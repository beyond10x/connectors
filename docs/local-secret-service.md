# Local Secret Service custody binding

The Linux custody binding (`secret_service`) implements immutable scoped writes and
exact-version reads against one qualified Linux Secret Service implementation. It is
one of the three platform bindings that
[custody semantics §5.1](../contracts/auth/custody/v1alpha1/semantics.md#51-platform-bindings-of-the-local-host)
names, beside the macOS login keychain and the Windows Credential Manager; the binding
is fixed when the binary is built, `setup check` reports it as `custody_backend`, and
none falls back to another. Its code is `crates/connectors-custody/src/secret_service`,
behind the `connectors-custody` backend trait; the host's `local::keyring::custody`
coordinator keeps the writer lock, the guards and the receipts and calls that trait.
It is infrastructure for the persistent GitLab journey. The
[SQLite coordinator](local-connection-registry.md) now binds connection publication
and guarded retirement. [Protected CLI entry and supervised GitLab reads](local-catalog-provider.md)
now use this binding. `setup check` qualifies the current daemon/storage against this exact
binding; that prerequisite alone does not establish a usable saved connection.

A headless or container host has no session bus and no keyring. There, an owner
configuration can explicitly select the sibling, read-only
[mounted-secret binding](local-mounted-secret-custody.md) instead; nothing selects it
when this binding is unusable, which still answers `custody_unavailable`.

## Selected implementation

The binding accepts two daemon builds, each by the SHA-256 of its installed binary:

| Build | Daemon SHA-256 | Upstream source | Package |
|---|---|---|---|
| Arch Linux `gnome-keyring 1:50.0-1` | `b9a71f6b4c4bfaf1759a99036b7b3ab6cf98b2b479c0c2a24f02f5f2ca53958b` | GNOME Keyring 50.0, commit `2ff8b070763ae025b90916a7b98643865819b451` | `gnome-keyring-1:50.0-1-x86_64.pkg.tar.zst`, SHA-256 `96c5f9dfd143103781ba78be1ee28e3a756e454adeb8a1a097ac34f7f5faed08` |
| Arch Linux `gnome-keyring 1:51.1-1` | `29cb44793218cbda04694fc11d6cdd8bac6cc69f2347be03e5c356c5455f9c00` | GNOME Keyring 51.1, commit `59efa448c41173d4f8a94bc3df705e692a88905c` (tag `51.1`) | `gnome-keyring-1:51.1-1-x86_64.pkg.tar.zst` from Arch `extra`, SHA-256 `8e6dc27e40ebadae6569098dff9fffcad4ca9f67c211951f80a17c01485b4de4`; its detached signature verified on 2026-12-01 against the Arch Linux packager keyring |

Both packages are in the Arch Linux package archive (`archive.archlinux.org/packages/g/gnome-keyring/`).
51.1 was admitted on 2026-12-01 after the custody fixture suite passed against it
(`custody on GNOME Keyring 51.1` in [`rust-gate.yml`](../.github/workflows/rust-gate.yml));
the `ignored CLI journeys` job still runs the 50.0 build. Different implementations or
daemon binaries require their own qualification; a version string is insufficient.
The initial filesystem admission is the local ext family (`EXT4_SUPER_MAGIC`),
tested on ext4. In-memory and other unqualified filesystem types are refused even
if their fsync call succeeds. This is a deliberately narrow initial binding.

Admission authenticates the local bus socket and unique Secret Service owner to
the effective UID. Production defaults to `/run/user/<uid>/bus`. An optional
`secret_service_socket` in the private owner configuration selects another absolute
local Unix socket with an owner-only parent and the same peer/daemon/storage checks.
The disposable CLI fixtures use that binding; no desktop collection is touched.
Environment-selected and remote buses remain excluded. It pins the unique bus name, opens a pidfd for
that owner's PID, verifies the executable digest, and requires the same mount and
user namespaces and filesystem root. A dead owner cannot be replaced underneath
an existing capability. There is no service activation, unlock, or prompt.

Only the collection behind the Secret Service `default` alias (`ReadAlias("default")`;
`login` on a stock GNOME Keyring), already unlocked, receives writes. The alias is read, never
set. Items already stored under `/org/freedesktop/secrets/collection/login` stay readable and
deletable when the alias resolves elsewhere; nothing is moved. The collection's file is
`<identifier>.keyring`, the identifier decoded from the object path the way GNOME Keyring
encodes it (`gkd_secret_util_build_path`: every byte but an ASCII letter or digit as `_` and two
lower-case hex digits, so `Standard_2dSchl_c3_bcsselbund` is `Standard-Schlüsselbund.keyring`).
Any other escape, a name that is not UTF-8 and a name with `/`, NUL, a control character, `.`
or `..` are refused. The default collection's identifier must equal the one the keyrings
directory's `default` file names (`login` when it is missing or empty), which the daemon
rereads on each client connection. A second keyring of one label is filed as `<label>_1.keyring`
and named `<label>_1` (path `<label>_5f1`), so the decoded name still names its file. An item is
read only while its own collection's file, the legacy `login` one included, is encrypted.
`items_at`, `remove_authority_at` and
`orphans_at` list and delete custody items by authority, reading attributes only. Test builds
refuse to open the session bus's Secret Service: they panic naming
`DBUS_SESSION_BUS_ADDRESS` (or the missing `secret_service_socket`) before any write. That guard covers
the writers and the inventory; `inspect_at` and `available_at`, which `setup check` reaches, still open the
session bus read-only in a test build and write nothing. The binding derives its storage directory from the
verified daemon's bounded environment, using the audited HOME/XDG and legacy
directory rules. It does not assume the client's environment matches the daemon's.
The temporary environment buffer is zeroized without diagnostics. Duplicate or
relative selected paths, library injection variables and the debug-only storage
override are refused. Every selected storage path component is then admitted
without symlinks; the collection file must be owner-only, regular and singly linked.

The binding verifies the
[encrypted binary file header](https://github.com/GNOME/gnome-keyring/blob/2ff8b070763ae025b90916a7b98643865819b451/pkcs11/secret-store/gkm-secret-binary.c)
before transferring any
credential and after writing. GNOME Keyring can store a collection with an empty
master password in textual form; that form is refused. No direct file read returns
credential material: only the nonsecret format header is inspected. Credential
values pass through Secret Service.

The implementation details come from the pinned upstream
[daemon initialization](https://github.com/GNOME/gnome-keyring/blob/2ff8b070763ae025b90916a7b98643865819b451/daemon/gkd-pkcs11.c),
[directory selection](https://github.com/GNOME/gnome-keyring/blob/2ff8b070763ae025b90916a7b98643865819b451/pkcs11/gkm/gkm-util.c),
[filename mapping](https://github.com/GNOME/gnome-keyring/blob/2ff8b070763ae025b90916a7b98643865819b451/pkcs11/secret-store/gkm-secret-module.c)
and [collection persistence](https://github.com/GNOME/gnome-keyring/blob/2ff8b070763ae025b90916a7b98643865819b451/pkcs11/secret-store/gkm-secret-collection.c).

## Acknowledgement and scoped identity

The existing [custody contract](../contracts/auth/custody/v1alpha1/semantics.md)
owns these semantics. The existing ESS `CustodyVersion` scope and store-version
tuple maps injectively to private lookup attributes: a format marker, local
authority UUID, allocated scope UUID and version UUID, plus the fixed native
`xdg:schema` marker `org.beyond10x.Connectors.Credential`. Setting that marker
explicitly prevents GNOME's binary-file compatibility reader from adding a
different default schema on reload. The host allocates and
records the tuple before a write. These are opaque store coordinates, not new
provider identities, public selectors or dispatch grants. Values and references
have no Debug or Serialize implementation. Secret byte buffers clear on drop.

The guarded writer refuses an existing exact version and always calls `CreateItem` with
replacement disabled. A process-local mutex and directory flock serialize the
lookup/create gap among cooperating Connectors instances. There is no listing of
credential values; searches are confined to the admitted collection and exact
scope/version attributes. Duplicate matches or changed attributes refuse. A
capability for one scope cannot read or write another scope's version.

After the native write acknowledgement, the binding reads back that exact item
and compares the opaque bytes, then opens the current encrypted file and fsyncs
it, its directory and the admitted ancestor directories. The reopened file matters:
GNOME uses an atomic rename to replace the previous inode. Its inspected
[transaction implementation](https://github.com/GNOME/gnome-keyring/blob/2ff8b070763ae025b90916a7b98643865819b451/pkcs11/gkm/gkm-transaction.c)
syncs the temporary file but does not provide the directory barrier in that write
path. The Connectors binding supplies it before acknowledging custody. This
assumes the filesystem and storage honor fsync; process restart tests do not
simulate a power failure or prove hardware behavior.

Any failure after `CreateItem` may have been sent returns `OutcomeUnknown`.
Neither a positive method response nor a readable candidate alone becomes a
durable acknowledgement. No automatic write retry or overwrite follows. A
candidate is never connection authority until the separate metadata coordinator
has acknowledged its publication. Failed repair must preserve a still-valid
published version.

The Secret Service plain transfer session is restricted to the authenticated local
bus. OS, D-Bus and service-owned buffers are outside the application's clearing
guarantee. Values remain opaque byte strings of 1–65536 bytes. This GNOME version
returns `text/plain` even for binary secrets, as its
[secret response code](https://github.com/GNOME/gnome-keyring/blob/2ff8b070763ae025b90916a7b98643865819b451/daemon/dbus/gkd-secret-secret.c)
shows. That label is accepted only under this qualified implementation; it never
selects a decoder, changes bytes, or grants authority. Each D-Bus method has a
two-second timeout, and backend errors expose only closed safe categories.

One process holds at most one transfer session per bus. Every handle that opens
the same socket shares one checked connection, and the session is opened at the
first `GetSecret` or `CreateItem`, never for a search, an alias read, a state
query or the inventory. It is closed with `Session.Close` when the process ends
its work (`connectors` closes it before it exits, the long-lived owner included),
after a transfer on it fails, and when the last handle of a connection not shared
with others drops it. A connection whose pinned owner no longer owns
`org.freedesktop.secrets` is replaced by a newly checked one at the next open; a
handle opened before keeps its pin and fails. GNOME Keyring 50.0 keeps the memory of
every session it opened (fixed in 51.0), so the number opened is held low on
purpose: `tests::session_reuse` counts the calls on the fixture's bus.

The registry checks the candidate's current acquisition/publication fence while
the backend holds its physical writer lock. The deletion path checks the durable
retirement fence, full 24-hour retention, terminal acquisition and absence of a
live use under the same lock. A paused writer cannot recreate an acknowledged
retired version. Unknown deletion retains its fence and cleanup obligation; a
subsequent exact guarded deletion may confirm absence and acknowledge completion.
These guards run in short metadata transactions before physical I/O; no SQLite
handle is retained over a Secret Service method call.

## Disposable qualification

The host test `disposable_secret_service_restart_and_failures` creates its own
private bus, encrypted keyring, fictional password and daemon processes beneath
the task's `TMPDIR`. It never connects to the desktop keyring. Every owned child
is killed and reaped on success or failure; temporary fixture files are removed
after the children exit. The test is opt-in because it needs the exact qualified
OS binary. Run it explicitly in addition to the repository gate. The journey binary is
built with `--features connectors-host/test-support`: that build panics, naming
`DBUS_SESSION_BUS_ADDRESS` or the missing `secret_service_socket`, before it writes the
session bus's Secret Service. A release build has no such guard and never refuses a user:

```sh
CARGO_BUILD_JOBS=2 cargo build --locked --offline -p connectors --features connectors-host/test-support
export CONNECTORS_TEST_CLI="$CARGO_TARGET_DIR/debug/connectors"
CARGO_BUILD_JOBS=2 cargo test --locked --offline -p connectors-host --lib \
  local::keyring -- --include-ignored --nocapture
```

The fixture lives beside the binding (`connectors_custody::secret_service::fixture`).
The custody contract suite, which every binding answers, runs against this binding in
the same kind of private fixture:

```sh
CARGO_BUILD_JOBS=2 cargo test --locked --offline -p connectors-custody -- \
  --ignored tests::secret_service_answers_the_custody_contract
```

Set `TMPDIR` and `CARGO_TARGET_DIR` to the task-owned paths described in the
[development guide](development.md). Qualification results and exact inputs belong
in dated evidence receipts; an ignored test is not a passing runtime check.

## Threat model

The adversary is anyone other than the configured owner user, plus a careless operator.
Connectors writes the bytes, from a protected entry source, into the encrypted collection behind the `default` alias (`login` on a stock GNOME Keyring); the textual empty-password form is refused. Items older versions wrote to `login` stay readable and deletable there.
Any process of the same user that
can reach the unlocked collection over the session bus, and root, can read the items:
same-user compromise is outside the promise. Item attributes are scoped and verified, the
writer refuses an existing version, and every storage component is admitted without
symbolic links. A locked or absent store is `custody_unavailable`, with no prompt and no
fallback. No value, locator or scope id appears in output, logs or errors. The
[mounted-secret binding](local-mounted-secret-custody.md#threat-model) compares the two
side by side.
