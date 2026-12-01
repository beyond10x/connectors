//! A private, disposable Secret Service: its own `dbus-daemon` and the
//! qualified `gnome-keyring-daemon`, under a task-owned `TMPDIR`. These
//! fixtures own every process and path they touch. They never connect to the
//! desktop bus, use a user's existing collection, or invoke an unlock prompt.
use super::SecretService;
use crate::{Result, Scope, State};
use std::{
    io::Write,
    os::unix::{fs::DirBuilderExt, fs::PermissionsExt, net::UnixStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

struct OwnedChild(Child);
impl Drop for OwnedChild {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub struct Fixture {
    daemon: Option<OwnedChild>,
    _bus: OwnedChild,
    pub root: tempfile::TempDir,
    pub socket: PathBuf,
    pub data: PathBuf,
    incarnation: u32,
}

/// The qualified daemon: `/usr/bin/gnome-keyring-daemon`, or the binary
/// `CONNECTORS_TEST_GNOME_KEYRING_DAEMON` names on a host whose installed
/// daemon is another release (docs/development.md § Ignored tests).
fn daemon() -> PathBuf {
    std::env::var_os("CONNECTORS_TEST_GNOME_KEYRING_DAEMON").map_or_else(
        || PathBuf::from("/usr/bin/gnome-keyring-daemon"),
        PathBuf::from,
    )
}

/// The members of the Secret Service method calls on a fixture's bus, in the
/// order the bus routed them. Only the header is read, never a body.
pub struct Monitor {
    calls: Arc<Mutex<Vec<String>>>,
    socket: PathBuf,
    _connection: zbus::blocking::Connection,
}

impl Monitor {
    /// Every call routed before this one returns: a `Ping` to the service is
    /// sent after the calls to count and waited for on the monitor.
    pub fn calls(&self) -> Vec<String> {
        let ping = |connection: &zbus::blocking::Connection| {
            connection.call_method(
                Some("org.freedesktop.secrets"),
                "/org/freedesktop/secrets",
                Some("org.freedesktop.DBus.Peer"),
                "Ping",
                &(),
            )
        };
        let connection = zbus::blocking::connection::Builder::async_io_unix_stream(
            UnixStream::connect(&self.socket).unwrap(),
        )
        .build()
        .unwrap();
        let before = self.count("Ping");
        let _ = ping(&connection);
        let until = Instant::now() + Duration::from_secs(5);
        while self.count("Ping") == before {
            assert!(Instant::now() < until, "the monitor saw no barrier");
            std::thread::sleep(Duration::from_millis(10));
        }
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|member| *member != "Ping")
            .cloned()
            .collect()
    }

    fn count(&self, member: &str) -> usize {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|m| *m == member)
            .count()
    }
}

fn private_directory(path: &Path) {
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(path)
        .unwrap();
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

impl Fixture {
    pub fn new() -> Self {
        let temporary = std::env::var_os("TMPDIR").expect("task-owned TMPDIR required");
        let root = tempfile::Builder::new()
            .prefix("secret-service-")
            .tempdir_in(temporary)
            .unwrap();
        // Production socket admission requires a private parent.
        std::fs::set_permissions(root.path(), std::fs::Permissions::from_mode(0o700)).unwrap();
        let socket = root.path().join("bus");
        let data = root.path().join("data");
        private_directory(&data.join("keyrings"));
        private_directory(&root.path().join("home"));
        let bus = OwnedChild(
            Command::new("/usr/bin/dbus-daemon")
                .args(["--session", "--nofork", "--nopidfile"])
                .arg(format!("--address=unix:path={}", socket.display()))
                .env_clear()
                .env("PATH", "/usr/bin")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let until = Instant::now() + Duration::from_secs(5);
        while UnixStream::connect(&socket).is_err() {
            assert!(Instant::now() < until, "private fixture bus unavailable");
            std::thread::sleep(Duration::from_millis(20));
        }
        let mut fixture = Self {
            daemon: None,
            _bus: bus,
            root,
            socket,
            data,
            incarnation: 0,
        };
        fixture.start(true);
        fixture
    }

    pub fn start(&mut self, unlock: bool) {
        assert!(self.daemon.is_none());
        self.incarnation += 1;
        let runtime = self
            .root
            .path()
            .join(format!("runtime-{}", self.incarnation));
        private_directory(&runtime);
        let mut command = Command::new(daemon());
        command
            .args([
                "--foreground",
                "--components=secrets",
                "--control-directory",
            ])
            .arg(&runtime)
            .env_clear()
            .env("PATH", "/usr/bin")
            .env("HOME", self.root.path().join("home"))
            .env("XDG_DATA_HOME", &self.data)
            .env("XDG_RUNTIME_DIR", &runtime)
            .env(
                "DBUS_SESSION_BUS_ADDRESS",
                format!("unix:path={}", self.socket.display()),
            )
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if unlock {
            command.arg("--unlock").stdin(Stdio::piped());
        } else {
            command.stdin(Stdio::null());
        }
        let mut daemon = OwnedChild(command.spawn().unwrap());
        if unlock {
            // Fictional fixture password, supplied only over the owned pipe.
            daemon
                .0
                .stdin
                .take()
                .unwrap()
                .write_all(b"connectors-disposable-keyring-password")
                .unwrap();
        }
        self.daemon = Some(daemon);
        let expected = if unlock {
            State::Available
        } else {
            State::Locked
        };
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            let state = UnixStream::connect(&self.socket)
                .ok()
                .and_then(super::state_of);
            if state == Some(expected) {
                break;
            }
            assert!(
                Instant::now() < until,
                "private fixture collection did not become ready"
            );
            assert!(
                self.daemon
                    .as_mut()
                    .unwrap()
                    .0
                    .try_wait()
                    .unwrap()
                    .is_none(),
                "fixture daemon exited"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pub fn stop(&mut self) {
        drop(self.daemon.take());
    }

    /// The collection a Secret Service alias resolves to on this bus.
    pub fn alias_target(&self, alias: &str) -> String {
        let connection = zbus::blocking::connection::Builder::async_io_unix_stream(
            UnixStream::connect(&self.socket).unwrap(),
        )
        .build()
        .unwrap();
        let reply = connection
            .call_method(
                Some("org.freedesktop.secrets"),
                "/org/freedesktop/secrets",
                Some("org.freedesktop.Secret.Service"),
                "ReadAlias",
                &(alias,),
            )
            .unwrap();
        let path: zbus::zvariant::OwnedObjectPath = reply.body().deserialize().unwrap();
        path.as_str().to_owned()
    }

    /// A monitor of this bus that records the member of every Secret Service
    /// method call from now on.
    pub fn monitor(&self) -> Monitor {
        let connection = zbus::blocking::connection::Builder::async_io_unix_stream(
            UnixStream::connect(&self.socket).unwrap(),
        )
        .build()
        .unwrap();
        // Subscribe before becoming a monitor: a message that arrives before the
        // iterator exists is not queued for it.
        let messages = zbus::blocking::MessageIterator::from(&connection);
        let rules = [
            "type='method_call',interface='org.freedesktop.Secret.Service'",
            "type='method_call',interface='org.freedesktop.Secret.Session'",
            "type='method_call',interface='org.freedesktop.Secret.Collection'",
            "type='method_call',interface='org.freedesktop.Secret.Item'",
            "type='method_call',interface='org.freedesktop.DBus.Peer',member='Ping'",
        ];
        connection
            .call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus.Monitoring"),
                "BecomeMonitor",
                &(&rules[..], 0u32),
            )
            .unwrap();
        let calls = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&calls);
        std::thread::spawn(move || {
            for message in messages {
                let Ok(message) = message else { break };
                let header = message.header();
                if header.message_type() != zbus::message::Type::MethodCall {
                    continue;
                }
                if let Some(member) = header.member() {
                    record.lock().unwrap().push(member.to_string());
                }
            }
        });
        Monitor {
            calls,
            socket: self.socket.clone(),
            _connection: connection,
        }
    }

    /// The binding for one scope over this fixture's bus.
    pub fn backend(&self, scope: Scope) -> Result<SecretService> {
        SecretService::connect_stream(UnixStream::connect(&self.socket).unwrap(), scope)
    }
}
