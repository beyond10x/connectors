//! The Linux binding: immutable, scoped versions in the qualified Secret
//! Service `login` collection, over an owner-checked local transport.
//! Inspection never activates a service, unlocks a collection or reads
//! credentials. No public management endpoint exposes this binding or its
//! private locators. See docs/local-secret-service.md.
#[cfg(any(test, feature = "test-support"))]
pub mod fixture;
mod fs;
mod gnome;
mod inventory;
pub use inventory::{CustodyItem, Orphans, Removal, items_at, orphans_at, remove_authority_at};

use crate::{
    Backend, CustodyBackend, Failure, MAX_BYTES, Material, Purpose, ReadBackend, Result, Scope,
    State, Version, admit_material,
};
use std::{
    collections::HashMap,
    os::{
        fd::AsRawFd,
        unix::{
            fs::{FileTypeExt, MetadataExt},
            net::UnixStream,
        },
    },
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};
use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

/// The collection older custody wrote to; still read when the alias differs.
pub const LOGIN_COLLECTION: &str = "/org/freedesktop/secrets/collection/login";
/// The alias of the user's persistent collection; custody writes behind it.
const DEFAULT_ALIAS: &str = "default";
const CREDENTIAL_SCHEMA: &str = "org.beyond10x.Connectors.Credential";
const SIGNING_SCHEMA: &str = "org.beyond10x.Connectors.ApprovalSigningKey";
const SERVICE: &str = "/org/freedesktop/secrets";
const SERVICE_INTERFACE: &str = "org.freedesktop.Secret.Service";
const COLLECTION_INTERFACE: &str = "org.freedesktop.Secret.Collection";
const ITEM_INTERFACE: &str = "org.freedesktop.Secret.Item";
const SESSION_INTERFACE: &str = "org.freedesktop.Secret.Session";
const CONTENT_TYPE: &str = "application/octet-stream";

type WireSecret = (OwnedObjectPath, Vec<u8>, Vec<u8>, String);

/// Passive state of the owner's runtime bus Secret Service.
pub fn inspect() -> State {
    inspect_at(None)
}
pub fn inspect_at(socket: Option<&Path>) -> State {
    Service::open(socket)
        .and_then(|service| service.state())
        .unwrap_or(State::Unavailable)
}

/// The owner's runtime bus, the socket every binding opens unless a test or a
/// configuration names another.
fn default_socket() -> PathBuf {
    PathBuf::from(format!("/run/user/{}/bus", fs::uid()))
}

fn local_stream_at(socket: Option<&Path>) -> zbus::Result<UnixStream> {
    // The initial Linux profile binds the owner's runtime bus. Do not accept a
    // caller-controlled TCP DBUS_SESSION_BUS_ADDRESS as local owner authority.
    let default = default_socket();
    let path = socket.unwrap_or(&default);
    fs::validate_path(path)
        .map_err(|_| zbus::Error::Failure("local transport unavailable".into()))?;
    let parent = path
        .parent()
        .ok_or_else(|| zbus::Error::Failure("local transport unavailable".into()))?;
    if fs::directory(parent, true).is_err() {
        return Err(zbus::Error::Failure("local transport unavailable".into()));
    }
    let metadata = std::fs::symlink_metadata(path)?;
    if !metadata.file_type().is_socket() || metadata.uid() != fs::uid() {
        return Err(zbus::Error::Failure("local transport unavailable".into()));
    }
    let stream = UnixStream::connect(path)?;
    Ok(stream)
}

fn check_peer(stream: &UnixStream) -> zbus::Result<()> {
    let mut peer: libc::ucred = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
    // SAFETY: peer is an initialized correctly sized output buffer, length is
    // writable, and stream retains ownership of the socket throughout the call.
    let status = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            std::ptr::from_mut(&mut peer).cast(),
            &mut length,
        )
    };
    if status != 0 || length as usize != std::mem::size_of::<libc::ucred>() || peer.uid != fs::uid()
    {
        return Err(zbus::Error::Failure("local transport unavailable".into()));
    }
    Ok(())
}

/// One checked connection to the Secret Service owner and the one secret
/// session it opens, lazily, at the first transfer of a secret (GetSecret,
/// CreateItem). A search, an alias read or a state query opens none. The
/// session is closed when the last handle drops the bus, when a transfer on it
/// fails, and when [`close_sessions`] ends the process's work.
struct Bus {
    connection: zbus::blocking::Connection,
    owner: zbus::names::OwnedUniqueName,
    session: Mutex<Option<OwnedObjectPath>>,
}

/// The buses this process shares, one per socket path. Every handle that names
/// the same socket reuses its connection and its one session.
static BUSES: Mutex<Vec<(PathBuf, Arc<Bus>)>> = Mutex::new(Vec::new());

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Bus {
    fn connect(stream: UnixStream) -> zbus::Result<Self> {
        check_peer(&stream)?;
        let connection = zbus::blocking::connection::Builder::async_io_unix_stream(stream)
            .method_timeout(Duration::from_secs(2))
            .build()?;
        let bus = zbus::blocking::fdo::DBusProxy::new(&connection)?;
        let service = zbus::names::BusName::try_from("org.freedesktop.secrets")?;
        if !bus.name_has_owner(service.clone())? {
            return Err(zbus::Error::Failure("service unavailable".into()));
        }
        let owner = bus.get_name_owner(service)?;
        if bus.get_connection_unix_user(owner.clone().into())? != fs::uid() {
            return Err(zbus::Error::Failure("service unavailable".into()));
        }
        drop(bus);
        // Pin the unique bus owner so a replaced service cannot inherit this check.
        Ok(Self {
            connection,
            owner,
            session: Mutex::new(None),
        })
    }

    /// The shared bus for `socket`: the cached one while its pinned owner still
    /// owns the service name, else a new checked connection that replaces it.
    fn shared(socket: Option<&Path>) -> zbus::Result<Arc<Self>> {
        let path = socket.map_or_else(default_socket, Path::to_path_buf);
        let mut buses = lock(&BUSES);
        if let Some(index) = buses.iter().position(|(cached, _)| *cached == path) {
            if buses[index].1.current() {
                return Ok(Arc::clone(&buses[index].1));
            }
            // A replaced or stopped service: its session is closed when the last
            // handle that still holds the bus drops it.
            drop(buses.swap_remove(index));
        }
        let bus = Arc::new(Self::connect(local_stream_at(Some(&path))?)?);
        buses.push((path, Arc::clone(&bus)));
        Ok(bus)
    }

    /// Whether the pinned owner still owns the service name. A bus daemon
    /// call; the Secret Service itself is not called.
    fn current(&self) -> bool {
        zbus::blocking::fdo::DBusProxy::new(&self.connection)
            .and_then(|bus| {
                Ok(bus.get_name_owner(zbus::names::BusName::try_from("org.freedesktop.secrets")?)?)
            })
            .is_ok_and(|owner| owner == self.owner)
    }

    fn proxy<'a>(
        &'a self,
        path: &'a str,
        interface: &'a str,
    ) -> zbus::Result<zbus::blocking::Proxy<'a>> {
        zbus::blocking::Proxy::new(&self.connection, self.owner.as_str(), path, interface)
    }

    /// The bus's one secret session, opened at the first call that transfers
    /// a secret and reused by every later one.
    fn session(&self) -> Result<OwnedObjectPath> {
        let mut session = lock(&self.session);
        if let Some(path) = session.as_ref() {
            return Ok(path.clone());
        }
        let proxy = self
            .proxy(SERVICE, SERVICE_INTERFACE)
            .map_err(unavailable)?;
        // The bus and service are authenticated to this local UID. This plain
        // session is never transported over TCP. D-Bus/OS buffers are outside
        // the transient application-buffer zeroization guarantee.
        let (output, path): (OwnedValue, OwnedObjectPath) = proxy
            .call("OpenSession", &("plain", Value::from("")))
            .map_err(unavailable)?;
        if path.as_str() == "/" {
            return Err(Failure::Unavailable);
        }
        if <&str>::try_from(&output).ok() != Some("") {
            self.close_path(&path);
            return Err(Failure::Unavailable);
        }
        *session = Some(path.clone());
        Ok(path)
    }

    /// Close `path` after a failed transfer on it, so the next transfer opens a
    /// new session instead of reusing one the service may have dropped.
    fn forget(&self, path: &OwnedObjectPath) {
        let mut session = lock(&self.session);
        if session.as_ref() == Some(path) {
            *session = None;
            drop(session);
            self.close_path(path);
        }
    }

    /// Close the session, if one is open.
    fn close(&self) {
        let taken = lock(&self.session).take();
        if let Some(path) = taken {
            self.close_path(&path);
        }
    }

    fn close_path(&self, path: &OwnedObjectPath) {
        if let Ok(proxy) = self.proxy(path.as_str(), SESSION_INTERFACE) {
            let _: zbus::Result<()> = proxy.call("Close", &());
        }
    }
}

impl Drop for Bus {
    fn drop(&mut self) {
        self.close();
    }
}

/// Close the secret session of every bus this process shares and forget the
/// buses: the end of the process's work. A handle still held keeps working; it
/// opens a new session at its next transfer.
pub fn close_sessions() {
    let buses = std::mem::take(&mut *lock(&BUSES));
    for (_, bus) in buses {
        bus.close();
    }
}

struct Service {
    bus: Arc<Bus>,
    collection: OwnedObjectPath,
    legacy: Option<OwnedObjectPath>,
}

impl Service {
    /// A service over its own connection, shared with no other handle. Test
    /// fixtures only.
    #[cfg(any(test, feature = "test-support"))]
    fn connect(stream: UnixStream) -> zbus::Result<Self> {
        Self::resolve(Arc::new(Bus::connect(stream)?))
    }

    /// A service over the process's shared bus for `socket`.
    fn open(socket: Option<&Path>) -> zbus::Result<Self> {
        Self::resolve(Bus::shared(socket)?)
    }

    fn resolve(bus: Arc<Bus>) -> zbus::Result<Self> {
        let service = bus.proxy(SERVICE, SERVICE_INTERFACE)?;
        // The collection behind the `default` alias is the user's chosen persistent
        // collection. The alias is only read, never set or changed. Items already
        // stored under `login` stay readable when the alias resolves elsewhere.
        let collection: OwnedObjectPath = service.call("ReadAlias", &(DEFAULT_ALIAS,))?;
        let collections: Vec<OwnedObjectPath> = service.get_property("Collections")?;
        if collection.as_str() == "/" || !collections.contains(&collection) {
            return Err(zbus::Error::Failure("collection unavailable".into()));
        }
        let login = OwnedObjectPath::try_from(LOGIN_COLLECTION)?;
        let legacy = (login != collection && collections.contains(&login)).then_some(login);
        drop(service);
        Ok(Self {
            bus,
            collection,
            legacy,
        })
    }

    /// The collection custody writes to, then the legacy one it still reads.
    fn collections(&self) -> impl Iterator<Item = &OwnedObjectPath> {
        std::iter::once(&self.collection).chain(self.legacy.as_ref())
    }

    fn proxy<'a>(
        &'a self,
        path: &'a str,
        interface: &'a str,
    ) -> zbus::Result<zbus::blocking::Proxy<'a>> {
        self.bus.proxy(path, interface)
    }

    fn state(&self) -> zbus::Result<State> {
        let collection = self.proxy(
            self.collection.as_str(),
            "org.freedesktop.Secret.Collection",
        )?;
        let locked: bool = collection.get_property("Locked")?;
        Ok(if locked {
            State::Locked
        } else {
            State::Available
        })
    }
}

/// Persistent custody for one admitted scope, pinned to one bus owner and its
/// qualified backing store. No activation, unlock, prompt, or fallback occurs.
/// Handles of one process that name the same socket share one connection and
/// one secret session.
pub struct SecretService {
    service: Service,
    scope: Scope,
    persistence: gnome::Persistence,
}

impl std::fmt::Debug for SecretService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SecretService")
            .field("scope", &self.scope)
            .finish_non_exhaustive()
    }
}

impl SecretService {
    pub fn open(scope: Scope) -> Result<Self> {
        Self::open_at(scope, None)
    }
    /// Open over the process's shared bus for `socket`; no secret session is
    /// opened until a read or write transfers a secret.
    pub fn open_at(scope: Scope, socket: Option<&Path>) -> Result<Self> {
        guard_session_bus(socket);
        Self::admit_service(Service::open(socket).map_err(unavailable)?, scope)
    }

    /// Open over an already connected bus stream, shared with no other handle.
    /// The peer, the service owner and the qualification are checked exactly
    /// as [`Self::open_at`] does; only the socket path admission is skipped.
    /// Test fixtures only.
    #[cfg(any(test, feature = "test-support"))]
    pub fn connect_stream(stream: UnixStream, scope: Scope) -> Result<Self> {
        Self::admit_service(Service::connect(stream).map_err(unavailable)?, scope)
    }

    fn admit_service(service: Service, scope: Scope) -> Result<Self> {
        if service.state().map_err(unavailable)? != State::Available {
            return Err(Failure::Unavailable);
        }
        let persistence = gnome::Persistence::admit(&service)?;
        Ok(Self {
            service,
            scope,
            persistence,
        })
    }

    /// Make the durability barrier fail, as a failed fsync would.
    #[cfg(any(test, feature = "test-support"))]
    pub fn fail_synchronization(&self, fail: bool) {
        self.persistence
            .fail_sync
            .store(fail, std::sync::atomic::Ordering::SeqCst);
    }

    /// Whether the collection holds an item for this exact version.
    #[cfg(any(test, feature = "test-support"))]
    pub fn contains(&self, version: Version) -> Result<bool> {
        self.find(version).map(|item| item.is_some())
    }

    /// Run the durability barrier alone.
    #[cfg(any(test, feature = "test-support"))]
    pub fn synchronize(&self) -> Result<()> {
        self.persistence.synchronize()
    }

    /// Add an unexpected attribute to a version's native item, as another
    /// application on the bus could.
    #[cfg(any(test, feature = "test-support"))]
    pub fn tamper_attributes(&self, version: Version) -> Result<()> {
        let item = self.find(version)?.ok_or(Failure::Missing)?;
        let proxy = self
            .service
            .proxy(item.as_str(), ITEM_INTERFACE)
            .map_err(unavailable)?;
        let mut attrs = self.attributes(version);
        attrs.insert("unexpected.attribute", "fictional".to_owned());
        proxy
            .set_property("Attributes", attrs)
            .map_err(|_| Failure::Unavailable)
    }

    fn attributes(&self, version: Version) -> HashMap<&'static str, String> {
        let (schema, format) = match self.scope.purpose() {
            Purpose::Credential => (CREDENTIAL_SCHEMA, "custody/1"),
            Purpose::ApprovalSigning => (SIGNING_SCHEMA, "approval-signing-custody/1"),
        };
        HashMap::from([
            ("xdg:schema", schema.to_owned()),
            ("connectors.format", format.to_owned()),
            ("connectors.authority", self.scope.authority().to_string()),
            ("connectors.scope", self.scope.allocation().to_string()),
            ("connectors.version", version.id().to_string()),
        ])
    }

    fn find(&self, version: Version) -> Result<Option<OwnedObjectPath>> {
        let mut items: Vec<OwnedObjectPath> = Vec::new();
        for collection in self.service.collections() {
            let proxy = self
                .service
                .proxy(collection.as_str(), COLLECTION_INTERFACE)
                .map_err(unavailable)?;
            let found: Vec<OwnedObjectPath> = proxy
                .call("SearchItems", &(self.attributes(version),))
                .map_err(unavailable)?;
            items.extend(found);
        }
        if items.len() > 1 {
            return Err(Failure::Conflict);
        }
        let Some(item) = items.into_iter().next() else {
            return Ok(None);
        };
        if !self.is_item(&item) {
            return Err(Failure::Unavailable);
        }
        let item_proxy = self
            .service
            .proxy(item.as_str(), ITEM_INTERFACE)
            .map_err(unavailable)?;
        let attributes: HashMap<String, String> =
            item_proxy.get_property("Attributes").map_err(unavailable)?;
        let expected = self.attributes(version);
        if attributes.len() != expected.len()
            || expected.iter().any(|(k, v)| attributes.get(*k) != Some(v))
        {
            return Err(Failure::Denied);
        }
        drop(item_proxy);
        Ok(Some(item))
    }

    fn is_item(&self, path: &OwnedObjectPath) -> bool {
        self.service.collections().any(|c| is_item_of(path, c))
    }
}

impl ReadBackend for SecretService {
    fn kind(&self) -> CustodyBackend {
        CustodyBackend::SecretService
    }

    fn scope(&self) -> Scope {
        self.scope
    }

    fn state(&self) -> State {
        self.service.state().unwrap_or(State::Unavailable)
    }

    fn admit(&self, version: Version) -> Result<()> {
        if version.scope() != self.scope {
            return Err(Failure::Denied);
        }
        self.persistence.check_process()?;
        if self.service.state().map_err(unavailable)? != State::Available {
            return Err(Failure::Unavailable);
        }
        self.persistence.check_encrypted()?;
        Ok(())
    }

    fn read(&self, version: Version) -> Result<Material> {
        self.admit(version)?;
        let item = self.find(version)?.ok_or(Failure::Missing)?;
        // `admit` qualifies the collection custody writes to. The item may be in
        // the legacy `login` one: qualify the file of the collection holding it.
        let holder = self
            .service
            .collections()
            .find(|c| is_item_of(&item, c))
            .ok_or(Failure::Unavailable)?;
        self.persistence
            .check_encrypted_collection(holder.as_str())?;
        let proxy = self
            .service
            .proxy(item.as_str(), ITEM_INTERFACE)
            .map_err(unavailable)?;
        let opened = self.service.bus.session()?;
        let ((session, parameters, bytes, content_type),): (WireSecret,) =
            match proxy.call("GetSecret", &(&opened,)) {
                Ok(reply) => reply,
                Err(_) => {
                    self.service.bus.forget(&opened);
                    return Err(Failure::Unavailable);
                }
            };
        let secret = Material::new(bytes);
        if session != opened
            || !parameters.is_empty()
            // This qualified GNOME implementation always returns text/plain,
            // including for binary values. The custody contract treats bytes as
            // opaque; this backend label cannot select a parser or authority.
            || content_type != "text/plain"
            || secret.is_empty()
            || secret.len() > MAX_BYTES
        {
            return Err(Failure::Unavailable);
        }
        self.admit(version)?;
        self.persistence
            .check_encrypted_collection(holder.as_str())?;
        Ok(secret)
    }
}

impl Backend for SecretService {
    /// A successful method call alone is insufficient. Verify the exact stored
    /// bytes, then synchronize the encrypted backing file and its directories.
    /// Any failure once CreateItem may have been sent is OutcomeUnknown. Never
    /// retry it here, overwrite, or silently accept an existing version.
    fn write_new(
        &self,
        version: Version,
        material: &Material,
        until: Instant,
        guard: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        admit_material(self.scope, material, MAX_BYTES)?;
        let _lock = self.persistence.lock(until)?;
        self.admit(version)?;
        // The coordinator rechecks publication/retirement while this physical
        // lock excludes deletion. It closes its metadata handle before returning.
        guard()?;
        if self.find(version)?.is_some() {
            return Err(Failure::Conflict);
        }
        let attrs = self.attributes(version);
        let mut properties: HashMap<&str, Value<'_>> = HashMap::new();
        properties.insert(
            "org.freedesktop.Secret.Item.Label",
            Value::from(match self.scope.purpose() {
                Purpose::Credential => "Connectors credential",
                Purpose::ApprovalSigning => "Connectors approval signing key",
            }),
        );
        properties.insert("org.freedesktop.Secret.Item.Attributes", Value::from(attrs));
        let session = self.service.bus.session()?;
        let secret = (
            &session,
            Vec::<u8>::new(),
            material.as_bytes(),
            CONTENT_TYPE,
        );
        let proxy = self
            .service
            .proxy(self.service.collection.as_str(), COLLECTION_INTERFACE)
            .map_err(unavailable)?;
        let (item, prompt): (OwnedObjectPath, OwnedObjectPath) =
            match proxy.call("CreateItem", &(properties, secret, false)) {
                Ok(reply) => reply,
                Err(_) => {
                    self.service.bus.forget(&session);
                    return Err(Failure::OutcomeUnknown);
                }
            };
        if prompt.as_str() != "/" || !is_item_of(&item, &self.service.collection) {
            return Err(Failure::OutcomeUnknown);
        }
        // Check for duplicates as well as a wrong returned item before ack.
        if self
            .find(version)
            .map_err(|_| Failure::OutcomeUnknown)?
            .as_ref()
            != Some(&item)
        {
            return Err(Failure::OutcomeUnknown);
        }
        let retained = self.read(version).map_err(|_| Failure::OutcomeUnknown)?;
        if !retained.ct_eq(material.as_bytes()) {
            return Err(Failure::OutcomeUnknown);
        }
        self.persistence
            .synchronize()
            .map_err(|_| Failure::OutcomeUnknown)?;
        self.admit(version).map_err(|_| Failure::OutcomeUnknown)?;
        Ok(())
    }

    /// Recovery of a staged signing key only. Readback alone never converts a
    /// credential version into publication authority; the caller validates the
    /// seed while the physical writer lock excludes retirement.
    fn confirm(
        &self,
        version: Version,
        until: Instant,
        guard: impl FnOnce() -> Result<()>,
        validate: impl FnOnce(&Material) -> Result<()>,
    ) -> Result<()> {
        let _lock = self.persistence.lock(until)?;
        self.admit(version)?;
        guard()?;
        let material = self.read(version)?;
        admit_material(self.scope, &material, MAX_BYTES)?;
        validate(&material)?;
        self.persistence
            .synchronize()
            .map_err(|_| Failure::OutcomeUnknown)?;
        self.admit(version).map_err(|_| Failure::OutcomeUnknown)?;
        Ok(())
    }

    fn delete(
        &self,
        version: Version,
        until: Instant,
        guard: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let _lock = self.persistence.lock(until)?;
        self.admit(version)?;
        guard()?;
        // The collection whose file the delete rewrote: the legacy `login` one when
        // the item was found there, else the one custody writes to.
        let mut touched = self.service.collection.clone();
        if let Some(item) = self.find(version)? {
            if let Some(owner) = self.service.collections().find(|c| is_item_of(&item, c)) {
                touched = owner.clone();
            }
            let proxy = self
                .service
                .proxy(item.as_str(), ITEM_INTERFACE)
                .map_err(unavailable)?;
            let prompt: OwnedObjectPath = proxy.call("Delete", &()).map_err(unknown)?;
            if prompt.as_str() != "/" {
                return Err(Failure::OutcomeUnknown);
            }
        }
        if self
            .find(version)
            .map_err(|_| Failure::OutcomeUnknown)?
            .is_some()
        {
            return Err(Failure::OutcomeUnknown);
        }
        self.persistence
            .synchronize_collection(touched.as_str())
            .map_err(|_| Failure::OutcomeUnknown)?;
        Ok(())
    }
}

/// Passive qualification of the current custody owner and encrypted storage.
/// Opens no secret session and reads no credential item or encrypted payload.
pub fn available() -> bool {
    available_at(None)
}
pub fn available_at(socket: Option<&Path>) -> bool {
    (|| -> Result<()> {
        let service = Service::open(socket).map_err(unavailable)?;
        if service.state().map_err(unavailable)? != State::Available {
            return Err(Failure::Unavailable);
        }
        let persistence = gnome::Persistence::admit(&service)?;
        persistence.check_process()?;
        Ok(())
    })()
    .is_ok()
}

/// Passive state over an already connected bus stream. Test fixtures only.
#[cfg(any(test, feature = "test-support"))]
pub fn state_of(stream: UnixStream) -> Option<State> {
    Service::connect(stream).ok().and_then(|s| s.state().ok())
}

fn is_item_of(path: &OwnedObjectPath, collection: &OwnedObjectPath) -> bool {
    path.as_str()
        .strip_prefix(collection.as_str())
        .is_some_and(|suffix| {
            suffix.starts_with('/') && suffix.len() > 1 && !suffix[1..].contains('/')
        })
}

/// Under a test build the session bus's Secret Service is the operator's real
/// keyring: a test run that would open it fails here, before any write.
#[cfg(any(test, feature = "test-support"))]
fn guard_session_bus(socket: Option<&Path>) {
    let address = std::env::var("DBUS_SESSION_BUS_ADDRESS").ok();
    if let Some(reason) = session_bus_refusal(socket, address.as_deref()) {
        panic!("{reason}");
    }
}
#[cfg(not(any(test, feature = "test-support")))]
fn guard_session_bus(_: Option<&Path>) {}

/// Why a test run may not open this bus, or `None` when it may.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn session_bus_refusal(socket: Option<&Path>, address: Option<&str>) -> Option<String> {
    let session = PathBuf::from(format!("/run/user/{}/bus", fs::uid()));
    let from_address = address
        .and_then(|a| a.strip_prefix("unix:path="))
        .map(|a| PathBuf::from(a.split(',').next().unwrap_or_default()));
    let same = |a: &Path, b: &Path| {
        a == b
            || matches!((std::fs::canonicalize(a), std::fs::canonicalize(b)),
                (Ok(x), Ok(y)) if x == y)
    };
    let target = socket.unwrap_or(&session);
    if !same(target, &session) {
        return None;
    }
    let named = from_address.as_deref().is_some_and(|p| same(p, &session));
    Some(if named {
        format!(
            "refusing to open the session bus Secret Service ({}) from a test run: \
             DBUS_SESSION_BUS_ADDRESS points at it; use the private fixture and \
             pass its socket",
            session.display()
        )
    } else {
        format!(
            "refusing to open the session bus Secret Service ({}) from a test run: \
             no secret_service_socket was given; use the private fixture and pass \
             its socket",
            session.display()
        )
    })
}

fn unavailable<T>(_: T) -> Failure {
    Failure::Unavailable
}
fn unknown<T>(_: T) -> Failure {
    Failure::OutcomeUnknown
}
