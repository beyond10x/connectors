# Changelog

## 0.81.0 — 2026-12-01

### Added

- Secret Service custody admits the GNOME Keyring 51.1 daemon build beside 50.0: the Arch
  Linux `gnome-keyring 1:51.1-1` executable, SHA-256
  `29cb44793218cbda04694fc11d6cdd8bac6cc69f2347be03e5c356c5455f9c00` (pull request 323). A host
  that moved to 51.1 was refused before any session, and every credential read answered
  `custody_unavailable` at stage `custody` with `next_action` `unlock_keyring`. Any other daemon
  binary is still refused. The receipts of both builds (daemon digest, upstream tag commit,
  package file and its digest, signature check) are in
  [Secret Service custody](docs/local-secret-service.md#selected-implementation).

### Fixed

- A process opens at most one Secret Service transfer session and closes it (pull request 322).
  Before, every opening of the binding opened a new bus connection and a new session, also for
  work that transfers no secret, and the owner opened one per credential read; GNOME Keyring
  50.0 keeps the memory of every session it opened, so a busy owner grew the daemon without
  bound. Now every handle of a process that names the same socket shares one checked
  connection and one session, opened at the first `GetSecret` or `CreateItem` only; a search,
  an alias read, a state query, the availability check and the inventory open none. The
  session is closed with `Session.Close` when `connectors` exits, the owner included, after a
  transfer on it fails, and when the last handle of an unshared connection drops it. Measured
  on the private fixture's bus: six reads in one process took six sessions before and one now;
  a search-only sequence took one before and none now. No command, answer or record changes.

### Development

Nothing in this section changes an installed binary.

- The private Secret Service fixture starts the daemon `CONNECTORS_TEST_GNOME_KEYRING_DAEMON`
  names, and the ignored-test runner admits either qualified build there.
- The CI job `custody on GNOME Keyring 51.1` runs the Secret Service tests against the 51.1
  build; `ignored CLI journeys` keeps 50.0.

## 0.80.0 — 2026-11-27

### Added

- `connectors invoke --retry-not-attempted <n>` tries a keyed write up to `n` times, 1 to 10
  (story:invoke-retries-a-write-that-was-not-attempted-and-never-sends-one-twice). The owner
  makes the tries one after another on the instance's worker, inside the write's 20-second
  deadline, and makes another only while the provider answered the preflight with its own
  timeout or capacity answer and nothing was sent; every other answer ends the tries, and a
  write classified `applied`, `refused` or `unknown` is never sent again. No try starts after
  the caller was interrupted, or with less left before the deadline than the last try took
  plus 3 seconds. A try made again records no attempt and spends no proof and no grant use.
  The answer's `mutation.tries` names the tries made, 0 on a same-key replay; a write
  classified `unknown` exits 3 under the option. The option without `--idempotency-key`, or
  outside 1 to 10, is `invalid_input` naming `retry_not_attempted` at `arguments`. Without
  the option a write answers as before, with no `tries`.

## 0.79.0 — 2026-11-26

### Added

- Each release page carries `connectors-<version>-x86_64-unknown-linux-musl.tar.gz` beside the
  `x86_64-unknown-linux-gnu` archive, with the same binaries and layout, and `SHA256SUMS` names
  it. Its binaries are statically linked and need no C library, so they run on Alpine and other
  Linux systems without glibc. The release workflow checks each one before it is packed: `file`
  and `readelf` show no program interpreter and no shared library, and it answers `--version`
  in a plain `alpine:3` container with no network (`deploy/release/check-static.sh`). The
  pull-request workflow `musl-static.yml` builds and checks them when `Cargo.lock`,
  `rust-toolchain.toml` or the cargo configuration changes. The musl binaries use musl's own
  memory allocator; no faster allocator is linked until one is measured on the forge.

### Fixed

- A provider call whose budget ends before its connection opened, the TLS handshake included,
  answers `Timeout` without the provider's-timeout mark: no request was sent
  (story:a-provider-budget-that-ends-in-an-unanswered-tls-handshake-is-marked-as-the-providers-timeout).
  Before, it was marked as the provider's timeout. A connect may use the whole budget; a call
  sent on an open connection whose budget ends is the provider's timeout, as before.
- The host and the mounted custody make the `close_range` and `renameat2` system calls
  through `syscall`, not through the C library's wrappers, which the musl that Rust links
  statically does not have; the workspace built for glibc only. The calls, their flags and
  their errors are unchanged.

### Development

Nothing in this section changes an installed binary.

- The sixteen `ess_model` tests of the SQL adapter read schemas generated once per test run
  (story:the-sixteen-ess-model-tests-read-schemas-generated-once-per-run).
- Two MCP tests no longer wait out the 20 s request budget a listed tool needs
  (story:two-mcp-tests-wait-out-the-20-s-request-budget-a-listed-tool-needs).
- Ten `connectors-host` tests of the clock's second attempt end below quorum at once and no
  longer race a 2 s to 5 s write deadline on a slow runner.
- The gate's `apt-get update` runs under a time bound per attempt with three attempts, and the
  package steps of the gate have a step time limit.

## 0.78.3 — 2026-11-26

### Changed

- The metadata store builds the Entity Runtime registry and the map of its commands once per
  process (story:the-entity-runtime-registry-and-the-definition-bundle-are-built-once-per-process).
  Before, every persist and every fresh open of the store parsed the compiled-in definition
  bundle (469,676 bytes) and built the registry again, and a persist parsed it a second time.
  A failed build is kept and answered as `metadata_unavailable` on every later call. Records,
  errors and their order do not change.

### Development

Nothing in this section changes an installed binary: a release build reads none of the
variables below, and the SQL change is reached only by the adapter's own tests.

- `connectors_sdk::debug_override_ms` is the one place a build with `debug_assertions` reads a
  `CONNECTORS_TEST_OVERRIDE_*` variable; the owner is handed every such variable in a debug
  build (story:one-debug-only-override-helper-is-forwarded-to-the-owner-and-off-in-a-release-build).
  The HTTP client's request and connect timeouts are read through it, with production's 15 s
  and 5 s as defaults.
- The SQL adapter's query deadline no longer panics on a query timeout too large to add to the
  time now; production's query timeout stays 10 s, and only the adapter's tests set another
  (story:five-tests-no-longer-wait-out-the-http-and-sql-client-timeouts).
- The gate's `cargo run` calls name their program with `--bin`, so the three programs build
  with the workspace's feature set; the gate's workspace build no longer compiles 40 crates a
  second time (story:the-forges-gate-job-compiles-once-and-prints-its-time-per-step).
- The lane `slow` runs every `slow_lane_` test, each bound to 60 s.
- Tests of the gate's test step no longer wait out production timeouts and locks: the
  catalog provider tests read a committed lowering of the released definition, the MySQL test
  fixture sets `TCP_NODELAY`, and tests of the host, the CLI, the MCP server, the custody jail
  and the adapters wait for what they assert. Each change is a story of
  `story:the-gates-test-step-ends-within-120-s-on-the-forge`.

## 0.78.2 — 2026-11-24

### Changed

- The repository's gate and its step of the ignored tests print how long each of their steps
  ran (story:the-forges-gate-job-compiles-once-and-prints-its-time-per-step).
  `connectors-build gate` prints `gate: step ran <seconds> s: <name>` when a step ends and a
  table `gate: time per step` with one row per step and their sum when the program ends, also
  when an error ended a step; without `--msrv` the gate has 27 steps. `connectors-build
  ignored` prints the same lines on standard error for its four steps, so its report on
  standard output stays one JSON document. No step is added, removed or reordered, and no
  command of a step changes ([development guide](docs/development.md)). Read from the gate job
  of pull request 295, the first run with the lines: 1,948.1 s in the 27 steps, of them 638.6 s
  the tests, 599.3 s the build of the test binaries and 203.2 s the build of the workspace,
  after 344 s for the build of `connectors-build` itself. Nothing changes for an installed
  binary.

## 0.78.1 — 2026-11-24

### Changed

- The repository's gate and its step of the ignored tests (`connectors-build gate`,
  `connectors-build ignored`) start cargo without the `CARGO_MANIFEST_*` and `CARGO_PKG_*`
  variables that `cargo run` hands them
  (story:the-forges-gate-job-compiles-once-and-prints-its-time-per-step). With them set, cargo
  ran the build script of `ring` again at each change between a cargo of the shell and a cargo
  of the gate, and compiled `ring` and everything that depends on it again: in the gate job of
  pull request 293, 209 s inside the gate and 48 s at the start of the ignored step were read
  from the log, and the 567 s without a line in that step are inferred to be the same, of
  3,175 s. Nothing changes for an installed binary. Corrected after the release, from the gate
  job of pull request 294, the first with the change: the ignored step took 6 s (617 s on 293)
  and `ring` was compiled 3 times (5 on 293), but the build inside the gate still took 250 s,
  so the 209 s above were not a cost of `ring`.

### Fixed

- `file.upload` of the Slack catalog works through the local CLI
  (story:a-file-upload-through-the-local-cli-is-sent-with-its-ports). Since 0.74.0, which
  added the operation, every upload that was prepared, approved and sent with `connectors
  invoke` was answered `forbidden` at stage `dispatch`, classification `refused`, with
  nothing shared and only `auth.test` sent: the provider child committed the write without
  the upload's slot and byte ports, and the engine refuses an upload sent without them. The
  three requests of an upload (the slot, the bytes, the share) are now sent on that path
  too. The served host was not affected. No command, configuration member or answer member
  changes. An upload through the local CLI keeps its bounds: an approval input of at most
  256 KiB counting the base64 text, a file of about 196,000 bytes
  ([Slack catalog](docs/catalog-slack.md#files)). The three requests share the invocation's
  deadline: one that ends while the slot or the byte request is unanswered is answered
  `outcome_unknown` with `timeout`, with nothing shared.

## 0.78.0 — 2026-11-24

### Added

- A standing grant can bind a target member to a pattern or to a set of values
  (story:standing-grant-binds-a-pattern-or-a-value-set), so one grant covers a caller whose
  target changes on every call. A target member of a `connectors.standing-grants/1` grant holds
  exactly one of `value` (the exact value, as before), `pattern` and `one_of`:
  `{"pointer": "/issueIdOrKey", "pattern": "^DEV-[0-9]+$"}` admits every string the pattern
  matches whole, and `{"pointer": "/target_status", "one_of": ["10000", "10235"]}` admits each
  listed value. A pattern is written in the syntax of the Rust `regex` crate, starts with `^`,
  ends with `$`, and matches the whole value, case-sensitively; `\d` and `\w` are
  Unicode-aware, so write `[0-9]` for ASCII digits. A pattern folds case only with
  Unicode matching off, written as a group around the letters (`^(?i-u:sk)-[0-9]+$`, which
  folds ASCII letters only); inside the group and behind a bare `(?i-u)` the pattern is in
  byte mode, where `.`, a negated class, `\W` and every other class that can match a byte
  outside ASCII (`\D`, `\S`) are refused. `^(?i)dev$` is refused, since
  the Unicode case fold admits look-alikes. `.` matches every character but U+000A. A pattern
  is matched against a value of at most its `max_value_bytes`, which falls as the pattern's
  compiled program grows (`^DEV-[0-9]+$`: 22,055 bytes; `^Release review of (?s:.*)$`:
  8,192); a longer string is outside the grant. The writes one such grant covers share its
  `max_per_hour`. Bounds: a pattern of at most 256 bytes and 65,536 bytes compiled, at most 64
  pattern members in a grant file, 1 to 64 distinct values in a `one_of`. On a grant with
  `input_keys`, a target pointer may now lie below an `input_keys` pointer through an array
  index (`/a/list/0/text` beside `/a/list`), which is how a closed grant binds a member inside
  an array. This holds for the served grant file and for the local signed file
  (`approvals grant-standing`); no command or flag is added, and
  `list-standing` shows each member with the key it was written with and a pattern member
  also with `max_value_bytes`, the one added result member. A grant file with
  `value` members only is read and written as before. A host or CLI older than this release
  does not read a file that has a `pattern` member, a `one_of` member or such a pointer pair:
  the served host answers every write `unavailable`, the local `invoke` answers
  `approval_required` and the `approvals` commands `invalid_configuration`. Upgrade before you
  mount or sign such a file ([running services](docs/running-services.md#standing-write-grants),
  [local approvals](docs/local-approvals.md#a-grant-for-many-targets)).

### Fixed

- The release workflow publishes the archives of a tag also when the container image is
  built first. The job that uploads the archives to the release page took every artifact of
  the run; when the image job ended before it, the run also held the two build records of
  the image build, and the job stopped at its count of four files. This left 0.77.1 without
  archives. The job now takes the archive artifacts only.

## 0.77.2 — 2026-11-24

### Changed

- The local gate (`connectors-build gate`) lints the host and the CLI (`connectors-host`,
  `connectors`) for `x86_64-pc-windows-gnu` after the Linux lint, so code that is dead or
  does not compile on Windows fails on the workstation, before a push. The gate needs the Rust
  target `x86_64-pc-windows-gnu` on the pinned toolchain and the C compiler
  `x86_64-w64-mingw32-gcc`; without one of them it ends non-zero at its start and names what
  is missing
  ([development](docs/development.md#the-windows-lint)).

### Fixed

- An approved write no longer fails because one clock check got no answer. `approvals issue`,
  `approvals grant-standing`, `revoke-standing` and `list-standing`, a write through `invoke`
  and the recovery of a prepared write ask the clock sources a second time when the first
  attempt refused `below_quorum` with no `unverified` source and their deadline still holds
  one two-second query deadline plus a reserve (one second; three seconds before the first
  of a write's two readings). The second attempt uses new sockets and new nonces, and no
  third follows: one acquisition waits at most four seconds on the network (before: two),
  and a write at most eight (before: four). Before, one attempt below its quorum in any of
  the three acquisitions of an approved write (one in `issue`, two in `invoke`) answered
  `unavailable` (`stage` `readiness` from `issue`, `not_attempted` at `stage` `admission`
  from `invoke`) before any provider request. `approvals clock-check` still asks every
  source once and shows the dropout
  ([clock contract](contracts/service/clock.md#second-attempt),
  [local clock](docs/local-clock.md)).

## 0.77.1 — 2026-11-24

### Added

- The release archives hold `connectors-sql`, the program of the `mysql` and `postgres`
  connectors, beside the six programs they held, and the container image holds it with them:
  a released install reads `mysql/<instance>` and `postgres/<instance>` without a build from
  source. `connectors-sql --version` prints `connectors-sql <version>`; before, the option was
  refused. The MySQL guide has a section on a managed read replica and says what `query.read`
  does with a statement's own `LIMIT … OFFSET …`
  ([MySQL guide](docs/local-mysql-cli.md#a-managed-mysql-replica)); the Loki guide says that a
  Loki without a credential is not served and names the route through Grafana
  ([Loki guide](adapters/loki/README.md#through-grafana)).

### Changed

- A build from source uses the Rust toolchain that the new file `rust-toolchain.toml` names:
  1.98.1 with rustfmt and clippy. rustup installs it on the first `cargo` call in the
  checkout. The released binaries were built with 1.98.1 before and do not change, and no
  manifest changes its `rust-version`. The release workflow refuses to build a tag whose
  commit has no `rust-toolchain.toml`, so it no longer rebuilds the archives of 0.77.0 or an
  earlier tag
  ([development](docs/development.md)).
- The clock example names `time.txryan.com` at 149.56.214.17 (before: 148.113.255.71; the
  name moved, the key is the same). An installation that copied the old address reads that
  source as `unreachable` in `clock-check`
  ([local clock](docs/local-clock.md)).

## 0.77.0 — 2026-11-24

### Added

- A standing grant can close a write's input: the optional member `input_keys` of a grant in a
  `connectors.standing-grants/1` file lists, as JSON pointers (at most 16, the list may be
  empty), the input members a caller may set beside the grant's target. A write whose input
  holds any other member, or nests deeper than 64 levels, is outside that grant and is answered
  `approval_required` with no provider request and no attempt. A listed pointer admits
  everything below it; an array is admitted or refused whole, so a pointer into an array covers
  nothing. A closed list limits its own grant only: a second grant for the same instance,
  operation and target without `input_keys` admits what the first refuses. A grant without
  `input_keys` admits what it admitted before. A host older than this release refuses a grant
  file that has the member as malformed and answers every write `unavailable`: upgrade the
  served host before mounting such a file
  ([running services](docs/running-services.md#standing-write-grants)).
- A keyed write through the local CLI runs under a standing grant
  (story:local-invoke-admits-a-keyed-write-under-a-standing-grant): `connectors invoke
  <connector>/<instance> <operation> --idempotency-key <key>` with no `--approval-file` is
  admitted when a grant the operator signed covers it. Three commands manage an instance's
  grants: `approvals grant-standing --input-file <file>` (`{operation, target, input_keys,
  not_after_unix_ms, max_per_hour}`; answers `{grant_id, path}`), `approvals revoke-standing
  <grant id>` and `approvals list-standing`. The grants live in one file signed by the
  instance's approval key, named by the new optional configuration member `standing_grants =
  "<absolute path>"` of `[adapters.<alias>]` and `[connectors.<connector>.instances.<instance>]`.
  An instance without the member is unchanged in every byte. The configuration format does
  not change, and a binary older than this release refuses a configuration that carries the
  member, as it refuses any unknown key.
  The answer of a write under a grant names it in the new member `mutation.standing.grant_id`,
  on the fresh write, on a replay of its key and on a failure that has an attempt. A write no
  grant covers is `approval_required` with `mutation.classification` `not_attempted`, no
  provider request and no attempt; the answer does not say which part of the grant it missed.
  A write over the grant's hourly cap is answered with the new failure code `rate_limited`
  and the new member `retry_after_seconds` (1 to 3,600). A proof that is refused stays
  refused: a write with `--approval-file` never falls back to a grant. On an instance with
  `standing_grants`, an `--approval-file` that holds no byte is now answered by the CLI as no
  `--approval-file` is (`approval_required` with `approval_steps`, `next_action` `none`), and
  no owner is started for it. The attempt of a write under a grant records `approval_mode`
  `not_required`; the grant's id is bound to it in `<state>/standing-grants.sqlite3`
  ([standing grants](docs/local-approvals.md#standing-grants); contract:
  `contracts/cli/v1alpha1/semantics.md`, "Standing grants").
  Only `approvals grant-standing` creates `<state>/standing-grants.sqlite3`, the hourly count:
  when the file is removed, every write a grant covers is `unavailable` until the key holder
  runs `grant-standing` again, and the count then starts at zero.
  A number in a grant's target `value` is an integer from -9223372036854775808 to
  18446744073709551615: `grant-standing` refuses any other number (`invalid_input`), and a
  served host now refuses a mounted grant file whose target holds one (a fraction, an
  exponent, `-0`) as malformed, answering every write `unavailable`.

## 0.76.2 — 2026-11-24

### Changed

- Entity Runtime 0.33.1 (from 0.33.0). No change of the store's form: a store that 0.76.0 wrote
  opens as before. Measured 2026-11-23 on the code of 0.76.0, where a read invoke still recorded
  its uses, on a store of 50 recorded events, 100 read invokes per run, release profile, three
  runs per pin at host load 52 to 67: the median time of `er.execute_batch` per read invoke is
  110.3 ms with 0.33.1, 129.5 ms with 0.33.0 and 122.9 ms with 0.32.0, and a read invoke
  appended 24,500 blob bytes with 0.33.1 and 0.33.0, and 78,488 with 0.32.0. From 0.76.1 a read
  invoke appends nothing; the pin was not measured again on that code.

### Fixed

- On Linux and macOS the owner and every provider process it starts run in `/`. They kept the
  working directory of the CLI call that started the owner, and they outlive that call (the
  owner ends after 10 idle minutes, and it keeps an idle provider after a read), so the
  caller's directory stayed in use by processes the caller does not know. Reported on 0.65.2:
  an owner and two providers, up to 27 minutes old, had as working directory a checkout whose
  run had ended, and that checkout could not be removed. A relative path in a provider's
  `executable.args` therefore resolves against `/` in the provider the owner starts. In the
  CLI's own `--print-*` and `--version` calls of that provider it resolves against the
  directory the CLI was called from, as before. `executable.path` is absolute, as before.
  The working directory on Windows is not changed.
- On Windows every tool call through the MCP stdio server (`tools/call`) answered `timeout`,
  while `initialize` and `tools/list` answered. The bounded read, introduced in 0.57.0, was
  built for Unix only: its budget had no clock on Windows, the owner's watcher for a read's
  cancellation refused there, and the server answered a budget that did not start as
  `timeout`. A budget on Windows now counts the unbiased interrupt time, the owner watches a
  read's cancellation on a duplicate of the request's pipe handle, and a platform with no
  budget clock answers `unsupported`. No Windows binary was released, so no released binary
  had the defect (story:windows-mcp-tool-call-answers-timeout).

## 0.76.1 — 2026-11-23

### Changed

- A read invoke records nothing per read in the local metadata store (issue #267, item 1). A
  read use, the reservation a read, a credential reuse or a revalidation takes between capture
  and release, is held in the memory of the owner process and is no longer recorded. Before,
  one read invoke appended 3 events and 24,500 blob bytes (0.76.0, a store of 50 recorded
  events). What differs:
  1. The store holds no record that a read was captured, dispatched or released. The
     clock-floor event stays: a registry transaction more than 60,000 ms past the recorded
     floor records one, so an instance that reads all day adds at most one event per 60 s of
     use.
  2. A read use that is open when the owner process ends is gone with the owner. The read was
     not resumed before either. A dispatch of its id by the next owner answers
     `Failure::Conflict`, the answer for an unknown id.
  3. A read use is visible only to the process that captured it. One owner serves a state
     directory, so the bound of 1,000 open read uses counts as before.
  4. A `connections revoke` run by the CLI process no longer releases the owner's
     undispatched read uses of that connection. Such a use stays in the owner's bound until
     its deadline, at most 120 s. The owner's dispatch of it answers `revoked` where it
     answered `Failure::Conflict`, and an undispatched revalidation of it likewise; after the
     deadline both answer `Expired` as before.
  5. A store written by an earlier release gets one Expired event for each read use left in
     it, recorded by the first capture after that use's deadline, and keeps the records it
     has: such stores do not shrink.
  6. The uses a process holds are not written in one step with a recorded batch. When a batch
     commits and its persist then answers an error, the process keeps the uses it held, so a
     release by connection or by version that the same transaction made does not reach them.
     Their dispatch is still refused (`Failure::Conflict`, the publication fence), and they
     count in the bound until their deadline.

## 0.76.0 — 2026-11-23

### Breaking

- connectors 0.75.0 and earlier do not open a metadata store once this release wrote to it.
  Every record this release writes names its entity definition by digest (`er.record/5`,
  Entity Runtime 0.33.0), and Entity Runtime 0.32.0 and earlier do not read that form. Entity
  Runtime 0.33.0 has no switch that keeps a writer on the older form, so the change comes with
  the first write and without a command of the store's owner. Two runs on 2026-11-23, each on
  a store this release grew by read invokes to 50 recorded events: in a checkout of `v0.74.2`
  (Entity Runtime 0.32.0, the pin 0.75.0 also has) a test that is not in the repository loaded
  the store as the cost test does, and `Metadata::inspect` and `Registry::admit_read` each
  returned `Err(MetadataUnavailable)`; and the 0.74.2 release binary
  (`x86_64-unknown-linux-gnu`) answered `metadata_unavailable` with exit status 1 to
  `setup checkpoints-enable --confirm one-way`, and `setup check` reported the `metadata`
  prerequisite `failed`. The same two runs on a store 0.75.0 grew returned `Ok` and
  `already_enabled`. The store's schema level stays 9, so an older build has no named refusal
  for this case. The way back to an older release: move the state directory aside and connect
  again; nothing converts the store back. Upgrade every installed `connectors` binary and any
  other tool that opens the store together.
- Records already in a store keep their bytes: this release rewrites none of them, so a store
  does not shrink by upgrading. It grows more slowly from the first write on. Reclaiming the
  bytes of settled reads waits for compaction, which has not shipped.

### Changed

- Entity Runtime 0.33.0 on Eventlog 0.9.4 (from 0.32.0). A decision record names its entity
  definition by digest instead of carrying it, and the store keeps each definition once as an
  `er.definition/1` blob. A store Entity Runtime 0.32.0 wrote opens, verifies and takes writes
  without a rewrite (`a_store_the_previous_pin_wrote_a_read_into_takes_a_read_invoke`, on a
  store 0.74.2 wrote a read invoke into). One read invoke appended 78,488 blob bytes before and
  24,500 after, 3.2 times less (`read_invoke_cost_by_store_size`, a store of 50 recorded
  events, 100 invokes, the test's new `blob_bytes_per_invoke`). No call site changed.

## 0.75.0 — 2026-11-23

### Added

- `connectors invoke --deadline-seconds <n>` names a read's deadline, 1 to 120 seconds; left out,
  it is 30 as before. Reads of one instance are served one at a time, so a read behind slow ones
  ended `timeout` at `admission` after 30 seconds, unsent; a caller that can wait now says so.
  With `--walk` it is each page's deadline. It is refused `invalid_input` naming
  `deadline_seconds`, before an owner is started, when it is out of range or stands beside
  `--idempotency-key`, `--approval-file` or `--describe`.

### Changed

- A read on `invoke` has one cutoff, taken before its owner is started: the owner start, the wait
  for the read's turn and the provider's answer end by it. Before, a read that started its owner
  had up to 30 seconds for the start and 30 more for the read.
- A read that validates its stored credential again because only the provider executable changed
  ends that validation and its retries at the earlier of its deadline and the validation's
  30-second capture lease: no validation is sent that the registry would no longer record.

## 0.74.2 — 2026-11-23

### Changed

- Dependencies: ESS moves from 0.97.3 to 0.97.4, which removes a synthesis slowdown and keeps
  suites, refusals and notes byte for byte.

## 0.74.1 — 2026-11-22

### Changed

- Dependencies: ESS moves from 0.87.0 to 0.97.3, which synthesizes the local metadata authority's
  suite with less than half the CPU time (5.9 s to 2.4 s for `local-metadata-authority`). The
  generated MCP and operation types and the generated reference pages lose their `model digest`
  stamp (ESS 0.89.0). The per-domain metadata emissions list only their own domain's refusals
  (ESS 0.97.2), and the component emission check admits an `ESS-SYNTH-025` refusal whose
  `invariant/after` scenario is still emitted (ESS 0.95.0).
- The specification declares `connectors.declarations.DeclareAdapterSpecification`, which creates
  an `AdapterSpecification` and is accepted by `local-metadata-authority`. ESS 0.95.0 and later
  arrange a referenced row through the command that creates it, so without it synthesis refused
  every scenario that needs a service configuration, auth profile or connection, among them
  `DeclareAuthorizationServer/declared`, `ReserveRefresh/reserved` and the feed binding's
  `AddContainer/added`. No host route sends it: an adapter's specification ships as a
  `connectors.adapter/v1` document.
- The `datasource.feed/v1alpha1` family's binding suite holds 27 scenarios, not 28:
  `AddContainer/outcome/added` now arranges its connection through the metadata authority's
  commands, which a feed binding does not accept, so ESS lists it outside the `feed-binding`
  component. The Confluence declaration runs all 27, Jira and GitLab 25 of them.

## 0.74.0 — 2026-11-22

### Added

- The Slack bot connection uploads a file: `file.upload` takes the bytes (at most 2 MiB) as
  `content` (`base64`, `sha256`, optional `media_type`) and `body.channel_id`, `body.filename`,
  `body.title`, optional `body.thread_ts` and `body.initial_comment`, and under one approval or
  standing grant sends `files.getUploadURLExternal`, the bytes to the `upload_url` it answers and
  `files.completeUploadExternal`. The `upload_url` must be `https` on `files.slack.com` under
  `/upload/` and admitted by the connection's `hosts`, or nothing is sent there. Content that is
  not base64, is empty, is over 2 MiB or does not match its `sha256` is refused before any
  request, so an approval binds the bytes' digest (issue #269).
- A catalog selection can declare `upload`: a slot request, a POST of the bytes to the URL it
  answers, and the selection's own write whose body reads values from the slot's answer. A
  source amendment `add_operation` can add a `post` with an `application/json` body
  (`request_media_type`).
- A `connectors-definition/1` write can declare the same `upload` (`slot` with `op`, `with`,
  `expect` and `url`, `path_prefix`, `send`), so `connectors-build definition import` imports the
  Slack selection with `file.upload` and the definition lowers back to it.
- An operation can raise its own request limit with `x-connectors-input-bytes` in its input
  schema, at most 3 MiB. The served host reads `/v1alpha2/invoke` up to the largest operation's
  limit and refuses a request over the named operation's limit as `capacity`; every other route
  and operation keeps 64 KiB.
- `AuthenticatedWrite::send_bytes` sends a raw body with its media type; a write port that does
  not implement it refuses as `unsupported`.
- A private composition can refuse an input from itself alone (`runtime::Adapter::admit`, by
  default none); the served catalog host answers that refusal before it records an attempt, as
  it answers a repository the instance does not list. The catalog uses it for upload content.

### Changed

- A state directory with no `metadata.sqlite3`, because it was never initialised or its store was
  moved aside, is refused as `metadata_missing` at stage `observation` with the new `next_action`
  `initialize_state` (run `connectors setup init`), exit 1. Before, it was refused as
  `metadata_unavailable` with `retry_status`, and a retry never helped. A store that exists and
  cannot be used still answers `metadata_unavailable` (#268).
- The gate runs the workspace tests under cargo-nextest with `.config/nextest.toml`: each test
  runs in its own process, a test still running at 60 s is killed and fails, and the gate prints
  the ten slowest tests and the test step's time. Doctests still run under `cargo test --doc`. CI
  installs cargo-nextest 0.9.143 from its release archive, checked against a pinned SHA-256.
- The manifests of the local metadata authority's precedence-swap emission and of the all-class
  emissions of `connectors.oauth2` and `connectors.approval_issuers` are committed under
  `crates/connectors-build/generated/metadata-emissions` with the digest of their inputs (the ESS
  crates, the `ess` pin, `ess/` and the generator). Tests read them instead of running the
  emissions, which took over 60 s each; a test fails when the digest is stale.
  `connectors-build metadata-conformance emissions` regenerates them, and the new `slow` workflow
  runs it with `--check` when an input changes. The synthesized baseline suite a test runs is
  made once per digest into `target/metadata-emissions/`.
- `.cargo/config.toml` sets `debug = false` for the dev and test profiles, so a host-wide Cargo
  configuration cannot add debug info to this repository's builds.
- `connectors-build`, `connectors-catalog`, `connectors-core`, `connectors-docs`,
  `connectors-spec`, `connectors-tool-contracts` and `connectors-tavily` build their integration
  tests into one binary each (`tests/main.rs`, one module per file): 84 files in 7 binaries, 77 test binaries fewer. A
  test of `connectors-build` fails when a package with `autotests = false` has a `tests/*.rs`
  file no test binary declares.

### Fixed

- Linux Secret Service custody finds the file of a default collection whose name is not plain
  ASCII letters and digits, such as GNOME's German `Standard-Schlüsselbund`: it decodes the
  collection's object path (`Standard_2dSchl_c3_bcsselbund`) the way GNOME Keyring encodes it
  and qualifies `Standard-Schlüsselbund.keyring`. In 0.73.0 every stored credential answered
  `custody_unavailable` on such a host. A malformed escape, a name that is not UTF-8 and a name
  with `/`, NUL, a control character, `.` or `..` are refused, and the decoded name must equal
  the one the keyrings directory's `default` file holds.

### Security

- An open `connectors server --transport stdio` session keeps the instance, connection and owner
  it was admitted with. Every request checks them against the current configuration when it lists
  or describes, again before it reaches the owner, and again before its reply is delivered, and
  the read names the admitted connection. Once a connection is replaced under the same owner, a
  `tools/list` or `tools/call` of the open session is refused `forbidden` with no provider request,
  also before lease renewal ends the session. Before, each request took the replacement connection
  from the current configuration in the up to 500 ms until renewal noticed (review finding 6).
- `definitions install` admits only portable relative paths in a release on every platform: `/`
  separated segments with no backslash, `:`, NUL or other control character, none of `<>"|?*`, no
  trailing dot or space and no Windows device name (`CON`, `NUL`, `COM1`, `LPT1`, ... in any case,
  with any extension). A drive prefix (`C:foo`, `C:\`), a UNC or verbatim prefix (`\\server`,
  `\\?\`) or a root-relative `\x` in the index, the asset name or an archive member is
  `release_invalid`, and the writer checks that every path it would create lies under its staging
  directory before it creates anything. Before, Windows could join such a path outside the cache
  (review finding 9, high on Windows).
- Linux Secret Service custody reads an item of the legacy `login` collection only while
  `login`'s own file is encrypted. In 0.73.0, with the `default` alias on another collection,
  only that collection's file was checked, so an item in an unencrypted `login` collection was
  still read (security review finding 11).
- A saved client secret is no longer sent to a token endpoint the connection was not admitted
  under. A profile that exchanges its material at a token endpoint (the catalog's
  `oauth2_client_credentials`, which Zendesk ships, and `oauth2_refresh`) prints `token_recipient`
  in its bootstrap profile: the digest of the endpoint's scheme, host, port and path and of its
  token CA. The connection records it (`Connection.token_recipient`). A configuration that moves
  it is no longer followed by `connections revalidate`: admission and capture refuse it as a
  changed binding before custody is opened, so no secret is read and no exchange is sent, and the
  next action is a new connection. An operation-only change still revalidates in place, and a
  change of the API CA, admitted hosts or request prefix still follows D12. Before, the token URL
  moved only the credential-side digest, which an in-place upgrade accepted (security review
  2026-11-22, finding 1).
- The git relay sends the instance's token only to the origin its credential was provisioned
  for: `git.upstream` must be on the origin of the instance's API base, or on the Git origin a
  reviewed mapping names for it (`https://github.com` for `https://api.github.com`). Start refuses
  any other origin before the mounted credential is read, and every forge request, the mirror's
  fetch included, is checked against it before the token is read. Before, the upstream and the
  token-capable profile were accepted independently (security review 2026-11-22, finding 2).

### Documentation

- [Set up the local CLI](website/docs/guides/set-up-the-local-cli.md#reset-a-grown-metadata-store)
  describes how to reset a grown metadata store: `setup owner-stop`, move `metadata.sqlite3*`
  aside, `setup init`, then connect again (#268, until the store has retention, #267).

### Compatibility

- A definitions release with a file path the portable grammar refuses no longer installs, on any
  platform.
- A caller that matched `metadata_unavailable` for a missing store matches `metadata_missing`, or
  `next_action` `initialize_state`, instead.
- A connection of a token-exchanging profile saved before this release records no recipient. It
  follows a configuration whose credential side (without one, its configuration revision) is
  unchanged, and its next revalidation records the recipient; any other change needs a new
  connection. A provider executable from before this release states no recipient and keeps the
  earlier rule. A bootstrap with `token_recipient` is refused by a host from before this release:
  update the CLI and the provider together.
- A served instance whose `git.upstream` is on another origin than its API base, other than the
  reviewed GitHub mapping, no longer starts.

## 0.73.0 — 2026-11-14

### Added

- A definition whose `base_url` path ends in a variable its `config` declares, such as Basecamp's
  `https://3.basecampapi.com/{accountId}`, lowers each operation under that path without it: the
  lowerer drops the path and its parameter, so no caller passes `accountId`, and the instance's
  endpoint (`https://3.basecampapi.com/12345`) or the variable's default names the account. The
  declaration records the path as `endpoint_path`, and the catalog provider refuses an instance
  whose endpoint has no such path. An operation or guard read the definition reaches whose path
  does not start with it is refused as `outside_base_path`; a variable `config` does not declare
  is still `undeclared_variable`. No other definition, bundle, declaration or configuration
  revision changes (story:catalog-path-prefix-from-config).

### Changed

- Every provider now sees `User-Agent: connectors/<version> (https://github.com/beyond10x/connectors)`
  instead of `connectors/<version>`: every request of every connector, the token, form and
  assertion exchanges, the requests of an `oauth2_grant` profile's grant and refresh, and a
  WebSocket upgrade. Basecamp refuses a request whose `User-Agent` names no contact. Before, the
  grant and refresh requests of an `oauth2_grant` profile carried no `User-Agent`. A definition or
  configuration still cannot set or replace the header, and no definition, bundle or
  configuration revision changes. The git relay keeps its own `git/connectors-<version>`
  (story:user-agent-names-the-project).

### Compatibility

- Every provider sees the new `User-Agent`. A provider, proxy or allow-list that matched the
  exact old value `connectors/<version>` must match the new one.

### Limitations

- The definition importer does not yet accept a declaration's `endpoint_path`: a provider
  directory lowered from a base URL that ends in a config variable is refused on import as an
  unknown field. No shipped definition has such a base URL
  (story:definition-import-accepts-endpoint-path, draft).
- The stdio MCP server serves a session on Linux and macOS. On Windows it is built and its
  launch contract is tested, but the serving scenario has not yet passed in CI
  (story:mcp-stdio-on-macos-and-windows stays open).

## 0.72.0 — 2026-11-13

### Added

- The `hubspot` connector reads owners: `owners.list` (paged by `after`, `email` and `archived`
  filters) and `owner.get`, so the `hubspot_owner_id` a deal or company carries becomes a name,
  email and teams. Both come from HubSpot's published Crm Owners `2026-09` document, vendored
  under `adapters/hubspot/upstream/` with its digest, and enter the one-source HubSpot bundle as
  cited amendments that a test holds equal to that document. Deals, companies and line items
  through `objects.list` and `object.get` are covered by a fixture test, and the guide names the
  scopes for this set (deals, companies, line items and owners read; no contacts scope). Reads
  only. The HubSpot configuration revision moves: a pinned `configuration_revision` must be
  copied again (story:hubspot-owners-and-line-items).
- Drive `files.getMedia` reads an uploaded file's content, such as a PDF, under the read-only
  Drive scope: `drive.files.get` with `alt=media`, answered as base64 with its media type, length
  and SHA-256, and refused as `capacity` above 2 MiB; the provider's refusal names the size
  (also of a file over the transport's 4 MiB limit, from its `Content-Length`). A Google Docs,
  Sheets or Slides file is refused as forbidden, with a reason pointing to `files.export`. The
  Discovery projector is now
  `discovery-openapi/2`: it projects `alt` (`json` or `media`) on a method that supports media
  download and answers JSON, and a definition lowered from a Discovery source withholds `alt` on
  every selection that does not fix it, so a Drive definition written before this keeps `files.get`
  metadata-only. The Calendar, Drive, Gmail and Slides bundles record the new projector,
  so those four connectors' configuration revisions move: a pinned `configuration_revision` must be
  copied again (story:drive-file-content-read).
- `connections connect` and `reconnect` take `--credential-env <NAME>`, exclusive with the other
  credential inputs: the credential is read from that environment variable, so
  `op run --env-file <f> -- connectors connections connect hubspot/work --profile hubspot.private-app --credential-env HUBSPOT_TOKEN`
  passes a secret manager's value to one command. A profile of one entry field takes the bare
  value; any other takes the JSON object the other inputs take. An unset, empty or oversized
  variable is `protected_entry_unavailable` naming the variable (`environment_variable`) and never
  its value; a word that is no upper case variable name is refused unechoed, with the rule in
  `environment_variable_rule`, and one trailing line break of a bare value is dropped (story:credential-from-environment-variable).

### Changed

- The Gmail, Calendar and Drive connectors now declare a read-only auth profile,
  `google.oauth.readonly`, beside `google.oauth`, and it is their default: it requests `openid` and
  the one `.readonly` scope, requires only that scope, and offers none of the writes, so even the
  private protocol describes no write on it. A connection is bound to the profile it was saved
  under and is never rebound to another, so a connection saved under `google.oauth` is not
  revalidated or read by an instance that names no profile. To keep it, name
  `profile = "google.oauth"` in the instance (and `--profile google.oauth` on connect): the
  instance keeps its configuration revision and the connection works as before. To go read-only,
  `connections revoke` the old connection and `connections connect` again under the default
  profile. Slides is unchanged, and a connector declaration may name a `default_profile`. An instance of a Google
  connector may also state `allowed_domains` (one to eight lower-case domains), which the host
  passes as `--allowed-domain`: a connect, reconnect or revalidation compares the `hd` claim of
  the ID token with the list before any credential is stored and refuses another domain, or an
  account with no `hd`, as `insufficient_scope`, with a reason naming the account's domain and the
  admitted ones. The list is part of the credential revision, and a profile that is not an OAuth
  refresh profile with an ID-token identity refuses it at load. Instances made from a
  connectors-definitions file cannot yet state it
  (story:google-read-only-profiles-and-company-domain).
- A connectors-definitions file may mark an auth profile `read_only: true` and name the profile of
  an instance that names none at its top level as `default_profile`. Both lower into the connector
  declaration where the catalog provider reads them, so a read-only profile of a definition offers
  no write, as a shipped one does, and `connectors-build definition import` reads them from the
  shipped Gmail, Calendar and Drive declarations again instead of refusing every import. A
  `default_profile` naming none of the profiles is refused as `malformed`
  (story:google-read-only-profiles-and-company-domain).
- `connectors server --transport stdio` is built for macOS and Windows, not only Linux. Its data
  lease runs on the clock that counts across sleep, as it did on `CLOCK_BOOTTIME`: macOS
  `CLOCK_MONOTONIC_RAW` against `CLOCK_UPTIME_RAW`, Windows `QueryInterruptTimePrecise` against
  `QueryUnbiasedInterruptTimePrecise`, the local clock's own pairs, now pinned by a test on each
  platform. On Windows the standard handles are served through a reader and a writer thread; a
  reply goes to the writer as one frame and the loop waits for its completion, and a write is
  counted only once made. The macOS and Windows host jobs run the launch contract, the lease
  timers, the console tests and a serving scenario (launch, initialize, list, one call) against
  each platform's own credential store, with their counts checked. That scenario has passed on
  Linux only so far, so serving on macOS and Windows is not yet shown; the other end-to-end
  scenarios stay on Linux, against the mounted custody binding (story:mcp-stdio-on-macos-and-windows).
- On Linux a catalog provider that a derivation, `--print-profiles` or the installed-provider check
  starts for its printed output now ends when the process that started it is killed, as an adapter
  already did (`PR_SET_PDEATHSIG`, SIGKILL, set before exec). Test processes that wait on a
  child of their own ask the same, so a killed test leaves no process behind. An owner is not
  tied to the CLI that started it. No contract changed (story:test-children-die-with-their-parent).
- The owner contract now says what the plain `invoke` frame enforces: the grant, the description's
  revision and schema, a read requirement, the input and the connection's admission. The effects
  rule (a semantic effect or an effect other than `network` is `unsupported`) is not among them: it
  binds only the bounded and projected governed reads, and a granted read declaring effects is
  still served on `invoke`. The contract also names the `GovernedRead` frame without a projection
  revision, which skips that rule for a same-uid raw-frame client. No behaviour changed
  (story:owner-invoke-frame-effects-boundary).
- A connect, repair, revalidation or read under a changed provider authority or profile
  authentication answers `authentication_changed`, not `lifecycle_conflict`: only a new instance
  id helps, and `check_configuration` says so. MCP clients still see `unavailable`
  (story:configuration-change-error).
- A definition whose feed the catalog engine would refuse when an instance starts is refused when
  the definition loads, under a named rule (`feed_parameter_twice`, `feed_parameter_required`,
  `feed_operation_query`, `feed_query_template`, `feed_operation_get`, `feed_parameter_unbound`,
  `feed_item_pointer` and others)
  (story:definition-reader-refuses-what-the-feed-engine-refuses).
- A catalog write body whose required key, or `body_any_of` key, is given as `null` is refused
  before any request: null counts as missing. A selection may declare `body_null_clears: true`
  so a null `body_any_of` member is the change and is sent; Jira `issue.edit` does, so
  `assignee`, `description` or `priority` given as null alone still unassigns or clears. A
  nested `body_any_of` now requires its parent in the declared input schema. Jira's
  configuration revision moves: a pinned `configuration_revision` must be copied again, and a
  connected Jira instance is `pending` until `connections revalidate`
  (story:required-body-key-refuses-null).

### Compatibility

- A Gmail, Calendar or Drive instance that names no profile now connects under the read-only
  profile `google.oauth.readonly` and offers no write. An instance that writes names
  `profile = "google.oauth"`; an existing connection under `google.oauth` keeps working only
  when the instance names that profile, otherwise revoke and connect again.
- The Calendar, Drive, Gmail, Slides and HubSpot configuration revisions move: a pinned
  `configuration_revision` must be copied again.
- connectors-definitions files that use `read_only`, `default_profile`, Drive `files.getMedia`
  or the HubSpot owners amendment need this release; 0.71.0 refuses them as unknown fields.

### Limitations

- The stdio MCP server serves a session on Linux and macOS. On Windows it is built and its
  launch contract is tested, but the serving scenario has not yet passed in CI
  (story:mcp-stdio-on-macos-and-windows stays open).
- Bash completion of `--credential-env` offers file names, as `--profile` does
  (story:cli-option-value-hint, draft).
- A served write whose guard answers not-ok sends nothing but is answered `outcome_unknown`
  (story:served-guard-refusal-is-a-refusal, draft).

## 0.71.0 — 2026-11-11

### Added

- `connectors setup custody-orphans` lists the Secret Service items no store names.
  `--mode remove --authority <id>` removes only that authority's items
  (story:custody-keeps-out-of-the-session-keyring).
- An owner writes its failures to `<state>/owner.log`: owner-only, bounded at 256 KiB, holding fixed
  event names and error codes only. An `outcome_unknown` caused by an owner-side failure carries
  `owner_log` and this connection's `owner_error` in its error data (story:owner-errors-are-readable).
- Grafana through the catalog provider, from Grafana's OpenAPI 3 document pinned at tag
  `v13.3.1` with its AGPL-3.0 licence (`adapters/grafana/upstream/`): five reads, no write.
  `alert_rules.list`, `annotations.list` over a `from`/`to` window in epoch milliseconds,
  `dashboards.search` (`type` held to `dash-db`, paged by `page` and `limit`), `dashboard.get`
  and `datasources.list`, with a service-account token as `Authorization: Bearer` under the
  profile `grafana.service-account`, proved by `GET /api/user`. The definition
  `connectors/grafana.yaml` runs the five reads on a served instance with a mounted token
  (`catalog.definition`); locally the selection runs as a pinned instance. Paging, end conditions
  and time windows are in `docs/catalog-grafana.md` (story:catalog-grafana-reads).
- Prometheus and Loki through Grafana's data-source proxy, on the same Grafana catalog selection
  and token: `prometheus.query`, `prometheus.query_range` and `loki.query_range`, read only, under
  `grafana.service-account`. Each proxy sub-path is a cited `add_operation` amendment to the pinned
  document (`adapters/grafana/upstream/grafana.amendments.json`), which declares the proxy only as
  one `{datasource_proxy_route}` parameter; the bundle carries 317 operations. Loki's `limit` is
  held to 1 to 5000 (`max_entries_limit_per_query`), and an answer over the 4 MiB limit is refused
  as `capacity`. `uid` is held to Grafana's data-source uid rule, letters, digits, `-` and `_`, at
  most 40, and any other value is refused before any request, so a `uid` holding `/` or `\` cannot
  reach another Grafana path. Each answer is the upstream JSON value, written compact with object
  keys sorted, as for every catalog read. The definition `connectors/grafana.yaml` names the
  amendments (story:catalog-grafana-datasource-proxy-reads).
- An `add_operation` amendment's parameter may declare a `pattern`, a regular expression anchored
  at both ends; the bundle records it and the catalog provider refuses a value that does not match
  before any request, naming the parameter. The pipeline refuses an unanchored or invalid one, and
  any `pattern` on an `add_parameter` amendment (`docs/local-catalog-provider.md`).
- A served catalog instance takes `catalog.allowed_values`: per operation and string input, the
  only values it may take. A value outside a non-empty list is `forbidden` by name before any
  request; an empty or absent list admits every value; start refuses an operation the instance
  does not describe, an input it does not take, an empty or repeated value, or an operation or
  input written twice (`docs/running-services.md`). A Grafana instance holds the proxy reads'
  `uid` to its data sources this way.

### Changed

- A name that both a legacy `[connectors]` entry and an `[instances]` entry derive is refused as
  `instance_ambiguous` at every selection (invoke, connect, approvals prepare and issue), naming both
  entries. Before, it reached the instance silently. A name that only a legacy entry holds still
  connects through its own pinned endpoint (story:legacy-alias-sharing-an-instance-name).
- The catalog engine refuses some values as `invalid_input` before any request, for reads and
  writes:
  - a value outside a parameter's pinned `enum`, including one reached through a local schema
    `$ref` and each element of a comma-joined repeated value
    (story:catalog-validates-enum-and-date-time);
  - a `format: date-time` value that is not RFC 3339 (story:catalog-validates-enum-and-date-time);
  - a required path or query parameter given as an empty string
    (story:required-parameter-refuses-empty).
- An adapter program that refuses the private protocol it is asked for is reported as
  `unsupported_private_protocol`, with the protocol asked and the ones it supports, instead of
  `unavailable` (story:adapter-private-protocol-refusal-named).
- A Kubernetes exec credential plugin that is busy now answers `unavailable` with `retry_status`.
  A missing plugin still answers `invalid_configuration` (story:exec-plugin-busy-reaches-the-operator).
- Custody writes behind the Secret Service default alias. A test build refuses the session bus
  before any write (story:custody-keeps-out-of-the-session-keyring).
- A command without a deadline of its own counts the 60 s owner startup bound from the launch
  (story:cli-connect-admission-timeout-under-load).
- Documentation:
  - provider pages share five guides under `website/docs/guides/`
    (story:docs-provider-pages-shared-guides);
  - contract and model pages sit in one Specification category, with no URL moved
    (story:docs-specification-sidebar);
  - the README is back under its size limit (story:readme-back-under-its-size-limit).

### Fixed

- The PostgreSQL read session resolves `pg_catalog` first and the wrapper names `pg_catalog`
  objects, so no object another principal creates in `public` runs as the reader or defeats the
  size guard (story:sql-wrapper-resolves-pg-catalog-first).
- A reconnect checks retained material versions against the refresh bound of 64, not 8
  (story:reconnect-retained-bound-matches-refresh).
- Only unreleased read uses count against the 1,000-use bound (story:read-use-bound-counts-live-reads).
- An MCP tool list or call past its deadline answers `timeout`, and the session continues
  (story:mcp-tool-deadline-keeps-the-server).
- One busy instance no longer stalls the pool's idle checks of every other instance
  (story:pool-idle-checks-wait-outside-the-pool-lock).
- A guard input that resolves to a JSON boolean compares by JSON type
  (story:catalog-guard-typed-comparison).
- A closed body with an all-digit pointer segment, or with a key in both `body_enums` and
  `body_prefixes`, is refused when its selection loads (story:closed-body-load-refuses-ambiguous-pointers).
- A definition import keeps hand-written profiles in the shared auth library file
  (story:definition-import-merges-shared-auth).
- The catalog contract classifies an over-bound response body as `capacity`
  (story:catalog-oversized-body-one-classification).
- The owner's bounded read refuses a generic realization whose schemas are not inline
  (story:owner-bounded-generic-read-inline-schemas).
- The Slack file-read checks compare the request path exactly (story:slack-file-read-checks-exact-path).
- The SQL query text and parameters are bounded in characters, as the descriptor states
  (story:sql-length-units).
- A Tavily crawl whose `response_time` reaches the timeout sent is reported `complete: false` with
  `provider_partial` (story:tavily-crawl-cut-short-is-not-complete).
- Generated outputs (service metadata, CLI binding, MCP bindings) regenerate in a fresh checkout
  (story:generated-output-regenerates-in-a-fresh-checkout).
- The live acceptance runner no longer needs the removed `serve` command
  (story:live-acceptance-without-serve).
- The release image job's platform check tolerates the registry's inspect padding
  (story:release-image-platform-check-tolerates-padding).
- The Slack move guide enables the five writes the shipped selection carries
  (story:slack-move-names-four-writes).

### Compatibility

- No migration. A name that both a legacy `[connectors]` entry and an `[instances]` entry
  derive is now refused as `instance_ambiguous`; rename one of the two entries. The Grafana
  catalog selection, the amendment `pattern` and `catalog.allowed_values` are additions; a
  bundle or configuration without them loads as before.

### Limitations

- The Grafana catalog reads are verified against a local fixture only. The catalog selection
  ships no connector declaration, because `grafana` is the native `connectors-grafana`
  connector's name; that connector is unchanged.
- The Prometheus and Loki proxy reads are verified against a local fixture only; that Grafana's
  proxy passes each query and answer through unchanged is not checked against a live Grafana. A
  pinned local instance has no `allowed_values`.

## 0.70.0 — 2026-11-10

### Added

- Each release tag publishes the container image `ghcr.io/beyond10x/connectors:<version>` for
  `linux/amd64` and `linux/arm64`, beside the archives. `release-binaries.yml` builds it from the
  two Linux archives' binaries on `gcr.io/distroless/cc-debian13`
  (`deploy/images/connectors/Dockerfile`), checks that every binary in it answers `--version`
  with the release version as user `65532`, pushes it with the workflow's own token and refuses
  a version the registry already holds. The image starts `connectors-catalog-provider` and
  carries no configuration or credential (`docs/running-services.md` § In a container). A pull
  request that changes the workflow or the image builds both architectures and pushes nothing.

### Fixed

- A provider request with no query parameters is sent without a trailing `?`
  (story:http-empty-query-no-trailing-question-mark).
- The catalog bundle index refuses ambiguous or escaping rows, and loading a bundle reads no file
  outside its directory (story:bundle-index-refuses-ambiguous-rows).
- macOS: the owner keeps its private launch copy for its whole run and removes it when it stops; a
  keychain write from a process whose executable was deleted (OSStatus 100002) is pinned by a
  custody test, and the Grafana journey runs on the login keychain (issue #229,
  story:provider-programs-run-on-macos).
- `connections connect --endpoint`: connects that read one configuration text and write different
  endpoints replace it at most once, under an exclusive lock on the configuration whatever state
  directory each selects. A lock held past 30 s is `revision_conflict` with `retry_explicitly`; a
  lock the host refuses is `metadata_unavailable` (story:endpoint-publish-holds-one-writer).
- Following the next actions from a pending connection no longer cycles: a refused connect answers
  `retry_explicitly`, a revalidation the upgraded provider refuses names `revoke_connection`, and
  `connections list` and `describe` carry `pending_reason` (issue #181,
  story:connection-next-actions-no-cycle).
- Catalog guards: a preflight's `optional_values` stay optional, are forwarded when given, and are
  checked when the selection loads like `values`; a `values` or `optional_values` key the probe
  read does not declare, or a key bound in both, is refused at load
  (story:catalog-guard-optional-preflight-values). The shipped Google Drive selection uses
  `optional_values`, so its configuration revision changes.
- Catalog feeds: an incomplete cursor answer that does not advance its cursor is `unavailable`
  instead of a page read again forever (story:feed-cursor-unadvanced-is-unavailable).
- SQL: `query.read` provenance names the connected database, and the contract, the adapter page
  and the MySQL guide say the configured user's grants are the boundary
  (story:mysql-query-read-provenance).
- Tavily: the crawl `timeout` is derived from the caller's remaining deadline (less 5 s, within
  10–150 s), the tool profile bounds every call at 30 s, and the websearch contract states only
  the bounds that apply (story:websearch-contract-states-host-deadline).
- The owner's read answer is bounded at the result limit plus a fixed envelope and carries the
  adapter child's result bytes unchanged, so a read result the child admits reaches the CLI
  (story:owner-read-answer-size-envelope).

### Compatibility

- No breaking change and no migration. A catalog selection that binds a `values` or
  `optional_values` key its probe read does not declare, or binds one key in both, is now refused
  at load; the shipped selections load. The Google Drive instance's configuration revision
  changes.

### Limitations

- Releases after 0.4.1 and before 0.70.0 have no image.
- Unfinished: the second defect wave of epic:zero-open-issues-and-store-defects (51 stories) and
  21 draft review findings are not in this release. Open blockers:
  credential-blocker:google-oauth-client,
  credential-blocker:live-read-loop-no-configured-connections,
  credential-blocker:sandbox-accounts-jira-confluence-hubspot,
  hardware-blocker:macos-adopter-provider-sigkill and
  upstream-blocker:definitions-lack-agent-projections.

## 0.69.0 — 2026-11-06

### Changed

- The owner's bounded read serves an implemented realization only for a `resource` operation with
  self-contained (inline) input and output schemas, as the MCP projection does. A bounded-read
  frame sent to the owner directly is otherwise refused `unsupported` before any provider request
  (story:owner-bounded-read-realization-matches-projection). The projection and the owner share
  one inline-schema check in `connectors-core`. Generic reads keep their current rule.

## 0.68.0 — 2026-11-06

### Changed

- MCP stdio server: a listed mutating `tools/call` that names no descriptor revision is refused as
  invalid params (`-32602`) before any provider request. Read tools, and names the server does not
  list, still bind an absent revision to the one the server advertises, so an unlisted operation
  called by name stays `not_found` (story:mcp-mutating-tool-call-revision-rule). The contracts
  (`projection.md`, `mutations.md`) and `docs/local-mcp-stdio.md` say so. No mutating tool is
  projected today, so the refusal is held by a unit test of the binding.
- The owner refuses, as `unsupported` and before any provider request, a projected read of an
  operation that declares semantic effects or an effect other than `network`, with or without a
  budget. The rule no longer depends on the MCP projection hiding the operation, or on which frame
  the caller chooses (story:owner-bounded-read-rechecks-semantic-effects).
- Dependencies: ESS moves from 0.86.0 to 0.87.0. The generated MCP and operation types change their
  version stamp only, and the same 34 authored scenarios stay known failing.

### Added

- `claude mcp add --scope project` was recorded once with Claude Code 2.1.318, in an empty project
  directory with an empty HOME and no network (story:claude-mcp-add-registration-is-recorded). The
  MCP page and README show the command, its output and the `.mcp.json` it wrote.
  `apps/connectors/tests/claude_mcp_journey.rs` checks that entry against the replayed launch and
  the documented user form. The recording shows the registration only, not a session that uses it.

## 0.67.0 — 2026-11-05

### Added

- A headless Claude Code session (2.1.318) was run once against `connectors server --transport stdio`
  through an `--mcp-config` entry whose command was a capturing wrapper. It listed a Jira
  instance's eleven reads and called its search tool (story:claude-connects-to-the-mcp-server).
  `apps/connectors/tests/claude_mcp_journey.rs` replays its sanitized frames and holds its
  transcript in every `cargo test` on Linux. The MCP page shows the entry that ran and the user
  form. The client opened with `server/discover` on `2026-07-28`; its parallel `initialize` on
  `2025-11-25` is refused as an invalid request, and the session goes on with `2026-07-28`.
  `claude mcp add` is not exercised.
- Tests: the stdio MCP server refuses by name, `not_found` and with no provider request, an
  operation with a Write requirement or semantic effects whose approval is not required, with or
  without a revision (story:mcp-write-operation-call-by-name-is-refused). Further cases hold a
  binding check that admits `connectors-private/2`, variant names and frames, and the `2025-11-25`
  lifecycle.

## 0.66.0 — 2026-11-05

### Changed

- MCP stdio server: a `tools/call` without `_meta["io.beyond10x.connectors/revision"]` now runs
  against the revision the server currently advertises for that tool, instead of being refused as
  invalid params (story:claude-connects-to-the-mcp-server). A present but stale revision is still
  refused `stale_description` before any provider request, and a revision that is null, not a
  string or not a valid id, or a `_meta` that is not an object, is still invalid params (`-32602`).
  Such a client cannot tell that a tool's description changed since it listed it. The contract
  (`adapters/mcp/contracts/server/v1alpha1/projection.md`) and its case file state the rule.
- ESS 0.86.0: the pin and the `ess-*` crates move from 0.84.0. Generated MCP launch, configuration
  and operation types change in their version stamp only.

### Added

- GitHub: the ten reads of connectors-definitions 0.5.2 `connectors/github.yaml` are tested against
  a scripted provider (story:catalog-github-reads): exact paths and queries, caller-driven paging,
  the `per_page` and page bounds, the 1,000-result search cap, fields a caller may not set, the
  raw-read limits, and `rate_limited` with its wait. A new page, `website/docs/connectors/github.md`,
  shows running GitHub as a definition file.
- CI runs the ignored tests that a built catalog provider suffices for on every pull request
  (story:provider-ignored-tests-run-in-ci): `connectors-build ignored --required
  --only-prerequisite provider`.

### Fixed

- `connectors-build ignored` no longer inventories `harness = false` test targets. The CLI's stand-in
  targets run their own `main` and answered the terse listing with a summary line, which the
  inventory refused, so the full lane could not run since the first stand-in target.

## 0.65.2 — 2026-11-04

### Fixed

- `connections connect --endpoint` names a catalog provider that prints its bootstrap and then
  fails to start, instead of refusing the endpoint (story:connect-names-a-failed-provider-start).
  A provider that is killed, exits, misses its handshake deadline or prints an unreadable
  handshake during the derivation answers `unavailable` at stage `installed_provider`, with
  `installed_provider_path` and `installed_provider_failure`. In 0.65.1 such a start was
  `invalid_input` on `endpoint`. An endpoint that a running provider refuses still answers
  `invalid_input` on `endpoint`.

### Known issue

- On one macOS Apple-silicon laptop the catalog provider is killed during its start, before the
  handshake (story:macos-release-provider-starts-through-the-private-copy). This is under
  investigation and does not reproduce on CI macOS 26.6.2: the published 0.65.0 provider and
  a fresh build both start through the host there. Such a start now reports the kill as above.

### Added

- CI: a macOS job builds the release CLI and catalog provider, checks the published archive,
  and starts both providers through the host twice, as a standing guard.

## 0.65.1 — 2026-11-03

### Fixed

- A cold start verifies the local store once (story:cold-owner-start-verifies-once). A read,
  `operations describe` or `invoke` that finds no running owner now starts the owner first and
  takes its connection listing, description and binding from it, instead of verifying the whole
  store in the CLI and again in the owner. On a store of about 200 MB a cold read went from two
  verification passes in about 17 s to one in about 10.5 s (local debug build). An open inside the
  owner that is already running waits for the handle another request is using instead of
  verifying the store again, except while it holds the store's lifecycle lock. A store that fails
  verification still refuses `metadata_unavailable` before any provider call. `invoke
  --describe` starts no owner.

### Changed

- ESS 0.84.0 (from 0.77.0). No user-visible effect: the specifications stay at their current
  formats, and the regenerated types differ only in the generator version they name.

## 0.65.0 — 2026-11-02

### Fixed

- `connections connect --endpoint` no longer blames the endpoint when the catalog provider
  installed beside the CLI cannot run (story:catalog-provider-failure-is-named). After a refused
  derivation the host runs that provider with `--version`; a provider that is missing, not
  executable, killed, exited, past its deadline or printing nothing usable answers `unavailable`
  at stage `installed_provider`, with `installed_provider_path` and `installed_provider_failure`.
  Before, every endpoint was refused as `invalid_input` on `endpoint`, which on macOS is what a
  quarantined or unsigned download looks like. An endpoint a running provider refuses stays
  `invalid_input` on `endpoint`. `setup check` lists the `installed_provider` prerequisite.
- `setup init` writes `connectors-local/5`, and `setup migrate --apply` moves a
  `connectors-local/2` file with no legacy entries to `/5`, with a backup, so instance tables
  can be written into a freshly initialized file.

### Added

- A program that fails to start says why (story:program-start-failure-reason). `instances
  status` names the step for a failed instance, `start_failure` (`admission`, `digest`, `copy`,
  `spawn`, `exited_before_handshake`, `handshake_deadline`, `handshake_mismatch`), with
  `start_exit_code` or `start_signal` when the program ended, and `start_log`: an owner-only
  file under the state directory, `start-logs/<instance id>.log`, holding the first 64 KiB the
  program wrote to standard error before its handshake ended, replaced on each start. The owner
  reads that pipe while the program starts, so a program that writes more is not held up. After
  the handshake the program's standard error goes to `/dev/null` as before: nothing it writes
  once it can hold a credential is kept. The failure codes are unchanged. Windows keeps no start
  log.
- The release archives carry `connectors-grafana`, `connectors-prometheus`, `connectors-loki`
  and `connectors-kubernetes` beside `connectors` and `connectors-catalog-provider`, for every
  target, including Apple-silicon macOS (story:provider-programs-run-on-macos). Each program
  answers `--version`. A new macOS CI job runs clippy and every test target of the four
  programs. The Grafana, Loki and Prometheus READMEs state macOS support and show how to pin a
  program from the release archive, including the quarantine step for the unsigned macOS
  binaries.
- A Kubernetes exec credential plugin, such as `aws eks get-token`, runs on macOS
  (story:kubernetes-exec-plugin-on-macos). macOS cannot run an open file, so the pinned path
  itself runs after the same checks as on Linux. Every directory on the path must be owned by
  root or by the user and not writable by group or others, and right before the run the path
  must still name the file that was hashed. Root or a process running as the same user can
  still swap the file between the check and the run; Linux keeps running the file it hashed.
  The pin must name the plugin's real file, not a symbolic link on `PATH`.

## 0.64.0 — 2026-10-31

### Fixed

- A served write the provider definitely refuses answers `refused`, not `outcome_unknown`
  (story:served-merge-refusal-answers-refused). On `POST /v1alpha2/invoke`, a 4xx the catalog
  engine classifies as a refusal, such as 405, 409 or 422 to a pull request merge, answers the
  refusal's code (`forbidden` for 405, `invalid_input` for 409 and 422) with a message carrying
  the provider's own `message`, `mutation.classification: refused` with its attempt, settled
  `Failed`; a replay of its key answers the same refusal with no request. Before, every provider
  error after dispatch answered HTTP 502 `outcome_unknown`, so an agent could not tell a refused
  merge from a lost one. A 5xx, a cut connection and a timeout stay `outcome_unknown`.
  `connectors_sdk::Adapter` gains `invoke_write_at`, whose default keeps the old answer for an
  adapter that does not override it. The host bounds an adapter error's message to 512 bytes,
  keeps a positive `retry_after_seconds` of a refused rate limit, and a replay of a refusal
  answers its original code even when its message is empty.

### Added

- A derived instance table `[connectors.<connector>.instances.<name>]` may state `alias` and
  `instance_id` (story:migrate-writes-the-short-instance-form, migration plan step 2). The installed
  catalog provider derives the instance under that id (`--instance-id`), so a migrated instance
  keeps its old id, and with it its connections, approval policy, audits and custody records. An
  instance id that two instances, or an instance and a legacy entry, resolve to refuses the file.
  `connections connect --endpoint` writes into such an instance as into any derived one, and
  refuses a host that would strand a connection admitted under its stated id.
- `setup migrate` writes a legacy catalog entry in that short form (`alias`, `instance_id`, and
  `endpoint` and `profile` only where they differ from the declaration's defaults) when the
  installed provider derives it with the same instance id, configuration revision, credential
  revision, permissions and startup, no approval policy is published for the instance, and the
  operation curation (`<config>.operation-curation.json`) neither names the entry's alias or
  executable selection nor is present but unreadable. Every
  other mapped entry is still written pinned, as before; each migrated entry's new `form` says
  which, and a pinned one's `pinned_field` names why, for a revision difference the first differing
  key of the provider's revision digest input (`auth` for other scopes).
- `connectors-catalog-provider --print-revision-inputs` prints, per key of the configuration
  revision's digest input, that value's digest.

### Known limits

- The short form changes an instance's executable selection digest, to which a published approval
  policy and an operation curation are bound, so an instance with either stays pinned.
- The response bodies the tests use are GitHub's documented shapes, not a recorded answer to a
  merge of a branch behind a strict ruleset; recording that answer is
  story:served-merge-refusal-live-record.

## 0.63.1 — 2026-10-31

Slack's bot selection ships a connector declaration, so a legacy Slack entry migrates and a Slack
bot instance can be named by its connector alone.

### Added

- `adapters/catalog/providers/slack/connector.json` declares the connector `slack`: provider
  `slack`, default endpoint `https://slack.com/api`, the bot selection `operations.json` and the
  profile `slack.bot`, lowered from `connectors/slack.yaml` of `beyond10x/connectors-definitions`
  (story:slack-connector-declaration). `--connector slack --instance <name>` derives the Slack
  guide's bot configuration and its revision.
- `setup migrate` moves a legacy Slack entry, on the bot or the user selection, to a pinned
  instance `[connectors.slack.instances.<alias>]` with every pin unchanged; before, it kept it as
  `connector_undeclared`, and such an entry was no instance (`legacy_entry_unmigrated`).

### Known limits

- The user selection (`user-operations.json`, profile `slack.user`, search) has no declaration: a
  catalog directory holds one. A user-token instance stays pinned, and a derived `slack` instance
  refuses the profile `slack.user`. Declaring it as the connector `slack-user` is
  story:slack-user-connector-declaration.
- The connectors index lists `slack` from its declaration: the bot selection's 12 reads and 5
  writes, the profile `slack.bot`, derived.

## 0.63.0 — 2026-10-30

`invoke` prints only what an agent asks for, and walks a declared page sequence itself, so one
page of 40 ticket audits no longer costs about 38 KB of context and no agent writes its own
cursor loop. The local MCP server takes the same shaping and walk arguments.

### Breaking

- MCP `tools/list`: every tool's `outputSchema.properties.result` is now any JSON, and the
  operation's own output schema moves to `_meta["io.beyond10x.connectors/operation"].output_schema`
  (story:mcp-tool-call-shapes-its-result). A client that validated `structuredContent` against the
  operation schema reads it from `_meta` instead.

### Added

- `invoke --fields <paths>` prints only the named members of the provider result, and
  `invoke --each <path>` prints one NDJSON line per element of an array, the envelope last
  (story:invoke-shapes-its-result). A path is dotted names, `[]` over an array, `alias:path`, or an
  RFC 6901 pointer for a key holding `.`, `[`, `]`, `:`, `/` or `~`. A path that matches nothing is
  listed in `result.missing`. `--fields status` is a status-only probe. A refusal and a catalog
  result whose status is not 2xx are printed whole; on a write `request_id`, `mutation` and
  `source_audit` are always printed. Shaping runs after the owner, the audit record and the
  mutation ledger have the full answer, and is never sent to the provider.
- A catalog read may declare a `walk` (position parameter, next-position pointer, records pointer,
  fixed query, named end conditions) in its selection (story:catalog-operation-declares-its-walk).
  It reaches callers in the operation's input schema as `x-connectors-walk`, so `invoke --describe`
  shows it. Declared for Zendesk (ticket comments, ticket audits, the incremental exports), Gmail,
  Google Calendar, Google Drive, Confluence, Jira `issues.search`, HubSpot `objects.list` and Slack.
  The configuration revision of these providers' instances changes, because their selection files
  change; their bundles do not.
- `invoke --walk --out <file|-> [--max-pages n]` follows a declared walk (story:invoke-walks-declared-pages).
  Each page is one admitted read. Records are written as NDJSON to a new owner-only file, or to
  stdout with `--out -`, and a summary (`pages`, `records`, `complete`, `end`, `stopped`, `resume`)
  is printed last. `--max-pages` is 1 to 10,000, default 20. A walk that stops early keeps the
  records it wrote and gives the input for the next call as `resume`. `--walk` without `--out`,
  on a write, or on an operation that declares no walk is refused before any call.
- MCP `tools/call` takes `fields`, `each`, `walk` and `max_pages` beside `input`, with the CLI's
  semantics; a walk returns its records as `items`, bounded by the response size, never a file.

### Limitations

- An operation lowered from a `connectors-definition/1` file declares no walk yet; `--walk` on it
  is refused as `unsupported` (story:definition-lowerer-carries-walk). `connectors-build` import
  of a selection with walks reports each dropped walk.
- `--fields` cannot name a key holding `,` or with leading or trailing whitespace.
- Shaping applies to `invoke` and MCP `tools/call` only, not to the list commands.


## 0.62.1 — 2026-10-30

Findings from a cluster rehearsal of 0.62.0's served forge access: one instance serves several
agent service accounts, the review token and `state` work on an ordinary pod's volumes, and a
served catalog instance's reads stay inside the repositories it is configured for.

No breaking changes.

### Added

- A served host under `service-account-token` admits several service accounts: `principals`
  (1 to 64 accounts) or `service_accounts: {namespace, name}`, where `*` is the only wildcard in
  the name. A single `principal` works as before. The audit anchor records the username the
  review named (story:served-admission-admits-a-set-of-service-accounts). A configuration key
  such as `principals` written with no value is refused, not read as absent. A
  `service_accounts` pattern that no account name can match is refused at start.
- A served catalog instance takes an optional `catalog.repositories` (`<owner>/<repo>`; owners
  and names compare without case and a trailing `.git` in any case is dropped, as in
  `git.repositories`, which now drops it the same way). An empty, `null` or invalid list
  refuses start. With it set, operations taking `owner` and `repo` reach only listed
  repositories; any other answers `not_found` before anything is recorded or sent. Other
  operations are not described (story:catalog-reads-stay-inside-the-instance-repositories).
  `connectors_sdk::Adapter` gains a defaulted `admit`, which the host asks before it records a
  `/v1alpha2/invoke` call.

### Changed

- A `service-account-token` host now reads its TokenReview `credential_file` at exactly `0640` or
  `0440` when its group is one the process holds (a pod with `fsGroup`). Special bits and
  owner-execute are still refused, and every other credential file still needs `0600`
  (story:review-token-file-admits-fsgroup-read).
- A host whose `state` cannot be admitted now names the refused directory and why: an ancestor
  that is owned by neither the host user nor root, or is writable by group or others, or `state`
  itself, which must be owned by the host user with mode 0700, no group or other bits. A
  directory the host cannot open still refuses with the closed text. The admission is
  unchanged; docs/running-services.md shows how to run on a `0777` volume root
  (story:served-state-on-a-shared-volume-root).

### Fixed

- The documented TokenReview example now names
  `/var/run/secrets/kubernetes.io/serviceaccount/..data/token`, because the conventional `token`
  name is a symbolic link the host refuses (story:review-token-path-in-docs-opens).

## 0.62.0 — 2026-10-30

A served catalog instance takes a GitHub App credential, admits a Kubernetes service account,
runs writes under a standing grant when asked to, and relays git smart-HTTP, so an agent pod
clones and pushes with no forge credential of its own. The lowerer reads the four features
connectors-definitions 0.5.2 publishes.

No breaking changes.

### Added

- A published definition that uses `rate_limit_headers` (on `defaults` or an operation),
  `query_fixed`, `query_folds` or `embedded_text` now lowers, so `invoke --definition`
  and `connectors-build definition` accept connectors-definitions 0.5.2's `connectors/github.yaml`
  (story:definition-lowerer-reads-published-features). Each member reaches the catalog provider's
  selection as written; `rate_limit_headers` on `defaults` applies to every operation that sets
  none, and a default `envelope` does not apply to an `embedded_text` read. `query_fixed` or
  `query_folds` on a write, and `embedded_text` other than on a read answering JSON that sets no
  `response`, `envelope`, `binary` or `download`, are refused when lowering, as the catalog
  provider would refuse them. So are the members the catalog provider would refuse at load or
  never read, each by name: `rate_limit_headers` that are not two distinct header names, or set on
  a `download`; `query_fixed` or `query_folds` on a `download`; a `query_fixed` value that is
  empty, on more than eight parameters, or on a parameter that is not a query parameter of the
  operation or that it bounds, requires, withholds or passes as the credential; a `query_folds`
  fold not named by an id, named after a parameter, into a value it does not fix or another fold
  joins, or with an empty prefix or one holding whitespace; and `embedded_text` with a pointer not
  starting with `/`, a `max_bytes` outside 1 to 2 MiB, or on an operation that answers only text.
  A default `rate_limit_headers` does not apply to a `download`.
- Catalog auth scheme `github_app`: an instance authenticates as a GitHub App installation. The
  stored entry holds the App id, the installation id and the App's RSA private key (PEM, PKCS #1
  or PKCS #8). The provider signs a nine-minute RS256 JWT, exchanges it at
  `{api_base}/app/installations/{installation_id}/access_tokens` for an installation token, sends
  that token as `Authorization: Bearer` and keeps it in memory only, reused until five minutes
  before its `expires_at`. The token is never returned, logged, stored or written into an error.
  An answer whose `expires_at` is not in the future, or that is not a JSON object, is `protocol`
  and its token is never sent. The connection is the installation (`identity.source` `configuration`, subject the installation
  id). A definition declares it as `scheme: github_app` with a label and no identity block.
  Nothing in the entry rotates, so `mounted_secret` custody admits the profile. See
  `docs/local-catalog-provider.md`. Run against a local fixture only, not against GitHub.
- A served host can admit its caller by a Kubernetes service account token instead of a static
  bearer. With `admission: service-account-token` in a `urn:connectors:config:v3:service`
  configuration, the host sends each request's bearer to the configured TokenReview endpoint
  and admits it only when the review authenticates it for the configured `audience` as the
  configured `principal` (`system:serviceaccount:<namespace>:<name>`). Any other answer is
  `unauthorized`; a review that fails, times out or cannot be reached is `unavailable`. In both
  cases no operation runs. At most 8 reviews run at once; a request that arrives while 8 are
  under way is `unavailable` at once, with no review sent. Reviews are not cached, and the
  token is never logged. The audit
  anchor names the service account. Under this profile `POST /v1/invoke` answers
  `unsupported`. `static-bearer` stays the default, and v1 and v2 configurations read
  unchanged.
- `connectors-catalog-provider --config <file>` serves one catalog instance on the HTTP host:
  a shipped connector's instance, a local catalog configuration, or a definition file under a
  definitions checkout. The instance's credential document is a file the platform mounts. The
  host reads it at every request under the `mounted_secret` checks, so a rotated Secret is used
  from the next read on. A missing or refused item answers `unavailable` and sends nothing. The
  served host lists and runs the instance's reads only; a catalog write is not offered. See
  [Run connector services](docs/running-services.md#catalog-instances).
- On Unix, a served catalog instance can relay git smart-HTTP
  (story:git-smart-http-relay-with-quarantine).
  With a `git` member in its configuration it serves `/git/<owner>/<repo>.git` for clone, fetch
  and push to the repositories it lists, under the host's admission profile, and sends each
  request to the forge with its own profile's token (a `token` profile's, or a `github_app`
  installation token) in HTTP basic authentication; the caller holds no forge credential. A push
  is read whole up to `push_limit_bytes` and is refused, with nothing sent to the forge's
  receive-pack, when a command is not a branch under `ref_prefixes` (deletes, tags and push options
  included),
  when its pack does not index into a quarantine repository beside the instance's mirror or carries
  an object no pushed branch reaches and the mirror lacks, when a
  new commit's author or committer is not `commit_identity`, or when `pre_push_check`, a configured
  command run in the quarantine with no credential in its environment, exits non-zero (it runs as
  the instance's user, so it must not run pushed code). A passing push is sent once;
  each command is logged `applied`, `refused` or `unknown`, and a push whose answer is lost is
  reported `unknown` and never resent. See
  [Run connector services](docs/running-services.md#git-relay).
- Opt-in keyed writes under a standing grant on a served host
  (story:served-keyed-writes-under-a-standing-approval). A host whose service configuration
  has no `standing_grants` is unchanged: a write on `POST /v1alpha2/invoke` is dispatched
  unkeyed and `idempotency_key` is still `unsupported`. Setting `standing_grants` (it requires
  `state`) names a `connectors.standing-grants/1` file the operator mounts; each grant names the
  instance, one operation, the input members a write must hold (a JSON pointer and its exact
  value), an expiry and `max_per_hour`. On such a host every write on `POST /v1alpha2/invoke`
  needs `idempotency_key` and a covering grant, and `POST /v1/invoke`, which records no attempt,
  refuses writes as `unsupported`. The host reads the file on every write, so an edit or a
  revocation applies from the next call on. The file may be a key of a Kubernetes Secret or
  ConfigMap volume (on Linux its `..data` link is read as the `mounted_secret` custody binding
  reads an item); the host refuses it as `unavailable` when it is reached through any other
  symlink or a directory another user can write, is writable by group or others, owned by
  another user than the host's or root, over 64 KiB or malformed. A write without
  `idempotency_key` is `invalid_input`, a key used for another request `idempotency_conflict`,
  a write no grant covers `approval_required`, a grant over its hour `rate_limited` with
  `retry_after_seconds`; none of them records an attempt or reaches the provider. The same key
  and input again replays the original outcome with `replayed: true` and never sends again;
  the host admits requests with one key one at a time, so concurrent requests with one key
  make one provider request and take one grant use. A replay of a write still running waits
  up to 25 s without holding an in-flight slot, at most 4 per write; a further one, or one
  whose write a restart interrupted, answers `outcome_unknown` at once. An applied keyed write
  keeps its provider result, up to 64 KiB, for the replay; a replay of a larger result answers
  `capacity`, with the write still reported as applied. Keys and hourly counts survive a
  restart in `standing-grants.sqlite3` (mode 0600); keys do not expire. Limitation: the
  `state` directory holds at most 100,000 recorded attempts per instance and the host removes
  none, so once that many are recorded every further write answers `capacity` (a replay of a
  recorded key still answers) until the operator moves the host to a fresh `state` directory,
  which carries no earlier key over. With a grant file,
  `connectors-catalog-provider --config` lists and runs the instance's writes too; without one
  it serves reads only, as before. Rust callers send a key with the new
  `Client::invoke_v1alpha2_keyed`; `Client::invoke_v1alpha2` is unchanged. Contract:
  `contracts/service/compatibility.md` § 2.1, "Keyed writes under a standing grant"; model:
  `ess/domains/standing_approvals.yaml`; operator guide:
  [Standing write grants](docs/running-services.md#standing-write-grants). Scenarios added:
  `v1alpha2-invoke-keyed-write-under-standing-grant`, `v1alpha2-invoke-keyed-replay`,
  `v1alpha2-invoke-write-outside-grant-refused`.

### Fixed

- Every provider request now carries `User-Agent: connectors/<version>`, set on the HTTP client;
  GitHub's REST API refuses a request without one. Neither an instance's credential header nor a
  fixed header may take that name (`invalid_input` when the instance loads), so no configuration
  or definition replaces it (`contracts/auth/capability/v1alpha1/http-headers.md`).
- The catalog provider refuses an OAuth token answer, a `tokeninfo` answer or `id_token` claims
  that are a JSON array as `protocol` (stored grant claims as an invalid credential). Before, the
  array was read field by field in order, so its first string could be sent as the access token.
- A served host whose standard error is a closed pipe, for example after its supervisor exited,
  now answers requests normally. Before, the first log line it could not write ended the
  request: a read the provider had answered came back `internal` (HTTP 500) with no final audit
  observation, and an admission refusal closed the connection with no answer. Every binary that
  uses the shared log setup now drops a log line it cannot write.

### Limitations

- Keyed writes under a standing grant stay opt-in (D269). A host without `standing_grants`
  dispatches unkeyed writes as before; the default changes only after the consumers send
  `Client::invoke_v1alpha2_keyed`, so no consumer breaks.
- Keyed attempts on the HTTP host never expire, and a keyed write cut off by a restart is not
  recovered: its replay answers `outcome_unknown`.
- `connectors-oauth2` and the local host's OAuth handling still read a token answer that is a
  JSON array field by field; only the catalog provider refuses it.
- The lowerer and the catalog engine check a definition's members separately; one shared check
  is still to come.
- The git relay's `pre_push_check` runs as the instance's user, so it can read what the instance
  reads; configure a check that inspects the pushed objects and never runs them
  (story:git-relay-pre-push-check-sandbox).

## 0.61.0 — 2026-10-30

One command installs a connectors-definitions release, verified file by file, into a read-only
cache and a lock.

### Added

- `connectors definitions install --source <source> --tag <tag>` installs a connectors-definitions
  release (story:definitions-install). It reads `index.json` and the release asset from an `https`
  repository (`<source>/releases/download/<tag>/`) or a local directory (`<source>/<tag>/`),
  checks every file against the index, and only then writes a read-only cache entry,
  `<state>/installed-definitions/<index sha256>/`, and `definitions.lock` beside the configuration
  file, naming source, tag, commit and index SHA-256. A digest mismatch, an index format version
  this build does not read and a feature it does not support are refused by name
  (`digest_mismatch`, `unknown_format_version`, `unmet_feature`), as is an index or asset outside
  the format (`release_invalid`); a refusal leaves the lock and the cache as they were. A release
  this binary was never built with installs without a rebuild: install takes only the supported
  format versions and features from the build. Installing grants nothing, starts no process, and
  no instance resolves through the lock yet. The four features install admits
  (`embedded_text`, `query_fixed`, `query_folds`, `rate_limit_headers`) are not yet read by the
  definition lowerer, which refuses a published definition that uses them. The core is the new library
  `connectors-definitions-install`, which depends on no connectors crate. Contract:
  `contracts/cli/v1alpha1/semantics.md`, "Installing a definitions release"; model:
  `ess/domains/definitions_install.yaml`.

## 0.60.0 — 2026-10-30

Breaking changes. One command invokes an operation, named by connector and instance, and the
commands that called a standalone service are gone.

### Breaking

- `operations invoke` is removed. Use `invoke <connector>[/<instance>] <operation>`.
- `operations invoke --definition <file> --operation <op>` is removed. Use
  `invoke --definition <file> <op>`, with no target: the file names the connector and instance,
  and the on-the-fly lowering and the digest cache are the same.
- `connectors invoke --endpoint <url> --token-file <file> --operation <op> --input <json>` is
  removed. Give an instance its `endpoint` (`connections connect <connector>/<instance> --endpoint
  <url>`) and run `invoke` on it. A standalone service is called over HTTP
  (`GET /v1/describe`, `POST /v1/invoke`), as `docs/running-services.md` shows.
- `connectors describe --endpoint …` is removed. Use `invoke <connector>/<instance> <operation>
  --describe` for one operation, or `operations describe`.
- `connectors serve --config …` is removed, with no command in its place. The federation host
  stays a library, `connectors_host::federation`, which a Rust program embeds
  ([Federate services](website/docs/guides/federate-adapter-services.md)).
- Each of those command lines is now a parse refusal, exit status 2, and contacts nothing.
- `instances list` items no longer carry `adapter` or `adapter_id`: each is `connector`,
  `instance`, `instance_id`, `startup` and `restart`. An invoke result carries no `adapter`
  member; it names `connector` and `instance`.
- A legacy catalog entry is named, in `instances list` and every selection, by the connector
  `setup migrate` derives for it. `--connector catalog --instance <alias>` and the target
  `catalog/<alias>` no longer select such an entry; they are `not_found`. Name it as
  `<connector>/<alias>`, or keep the deprecated `--adapter <alias>`.

### Added

- `invoke <connector>[/<instance>] <operation>`. With the instance left out, the connector's only
  instance is used; `default_instance` is not read. Without `--connection` the instance's one
  ready connection is used, else its one usable one. `--schema` and `--revision` default to the
  current description's; given, they are pins, and a differing description is
  `stale_description`.
- `invoke … --describe` prints the operation's description, effect (`read` or `write`), schema,
  revision and input schema, and calls nothing. With `--definition` it answers from the file's
  lowering and records, asks and connects nothing.
- `invoke` reads its input from standard input when no input flag is given and standard input is
  not a terminal; `--input-stdin` asks for it explicitly.
- Refusal `instance_ambiguous` (usage, stage `arguments`, exit status 2): the connector has more
  than one instance and none was named. `instances` lists each as `<connector>/<instance>`.
- Refusal `connection_unresolved` (operational, stage `admission`, exit status 1): no usable
  connection, or several. `connections` lists each held connection with its state, and the next
  action is `create_connection`, `repair_connection` or `none`.
- A write without `--approval-file` is refused `approval_required` before any provider call, and
  `approval_steps` names the commands that issue the proof: `approvals prepare`,
  `approvals clock-check`, `approvals issue`.
- `connections connect` takes the target `<connector>/<instance>` and `--endpoint <url>`. The
  endpoint is written into the configuration before a credential is asked for: the instance, and
  its connector's table when absent, are created, every other byte of the file is kept, and a
  different endpoint on an existing instance is refused `lifecycle_conflict` naming `endpoint`. A
  connector without a default endpoint, on an instance without one, needs `--endpoint`.
- `connections revalidate`, `revoke` and `reconnect` refused for a revision name it:
  `revision_expected` and `revision_given` give the kind of revision each is, and `read_with`
  the command that reads the right one.
- `instances list` names a legacy catalog entry no connector is derived for in `unmigrated`,
  sorted, instead of listing it as an instance.
- Configuration rule `legacy_entry_unmigrated`: selecting such an entry as an instance
  (`--connector catalog --instance <alias>`, or the `invoke` target `catalog/<alias>`) is
  `invalid_configuration` at `configuration` with next action `check_configuration`. Its
  replacement is a `[connectors.<connector>]` instance.
- Zendesk read `ticket.audits` (`ListAuditsForTicket`) returns one ticket's audits by cursor
  (`page[size]`, `page[after]`). Each audit carries its author, time, via channel and source, and
  its events, field changes included. When `meta.has_more` is present it decides the walk: false
  ends it, and true continues even past an empty page and is an error without
  `meta.after_cursor`. Without `meta.has_more`, a page with no `meta.after_cursor` or no audits
  ends the walk. A cursor seen before is an error. Sending `include_boundary_indicators: true` is
  recommended so that pages carry `has_more`. The catalog inventory now expands a deepObject
  `page` that is either an offset number or cursor pairs into its cursor pairs. The Zendesk
  descriptor and the configuration revision of its guide change. An existing local entry keeps
  working with the operations it names; add `ticket.audits` to its `operations` permission to use
  it.

### Changed

- Zendesk `ticket.comments`: the walk follows the rule of `ticket.audits`. `meta.has_more`
  decides when present; without it, a page with no `meta.after_cursor` or no comments ends the
  walk; a cursor seen before is an error. Before, it ended only on `meta.has_more` false, which the
  pinned API document never declares for comments.
- `connections revalidate` and `revoke` given the instance's configuration revision in place of a
  connection revision are `invalid_input` at `arguments`, exit status 2; any other stale revision
  stays `lifecycle_conflict`.
- `--adapter` on a command that takes none, such as `invoke`, is a parse refusal without a
  deprecation notice.
- `connectors-build live-read-loop` invokes each read as `invoke <connector>/<instance>`.
- README, the guides, every connector page and the CLI contract show `invoke`. Getting started
  calls the Kubernetes service over HTTP with `curl`; Federate services describes the library. The
  landing page's terminal session is recorded again with 0.60.0. README states that
  `connectors server --transport stdio` is a local MCP server on Linux.
- Tests: the adversary test `root_help_after_a_global_output_carries_the_service_block` is
  inverted to `root_help_after_a_global_output_carries_no_service_block`
  (`apps/connectors/tests/adversary_legacy_edges.rs:42`), because the service commands are
  removed (`contracts/cli/v1alpha1/semantics.md:282`). Root help lists `invoke`.
- Tests: `describe_of_a_definition_needs_no_connection`
  (`apps/connectors/tests/adversary_d218_u1.rs:687`) needs a built catalog provider. Like the
  definition connect-question tests, it runs under `connectors-build ignored`, which supplies the
  provider (`crates/connectors-build/src/ignored.rs:403`). No CI job runs it yet
  (story:provider-ignored-tests-run-in-ci). It passed by hand against this release.

## 0.59.3 — 2026-10-30

No breaking changes.

### Fixed

- A read with no owner running no longer times out for ever on a large store. The owner it
  starts verifies the whole store before it answers, and the CLI waited for that at most
  10 seconds, then ended the owner and answered `timeout` at `admission`; every retry did the
  same. A read on `operations invoke` now waits for the owner it starts within its own
  30-second deadline. Other commands that start an owner, such as `connections revalidate`,
  wait up to 60 seconds for it; a running owner is still reached within 10 seconds. A command
  that finds an owner another process is starting waits for it up to 60 seconds, and a command
  that times out leaves the owner it started to finish its start, so the next command reaches
  it. Writes keep their 10-second wait.

## 0.59.2 — 2026-10-29

No breaking changes.

### Changed

- ESS 0.77.0 (from 0.75.0). No user-visible effect: the specifications stay at their current
  formats, and the regenerated types differ only in the generator version they name.

### Fixed

- `connectors server --transport stdio` no longer exits with status 1 and `mcp_unavailable` while
  it answers a long read on a loaded host. Renewing the session's data lease waited on the
  store's lock, and an owner holding that lock past the lease's remaining 1.4 s ended the
  session. A renewal now greets the owner by the authority the session was admitted under. It
  still compares the store's authority whenever the lock is free, so a replaced store still
  ends the session.
- `connectors server --transport stdio` no longer sends a call to the owner after the client has
  closed standard input. Admission now checks the input's hangup directly instead of waiting for
  the serve loop to read the end of file, which a loaded host could delay. Such a call is
  answered `unavailable`, as documented.

## 0.59.1 — 2026-10-29

No breaking changes. No change in the CLI's or the owner's behaviour.

### Changed

- ESS 0.75.0 (from 0.69.2). No user-visible effect: the specifications stay at their current
  formats, and the regenerated types differ only in the generator version they name.

### Fixed

- Two owner-capacity tests of the local CLI (`apps/connectors/tests/local_cli.rs`) no longer fail
  on a loaded or single-CPU host. The owner serves its startup channel in one of its 32 client
  slots. The tests closed that channel before the owner read it, so the slot could free after
  they had seen the owner full. They now hold it with the clients that fill the owner.

## 0.59.0 — 2026-10-26

No breaking changes.

### Added

- Tool contracts for admitted operations, contract `tools/v1alpha1`: Connectors publishes one
  `tool-contract/1` document per instance, toolset `connector-<instance>`, one operation per
  admitted operation, with the profile (effects, consequences, risk, idempotency, determinism,
  bounds, subjects, placement, capability, output) authored beside the adapter in
  `adapters/<adapter>/spec/tool-profiles.json`. The format, validator and conformance runner come
  from the tools crate `b10x-tool-contract` 0.5.0.
- Crate and command `connectors-tool-contracts`: `publish --descriptor --profiles` prints the
  contract or the refusals, and `generate [--check]` writes or drift-checks the committed contract
  of each adapter. It refuses an admitted operation without a profile (a descriptor's provider
  profile name is not one), an input or output schema `tool-contract/1` cannot represent (named by
  its schema path), a risk under the profile's effects and consequences, any other validator
  finding, and a name outside the grammar. Fields the connection fills are listed under `omit`:
  they leave the published input, and a call that carries one answers
  `connector.FieldNotAllowed`.
- The Tavily adapter's contract, `adapters/tavily/generated/tool-contract.yaml`
  (`connector-tavily.search`, `.fetch`, `.crawl`; risk high, consequence money, untrusted output),
  held to a `tool-conformance/1` suite of 7 scenarios through the adapter's own invoke over a local
  fake of the provider's API. Four mutants each fail a scenario. Errors answer `connector.Failed`
  with a `connector.ErrorCode`.
- Model domain `connectors.tool_contracts` and authored scenarios under
  `contracts/tools/v1alpha1/scenarios`, run by the repository gate.

### Changed

- The repository gate drift-checks each published tool contract. `--msrv` leaves
  `connectors-tool-contracts` out of the Rust 1.91 check, because `b10x-tool-contract` needs
  Rust 1.98.

### Fixed

- The list tests copy each executable they run into place through a child process, so a test
  never holds an executable open for writing while another thread forks ("Text file busy" in CI).

### Limitations

- Only the Tavily adapter publishes a contract; the catalog connectors follow in
  `story:tool-contracts-for-catalog-connectors`. Serving the contract to a tool host through the
  owner's governed invocation is `story:tool-contract-serving`; the conformance suite calls the
  adapter directly.

## 0.58.0 — 2026-10-26

No breaking changes.

### Added

- OAuth2 grants for any provider: an `oauth2_grant` profile declares its authorization server, and
  `connections connect` runs the authorization code grant with PKCE (loopback or pasted code) or,
  with `--device`, the device grant (RFC 8628, or a dialect a connector registers). The token and
  refresh token are stored in the connection's custody; nothing is stored when the grant fails.
- The owner refreshes an `oauth2_grant` connection through the refresh ledger: the exchange is
  authorized durably before the one request, a stored response survives a crash and is published
  at the next start without a second request, concurrent callers share one exchange, and an
  HTTP 429 or a failure before the request left changes nothing.
- `connections token` hands out a currently valid access token of an `oauth2_grant` connection,
  refreshing first inside the declaration's refresh lead. It prints only metadata unless
  `--reveal` is given; standard error never carries a token. Rust callers get the same through
  `connectors_host::local::access_token::access_token`, whose type redacts the token in `Debug` and `Display`.
- `connections launch` on an `oauth2_grant` connection puts only the current access token on
  descriptor 3, never the stored entry or its refresh token.
- The `chatgpt` connector (provider OpenAI, catalog provider) signs in with a ChatGPT
  subscription as the Codex CLI does, profile `chatgpt.subscription`: browser with PKCE on
  `127.0.0.1:1455`, or `connections connect --device` through the ChatGPT device sign-in. It
  refreshes with JSON and rotation, names the connection by the ChatGPT account id from the
  `id_token`, serves `connections token --reveal` and one read, `models.list`. No client id
  ships: an instance is pinned with its own `oauth2_client_id`, and a derived one is refused as
  `InvalidConfiguration`. The device sign-in waits 240 s, inside the owner's 300 s entry window,
  not the Codex CLI's 15 minutes; a server poll interval that leaves no poll inside that window
  ends any `--device` grant at once as `unsupported`, not `timeout`. Verified against a local
  fixture only, not live. Guide `website/docs/connectors/chatgpt.md`.
- Catalog connector `claude-subscription` (provider Anthropic): the Claude Code sign-in as two
  `oauth2_grant` profiles, `claude.subscription` (loopback redirect) and
  `claude.subscription-pasted` (pasted `code#state`), with JSON exchange and refresh and
  `connections token` issuing the access token. For the operator's own Claude plan only; the guide
  quotes the provider's terms. No client id ships: an instance is pinned and configures
  `oauth2_client_id`, and one without it is refused as `InvalidConfiguration`. One read,
  `account.profile`. Verified against a local fake
  authorization server only, not live.

### Changed

- ESS 0.69.2 (from 0.67.0). No user-visible effect: the specification stays at its current
  format. The regenerated types name their enum variants after their wire values instead of
  `V0`, `V1` …, and their manifests take compatible version ranges; both crates are internal.

### Limitations

- The ChatGPT and Claude subscription sign-ins and refreshes are verified against a local fake
  authorization server only, never live. Neither connector ships a client id.
- A device sign-in waits about 4 minutes, inside the 300 s acquisition entry window; the user
  code is shown before a poll interval that does not fit that window is refused.
- The Google consent flow does not yet use the OAuth2 core.

## 0.57.0 — 2026-10-23

### Added

- The Jira issue feed (`jira-issues/1`) and the Confluence REST v1 page feed
  (`confluence-pages/1`) ship in their selections: a `jira` or `confluence-v1` instance now has
  `feed.containers` and `feed.items`. Verified against fixtures only, not live.
- Jira gains `projects.list` (`searchProjects`) and `project.get` (`getProject`), 17 operations.
- The connector definition reader accepts a cursor `offset` with a completion condition and
  `url_parameter`; a time position with a `query` (JQL or CQL `first`/`resume`), `precision`,
  `page` and `utc_offsets`; and items `url`, `url_base` and `parent`. Each of its rules is refused
  by name (`feed_cursor_continuation` … `feed_item_pointer`).
- New guide `website/docs/guides/upgrade-the-cli.md`.
- `connectors list` prints every connector the CLI ships a declaration for, one row each, with its
  auth profiles and the names of its configured instances; `--output json` prints the same rows.
  It needs no configuration file and starts no process. Connectors served by their own
  executables (Kubernetes, SQL and the others without a shipped declaration) have no row yet.
- `Taskfile.yml` with `task install`, which runs `cargo install --locked` for `connectors` and
  `connectors-catalog-provider` from the checkout.
- `connectors server --transport stdio` (Linux) is a local MCP server that offers admitted read-only
  operations as tools, for protocols `2026-07-28` and `2025-11-25`, through the protected local
  owner, credential custody and bounded reads. It is configured with `CONFIG.mcp-stdio.json`
  (`connectors-mcp-local/1`) and `CONFIG.operation-curation.json`
  (`connectors-operation-curation/1`). A request and its reply follow the request's own time budget
  across lease renewals; a cancelled call frees its request slot. After stdin closes, a request
  that has not yet reached the owner gets `unavailable`, and replies to requests already at the
  owner are written while the lease live at the close lasts.
- Private protocol `connectors-private/3` adds bounded-read execution (`invoke_bounded` with a read
  budget). `connectors-private/1` and `/2` are unchanged.

### Changed

- Under a selection's declared `rate_limit_headers`, a `403` or `429` that carries `Retry-After`
  is now `rate_limited` with that delay, whatever its `remaining` header says. A secondary limit,
  such as GitHub's, answers so while requests are left; before, it was `forbidden`.
- On macOS and Windows a valid `connectors server --transport stdio` launch exits 1 with
  `mcp_unavailable`; `--help` still prints the launch grammar.
- The definition reader refuses a feed whose `first` query names `{since}`
  (`feed_query_first`), as the catalog engine does when it loads.
- New refusal `feed_position_parameter`: a feed position's `time`, `query.parameter` or
  `page.parameter` that the items list does not take as a query parameter is refused when the
  definition is lowered.
- README: the custody paragraph names all four platform stores and states that the Kubernetes and
  SQL services advertise no writes; MCP's two decision blockers are no longer called open.
- The Zendesk page lists the three approved ticket writes and walks through one.
- Getting started covers the Windows build from source and links the macOS and Windows platform
  guarantees.
- The definition-authoring guide's `auth_library` row states the name rule and the refusal of
  `use`/`default`.
- The public-output audit admits the documented default state directory
  `~/.local/state/connectors` and paths under it, and no other `.local/` path.

### Limitations

- The definition reader still lowers four feed shapes the catalog engine refuses at load (a
  parameter bound twice, a required page parameter sent only on resume, query keys the operation
  does not take, a template slot beside a quote); they fail when the instance starts.
- The stdio MCP server offers no resources, prompts, subscriptions, mutations or outbound MCP, and
  the MCP status stays `deferred`. When a session is lost, a bounded read already at the provider
  runs to its own budget instead of being cancelled.

## 0.56.0 — 2026-10-22

### Added

- One catalog instance can pick its API each time it validates. A `connectors-catalog-local/2`
  native configuration takes an optional `bindings` member: 1 to 8 alternatives, each with its
  own bundle, selection set and access read, and the answer that moves on to the next (`next`).
  Read-only, pinned instances only (docs/catalog-confluence.md, "One instance for either API").
- `connections connect`, `describe` and `revalidate` name the `binding`; a revalidation that
  changes it adds `"rebound": {"from", "to"}`. `operations list` and `operations describe` take
  `--connection` to describe the binding that connection uses.
- When every binding refuses, the result is `insufficient_scope` and names each answer. A wrong
  password is `invalid_credential` and tries no other binding.
- The catalog feed engine reads the list shapes Jira and Confluence answer with: offset container
  paging that ends on a declared flag, a cursor read from one query parameter of a returned next
  URL, a JQL or CQL item template whose container and time slots are quoted literals checked when
  the selection loads, `±hhmm` offsets and minute precision, a body-token continuation (`page`),
  and relative item URLs resolved under the connection's origin or a declared `items.url_base`
  (contracts/catalog/v1alpha1/semantics.md §3.3).
- A feed time query can carry `utc_offsets {least, greatest}` (minutes east of UTC, -1439 to
  1439; `page` required) when the provider reads `{since}` in a zone the engine is not told. A
  resume sends the kept minute shifted by `least`, drops re-read items the watermark already
  holds, checks order from `least - greatest` earlier, and answers `unavailable` when its 10 pages
  hold only re-read items. An older reader refuses a selection that uses it.
- Jira issue feed (`datasource.feed/v1alpha1`, profile `jira-issues/1`) and Confluence REST v1
  page feed (profile `confluence-pages/1`), specified in
  `adapters/catalog/contracts/feed/v1alpha1/{jira,confluence-v1}.md` and held to the feed suite in
  five profile zones over test fixtures. Neither is in a shipped selection yet (Limitations).

### Changed

- The ESS pin moves from 0.59.0 to 0.67.0 (`crates/connectors-spec/toolchain.json` and the
  `ess-*` dependencies); the Rust 1.88 MSRV holds.
- docs/local-catalog-provider.md says which configuration changes a connection follows on one
  revalidation without re-entering the secret, and which need a new instance.
- A binding whose `next.status` is not 401 or 403 is refused when the configuration loads.
- A minute-precision feed keeps only the items at the watermark's instant, so about 1,000 items
  changed in one minute are read in full; an item indexed late inside the kept minute but stamped
  before that instant is not re-read.

### Fixed

- A feed watermark the read cannot resume is judged only after the container lookup and the
  listing answer.
- A feed watermark that can no longer be resumed (no `page`, a provider page of items at one
  instant, such as 100 GitLab merge requests in one millisecond) answers `stale_cursor`, as the
  feed family contract says, instead of `unavailable`.
- Once the container lookup has answered, a 404 or 410 from the item listing answers `not_found`
  "container not found", as a 403 already did.
- The watermark ceiling message names what fills it: the provider's cursor, or the container id
  and the items sharing one instant.

### Limitations

- The shipped Jira and `confluence-v1` selections carry no `feed`, so no instance has
  `feed.containers` or `feed.items` yet: the connector definition notation cannot express offset
  paging, the query template or `utc_offsets`. Once a selection carries the Confluence feed, only a
  connection bound to REST v1 reads it.
- The shipped connector declarations carry no `bindings`; only a pinned instance binds.
- The bindings and both feeds are verified against local fixtures only. Not established against a
  live site: Jira search index lag; CQL `lastmodified` precision, its ordering and whether it
  equals `version.when`; the zone each query language reads its literal in.
- More than 296 Jira issues or 866 Confluence pages changed in one millisecond answer
  `unavailable`.
- About 1,000 items changed within a feed's re-read window (12 to 26 hours) leave it
  `unavailable` for that watermark, and a first read does not get past it.
- 100 or more GitLab merge requests changed in one millisecond in one project bring a first read
  back to the same `stale_cursor` watermark, so a consumer that starts again loops.

## 0.55.0 — 2026-10-20

### Added

- An `invalid_input` that `approvals policy-set`, `approvals prepare` or `approvals issue` decides
  names the refused argument in the new optional `Failure.field`: `connection`, `operation`,
  `schema`, `revision`, `input`, `approve_subject`, `proof_output`, `input_file`,
  `expected_revision` or `adapter`. The value is one of these names, never the caller's value; no
  other command carries `field` (contracts/cli/v1alpha1/semantics.md, "The refused argument").
- A catalog guard check can require a member to be present: `{"present": true}` holds when the
  member exists and is not `null`; `present: false` is refused when the selection loads. A
  connector definition writes it as `"?"` (`{/id: "?"}`); `"=?"` is the literal text `?`
  (docs/local-catalog-provider.md, website/docs/guides/author-a-definition.md).

### Changed

- Jira `issue.create` checks `/id` and `/key` after the write and `issue.comment.add` checks
  `/id`, so a `2xx` answer that names no new id (`201` with no body, `{}`, `204`) is `unknown`,
  not `applied` (docs/catalog-jira.md).
- Before a write, a `present` check refuses an absent member as it refuses a `null` one:
  `forbidden`, or `conflict` under `mismatch: conflict`. A preflight answer that is no JSON object
  or array (an empty body, `null`, a scalar) is refused as `upstream_protocol` before any check
  reads it.
- An owner request for one instance no longer waits behind another instance's write: the pool
  releases its lock before it waits on the instance's control lock, and the wait ends at the
  request's deadline (`timeout`) or when the owner stops (`unavailable`).
- The owner binds its socket at `owner.bind` in the state directory, restricts it to its own user
  (mode 0600) and only then links it at `owner.sock`, so a command never finds the socket before
  it is owner-only (contracts/cli/v1alpha1/owner.md).

### Fixed

- `approvals issue` refusing its `--proof-output` (a relative path, a directory other users can
  read, an existing file, a symbolic-link component) now says so with `field: "proof_output"`;
  before, the refusal named no argument
  ([#180](https://github.com/beyond10x/connectors/issues/180)). The OpenRouter guide's example wrote
  the proof to a relative path, which `issue` refuses; it now uses a private absolute path.
- Test flakes on CI ([#183](https://github.com/beyond10x/connectors/issues/183)): the Kubernetes
  exec-plugin tests no longer write the plugin from the test process (a child forked by a parallel
  test kept it open and the plugin's exec failed with `ETXTBSY`), and the OAuth drain tests wait
  until the listener's kernel has acknowledged a request.

### Limitations

- The `connectors-definitions` repository does not yet carry the Jira `present` checks of
  `issue.create` and `issue.comment.add`; a definition using `"?"` needs this release, since an
  earlier lowerer reads `"?"` as an input reference.
- An exec plugin that cannot run answers `invalid_configuration` whether it is missing or busy; the
  operator cannot tell the two apart yet.
- The macOS OAuth drain fix rests on an inferred cause (asynchronous loopback delivery); it was not
  reproduced on Linux, and the 20 consecutive macOS CI runs that would confirm it are not recorded.

## 0.54.0 — 2026-10-19

### Added

- Zendesk ticket writes through the catalog provider, each `effect: write` and run only under an
  issued approval: `ticket.update` (group, tags, priority, type), `ticket.note` (a private
  internal note) and `ticket.draft_reply` (a private note behind the fixed first line
  `[Draft reply - not sent to the requester]`; nothing reaches the requester). Each is guarded by
  a `ShowTicket` preflight on the caller's `updated_stamp` and sends `safe_update: true`; a changed
  ticket is refused as `conflict` with nothing sent, and Zendesk's `409` is `conflict`, never
  retried (docs/catalog-zendesk.md, "Writes" and "Use the writes from a local install").
- The catalog engine admits nested closed write bodies (RFC 6901 pointers in `body_keys`, each
  object above closed), `string_list` body types, fixed values, enums, any-of sets and required
  prefixes, all held before anything is sent; a closed-body refusal names the key. The shared
  error code `conflict` (`ErrorCode::Conflict`), a write's `conflict_status` and a guard
  preflight's `mismatch: conflict` carry a lost update as `conflict`.
- Connector vocabulary: providers declare their connectors (`connector.json`); a
  `connectors-local/5` configuration enables connectors and names their instances, and an
  instance that pins nothing is derived from the provider installed beside the CLI. `--connector`
  and `--instance` select an instance; `instances` replaces the `adapters` group and
  `connections reconnect` replaces `connections repair`. A connection whose stored credential the
  provider refused is `stale` until a reconnect publishes a new one, and an instance holds one
  published connection. `connectors setup migrate` moves a legacy configuration to instances,
  keeping instance ids, revisions, executable selections and custody items.
- Connector definitions: a hand-written `connectors-definition/1` file
  (`schema: urn:beyond10x:connectors-definition:1`) over a vendored API source names its auth
  profiles and operations. `connectors-build definition` lowers it to a bundle, its index, a
  `connectors-catalog-operations/1` selection and a `connector.json` declaration under
  `--out/<catalog>/`, and `connectors-build definition import` writes a definition from a shipped
  selection; every shipped catalog selection lowers to its committed declaration byte for byte
  (`architecture-decision-record:provider-definitions-and-runtimes`). The definitions themselves
  live in the `connectors-definitions` repository.
- `connectors operations invoke --definition <file.yaml> --operation <key>` runs an operation of
  a definition file with no configured instance, with the existing input flags and envelope. The
  file is lowered into an owner-only cache under the state directory, keyed by the digest of the
  definition and its source; its instance `<connector>.definition` lives in an owner-only entry
  beside it, and the operator's configuration file is never written. With no connection the
  command asks once whether to connect, naming the provider endpoint the credential is validated
  at (and an OAuth token host elsewhere), then runs the profile's acquisition (the token prompt, or
  OAuth consent with `--credential-file`); without a terminal, or on any answer but yes, it
  refuses with `next_action` naming the connect command. `--definition` is exclusive with
  `--adapter` and `--connector`/`--instance`; `--definitions-root <dir>` names the tree holding
  the vendored source and shared auth files (default: the parent of the file's directory). A
  definition moved to another host connects fresh under the instance id
  `<connector>.definition-<16 hex>`; the connection left at the old host is unchanged and stays
  revocable. The bare `connectors invoke` remains the legacy command.
- The one question of `operations invoke --definition` offers to reuse a stored credential of the
  same connector when a published, current connection of another instance exists at the same
  provider authority with the same profile authentication: the chosen connection's custody
  version is copied inside the owner to a new connection of the definition's instance, validated
  against the platform's trust roots, and published only when the validated identity equals the
  source's and the source is still what was captured; the source connection is unchanged either
  way, and a different identity publishes nothing and offers connect fresh. A copy goes only to a
  definition instance whose profile names no URL; a credential is never reused across provider
  authorities (docs/local-connection-registry.md, "Reusing a stored credential").
- Jira issue writes through the catalog provider, each `effect: write` with a closed body and run
  only under an issued approval: `issue.create` (`createIssue`), `issue.comment.add`
  (`addComment`), `issue.edit` (`editIssue`), `issue.link.add` (`linkIssues`) and
  `issue.delete` (`deleteIssue`). The create reads the project by key first, the comment the
  issue, the link both issues; the edit and the delete compare the issue's `fields.updated` with
  the caller's `updated_stamp` and refuse a difference as `conflict` with nothing sent, Jira's
  `409` to an edit is `conflict`, the edit is read again after its `204`, and the delete is
  applied only when a read after it answers `404`. Beside them the read
  `issue.create_meta.fields` (`getCreateIssueMetaIssueTypeId`) lists the create fields of one
  issue type in one project (docs/catalog-jira.md, "Issue writes").
- Slack one-user reads on the bot connection, `users.info` by user id and
  `users.lookupByEmail` by e-mail address (scope `users:read.email`), and the write
  `files.delete` under approval: guarded by `auth.test`, then `files.info` on the same file,
  which must answer that file, so a file Slack does not find is refused before the write;
  `file_not_found` and `file_deleted` are refused as `not_found` and `cant_delete_file` as
  `forbidden` (docs/catalog-slack.md, "Files").
- The definition format carries the write members the engine gained in this release:
  `body_enums`, `body_any_of`, `body_prefixes`, `conflict_status`, a guard preflight's
  `mismatch`, and `string_list` in the `body` notation. The lowerer refuses, by name
  (`BodyEnum`, `BodyAnyOf`, `BodyPrefix`, `ConflictStatus`), the shapes the engine's loader would
  refuse, and a body member on a read; `connectors-build definition import` writes the members
  back from a shipped selection.
- A guide to authoring a definition for an API with no catalog
  (`website/docs/guides/author-a-definition.md`): the definitions-tree layout, writing the file,
  checking it with the lowerer and invoking it with `--definition` and `--definitions-root`.

### Changed

- A connection connected or revalidated once keeps serving reads unattended: a read on lapsed
  validation evidence recollects it once from the credential in custody (no re-entry, no new
  custody version) before it is served, and evidence with less than half its lifetime left is
  recollected first. Only a read still refused after that recollection answers
  `revalidate_connection`; a consumer launch recollects nothing. Concurrent revalidations of one
  connection both answer within the 30-second revalidation bound.
- A connection is bound to the credential side of its configuration and to the provider
  executable, not to the operation list (ADR D12): the binding records `credential_revision`
  (the implementation's digest of the provider authority, instance id, profile declaration, CA
  file, token CA, admitted hosts and request prefix; never the bundle, its source or the
  selection) and the executable's SHA-256 beside `configuration_revision`. A bundle, source or
  selection change leaves the connection `ready`, and an added read works with no
  `connections revalidate`, no credential source and no question; its next revalidation records
  the new revision. A provider executable change alone validates the stored credential once
  under the new executable on the next read or write, follows when the recorded identity
  answers, and refuses as `identity_mismatch`, changing nothing, otherwise; the follow keeps the
  public revision, so a write's approval stands. A CA file, token CA, admitted host or request
  prefix change still gives `pending` with `stale` until `connections revalidate`; a changed
  provider authority or profile authentication still refuses as `lifecycle_conflict`; a revoked
  connection still refuses. A connection saved before this release keeps the previous rule until
  its first revalidation records both digests; nothing is migrated by guess.
  A connection under an entry that states no `credential_revision` (every adapter but the catalog provider)
  keeps the configuration-revision rule, and its executable is not compared. A read's automatic
  recollection of lapsed evidence runs under the binding the connection was admitted under and
  advances no revision; only `connections revalidate` records a configuration move.
- `operations describe`, `operations list` and `operations invoke` start the configured,
  digest-pinned provider, reading no credential and asking for none, when no description is
  cached for the instance's configured selection and the instance holds a connection that is
  current under it, unrevoked, not stale and usable (`contracts/cli/v1alpha1/semantics.md`,
  "Launching for a description"); this replaces "never implicit launch".
- The Slack read envelope of both selection sets names `user_not_visible` and
  `enterprise_is_restricted` as `forbidden` and `users_not_found` as `not_found`; they were
  `internal`.

### Deprecated

- The `[adapters.<alias>]` configuration, the `--adapter` flag, the `adapters` command group and
  `connections repair` keep working and say once that they are deprecated.

### Removed

Every removed file stays readable at commit `6498a881c`.

- `connectors-build package` and `connectors-build check`, which already failed on the local
  realization declaration they read (`adapters/catalog/realizations/local.json`, removed with
  them); the SQL `live_deadlines` example and the custody keychain probe examples with the
  workflow step that ran them (4 files, 17,952 bytes).
- The unused v2 adapter generator in `connectors-spec`: the binary, its tests and fixtures and
  the `spec-kinds/adapter/v2` kind (6 files, 90,596 bytes); the v2 helpers stay.
- Specification-only material no runtime implements: the Atlassian native documents profile
  (14 files, 287,463 bytes); the media contract, the `datasource_reads` ESS domain, the 13
  proposed session scenarios and `docs/compositions/` (17 files, 64,974 bytes); the Docker, SIP
  and RTVBP adapter directories and their site pages (30 files, 87,080 bytes).
- Records of finished work: `docs/waves/`, `docs/plans/` and `docs/handoff/` (62 files, 384,431
  bytes), and six dated documents of 2026-09 with sections 27–30 and 32–34 of `docs/design.md`
  (109,711 bytes in the deleted files).
- `docs/evidence/`: the dated review records, logs, specification snapshots and source-hash
  manifests of 2026-09-08 to 2026-10-02 (1,364 files, 23,441,342 bytes) moved to the branch
  `history/evidence-2026-10`; `docs/evidence/README.md` says how to read a record there.

### Fixed

- A passive command no longer writes the metadata store: returning an inspection's Entity Runtime
  handle persisted its observation as an open checkpoint.
- The build runner's signal test no longer leaves a core file in the checkout.
- `connectors-build definition` no longer writes outside `--out`: a `catalog` or a file stem that
  is not a plain name (`..`, `/`, `\`, empty, NUL) is refused as `not_plain_name` before anything
  is written, and `operations invoke --definition` refuses such a name before lowering.
- `operations invoke --definition` catches an interrupt before it starts any child: the handler
  is installed before the configuration read, which can start the provider, and an interrupt
  seen during preparation ends the command with exit 130 whatever that step answered.

### Limitations

- The Zendesk writes are verified against fixtures with the basic profile `zendesk.basic` only;
  the documented `zendesk.oauth` block requests `scope=read`, which does not cover a write.
- OAuth consent from a definition file was tested against a token-profile fixture only, not a
  live consent flow; consent that reads a definition's own authorize and token parameters
  (ADR D6) is not implemented.
- A definition cannot name its own CA file: its instance trusts the platform's roots, and every
  `base_url` variable needs a default.
- No command removes a cached definition or its owner-only instance entry: revoke its connection,
  then remove `definitions/` under the state directory.
- After a provider executable change the approval policy must be republished: approvals bind the
  executable selection, which the credential-side binding leaves unchanged.
- Installing a definition from an index or tag (ADR D5) and executors in other languages (D7)
  are not in this release.
- Five fluxplane parity units stay open, 64 gap-unit calls (62 of the
  6,356 baseline calls and 2 mapped calls); coverage is 6,294 of 6,356 baseline calls (99.0 %) and
  99 of 109 used operations (90.8 %)
  (docs/fluxplane-plugin-parity.md, "Gap units"): Homer SIP capture reads (33), the Slack file
  upload (24; the catalog engine sends no binary request body), Kubernetes port-forward (4),
  Alertmanager alerts (2) and the Kubernetes Secret read (1, waiting for a disclosure decision).
- Jira rich text, the description of `issue.create` and `issue.edit` and a comment's content, is
  Atlassian Document Format the caller writes and the provider sends as given; plain text and
  Markdown are not converted.
- `issue.link.add` is not verified after the write: Jira answers `201` with no body, also for a
  link that already exists. The Jira writes and the Slack reads and delete are verified against
  fixtures only.
- The catalog engine does not refuse a required body key sent as JSON `null` or a required
  parameter sent as `""`: the request is sent (stories `required-body-key-refuses-null` and
  `required-parameter-refuses-empty`).

## 0.53.1 — 2026-10-17

### Changed

- A Runpod `pod.create` refused for lack of capacity is now `refused` with code `capacity`, not
  `invalid_input`: a 4xx whose `message` or `detail` contains one of the stock-out texts Runpod's own
  clients recognise (case-insensitive; a 5xx stays `unknown`), declared through the new catalog
  selection member `refusal_texts` (modelled as `connectors_catalog.selection.WriteRefusalTexts`).

### Limitations

- The stock-out texts are taken from Runpod's own clients and verified against a local fixture
  only; no real stock-out answer has been recorded yet.

## 0.53.0 — 2026-10-17

### Added

- OpenRouter management through the catalog provider (`openrouter`, profile
  `openrouter.api-key`, pinned OpenRouter OpenAPI document): the reads `key.get`,
  `workspaces.list` and `keys.list`, and the required-approval write `key.create`
  (docs/catalog-openrouter.md).
- A write that creates a credential holds it in custody. `key.create` sends the create once;
  the key OpenRouter returns once goes straight into the protected store as a new connection
  of the alias and profile `[adapters.<alias>.permissions.custody]` names for the operation,
  and the caller receives only that connection's reference and the key's hash, never the key.
  A create with no custody target, or a declaration and target that disagree, is refused
  before anything is sent; a timeout or crash after dispatch is an unknown outcome that is
  never re-sent (docs/local-mutation-ledger.md, "Created credentials").
- Runpod: the read `billing.pods` (`PodBilling`, `GET /v1/billing/pods`) beside `pods.list`.
- GitLab catalog reads `file.raw` and `project.languages`: a repository file's exact UTF-8 text at a ref (a file that is not UTF-8 is refused `upstream_protocol`, one over the 4 MiB provider response bound `capacity`, on its raw bytes) and a project's languages with their percentages; verified against fixtures only.

### Fixed

- An owner no longer outlives its state directory. A Unix owner exits, as a shutdown request
  stops it, once its socket is no longer in its state directory or the state directory's path no
  longer names the directory it opened (removed or replaced); it checks at least every 250 ms and
  lets connected clients finish for at most 5 seconds. Such an owner was unreachable and, with its
  directory deleted, never became idle, so it ran until killed. A Windows owner holds its state
  directory open, so that directory cannot be removed beneath it; it has no such check. Idle
  retirement after 10 minutes is unchanged.
- Journey tests stop the owners they start (#175). A CLI built with debug assertions passes
  `CONNECTORS_TEST_OWNER_PARENT` to the owner it starts on Unix, and that owner exits once the named
  process has ended; a release build reads no such variable. The catalog journey harness names its
  own test process, so its owners end with it however it ends, and on drop, pass or panic, it stops
  every owner of its state directory: an owner that has not exited within 5 seconds of the
  harness's shutdown request is killed through its pidfd (Linux) and waited for.

### Limitations

- A custody store that answers `outcome_unknown` while holding a created key is reported as
  custody `failed`, though the connection may have been published; check `connections list` on
  the custody alias before creating again.
- The HTTP client's buffers that held OpenRouter's answer are not wiped after the key moves into
  custody.
- An owner crash between OpenRouter's applied answer and the settle recovers the attempt as
  `unknown`, with the key's hash recorded nowhere; nothing is re-sent, and the created key is
  visible (by hash and label) in `keys.list`.
- The ignored CLI journeys, custody included, run in no CI job.

## 0.52.1 — 2026-10-16

### Fixed

- `connections revalidate` no longer fails `unavailable` at `dispatch` when the provider closed
  the adapter's idle keep-alive connection (beyond10x/connectors#174). The adapter child kept the
  connection a connect or an earlier probe left in its pool; once the provider's keep-alive
  timeout had closed it, the next identity probe went out on it and failed, the owner recorded
  the revalidation as failed, and only a second command, on a new connection, succeeded. The
  owner now sends a revalidation's validation again when it fails transiently (the adapter's
  `unavailable`, a provider timeout, rate limit, internal error or capacity answer; the catalog
  provider's probe also on a 429 or 5xx): at most three attempts, 200 ms and then 1 s apart, only
  while the adapter runs, the owner is not stopping and the next attempt can end before the
  revalidation's 30 s deadline. A credential (401), permission (403), scope, identity or protocol
  refusal is never sent again. A revalidation that still fails keeps its code, stage and next
  action and now names `cause` (`connectors.cli.FailureCause`: `provider_unavailable`,
  `provider_timeout`, `provider_rate_limited`, `provider_internal`, `provider_capacity`,
  `adapter_exited`, `owner_stopping`) and `attempts` in its error data; no other command or
  failure carries them (contracts/cli/v1alpha1/semantics.md §6, "Revalidation retries"). A
  provider that is down for longer than the deadline still fails the revalidation, now after
  three probes instead of one. A provider's Retry-After is not read; a rate-limited probe is
  re-sent after 200 ms and 1 s.

## 0.52.0 — 2026-10-15

### Added

- Confluence Cloud REST v1 reads as their own provider configuration, `confluence-v1`, chosen by
  `provider` in the native configuration beside the REST v2 provider `confluence`. Its selection
  set (`adapters/catalog/providers/confluence-v1/operations.json`, profile `atlassian.basic`)
  selects seven reads and no write: `spaces.list`, `space.get`, `space.pages`, `pages.changed`
  (CQL with `lastmodified`), `page.get`, `page.comments` and `content.search` (CQL search). The
  source is a contract this repository writes itself from Atlassian's public REST v1 reference
  pages (`adapters/atlassian/contracts/confluence-rest-v1/confluence-rest-v1.yaml`); no Atlassian
  v1 document is vendored, because Atlassian's declares no licence. Its access read is the v1
  space list, so a token with classic scopes only, whose v2 reads answer `401` "scope does not
  match", connects and reads through it. Verified against a local fixture only; no live site has
  been read through REST v1. A local install moves with the steps in
  [docs/catalog-confluence.md, "Moving a local install onto REST v1"](docs/catalog-confluence.md#moving-a-local-install-onto-rest-v1).
- Slack history and threads on a user token. The user-token selection set
  (`adapters/catalog/providers/slack/user-operations.json`, profile `slack.user`) selects
  `conversations.list`, `conversations.history`, `conversations.replies` and `users.list` beside
  `search.messages`, and still no write. A bot token reads only the channels the bot is a member
  of (Slack answers `not_in_channel` elsewhere); a connection on a user token reads every
  conversation that user can read, under the user scopes `channels:read`, `groups:read`,
  `channels:history`, `groups:history`, `im:history`, `mpim:history` and `users:read`. A user
  is looked up by reading `users.list`; `users.info` and `users.lookupByEmail` are not selected.
  An existing `slack.user` connection serves the new reads once the adapter reloads the file; its
  configuration revision changes. The parity page scores the history, thread, channel-list and
  user-list rows by the user profile. Verified against a local fixture only.
- Kubernetes reads of statefulsets (`apps/v1`), nodes (`nodes.list`, the full Node objects of
  `GET /api/v1/nodes`) and configured custom resources (`custom_resources.list`, one namespaced
  collection by group, version and plural). `nodes.list` is offered only when the native
  configuration sets `node_reads`, and refused as `forbidden` with no request otherwise; a custom
  resource collection or namespace outside `custom_resources` is `forbidden` before any request,
  and an unserved collection is `not_found`. An existing binding that sets neither keeps its
  configuration revision. Setup and permissions: [the Kubernetes guide](docs/local-kubernetes-cli.md),
  "Read statefulsets, nodes and custom resources".
- Kubernetes connections through an `exec` credential plugin, such as `aws eks get-token`, on
  Linux. The native configuration pins the plugin (`exec_plugin.path`, `exec_plugin.sha256`); the
  adapter verifies the file from an opened descriptor (regular, not group or other writable, no
  set-ID bit, no `security.capability` attribute, owned by root or the adapter's user), runs that
  descriptor from an empty environment in its own process group with no inherited descriptor, and
  passes only the allow-listed variables; an exact list of loader, interpreter, shell start-up and
  library module names is refused. The token is held zeroized until its `expirationTimestamp`; the
  deadline or more than 64 KiB of output ends the run and kills the plugin and its process group.
  The kubeconfig command must name the pinned path byte for byte or its bare file name. Off Linux
  no plugin runs. Setup: [the Kubernetes guide](docs/local-kubernetes-cli.md),
  "Authenticate through an exec credential plugin". Verified against local plugins and a recorded
  API session; no live EKS cluster was read.
- `connectors-build live-read-loop` runs a declared set of reads through the command line for a
  bounded time with no revalidation, and writes a report of every call's outcome and latency
  without inputs or results ([the development guide](docs/development.md)).

### Changed

- The approval clock answers from a quorum of Roughtime sources instead of one trusted source.
  `[approval_clock]` takes `format = "roughtime-quorum/1"`, a `quorum` (2 to 8) and two to
  eight `[[approval_clock.sources]]`, each with a numeric `address`, its `public_key` and the
  one wire `version` it speaks (only `roughtime-0x8000000c`; no negotiation; any other
  version, `roughtime-1` included, is refused as unknown, since no source answered RFC
  10049's version and no reply at it could be recorded). No
  two sources share an address or a key (an IPv4-mapped IPv6 address is its IPv4 address).
  All sources are asked in parallel under one shared
  two-second deadline, with no retries; the answer is the hull of the instants at least
  `quorum` verified sources' intervals contain, so one lying source among honest ones cannot
  move it off true time and one unreachable source does not stop it while a quorum remains.
  A verified source counts at any radius; only the combined answer is capped. A source whose
  interval is disjoint from the answer, or whose signed values give no interval, is an
  `outlier` and never refuses the clock. The UTC-midnight refusal starts from the answer as
  acquired, back-dated to the earliest exchange start, never from one source's interval: an
  outlier or a wide source on another UTC day refuses nothing, and a reading refuses once it
  reaches past the first UTC midnight after the samples were taken. The width cap
  moves from 4,000 ms to 8,000 ms for the clock answer, the approval proof and the
  mutation ledger alike (the delegation contract's "at most eight seconds"). The observation
  adds `sources`, one line per source (`agreed`, `outlier`, `unreachable` or `unverified`,
  with the signed `radius_ms` when the reply verified). A refusal's
  `clock_refusal` is now the combined `below_quorum`, `split` or `too_imprecise` (the answer
  over 8,000 ms; never a single source), and
  `clock_sources` replaces `clock_radius_ms` with every source's line.
  **Limitation:** of the four public sources in `docs/local-clock.md`, only int08h (signed
  radius 5 s) and time.txryan.com (3 s) answered on 2026-10-14; Cloudflare and roughtime.se
  were unreachable at `roughtime-0x8000000c`. That configuration is a quorum of two of two:
  it answers, but tolerates no outage and no lying source until a third source answers.
  **Migration:** the single-source `roughtime-clock/1` table is retired. It still parses, so a
  configuration that carries it loads and every command that does not use the clock keeps
  working, but `clock-check`, approval issuance and approved writes refuse it as
  `invalid_configuration` with `configuration_rule` `approval_clock_format_retired`. Rewrite
  it as `roughtime-quorum/1` with at least two sources (`docs/local-clock.md`); the new table
  has a new configuration digest. The live check is now `independent_live_quorum`.
  This replaces the 0.51.0 `clock_refusal` causes `unreachable` and `unverified`, which are now
  per-source results on `clock_sources` lines.
- A Slack read answered `200` with `{"ok": false, "error": "<name>"}` is a refusal, no longer a
  successful invocation with Slack's body. Every JSON read of both Slack selection sets declares
  the new selection member `envelope`: `missing_scope`, `not_in_channel`, `no_permission` and
  `user_is_bot` are `forbidden`; `not_authed`, `invalid_auth`, `account_inactive` and
  `token_revoked` are `unauthorized`; an unknown channel, thread, file or user is `not_found`;
  `ratelimited` is `rate_limited` with the delay its `Retry-After` names, sent once more when that
  fits the deadline, as a `429` is; a cursor or argument Slack refuses is `invalid_input`; any other
  name is `internal`. Slack's `error` is the provider's reason, and an answer without a boolean
  `ok` is `upstream_protocol`. The member is generic: any read answering JSON may declare
  `envelope` for a provider that signals failure in the body of a `2xx` answer
  ([the catalog provider guide](docs/local-catalog-provider.md#configure-the-provider)).
  Migration: a caller that read `body.ok` of a Slack read now receives a refusal with exit status
  non-zero instead. Existing Slack connections take the change once the adapter reloads the
  files; their configuration revision changes. Verified against a local fixture only.

### Limitations

- Confluence REST v1 is chosen per adapter in the operator's configuration (`confluence-v1`
  beside `confluence`); the host does not yet probe a token and bind v1 or v2 by itself. The v1
  source document is authored from Atlassian's reference pages and was checked against a local
  fixture only; no live Confluence site was read through it.
- The Kubernetes exec credential plugin runs on Linux only, and was checked against local
  plugins and a recorded API session; no live EKS cluster was read. A process the plugin starts
  that leaves its process group is not followed and keeps running.
- The approval clock quorum is configured with the two public sources that answered on
  2026-10-14, a quorum of two of two: it tolerates no outage and no lying source until a third
  source answers. Slack writes stay behind it.
- A connection still needs a manual `connections revalidate` after its lease lapses; the
  10-minute unattended read loop `live-read-loop` measures waits on that change.

## 0.51.0 — 2026-10-15

### Added

- Release archives carry the catalog provider: each `connectors-<version>-<target>.tar.gz` holds
  `connectors` and `connectors-catalog-provider`, both built, checked against the tag's version,
  signed and notarized on macOS where the signing secrets are set, and covered by `SHA256SUMS`
  through their archive. Archives of 0.50.0 and earlier hold `connectors` alone; the other
  adapters are still built from the checkout. `connectors-catalog-provider --version` prints the
  package version.
- The repository gate runs `connectors-build release-binaries`, which refuses a guide that runs an
  installed binary the release workflow's `BINARIES` list leaves out.

- SQL read profiles (`profile.read`), on PostgreSQL and MySQL. A connection's native file may
  declare up to 32 `read_profiles`: an operator-written read statement, the names of its
  parameters, its output columns with a type (`text`, `integer`, `timestamp` or
  `phone_number`) and optional masking, the column that carries the call identifier and the
  column pages follow. The repository holds only that shape and its validation, which the
  adapter's ESS model (`connectors_sql.profiles`) fixes; the statement, columns and masking stay
  in the operator's file. A caller names the profile and passes values for its declared
  parameters only, bound and never interpolated; anything else is `invalid_input` before a
  session opens. Each item carries the declared columns under their declared names; `phone_number`
  columns are masked unless the profile unmasks them (the last four characters kept), and the
  answer names its call identifier column so a workflow joins without a model. Pages follow a
  keyset cursor over the ordering column, ordered and continued by one expression of it, and
  never take a short page for the end, so a server that returns fewer rows than any `LIMIT`
  asks for still yields every row. The ordering column must be unique: a page whose row past
  the limit shares the last returned value is refused as `unsupported` rather than skipping a
  row, and an ordering column the engine cannot follow consistently with the cursor (on MySQL
  a binary string, written as base64; on either engine an `integer` or `timestamp` ordering
  over a column of another type) is refused by name before a row is read. A cursor is not
  signed; it is checked for its shape, its type and its context (the profile's definition,
  the connection and the parameter values), and any other is `stale_cursor` before a session
  opens. Every issued cursor fits the published 16,384 characters. `operations describe`
  publishes each profile's exact input and output. The operation is a declared read,
  advertised only when the file declares a profile; a file without profiles keeps its
  configuration revision. Checked against scripted wire fixtures of both engines and a
  synthetic call table, not a live database.
- Loki line and trace profiles. An operator configures named profiles in the Loki connection's
  configuration file (`line_profiles`, `trace_profiles`); the caller names one and passes no
  LogQL. `logs.profile_lines` answers one typed record per line a line profile selects: its
  declared fields read with logfmt or a declared pattern, typed (`string`, `integer`,
  `phone_number`, or a Unix timestamp in seconds, milliseconds or nanoseconds, answered as
  nanoseconds), masked per field (phone numbers to their last four characters unless declared
  otherwise) and its call identifier, optionally narrowed to exact values of fields the profile
  declares filterable. `logs.call_trace` answers the lines of one call, by its identifier, from
  every source a trace profile selects, oldest first, each naming its source and none of another
  call's. The adapter composes each query from the profile's structured selector and renders the
  caller's value only as an escaped LogQL string literal; a matched value and a line-carried call
  identifier are exact label filters after the format's parser stage (`| logfmt` or
  `| pattern`), never substring filters, and no count or `complete` in either answer reflects a
  line that does not hold the caller's exact value. A matched key must be a label name not
  beginning with `__` and not a selector label (nor, for a trace profile, its source label).
  Every profile must carry every configured scope equality. Both are reads with published output schemas, window-bounded to a
  day and limit-bounded to 1,000 lines, unpaged. A configuration without profiles keeps its
  configuration revision; adding or changing a profile changes it. The Loki contract gains §12.
  Limits: the configuration still admits only the empty scope; a profile's output schema in
  `operations describe` is the generic record shape, not the profile's own fields.
- Slack message edit and delete through the catalog provider (`docs/catalog-slack.md`,
  *Messages*): the bot selection set gains two writes under approval, `chat.update` (`channel`,
  `ts` and `text`, all required and non-empty; scope `chat:write`; answers `channel`, `ts`, `text`
  and `message`) and `chat.delete` (`channel` and `ts`, required and non-empty; scope
  `chat:write`; answers `channel` and `ts`), each on a message the caller names, in a channel or a
  direct message. Like send, each reads the token's `auth.test` first and is refused, with nothing
  sent, unless it answers `ok` as the JSON boolean `true`, and Slack's answer must carry the same
  to be applied. A bot token edits and deletes only its own messages: Slack's
  `cant_update_message` and `cant_delete_message` (and `edit_window_closed`,
  `compliance_exports_prevent_deletion`) are refused as `forbidden`, `message_not_found` and
  `channel_not_found` as `not_found`, and an edit's `msg_too_long` and `no_text` as
  `invalid_input`, each as the provider's own answer with the `error` value as its reason, never
  sent again. Every other `ok` false answer stays `outcome_unknown`. `blocks`, `attachments`,
  `as_user`, `parse` and `link_names` are not admitted; the pinned document says an omitted
  `parse` or `link_names` is reset to its default, so every edit resets both. The cited amendment
  `adapters/slack/upstream/slack-web.amendments.json` records both with a JSON request body. The
  Slack ESS model gains the edit and delete inputs and answers and the named refusals
  (`MessageEdit`, `MessageEdited`, `MessageDelete`, `MessageDeleted`, `MessageRefusal`).
  Verified against a local fixture only, not a live Slack.
- A catalog guard can name the answers a provider gives with a success status when it did not
  apply the write, `postflight.refusals` (`docs/local-catalog-provider.md`, `guard`;
  `connectors_catalog.guard.Refusal`): a 2xx answer that fails the postflight checks and carries
  at a refusal's `pointer` a string equal to one of its `values` is refused with its `code`
  (`invalid_input`, `forbidden` or `not_found`), as the provider's own answer, with the matched
  value as its reason. Only on the write's own answer and beside at least one check; any other
  answer is classified as before.
- Grafana Cloud IRM reads in the native `grafana` adapter, read only:
  `irm.alert_groups.list` and `irm.incidents.list` over a since window (`since`, `until`, both
  `YYYY-MM-DDTHH:MM:SSZ`, UTC) with a page cursor of the same window, and
  `irm.alert_group.get` and `irm.incident.get` to re-read one record's state by id. Each
  incident answer carries `links`, the alert groups the incident references through its
  `com.grafana.oncall` references; that such a reference names the alert group's id is
  inferred and not yet confirmed against a real stack. They need the new optional
  `irm_api_url` in the native configuration and a connection under the new profile
  `grafana.irm_service_account`, whose probe is one alert-group read over a fixed one-second
  window. A configuration without `irm_api_url` keeps its configuration revision, and the IRM
  reads are unavailable on it; existing `grafana.service_account` connections are unchanged.
- `ScopedHttp::with_fixed_header`: trusted composition may fix one nonsecret header on a
  native port, refused for credential, routing, framing, content, upgrade and cookie names
  (the implemented slice of the auth capability's receiver-owned headers). A read may name a
  collection path ending in `/` with one final empty segment.
- The catalog provider reads Opsgenie: `alerts.list` and `incidents.list` over a creation window
  the caller advances (`query` `createdAt >= <epoch ms>`, `sort` held to `createdAt` and `order`
  to `asc`, `offset` bounded to 19,899 under Opsgenie's 20K cap, `limit` 1..100), `alert.get`,
  `incident.get`, and `incident.alert_ids`, the alert ids linked to an incident. All five are
  reads with no approval. The caller holds the cursor: the last `createdAt` it read, sent back as
  the next window's lower bound; delivery is at least once. The source is the Apache-2.0
  `opsgenie/opsgenie-oas` Swagger document at `71c55343` (SHA-256 `60901e17`), vendored with its
  `LICENSE`. Verified against a local fixture only; Opsgenie ends service on 2027-04-05
  (`docs/catalog-opsgenie.md`).
- A token profile's optional `auth.prefix` sends the token as `<prefix> <token>`, such as
  `Authorization: GenieKey <key>`. It is 1 to 32 visible ASCII bytes, belongs to the `token`
  scheme only and is refused beside `bearer: true`. A configuration without it keeps its
  revision. Modelled in `connectors_catalog.identity.Profile`.
- A fourth cited amendment kind, `add_operation`, adds a GET the vendor's reference documents and
  its pinned document leaves out: a new `operationId`, a path no GET of the source has, path
  parameters exactly its placeholders and otherwise query parameters only. Modelled in
  `connectors_catalog.amendment.AddedOperation`.
- The Swagger 2.0 projection moves to `swagger2-openapi/2`. It reads the document's shared
  `parameters` and `responses` through `$ref` and inlines them, projects response headers, `csv`
  and `multi` array query parameters, operation `x-*` extensions, `discriminator`, `nullable` and
  a property's described `$ref`, and lists a shared entry no operation references. An operation
  with no exact projection for its own reason (a request body no `consumes` gives a media type, a
  `formData` file, a `schema` on a non-body parameter) is no longer a refusal of the document: it
  is left out, listed in the projection record's new `unprojected_operations` with its pointer and
  reason, and counted unsupported in the bundle. `operationId` must be unique among the projected
  operations. Every document version 1 accepted projects to the same bytes; Slack's projection
  record names the new version and its bundle was rebuilt.
- Read-only mounted-secret custody for headless and container hosts. A `connectors-local/4`
  owner configuration can select it with a `[custody]` table (`binding = "mounted_secret"`,
  `directory = "<absolute path>"`; Linux only): credentials are read from a read-only mounted
  directory, such as a Kubernetes Secret volume in its projected `..data` layout or a read-only
  bind mount, as items `<adapter alias>/<profile>`. It is never a fallback: without `[custody]`
  custody is the platform binding exactly as before, and an unusable platform store still answers
  `custody_unavailable`. Every item is opened without following symbolic links (only `..data` to
  one `..`-prefixed sibling is resolved) and admitted only as a regular, singly linked file of at
  most 64 KiB, with no write or other bits, owned by the effective user or root, on a read-only
  mount; group read is admitted only on a root-owned item whose group the process holds, which
  is how Kubernetes presents a Secret to a non-root pod with `fsGroup`. `setup check` reports
  `custody_backend = "mounted_secret"` and a `mounted_custody` prerequisite.
- Under that binding `connections connect` and `repair` take no protected source: the owner reads
  the item itself and the provider validates those bytes. Each version pins its bytes with an
  HMAC-SHA-256 under a key kept owner-only in the state directory; once the platform replaces an
  item, a read is refused with `custody_unavailable` and `next_action = revalidate_connection`,
  the new bytes are never sent, and `connections revalidate` publishes them as a new version.
- A new failure code, `custody_read_only` (exit 1, `stage = custody`,
  `next_action = check_configuration`): a write the read-only binding cannot make, a second
  connection of the same profile, an OAuth-acquired (refresh-rotating) profile or an
  approval-signing key, refused before any provider exchange.
- `invalid_configuration` at stage `configuration` names the rule that refused in
  `configuration_rule`: `config_path_unresolved`, `config_missing`, `config_not_private` or
  `owner_uid_mismatch`, never a path.
- `docs/local-mounted-secret-custody.md` describes the binding and its threat model beside the
  Secret Service's; `docs/local-container.md` the container setup, with a CronJob example.

- `setup owner-stop` stops the owner an older binary started, the step the `stop_owner` next
  action of `owner_build_mismatch` and `lifecycle_conflict` asks for. It sends the owner's own
  shutdown request over the state directory's socket, after a greeting that names the store's
  authority and the incarnation that answered, and waits up to 30 seconds for the owner to
  exit: `disposition` `stopped` with that `host_incarnation`. A state directory where no owner
  runs answers `no_owner`, exit 0, and nothing is started or created. A held lifetime lock with
  no owner answering is `unavailable`, an owner still running at the bound is `timeout`, and a
  state directory, socket or lock file of another user is `forbidden`, each at stage `stop`; no
  process is ever signalled. The CLI guide's new "After an upgrade" section shows it.

### Changed

- `approvals clock-check` names why the configured clock source gave no observation. The
  refusal stays `unavailable` at stage `observation`, and its `Failure` adds `clock_refusal`:
  `unreachable` (no reply within the two-second deadline, or a send or receive error;
  `next_action` `retry_explicitly`), `unverified` (the reply did not parse or did not verify
  against the configured key and protocol version; `check_configuration`) or `too_imprecise`
  (a verified reply whose signed radius, with the network delay and timer-rate error, is wider
  than the 4,000 ms the clock contract admits; the new next action `choose_clock_source`, with
  the signed radius in `clock_radius_ms`). Before, all three answered `check_configuration`
  with no cause. A local timer or UTC-midnight refusal is unchanged and names no cause. The
  width, the deadline, the protocol version and the trusted-source model do not change, and
  the approval paths that acquire the clock (`approvals issue`, a business write and its
  recovery) still answer `unavailable` without a cause. `docs/local-clock.md` lists the three
  refusals and what to do about each.
- SQL: a statement that prepares with columns but cannot run as a derived table is refused as
  `unsupported` on both engines, as a statement that returns no columns already was. On
  PostgreSQL that is `INSERT`, `UPDATE` or `DELETE` with `RETURNING`, `EXPLAIN` and `SHOW`,
  which `query.read` answered `invalid_input` before; on MySQL, `SHOW` and `EXPLAIN`. A caller
  that matched `invalid_input` for those statements now receives `unsupported`; a syntax error
  in the statement itself stays `invalid_input`. The live PostgreSQL case that pins this was
  updated, not re-run.

- `connections connect` and `repair` no longer require a protected source flag in the parser.
  Under a platform binding a connect without one is refused with `protected_entry_unavailable`
  and `next_action = select_protected_source`; under the mounted binding a source flag is
  `invalid_input`.
- The custody backend trait splits into a read capability (`ReadBackend`) and a write capability
  (`Backend: ReadBackend`); the mounted binding implements only the first.

### Fixed

- A configuration change that moves an adapter's bootstrap revision no longer strands its
  connections. The evidence lifetime is no longer part of a connection's identity: after
  raising `auth.evidence_lifetime_ms` (which every shipped adapter digests into the profile
  revision), revalidate still answers `lifecycle_conflict` / `create_connection`, and
  `connections connect` under the same instance id now answers `ready`, where it answered
  `lifecycle_conflict` / `retry_status` and repair `identity_mismatch`; the old connection stays
  revocable. A saved connection is not moved to the new lifetime in place: it stays bound to the
  profile record it was saved under. A change to the identity itself (the provider
  authority or any other field of the profile) is refused by revalidate, repair, reads and
  connect alike with `lifecycle_conflict` and `next_action: check_configuration`, since only a
  new instance id helps; connect answered `retry_status` there before. A repair of a connection
  saved under another binding answers what a read does instead of `identity_mismatch`. A
  revalidate, connect, repair or read that finds the adapter process of an earlier adapter entry
  still running stops it and starts the configured one, where every command answered
  `retry_status` until `adapters stop`; credential validation and writes keep refusing.
  Compatibility: a caller that matched `retry_status` from connect, or `create_connection` from
  revalidate, after a changed provider authority or profile now receives `check_configuration`.
- SQL on PostgreSQL: a `query.read` statement ending in a `--` comment ran into the derived
  table's closing parenthesis and was refused; the derived table now closes on its own line,
  as it already did on MySQL.

### Limitations

- A retired version of the mounted binding stays retired: its own terminal state (`Released`,
  nothing deleted) needs a metadata store migration and is not recorded yet. No version of any
  binding is reclaimed today.
- The `fsGroup` group-read delivery is exercised against root-owned files in an unprivileged
  test jail; a run against a real Secret volume in a cluster is not part of the gate.
- The Slack writes (send, open, edit, delete) run under approval, and an approval needs the
  approval clock to answer. That clock is still the single Roughtime source with its 4,000 ms
  width; where the source answers `too_imprecise` or `unreachable`, every write is refused
  `unavailable`, with nothing sent. A multi-source clock with a quorum replaces it in a later
  release. The local runs behind the move steps in `docs/catalog-slack.md` did not issue an
  approval, invoke a write or call a real Slack.

## 0.50.0 — 2026-10-14

### Added

- The metadata store records its newest writer: the release version of the newest binary that
  wrote it and a digest of the record model that binary persists (`connectors.cli.StoreWriter`).
  A binary older than the marker whose record model differs refuses the store before it reads a
  record, in every command and `setup check` included, with `metadata_schema_newer` (exit 1,
  `next_action = upgrade`) naming `store_version` and `binary_version`; it no longer answers
  `metadata_unavailable` with `retry_status`, which retrying never changed. A write the Entity
  Runtime refuses because a record carries a field the binary's model does not declare is
  `metadata_schema_newer` with `store_version = "unrecorded"`, as is a store migrated to a level the
  binary does not know or whose marker names a version it cannot order. Release versions order by
  SemVer precedence, pre-releases included, and the model digest covers the persisted record
  shapes only, not generated invariant names or messages. A newer release whose record model is
  unchanged is admitted, and a store written before the marker gets one on its next write. The
  CLI guide states the rule for sharing a state directory: binaries of different versions share
  one only while the oldest is at least the newest that wrote it; a pinned consumer keeps its own
  with `--state-dir`. Releases up to 0.49.0 cannot read the marker and keep answering such a store
  with `metadata_unavailable`.

### Fixed

- OAuth consent: a request that reaches the loopback listener after the redirect decided the
  flow, but before the flow returns, is answered `400` instead of being closed unanswered. The
  listener's drain now polls once more after it is told to stop.

## 0.49.0 — 2026-10-13

### Added

- The CLI and its local host build and run on Windows, with credentials in the Windows Credential
  Manager. The owner listens on a named pipe whose access control list grants the current user
  alone, under a name salted per state directory; the CLI and the owner compare the peer's user,
  integrity level and token restriction before anything is sent. Handles reach the other process
  through `DuplicateHandle` in place of `SCM_RIGHTS`. An admitted executable runs from an
  owner-only copy held without write sharing, its digest and PE header checked through that
  handle. Every child is created inside a job object with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`.
  Owner-only files are checked by their owner SID and access control list on the opened handle,
  the no-replace rename is `MoveFileExW` without `MOVEFILE_REPLACE_EXISTING` on NTFS, and the
  trusted clock reads `QueryUnbiasedInterruptTimePrecise` and `QueryInterruptTimePrecise`.
  Windows holds four of the seven platform guarantees and three in a named weaker form
  ([Windows platform guarantees](contracts/cli/v1alpha1/semantics.md#windows-platform-guarantees);
  `connectors.cli.PlatformGuaranteeStatement`).
- A consumer on Windows receives its credential as one inherited read-only handle whose value is
  in `CONNECTORS_CREDENTIAL_HANDLE` (`connectors.cli.ConsumerCredentialDelivery`;
  [consumer launch](contracts/cli/v1alpha1/consumer-launch.md#8-windows)), in place of
  descriptor 3.
- The `Windows host` workflow builds the workspace and runs the lint and test suites of
  `connectors-host` and `connectors` on `windows-latest` for every pull request and push to `main`.
- `connectors-build ignored --inventory` also names the tests that run on Unix only.

### Limitations

- No Windows release binary is built; the CLI is built from source on Windows.
- Tests whose fixtures need Unix mode bits, descriptors, file locks or the Secret Service run on
  Unix only; the inventory names them.
- On Windows every process a consumer starts without `CREATE_BREAKAWAY_FROM_JOB` is in the
  consumer's kill-on-close job and ends when the consumer exits; on Linux `PR_SET_PDEATHSIG`
  covers the consumer alone and such a process outlives it. An owner a consumer starts breaks
  away and keeps running.
- On Windows an admitted executable runs from a copy in the state directory, so DLLs installed
  beside the original executable are not found: adapters and consumers are self-contained.
- On Windows an inheritable handle exists for the duration of one consumer or owner creation, so a
  concurrent creation with handle inheritance elsewhere in the same process could inherit it; the
  host and the CLI make no such creation.
- On Windows `-wal` and `-shm` files that a crashed elevated session left in the state directory,
  owned by the Administrators group, are refused by a later session that is not elevated until
  they are removed.
- A CLI and an owner of the same user at different integrity levels (an elevated terminal beside
  a normal one) refuse each other with `lifecycle_conflict` until the running owner retires.

## 0.48.0 — 2026-10-13

### Added

- The CLI and its local host build and run on macOS (checked on Apple silicon), with credentials
  in the login keychain. Peer credentials come from `LOCAL_PEERCRED`, an admitted executable runs
  from a private copy whose digest and Mach-O header are checked before exec, children are
  watched through kqueue, the no-replace rename is `renamex_np` on APFS, and the trusted clock
  reads `CLOCK_MONOTONIC_RAW` and `CLOCK_UPTIME_RAW` in place of the boot-time clock. The CLI semantics name seven platform guarantees
  ([macOS platform guarantees](contracts/cli/v1alpha1/semantics.md#macos-platform-guarantees);
  `connectors.cli.PlatformGuarantee`, `PlatformGuaranteeStatement`): Linux holds all seven, macOS
  holds one and six in a named weaker form.
- The `macOS host` workflow runs the lint and test suites of `connectors-host` and `connectors` on
  `macos-latest` for every pull request and push to `main`.
- Release pages carry pre-built `connectors` binaries: on a `v<version>` tag push,
  `release-binaries.yml` checks the tag's provenance, builds `connectors-<version>-<target>.tar.gz`
  for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin` and
  `aarch64-apple-darwin` on native runners, checks that each binary's `--version` names the
  version, and uploads the archives with a `SHA256SUMS` file once the release page exists. macOS
  binaries are signed and notarized when the repository holds the signing secrets; without them
  the run summary says so. The README's *Install a release binary* gives the install and checksum
  commands. No Windows binary is built.

### Limitations

- On macOS a consumer whose launching CLI dies first keeps running: there is no parent-death
  signal, and only an adapter, through its descriptor-3 channel, notices.
- On macOS a process of the same user can rewrite an executable's private copy between its
  digest check and exec.
- The release binary is not signed yet, so an upgraded binary on macOS still cannot read keychain
  items an earlier build wrote (0.46.0, *Limitations*) and has to store its credentials again.
- The macOS release archives hold an unsigned binary until the signing secrets exist: one
  downloaded through a browser is quarantined by Gatekeeper until
  `xattr -d com.apple.quarantine connectors` removes the attribute. Releases cut before
  `release-binaries.yml` carry source archives only.
- Tests that need the Secret Service fixture, or a socket path past the 104-byte macOS
  `sun_path`, run on Linux only. Windows does not run the CLI yet.

## 0.47.0 — 2026-10-13

### Added

- Slack message send through the catalog provider (`docs/catalog-slack.md`, *Messages*): the bot
  selection set gains two writes under approval, `chat.postMessage` (`channel` and `text`,
  optionally `thread_ts`, `mrkdwn` and `unfurl_links`; scope `chat:write`; answers `channel`, `ts`
  and `message`) and `conversations.open` (`users`, one user id or a comma-separated list, and
  optionally `return_im`; scope `im:write`, `mpim:write` for a group; answers `channel.id`). A
  direct message is two invocations, open then post. Each write reads the token's `auth.test`
  first and is refused, with nothing sent, unless it answers `ok` as the JSON boolean `true`;
  Slack's answer must carry the same to be applied, so Slack's own refusal, `200` with `ok`
  false, and a look-alike such as the string `"true"` are `outcome_unknown`, and Slack's `error`
  string is not returned. The cited amendment
  `adapters/slack/upstream/slack-web.amendments.json` records both with a JSON request body; the
  Slack bundle's source record names it. The Slack ESS model gains the send and open inputs and
  answers. Verified against a local fixture only; `chat.update` and `chat.delete` are not
  selected.
- A catalog guard check can expect a JSON boolean, `{"boolean": true}` or `false`
  (`docs/local-catalog-provider.md`, `guard`; `connectors_catalog.guard.Expectation`): it holds
  only for that JSON boolean, and a string, a number or `null` in its place differs. `input` and
  `literal` still compare as text.
- A catalog selection can hold string body keys non-empty, `body_nonempty`
  (`docs/local-catalog-provider.md`; `connectors_catalog.selection.ClosedBody`): a body carrying
  one as `""` is refused as `invalid_input` before any request, and the declared input schema
  gives it `minLength: 1`. Slack's `chat.postMessage` holds `channel`, `text` and `thread_ts`
  non-empty, and `conversations.open` holds `users`, which Slack would otherwise answer with `ok`
  false and leave as `outcome_unknown`.

### Changed

- A catalog guard check written `{"literal": "true"}` or `{"literal": "false"}` is refused when the
  selection loads, on every check, since as text it holds for the string `"true"` too; write
  `{"boolean": true}` or `false`. GitLab's `merge_request.discussion.resolve` (`/resolvable`) and
  `merge_request.auto_merge` (`/merge_when_pipeline_succeeds`) and Jira's `issue.transition.run`
  (`/transitions/0/isAvailable`) compare those members as JSON booleans, as the pinned documents
  type them, so a string `"true"` no longer satisfies them. Migration: a configuration carrying
  its own selection file with either literal no longer loads until it is rewritten.

## 0.46.0 — 2026-10-13

### Added

- Credential custody backends per platform, in the new crate `connectors-custody`
  ([custody semantics §5.1](contracts/auth/custody/v1alpha1/semantics.md#51-platform-bindings-of-the-local-host)):
  one backend trait (write a new scoped version, read an exact version, delete, inspect the
  store), an in-memory reference, and one binding per platform, fixed when the binary is built.
  Linux keeps the qualified Secret Service binding, moved unchanged behind the trait. macOS stores
  generic password items in the login keychain with user interaction disallowed, so a locked
  keychain is `Unavailable` and never prompts. Windows stores generic credentials in the
  Credential Manager with local-machine persistence; since one credential holds at most
  2,560 bytes, every value is written as numbered part entries, then a header entry naming the
  part count and the value's SHA-256, written last, and a read checks every part and the digest.
  Every binding holds values up to 64 KiB, which covers the largest material of every shipped
  auth profile. No binding falls back to another, to a file or to an environment variable.
- macOS keychain items are created with an access whose decrypt ACL admits any application of the
  user.
- `setup check` reports `custody_backend` (`secret_service`, `macos_keychain` or
  `windows_credential_manager`), and `setup init` and `setup check` report `os` from the build
  target.

### Changed

- ESS 0.59.0 (from 0.57.0): the seven ESS crates and the pinned toolchain; Entity Runtime Core
  stays 0.28.0 through `ess-entity-runtime`, and Entity Runtime stays 0.30.3. Install ESS 0.59.0
  (`b10x upgrade`) or select it with `--ess`/`CONNECTORS_ESS`. The generated CLI contract runtime
  is unchanged. Its binding, the local metadata Entity Runtime definitions and the generated
  documentation pages are regenerated and carry the committed model change:
  `connectors.cli.OperatingSystem` gains `macos` and `windows`, and
  `connectors.cli.SetupCheckResult` gains `custody_backend`.

### Limitations

- The CLI and its local host do not yet run on macOS or Windows: owner transport, consumer
  launch, filesystem admission and terminal entry are Linux-only, so the `connectors` binary
  does not build there. Only `connectors-custody` builds and is tested on those platforms, in the
  `Custody platforms` workflow.
- On macOS a second binary, such as an upgraded `connectors`, is refused an item an earlier binary
  wrote: OS status -25293 (`errSecAuthFailed`), observed on the CI runner. The cause is inferred to
  be the item's partition list, which names the creating binary; changing it needs the keychain
  password. Upgrade access is planned with the macOS host port.

## 0.45.0 — 2026-10-10

### Added

- Binary responses in the catalog provider (`docs/local-catalog-provider.md`, *Configure the
  provider*). A selection with `"response": "binary"` and `"binary": {"max_bytes", "hosts"}`
  reads the answer as bytes; the result stays JSON, with `body` holding `media_type`, `length`,
  `sha256` and `content_base64`. `max_bytes` is at most 2 MiB, and a longer body is refused as
  `capacity`, never truncated. A redirect is followed at most three times, only to an origin the
  selection's `binary.hosts` names and the connection admits; any other target is refused as
  `forbidden` with nothing sent there. A `download` selection (`{"path_prefix"}`) reads a URL the
  provider handed out, given as the input `url`. A URL or redirect target whose decoded path
  segment holds `/` or `\` is refused as `forbidden`; a body with a content coding other than
  `identity` is answered as `application/octet-stream`, and a repeated `Content-Type` is refused.
- Slack files (`docs/catalog-slack.md`, *Files*): `files.list` (paged by `page` and `count`),
  `files.info`, and `file.download`, which reads a file's `url_private` on
  `https://files.slack.com` under `/files-pri/` with the bot token. The file record gains
  `name`, `filetype`, `mimetype` and `size`.
- Jira attachment content (`docs/catalog-jira.md`, *Attachment content*): `attachment.content`
  selects `getAttachmentContent`. With `redirect=false` Jira answers the content itself;
  otherwise its `303` is followed to `https://api.media.atlassian.com` without the credential,
  when the connection admits that host.
- Kubernetes pod logs (`docs/local-kubernetes-cli.md`, *Read pod logs*): `pods.logs` reads a
  bounded tail of one container's log in a configured namespace (`tail_lines` up to 1,000,
  `since_seconds` up to 86,400, `max_bytes` up to 128 KiB), timestamped, in the cluster's order;
  a cut never splits a UTF-8 character.
- Kubernetes kubeconfig contexts (*List kubeconfig contexts*): `contexts.list` lists the
  contexts of the kubeconfig the local configuration names (name, cluster, namespace, current
  flag), never its credentials, servers or certificates, and makes no cluster request.
- Kubernetes pod exec (*Run a command in a pod*): `pods.exec` runs one command, an argument
  vector with no shell, in a named container. It is a write on the `connectors-private/2`
  exchange through the local CLI only: the approval is spent and the attempt recorded as for
  every write, then one WebSocket upgrade goes through the host's admitted request path. It
  returns the exit status and stdout and stderr, each bounded by `max_output_bytes` (at most
  1 MiB), within `timeout_seconds` (at most 60). A non-zero exit is an applied attempt; a lost
  stream is `unknown` and never resent. The SDK gains `AuthenticatedWrite::upgrade`, and a read
  capability cannot open an upgrade.

### Configuration

- Catalog: a connection may admit up to eight more origins in `hosts`,
  `[{"origin", "credential"}]`; `credential: true` sends the connection's credential there.
  A Slack connection that downloads files needs
  `{"origin": "https://files.slack.com", "credential": true}`; a Jira connection that follows
  attachment redirects needs `{"origin": "https://api.media.atlassian.com"}`, and without it
  callers pass `redirect=false`. Each admitted origin must be reached by some selected binary
  read, or the configuration is refused. Without `hosts` the configuration revision is
  unchanged.
- Kubernetes: `pod_logs: true` advertises `pods.logs`; `kubeconfig`, an absolute path to an
  owner-only kubeconfig, advertises `contexts.list`; `pod_exec: true` advertises `pods.exec` on
  the write exchange, and needs `private_protocol = "connectors-private/2"`, the operation in the
  adapter's permissions and an approval policy. Each is off when absent and then leaves the
  configuration revision unchanged. The service configuration can enable `pod_logs` only.

### Compatibility

- The Slack and Jira selection sets grow (Slack bot set from 7 to 10, Jira from 8 to 9
  operations), so their descriptors and configuration revisions change; copy the revision from
  `--print-local-bootstrap` again and add the new operations to the adapter's `operations` to use
  them. GitLab and Confluence revisions are unchanged.
- JSON and text selections read as before. A `connectors-catalog-operations/1` selection may now
  carry `response: binary`, `binary` and `download`.

### Limitations

- Fixtures only: no live Slack workspace, Jira site or cluster was called. Jira's redirect
  target `https://api.media.atlassian.com` is inferred, not verified against a live site.
- Not included: Slack file upload and delete, Jira attachment upload and delete (a binary
  request body is not sent), Kubernetes port-forward, log following, and exec with stdin or a
  terminal. The per-read Kubernetes permission pre-check is still not performed.

## 0.44.0 — 2026-10-10

### Added

- GitLab CI/CD and project writes through the catalog provider (`docs/local-catalog-provider.md`):
  `pipeline.retry`, `pipeline.cancel`, `pipeline.create`, `environments.list`, `commit.create`,
  `file.update`, `branch.create`, `branch.delete` and `project.create`. Each write is guarded on
  the caller's commit `sha` (`project.create` on the namespace path and id) by a read before it
  and a read or answer after it; `branch.delete` proves the branch before and its absence after.
  Write bodies are closed: no `force` or `start_*` on commits, no `start_branch` on file updates,
  no `import_url` or templates on projects. `commit.create` and `file.update` write onto an
  existing branch only. A retry or cancel of a pipeline with nothing to retry or cancel is
  reported applied; the answer's `status` says what happened. Verified against local fixtures in
  GitLab's shapes, not a live instance. The GitLab selection set has 51 operations, and a GitLab
  configuration has a new configuration revision.
- A `connectors-source-amendments/1` entry can correct an operation's request media type
  (`correct_media_type`, `{"from", "to"}`): `from` is the one type the source declares and `to`
  must be `application/json`. GitLab's amendment file uses it for commit create, file update and
  project create, which the pinned document declares as `multipart/form-data`.
- Kubernetes reads (`docs/local-kubernetes-cli.md`): `resources.get` reads one object by name
  (a missing object answers `not_found`); `namespaces.list` reads each configured namespace by
  name, never the cluster's list; `deployments.history` returns the ReplicaSets a Deployment
  controls, with their revisions; `resource_kinds` admits `replicasets` and `events`. Every read
  stays inside the configured namespaces and kinds.

### Compatibility

- The GitLab selection set grows from 42 to 51 operations, so the GitLab descriptor and the
  configuration revision of its guide change. An existing local adapter entry keeps working with
  the operations it names; add the new ones to its `operations` permission to use them.
- The Kubernetes descriptor gains `resources.get`, `namespaces.list` and `deployments.history`;
  existing configurations keep working, and `replicasets` and `events` are read only when listed
  in `resource_kinds`.
- A `connectors-source-amendments/1` entry may now hold `correct_media_type`; files with
  `add_parameter` or `correct_path` entries read as before.

### Limitations

- Fixtures only: no live GitLab or Kubernetes call. The namespace `get` RBAC a namespaced Role
  grants is stated from the API's documented behaviour, not checked against a cluster.
- Confluence CQL search is not in this release.

## 0.43.0 — 2026-10-10

### Added

- GitLab through the catalog provider searches a project's code: `search.blobs` selects
  `getApiV4ProjectsIdDashSearch` and sends `GET /projects/{id}/search` with `scope=blobs`, the
  required `search` expression and optional `ref`, one page per call with `per_page` 1 through 100
  (`docs/local-catalog-provider.md`, *Project code search*). Its `scope` is held to `blobs`, so
  the search cannot reach issues, merge requests, commits, notes, wiki text or users; any other
  scope, and the parameters that apply only to other scopes, are refused as `invalid_input`
  before any request. Verified against a local fixture in GitLab's blob search shape, not a live
  instance. The GitLab selection set has 35 operations, and a GitLab configuration has a new
  configuration revision.
- A `connectors-source-amendments/1` entry can correct an operation's path template
  (`correct_path`, `{"from", "to"}`) instead of adding a query parameter; each entry makes
  exactly one change. `to` must be `from` with each parenthesised optional segment removed or
  kept without its parentheses, so a correction keeps the method and every path parameter and
  cannot retarget the operation. GitLab's pinned document is unchanged: its cited amendment file
  corrects `/api/v4/projects/{id}/(-/)search` to `/api/v4/projects/{id}/search`, and the GitLab
  bundle records that file and its SHA-256. The format is modelled as `connectors_catalog.amendment`
  in `adapters/catalog/spec/ess`.
- A catalog selection bound can hold a string query parameter to a set of allowed values
  (`bounds`, `{"values": [...]}`), checked on the text the value is sent as and declared as the
  parameter's `enum`. A bound is a range or a set, never both; a set on a parameter the source
  does not type as a string, an empty set and an empty or repeated value are refused when the
  selection loads. Range bounds serialise as before, so every other selection keeps its bytes.
  The form is modelled as `connectors_catalog.selection.Bound`.
- GitLab tags and releases through the catalog provider (`docs/local-catalog-provider.md`,
  *Tags and releases*): the reads `tag.get` (one tag), `release.get` (one release) and
  `release.links` (one release's asset links, one page per call, `per_page` 1 through 100), and
  four guarded writes, each pinned to a commit `sha` the caller supplies. `tag.create` reads the
  commit `body.ref` names and refuses before any request unless it is `sha`, and is applied when
  GitLab answers the tag at `sha`. `tag.delete` reads the tag and refuses unless it exists at
  `sha`, then reads it again after GitLab's `204` and is applied only when that read answers
  `404`. `release.create` reads the tag `body.tag_name` and refuses unless it exists at `sha`;
  its body admits neither `ref` nor `tag_message`, so it releases an existing tag and never
  creates one (create it with `tag.create` first). `release.update` reads the release and refuses
  unless it is at `sha`, before and after. The write bodies are closed to the keys of the pinned
  request schemas, their string keys typed. Verified against a local fixture in the pinned
  document's tag, release, link and commit shapes, through the engine and the provider process,
  not a live instance. The GitLab selection set has 42 operations, and a GitLab configuration has
  a new configuration revision.
- A catalog guard's postflight can prove a delete: `postflight.absent`, only `true` and only
  beside a postflight `read` with no `checks` or `any_of`, requires that read to answer `404`
  after the write; the target still found, or a read that fails, leaves the outcome `unknown`.
  It is refused when the selection loads in any other form. Modelled as
  `connectors_catalog.guard.Postflight` in `adapters/catalog/spec/ess`; every other guard keeps
  its bytes.
- `connectors-prometheus`, a native Prometheus adapter executable for the local CLI:
  `series.query` (one PromQL expression at one instant, default now: a vector, matrix, scalar or
  string, at most 500 series), `series.query_range` (over at most seven days at an explicit
  step, at most 2,000 points per series) and `rules.list` (alerting and recording rules, with
  each alerting rule's state, at most 2,000 rules), each one GET and each answered through
  `operations invoke` on a saved connection. A connection uses the bearer profile
  `prometheus.bearer`: connect, repair and `connections revalidate` prove the token with
  `GET api/v1/status/buildinfo`, which runs no query, and the identity is the configured
  connection (`prometheus.connection`, subject the configuration's `instance`). The
  configuration is HTTPS-only, may carry a path prefix and takes an optional private CA file.
  The instant and rules profiles and the connection are new in
  `adapters/prometheus/contracts/series/v1alpha1/semantics.md` §11 and modelled in
  `adapters/prometheus/spec/ess`; the operator guide is `adapters/prometheus/README.md`.
- Prometheus through Grafana: a Prometheus connection whose `base_url` is a data source's
  Grafana proxy path (`https://<grafana>/api/datasources/proxy/uid/<uid>/`), with a Grafana
  service-account token as its `prometheus.bearer` token, answers the same three reads through
  Grafana. No Grafana adapter or host change.
- Limits: verified against hand-written fixtures in the Prometheus and Grafana API shapes only,
  not a live provider. No `X-Scope-OrgID` tenant header is sent; no query `timeout` parameter is
  sent, so the host transport deadline bounds a call; too many samples reaches the caller as
  `upstream_protocol`, not told apart from other execution errors; every query reads everything
  the token reaches; and a Prometheus without authentication cannot be connected, because the
  local host admits no credential-less profile.

### Compatibility

- `connectors_catalog_provider::Bound` is no longer `Copy`, its `maximum` is `Option<u64>`, and it
  gains `values: Vec<String>`; Rust code that builds or reads a bound changes accordingly. The
  configuration format is unchanged for range bounds.
- `connectors_catalog_provider::Postflight` gains `absent: Option<bool>`; Rust code that builds a
  postflight with a struct literal adds `absent: None`.
- The GitLab selection set grows from 34 to 42 operations, so the GitLab descriptor and the
  configuration revision of its guide change. An existing local adapter entry keeps working with
  the operations it names; add the new ones to its `operations` permission to use them.
- A `connectors-source-amendments/1` entry may now hold `correct_path` instead of
  `add_parameter`; files with `add_parameter` entries read as before.

## 0.42.0 — 2026-10-10

### Added

- A catalog guard can read after the write and read more than once before it, so a write whose
  answer carries no body can be proved (`docs/local-catalog-provider.md`, `guard`):
  - `postflight.read` names a GET of the bundle, bound from the write's input like a preflight.
    The engine issues it once after a `2xx`, and the postflight's checks apply to its answer
    instead of the write's. A read that fails, or answers with another value, leaves the outcome
    `unknown`. The write's own status and body are still what the operation returns.
  - `further_preflights` adds up to three reads before the write, each with its own checks, read
    in order after `preflight`; the first that refuses stops the write unsent.
  - The guard format is modelled as `connectors_catalog.guard` in `adapters/catalog/spec/ess`,
    and every shipped guard is checked against it. A guard without either member serialises as
    before, so every existing selection keeps its bytes and its configuration revision.
- Jira Cloud through the catalog provider runs a transition: `issue.transition.run` selects
  `doTransition` (`POST /rest/api/3/issue/{issueIdOrKey}/transitions`), a required-approval
  write by transition id (`docs/catalog-jira.md`, *Running a transition*). Its input names the
  issue's current status id and the transition's target status id; its body is closed to
  `transition`, `fields` and `update`. Before the `POST` the guard reads the issue (its status
  must be `current_status`) and the transition narrowed by `transitionId` (it must be open, with
  target `target_status`); after Jira's `204` it reads the issue again, whose status must be
  `target_status`, or the outcome is `unknown`. Verified against a local fixture written in the
  pinned document's shapes, not a live site. The Jira guide's example configuration therefore
  has a new configuration revision.
- A catalog selection can fix a body member to one value, and a postflight can accept one of
  several observations (`docs/local-catalog-provider.md`, `body_fixed` and `guard`):
  - `body_fixed` maps closed body keys to a JSON string, integer or boolean each. The provider
    sends exactly that value on every write; a caller's body naming the key at all is refused as
    `invalid_input` before any request, and the key is left out of the declared input schema.
    When every admitted key is fixed, `body` may be omitted. A fixed key `body_keys` does not
    admit, a value of another type, and a key a guard reads or `body_required` names are refused
    when the selection loads.
  - `postflight.any_of` lists two or more checks of which at least one must hold, beside every
    check in `postflight.checks`; an answer with none of them leaves the outcome `unknown`.
  - Both are modelled first in `adapters/catalog/spec/ess` (the new
    `connectors_catalog.selection.ClosedBody`, beside `body_keys`, `body_types` and
    `body_required`, and `connectors_catalog.guard.Postflight`), and every shipped selection is
    checked against the model. Both are omitted when empty, so every existing selection keeps
    its bytes and its configuration revision.
- GitLab through the catalog provider sets a merge request to merge when its pipeline succeeds,
  and reopens a closed one, each a required-approval write (`docs/local-gitlab-merge.md`,
  *Auto-merge and reopen*):
  - `merge_request.auto_merge` selects `putApiV4ProjectsIdMergeRequestsMergeRequestIidMerge`
    with `auto_merge` fixed to `true` and the body closed to `sha` and `auto_merge`. The guard
    pins the head and the open state, deliberately not a succeeded pipeline; GitLab's answer
    must keep the head and show either auto-merge set or the merge request merged.
  - `merge_request.reopen` selects `putApiV4ProjectsIdMergeRequestsMergeRequestIid` with exactly
    `state_event: reopen`. The guard requires state `closed` at the pinned `sha` before, and
    `opened` at that same `sha` in GitLab's answer: a branch pushed while the request was closed
    reopens it at a new head, which is reported as an unknown effect, not applied.
  - `merge_request.merge` and `merge_request.update` keep their guards. Verified against a local
    fixture written in the pinned document's shapes, not a live GitLab. The GitLab example
    configuration in `docs/local-catalog-provider.md` therefore has a new configuration
    revision.
- GitLab through the catalog provider lists a merge request's diffs and its discussions, two
  reads from the pinned OpenAPI document as it stands (`docs/local-catalog-provider.md`,
  *Merge-request diffs and discussions*):
  - `merge_request.diffs` (`getApiV4ProjectsIdMergeRequestsMergeRequestIidDiffs`,
    `GET /projects/{id}/merge_requests/{merge_request_iid}/diffs`) lists its file diffs, with
    `unidiff`.
  - `merge_request.discussions` (`getApiV4ProjectsIdMergeRequestsNoteableIdDiscussions`,
    `GET /projects/{id}/merge_requests/{noteable_id}/discussions`) lists its discussions, each
    with its notes and the id `merge_request.discussion.get`, `.reply` and `.resolve` take.
  Both are paged one page per call and bound `per_page` to 1 through 100, as every GitLab list
  read does. A merge request GitLab does not find is refused as `not_found`, one the token may
  not read as `forbidden`. Verified against local fixtures written in the pinned document's
  shapes, through the engine and through the owned provider process, not a live GitLab. The
  GitLab example configuration in `docs/local-catalog-provider.md` therefore has a new
  configuration revision.

### Compatibility

- The Jira and GitLab catalog selections grow, so their descriptors and the configuration
  revisions of their guides change. An existing local adapter entry keeps working with the
  operations it names; add the new ones to its `operations` permission to use them.
- `further_preflights`, `postflight.read`, `postflight.any_of` and `body_fixed` are optional
  selection members, omitted when empty: a selection without them declares, prepares and
  serialises exactly as before.

### Limits

- A transition that is not open on the issue is refused before the `POST` as `protocol`, not
  `forbidden`: Jira's narrowed answer has no transition, and a preflight answer without the
  checked value is read as a protocol failure for every guard.
- `merge_request.auto_merge` admits only `sha` beside the fixed `auto_merge`: an auto-merge with
  `squash` or `should_remove_source_branch` is refused before any request. The pinned document
  declares `merge_when_pipeline_succeeds` on GitLab's answer; that GitLab sets it `true` on an
  accepted auto-merge has not been observed against a running GitLab.
- `merge_request.discussions` returns GitLab's discussions unfiltered, system notes included.
  The flat merge-request note list (`getApiV4ProjectsIdMergeRequestsNoteableIdNotes`) is not
  selected; every note is in the discussion list, inside its discussion. The
  single-response `…/merge_requests/{merge_request_iid}/changes` is not selected; its unpaged
  body carries every diff at once.

## 0.41.0 — 2026-10-10

### Added

- Jira Cloud through the catalog provider reads the transitions open on one issue:
  `issue.transitions` selects `getTransitions` (`GET /rest/api/3/issue/{issueIdOrKey}/transitions`)
  from the pinned platform REST v3 document. Each transition carries its `id`, its `name` and its
  target status in `to`. It takes every optional parameter the pinned document declares:
  `transitionId`, `expand` (`transitions.fields` for the transition screen's fields),
  `includeUnavailableTransitions`, `sortByOpsBarAndStatus` and `skipRemoteOnlyCondition`.
  Verified against a local fixture written in the pinned document's shapes, not a live site
  (`docs/catalog-jira.md`). The Jira guide's example configuration therefore has a new
  configuration revision.
- GitLab through the catalog provider writes merge-request notes and discussions, from the pinned
  OpenAPI document, each a required-approval mutation (`docs/local-gitlab-merge.md`, *Notes and
  discussions*):
  - `merge_request.note.create` (`postApiV4ProjectsIdMergeRequestsNoteableIdNotes`) adds one
    note to a merge request, and `merge_request.discussion.reply`
    (`postApiV4ProjectsIdMergeRequestsNoteableIdDiscussionsDiscussionIdNotes`) one reply to a
    discussion. Both are unguarded, as creates: the same approved input sent twice adds a second
    note. Their bodies are closed: `body` and `internal` for a note, `body` for a reply, so
    `created_at`, the deprecated `confidential` and `merge_request_diff_head_sha` are refused
    before any request. As the pinned request bodies require, `body` must be present and a JSON
    string and `internal` a JSON boolean, so a note or reply without its text is refused before
    any request. GitLab runs quick actions written in the text, so the approver reads it whole.
  - `merge_request.discussion.resolve`
    (`putApiV4ProjectsIdMergeRequestsNoteableIdDiscussionsDiscussionId`) resolves or unresolves
    one discussion. `resolved` must be a JSON boolean, as the pinned document types it; `"true"`,
    `1` or `"yes"` is refused before any request. Its guard reads the discussion first through
    the new read `merge_request.discussion.get` and refuses unless that answer is the discussion
    `discussion_id` and it is resolvable; GitLab's answer must carry the same discussion id and
    the requested `resolved`, or the outcome is unknown.
  Verified against a local fixture written in the pinned document's shapes, not a live GitLab.
  The GitLab example configuration in `docs/local-catalog-provider.md` therefore has a new
  configuration revision.
- A catalog selection that closes a write's body with `body_keys` may also declare
  `body_types`, the JSON type (`string`, `integer` or `boolean`) of each key as the provider's
  request body schema gives it, and `body_required`, the keys that schema requires. A typed key
  must be a JSON value of exactly that type, with no string spelling and no `null`, and a body
  without a required key is refused; both as `invalid_input` before any request, and the declared
  input schema says the same (an `integer` key also refuses `3.0` or `1e2`, which the schema admits). Either naming a key `body_keys` does not admit, a repeated required
  key, or a guard reading a path nested under a typed key is refused when the selection loads
  (`docs/local-catalog-provider.md`). Selections without them are unchanged.
- GitLab through the catalog provider reads a repository's tree, single commits, commit diffs
  and branches, from the pinned OpenAPI document (`docs/local-catalog-provider.md`, *The shipped
  selection set*):
  - `repository.tree` (`getApiV4ProjectsIdRepositoryTree`) lists the entries under `path` at
    `ref`, `recursive` to descend. Offset paging only: `pagination` and `page_token` are
    withheld and refused before any request, as on `commits.list`.
  - `commit.get` (`getApiV4ProjectsIdRepositoryCommitsSha`) reads one commit by id, branch or
    tag name, with `stats`; `commit.diff` (`getApiV4ProjectsIdRepositoryCommitsShaDiff`) lists
    its file diffs, with `unidiff`. A sha GitLab does not find is refused as `not_found`.
  - `branches.list` (`getApiV4ProjectsIdRepositoryBranches`) lists branches with their head
    commits, filtered by `search` or `regex` and ordered by `sort`; `page_token` is withheld.
  The three paged reads bound `per_page` to 1 through 100, as every GitLab list read does.
  Verified against local fixtures written in the pinned document's shapes, through the engine
  and through the owned provider process, not a live GitLab. The GitLab example configuration
  in `docs/local-catalog-provider.md` therefore has a new configuration revision.

### Changed

- ESS 0.57.0 (from 0.56.0): the seven ESS crates and the pinned toolchain; it still brings
  Entity Runtime Core 0.28.0 through `ess-entity-runtime`, and Entity Runtime stays 0.30.3.
  Install ESS 0.57.0 (`b10x upgrade`) or select it with `--ess`/`CONNECTORS_ESS`. The
  regenerated CLI contract runtime (`apps/connectors-cli-contract/src/runtime.rs`, `wire.rs`)
  holds the `config` and `output` globals as optional, as `ess-cli-plan/2` allows; the binding
  declares all three, so its plan, flags and output are unchanged. The local metadata
  authority's scoped mutation emission still writes `ess-mutation-manifest/2` and leaves the
  new `identical_answer` field unset. The shared and adapter models, the authored scenarios and
  the generated documentation pages pass under 0.57.0's new validation rules unchanged.

### Compatibility

- The Jira and GitLab catalog selections grow, so their descriptors and the configuration
  revisions of their guides change. An existing local adapter entry keeps working with the
  operations it names; add the new ones to its `operations` permission to use them.
- `body_types` and `body_required` are optional selection fields; a selection without them
  declares and prepares exactly as before.

### Limits

- `connectors-build metadata-conformance emit` writes an `ess-mutation-manifest/2` manifest that
  the pinned ESS refuses for the `emit-swap` mutant class, which only `/4` holds. The repository
  gate runs the baseline metadata suite, which passes; `emit` is not on its path.

- GitLab code search within a project (`getApiV4ProjectsIdDashSearch`, scope `blobs`) is not
  selected. The pinned document declares its path as `/api/v4/projects/{id}/(-/)search`, GitLab's
  notation for an optional `-/` segment, and the catalog engine sends a declared path literally,
  so it would request `/projects/{id}/(-/)search`. A cited source amendment can add only an
  optional query parameter, not correct a path, and a selection bound is an integer range, so
  it cannot hold the required `scope` to `blobs`. The group search and project semantic search
  operations in the bundle carry the same `(-/)` path.

- A merge-when-pipeline-succeeds variant of `merge_request.merge` and a reopen variant of
  `merge_request.update` are not selected; both guards stay unchanged. Each needs a selection to
  fix a body member to a literal (`auto_merge: true`, `state_event: reopen`), which the catalog
  engine cannot declare; without it the auto-merge variant would merge at once without the
  pipeline check. Proving auto-merge afterwards also needs a postflight check that accepts
  either of two observations (`docs/local-gitlab-merge.md`, *Not selected: auto-merge and
  reopen*).

- Running a Jira transition (`doTransition`) is not selected. Jira answers it `204` with no body,
  and the catalog guard's postflight checks only the write's own response body, so it cannot
  prove the issue reached the target status; its single preflight read cannot check both the
  issue's current status and the transition's availability. Both are guard capabilities the
  engine lacks (`docs/catalog-jira.md`, *Running a transition: not selected*).

## 0.40.0 — 2026-10-09

### Added

- The SQL adapter (`connectors-sql`) serves MySQL as well as PostgreSQL, chosen per connection
  by a new `engine` member of its configuration (`postgresql` or `mysql`). `schema.list` and
  `query.read` keep their input bounds, deadlines and output shape on MySQL. Each read opens a
  fresh session made `READ ONLY`, bounded (`max_execution_time` 10 s, lock waits 2 s) and set
  to `time_zone = '+00:00'` before the caller's statement is prepared; a statement that returns
  no columns, such as any write, is refused as `unsupported` before execution, and a write the
  read-only session refuses is `forbidden`. The descriptor of a MySQL connection names the
  profile `mysql-native-text`: every cell is a JSON string or null — integers and `DECIMAL` as
  text, floats as the shortest text that reads back (`1e300`), `DATE` as ISO 8601, `DATETIME`
  as an ISO 8601 naive local date-time without offset, `TIMESTAMP` as its instant in UTC in
  ISO 8601 with a trailing `Z` (`2026-10-25T00:30:00Z`), `TIME` as a signed elapsed time,
  binary strings, `BIT` and geometry as base64. `schema.list` on MySQL reads only the
  connected database (a MySQL schema is a database): `schema` may be omitted or name it, and
  any other value is refused as `invalid_input` before a session is opened. A MySQL
  connection uses the profile `mysql.password`; connect, repair and `connections revalidate`
  prove the password with the handshake, and the identity is
  `mysql.user` (`user@database`). TLS is required unless `allow_plaintext`, and `ca_file`
  replaces the public roots, as on PostgreSQL. The adapter's own deadline or a dropped
  invocation kills the statement with `KILL QUERY` from a second session. The wire binding is
  `mysql_async` 0.37.1 on rustls with the ring provider (no native-tls/OpenSSL). Modeled in
  `adapters/sql/spec/ess` (engine, configuration, password profile, read binding and the MySQL
  cell rules); the operator guide is `docs/local-mysql-cli.md`.
- Four catalogue reads in the SQL adapter, on PostgreSQL and MySQL: `database.list` (the
  databases the role may connect to, or the user may see; names only), `table.list` (tables and
  views of a schema with `table_kind` and the engine's `row_estimate`), `table.describe` (one
  table's columns with `native_type`, `is_nullable`, `column_default`, `ordinal_position`,
  `primary_key_position` and the foreign key each column belongs to) and `index.list` (the
  indexes of one table, or of every table of a schema, one row per key column with
  `is_unique` and `is_primary`). Each is a declared read (`effect: read`) running one fixed
  statement, with the schema and table bound as parameters, in the same read-only transaction
  or session, row limit, byte limit and `truncated` flag as `query.read`, and answers the
  relational result shape with native-text cells. `schema` follows `schema.list` (required on
  PostgreSQL; on MySQL only the connected database, any other refused as `invalid_input`
  before a session is opened). `table.describe` of a table that does not exist, or whose
  columns cannot be seen, is `not_found`. A generated column's `column_default` is `null`. On
  PostgreSQL a foreign key into a schema, table or column the role cannot see is left out, a
  key into a partitioned table is reported once (not once more per partition), and
  `index.list` leaves out an index built on a column `table.describe` hides, a whole-row
  reference and an index on expressions alone counting as every column; MySQL keeps its
  own `KEY_COLUMN_USAGE` visibility for foreign keys. On MySQL a table name MySQL cannot hold
  (ending in a space, or not representable in its `utf8mb3` metadata, error 3988) is
  `not_found` on `table.describe` and `index.list`. Modeled in `adapters/sql/spec/ess`
  (`connectors_sql.reads.CatalogScope` and the row types); specified in
  `adapters/sql/contracts/reads/v1alpha1/semantics.md`. Verified against scripted PostgreSQL
  and MySQL wire fixtures; the visibility and name rules also against disposable PostgreSQL
  17 and MySQL 8.0 servers (2026-10-09).

### Compatibility

- A configuration without `engine` is PostgreSQL, unchanged: its effective configuration, and
  so its configuration revision, carries no `engine` member, and existing saved connections
  keep working. `engine: "postgresql"` yields the same revision. The library's `Config` gains
  a public `engine` field, so Rust code that builds a `Config` literal must set it
  (`Engine::Postgresql`). The descriptor's operation descriptions now name both engines.
- `schema.list`'s input schema no longer requires `schema`, so that a MySQL connection can omit
  it. PostgreSQL behaviour is unchanged: the PostgreSQL path still requires it and refuses an
  input without it as `invalid_input`, before any credential or connection. The SQL descriptor,
  and so its revision, changes for both engines.
- The local configuration's `host`, `database` and `user` bounds (1 to 512) now count
  characters, not bytes, as the adapter's ESS model and the published configuration schema
  (`maxLength`) do. This is the shared check, so it applies to PostgreSQL connections too: a
  value of up to 512 non-ASCII characters that was refused for exceeding 512 bytes is now
  admitted.
- The SQL descriptor gains `database.list`, `table.list`, `table.describe` and `index.list`, so
  its revision changes again on both engines. An existing local adapter entry keeps working
  with the operations it names; add the new ones to its `operations` permission to use them.

### Limits

- The catalogue reads' statements are checked on scripted PostgreSQL and MySQL wire fixtures,
  which script the server's answers; neither engine has parsed or run them on a live server
  yet. A PostgreSQL table with no column is reported as `not_found` by `table.describe`, and
  `index.list` answers an empty result alike for a table without indexes and a missing table.
- MySQL is verified against a scripted MySQL wire fixture on loopback (handshake, TLS,
  `caching_sha2_password`, session statements, prepared statements with typed binary rows,
  `information_schema` reads, `KILL QUERY`) in the default suite; ignored live cases ran the
  catalogue reads and the TIMESTAMP rule against disposable MySQL 8.0.46 and PostgreSQL 17.11
  servers. There is no real-provider evidence yet. MySQL 8.0 or later is assumed; MariaDB is not tested. SQLite is not served.
  `schema.list` remains column metadata only on both engines.
- The MySQL read guarantee is a read-only session plus one result-returning statement: table
  writes are refused (1792), but a routine the configured user may `EXECUTE` keeps its side
  effects (on a live MySQL 8.0.46 a definer-rights function ran `SET PERSIST` through
  `query.read`). Grant the user `SELECT` only, with no `EXECUTE` on routines that have side
  effects.

## 0.39.0 — 2026-10-09

### Added

- `connectors-grafana`, a native Grafana adapter executable for the local CLI with one read,
  `datasources.list`: the data sources a service account can read, each as its `uid`, `name`,
  plugin `type`, `access` mode and `is_default`, from one `GET /api/datasources`, unpaged and
  at most 1,000 records. Backend URLs, users, databases, `jsonData` and secure fields never
  reach a result. A connection uses the profile `grafana.service_account`: connect, repair and
  `connections revalidate` prove the token with `GET /api/datasources`, and the identity is the
  configured connection (`grafana.connection`, subject the configuration's `instance`). The
  configuration is HTTPS-only, may carry the sub-path Grafana is served under, and takes an
  optional private CA file. Modeled in `adapters/grafana/spec/ess`; the operator guide is
  `adapters/grafana/README.md`.
- Loki through Grafana: a Loki connection whose `base_url` is a data source's Grafana proxy
  path (`https://<grafana>/api/datasources/proxy/uid/<uid>/`), with a Grafana service-account
  token as its `loki.bearer` token, answers `logs.query_range`, `logs.query_metric` and
  `logs.labels` through Grafana. No code change: the tests now hold it, and
  `adapters/loki/README.md` documents it.
- Limits: verified against hand-written fixtures in the Grafana and Loki API shapes only, not a
  live Grafana. Grafana decides which data sources a token reaches; the design's mediated route
  (sealed uid, type allowlist), dashboards and datasource discovery are not built.
- The catalog provider's Jira selection gains three reads from the pinned platform REST v3
  document: `issue.get` (`getIssue`, one issue by id or key with `fields` and `expand`; its
  `attachment` field lists the issue's attachments), `issue.create_meta`
  (`getCreateIssueMetaIssueTypes`, the issue types a project can create, paged by `startAt`
  to `total`) and `users.search` (`findUsers`, by `query` or `accountId`, paged by `startAt`
  to an empty page). The bundle already carried all three; no bundle changes. Limits:
  verified against hand-written fixtures in the pinned document's shapes only; `getIssue`'s
  `updateHistory` parameter, which records a project view, is accepted like every declared
  parameter; the fields of one issue type are not selected. See `docs/catalog-jira.md`.
- The catalog provider reads Slack users: `users.list` (`users_list` in the pinned Slack Web
  API document), one page per call under `members`, ending on an empty
  `response_metadata.next_cursor`, with the optional `include_locale`. It needs the bot
  token's `users:read` scope. The document's `token` query parameter is withheld, as for the
  conversation reads, and `limit` carries no bound because the document states none. The
  Slack ESS model (`adapters/slack/spec/ess`) now cites the pinned document for `User` and
  declares `Workspace` from `team.info`'s `objs_team`. Limits: verified against a local
  fixture only; no lookup by id or e-mail. See `docs/catalog-slack.md`.
- A catalog selection may name `credential`: the parameters through which the pinned
  document passes the credential the connection already sends in its authentication
  header, such as Slack's `token`. Each is removed from the operation even when the
  document requires it, before the required-header refusal, so it is never declared,
  required or sent, and an input carrying it under any spelling is refused before any
  request. A name that is not a query or header parameter of the operation, or that the
  selection also bounds, marks required, withholds or reads through a guard, is refused
  when the selection loads. `withhold` is unchanged and still refuses a required
  parameter. Selection files without `credential` load, and keep their configuration
  revision, as before; one with it is refused by an older reader. See
  `docs/local-catalog-provider.md`.
- The catalog provider reads Slack's workspace, custom emoji and token identity:
  `team.info` (scope `team:read`), `emoji.list` (scope `emoji:read`) and `auth.test`, each
  one call with `token` named as the selection's credential. `auth.test` is the read
  connecting already makes, now also an operation a caller reads.
- Slack message search on a second connection with a user token: `search.messages` (scope
  `search:read`), the only selection of the new
  `adapters/catalog/providers/slack/user-operations.json`, under the profile `slack.user`
  with the same `auth.test` identity read. It pages by `page` and `count`, which is bounded
  to 1–100 as the pinned document states. No change to the local host. Limits: verified
  against a local fixture only; the pinned document states no member of the search or
  emoji answers, which are returned as Slack sent them. See `docs/catalog-slack.md`.

### Changed

- The documentation is served at its own address, <https://beyond10x.github.io/connectors/>:
  the `Documentation site` workflow deploys the `Documentation validation` build through
  Website's `project-site.yml`. The unified-site bundle (`b10x.docs.yaml` and its bundle, check
  and redirect-façade workflows) is removed.

## 0.38.0 — 2026-10-09

### Added

- `connectors-loki`, a native Loki adapter executable for the local CLI: `logs.query_range`
  (a LogQL log query over at most 24 hours, unpaged, at most 1,000 lines), `logs.query_metric`
  (a LogQL metric query, instant or with a step) and `logs.labels` (label names, or one
  label's values), each one GET and each answered through `operations invoke` on a saved
  connection. A connection uses the bearer profile `loki.bearer`: connect, repair and
  `connections revalidate` prove the token with `GET /loki/api/v1/labels`, and since Loki
  names no account, the identity is the configured connection (`loki.connection`, subject the
  configuration's `instance`). The configuration is HTTPS-only, with an optional private CA
  file. The metric and label profiles and the connection are new in
  `adapters/loki/contracts/logs/v1alpha1/semantics.md` §11 and modeled in
  `adapters/loki/spec/ess`; the operator guide is `adapters/loki/README.md`. Limits: no
  `X-Scope-OrgID` tenant header is sent, and a Loki without authentication cannot be
  connected, because the local host admits no credential-less profile.
- The catalog provider reads Slack conversations: `conversations.list`,
  `conversations.history` and `conversations.replies`, from the pinned Slack Web API
  Swagger 2.0 document (`adapters/slack/upstream/`, SHA-256 `8b92da26…936bc3a`) projected
  to `adapters/slack/generated/slack-web.openapi.json` by the new
  `connectors-build swagger` subcommand. A bot token travels as `Authorization: Bearer`
  under profile `slack.bot`; connecting reads `auth.test` and records its `user_id`.
  Each list returns one page per call and ends on an empty
  `response_metadata.next_cursor`; the two message reads take `oldest` and `latest`. The
  document's `token` query parameter is withheld. Limits: Slack answers most failures
  `200` with `"ok": false`, which is returned as a successful invocation; verified against
  a local fixture only. See `docs/catalog-slack.md`.

### Changed

- The documentation website moves to the shared `@beyond10x/docs-system` shell and builds
  for its own address, `https://beyond10x.github.io/connectors/` (`baseUrl: '/connectors/'`),
  with a product landing page and the shared page set: overview, getting started, concepts,
  guides, examples, reference and status. Every command a page shows was run in the
  repository and its output pasted from that run. The `Documentation validation` workflow
  (`.github/workflows/pages.yml`) builds and checks it on every pull request and push and
  uploads the built site from `main`; it is not yet served at that address, and the unified
  site's `/docs/connectors/` pages stay until the organization side moves the repository.
- The new crate `connectors-docs` generates the CLI reference from the clap definitions the
  `connectors` binary parses, the crate list from `cargo metadata`, the contract and ESS model
  reference from `website/publication.json` and the pinned `ess generate --kind docs`, and the
  status page and `website/data/status.json`, where every shipped item names the test that
  holds it. `connectors-docs generate --check` is a repository gate step. It replaces
  `connectors-build docs`, which is removed with the site's local reference renderer, theme
  wrappers and Pagefind search. Every workspace package now has a Cargo `description`, and
  `connectors` has a library target holding the explicit service commands' arguments.

## 0.37.0 — 2026-10-08

### Added

- The catalog ingests Swagger 2.0 through an exact, recorded projection to OpenAPI 3.1.0
  (`swagger2-openapi/1`). `connectors-build catalog --derived-from` accepts a Swagger 2.0
  document as it accepts a Google Discovery document, telling them apart by content; the
  source must equal the recomputed projection byte for byte, and the bundle's derivation
  records `format` `swagger/2.0`. Any construct the projection has no exact row for is
  refused naming its JSON pointer. The Slack Web API document is pinned under
  `adapters/slack/upstream/` (`slackapi/slack-api-specs` at `bc08db49`, SHA-256
  `8b92da26…936bc3a`); it projects and ingests all 174 operations. A derivation's
  `discovery_revision` is now optional and omitted when absent; Discovery-derived bundles
  keep their bytes.

### Changed

- Runpod `pod.create` admits three more `PodCreateInput` body keys: `dockerStartCmd`,
  `dockerEntrypoint` and `networkVolumeId`, so a pod can start its image with its own
  arguments and attach a network volume. Every other key outside the fifteen is still refused
  as `invalid_input` before any request. See `docs/catalog-runpod.md`.

- Entity Runtime 0.30.3 on Eventlog 0.8.3 (from 0.30.2 on 0.8.1). With the `file` and
  PostgreSQL eventlog providers a recorded batch now costs time linear in its members. Every
  store this host opens is SQLite, which was already linear; no API or on-disk format change,
  and a store written by 0.36.0 opens unchanged.

## 0.36.0 — 2026-10-08

### Added

- The catalog provider creates, lists and terminates Runpod pods: `pod.create` (`CreatePod`,
  `POST /v1/pods`), `pods.list` (`ListPods`, `GET /v1/pods`) and `pod.terminate` (`DeletePod`,
  `DELETE /v1/pods/{podId}`), from the Runpod REST API document pinned as served under
  `adapters/runpod/upstream/` (SHA-256 `9500a898…b580db`, with a gzip archive the gate
  re-derives). The API key travels as `Authorization: Bearer` under profile `runpod.api-key`.
  Both writes are unguarded required-approval mutations; `pod.create`'s body is closed by
  `body_keys` to twelve `PodCreateInput` keys. A create answered with a definite 4xx is
  `refused`; one whose connection is lost after the request was sent, or answered 5xx, is
  `unknown` and is never sent again. A terminate answered 404 is `refused` with `not_found`.
  See `docs/catalog-runpod.md`.
- `auth.identity.source` `configuration`: the read at `path` must answer 200 and its body is
  not read; the subject is the configuration's `instance` id. Runpod has no user or account
  read, so its identity is the configured connection (`runpod.connection`), not an account.
  Only a static credential (`token` or `basic`) may use it; an OAuth profile with it is refused
  at load. The rules are modeled as `connectors_catalog.identity.Probe` and `Profile` in
  `adapters/catalog/spec/ess`, and every identity the guides document is checked against them.

- The local metadata store records the release version of the build that wrote each local
  runtime bootstrap (`connectors.cli.LocalRuntimeRecord.build_version`). It is kept beside the
  bootstrap in its cached column; a store written before this release opens unchanged, its
  records carry no version, and the next bootstrap a build remembers records that build's.

### Changed

- A selection, guard preflight or feed declaration that names an `operationId` the bundle
  carries more than once is refused when it loads, instead of resolving to the first
  operation listed. No shipped selection changes: only the Runpod document declares an id
  twice (`UpdatePod`, `UpdateEndpoint`, `UpdateNetworkVolume`, `UpdateTemplate`), and none
  of them is selected.

### Fixed

- A local `connectors operations invoke` read whose deadline passes after the owner dispatched
  it (its read use recorded `DispatchReadUse`) reports `code = timeout` at `stage = dispatch`
  instead of `stage = admission`. A deadline that passes before dispatch keeps
  `stage = admission`, and the owner no longer dispatches that read afterwards. The CLI waits
  up to 2 s past the deadline for the owner's answer; an invoke it sent whose answer never
  arrives reports `outcome_unknown` instead of the host's admission timeout.

### Limits

- Runpod has not been called live: no account or key was used, and every outcome was
  produced by a local HTTPS fixture.

## 0.35.0 — 2026-10-08

### Breaking

- `connectors.mutations.AttemptRecord.connection_ref` is now optional: an attempt the HTTP
  host records names no connection, so the member is absent for it. This is a breaking change
  for `connectors-client` callers that read `connection_ref` from an attempt record; treat an
  absent value as an HTTP-host attempt and correlate it through the attempt id instead. Attempts
  the local owner records keep naming their connection.

### Added

- The HTTP host serves the first v1alpha2 binding, `POST /v1alpha2/invoke`
  (`contracts/service/compatibility.md` § 2.1), when its service configuration names a
  private `state` directory (`urn:connectors:config:v2:service`; `urn:connectors:config:v1:service`
  is read unchanged). Without `state` the route answers `unavailable` (HTTP 503) before decoding.
  The request is the five v1alpha1 members with `version: v1alpha2`; `connection`,
  `idempotency_key`, `approval` and `executor` are refused as `unsupported`. Describe stays on
  `GET /v1/describe`.
- Audit anchor: every admitted invocation on the route, read or write, is anchored in the
  host's execution audit before dispatch. The Response carries `audit_ref` and `audit_status`
  (`complete` when the final observation is recorded, `incomplete` when only its append
  failed, `unavailable` with a null `audit_ref` for a refusal before the anchor). A running
  host retries a retained final observation by itself.
- Attempt record: an admitted `external_write` records a `connectors.mutations.AttemptRecord`
  after the anchor and before its one dispatch. Its Response carries `mutation`
  (`classification`, `attempt: {instance, id}`, `original_request_id`, `replayed: false`,
  `cause`). A write whose answer is lost after dispatch is `outcome_unknown` with
  `classification: unknown` and its attempt, and is not dispatched again. Reads and refusals
  before the record carry no `mutation`.
- Client entry point: `connectors_client::Client::invoke_v1alpha2` invokes on
  `POST /v1alpha2/invoke` with a descriptor from `GET /v1/describe` and returns `Invoked`
  (the result value, the optional `MutationObservation`, `audit_ref`, `audit_status`) or a
  boxed `Failure` that keeps the host's `mutation` when one was recorded. It checks request
  correlation and the § 5 HTTP mapping, never falls back to `/v1/invoke` and never resends;
  an endpoint answering HTTP 404 without a v1alpha2 envelope is reported as `unsupported`.
  `Client::invoke` keeps its signature and the legacy `/v1/invoke` binding, whose wire is
  unchanged.
- The repository gate generates the JSON Schema of the v1alpha2 request and Response and
  checks every wire vector against it; raw-byte refusal vectors are excluded by a named rule.
- The ESS specification declares `UpgradeServiceConfiguration`, which moves an instance's
  configuration revision and registry epoch together.

### Fixed

- The browser realization example builds again with the optional attempt connection; the
  website production build failed with E0277.

### Limitations

- Final audit observations the host retains for retry are held in memory: a restart loses
  them and those audit records stay `Anchored`. With 10,000 retained the host refuses new
  invocations on the route and evicts none.
- A write whose completion cannot be stored stays `Dispatching`; its Response says `applied`
  with cause `{unavailable, attempt_store}`, and nothing retries the settlement.
- An HTTP host must not share its `state` directory with a local owner; nothing checks it.
- HTTP-host attempts carry no idempotency key and are stamped with the system clock under the
  anti-regression floor.

## 0.34.0 — 2026-10-08

### Fixed

- A connection saved under another configuration revision no longer refuses with
  `lifecycle_conflict` and `next_action = retry_status`, which no status change clears. Reads,
  approval targets, consumer launches and approval key and policy commands answer
  `revalidate_connection` when an upgrade can succeed (only the configuration revision
  changed, the credential is neither invalid nor expired, and no upgrade to the configured
  revision was refused), and `create_connection` otherwise. A refused upgrade is recorded on
  the connection; a repair clears it. Creating a connection under the configured revision is
  admitted again and moves the instance to that revision when it publishes, never back to an
  older one. A changed provider authority or profile declaration still needs a new
  instance id. Found by a read-only CLI audit: a Confluence connection saved before 0.30.0 added
  the profile's access read refused every read with `retry_status`.
- `connectors help describe`, `help invoke` and `help serve` print that command's usage, and
  `connectors completions bash` completes the three explicit service commands at the root with
  their own flags.

### Changed

- The repository plans with AEP 0.69.1 (from 0.68.0). A missing or mismatched `aep` names the
  pinned release's download, checksum and `CONNECTORS_AEP` steps.

- Due expiries of transient subjects are recorded in batches of at most 128 members (from 32)
  before the batch carrying a command's own change. Every store the host opens is SQLite,
  where Entity Runtime 0.30.2 no longer shows 0.29.0's superlinear batch cost. Measured on
  the release build of `first_owner_open_of_a_grown_store`, 2026-10-08, the catch-up of a
  fresh owner's first write:

  | store | bound | expiry batches | largest batch | catch-up |
  |---|---|---|---|---|
  | 1,201 events (396 expiries) | none | one, with the write | 4.0 s | 6.5 s |
  | 1,201 events | 128 | 4 | 1.4 s | 5.8 s |
  | 6,000 events | none | one, with the write | 14.4 s | 20.9 s |
  | 6,000 events | 32 (3 runs) | 32 | 0.5–1.3 s | 14.7–17.6 s |
  | 6,000 events | 128 (4 runs) | 8 | 1.5–2.5 s | 13.2–20.0 s |
  | 6,000 events | 256 | 4 | 2.8 s | 13.9 s |

  On Entity Runtime 0.29.0 one batch of 396 expiries took 101.9 s, past the 30-second bridge
  deadline. Unbounded batches now finish inside it at both sizes, but still grow with the
  backlog, so a bound stays: 128 keeps each batch more than ten times inside the deadline in
  a quarter of the batches 32 needs. The machine was loaded (load average about 21 on 20
  cores), so single runs vary by up to 40 %.

## 0.33.0 — 2026-10-08

### Breaking

- `setup init` creates every new metadata database with Entity Runtime 0.29.0 durable open
  checkpoints enabled. Enabling installs Eventlog's continuity tables and triggers, and is
  one-way for older releases: connectors 0.32.0 and earlier (Entity Runtime 0.28.0 and
  earlier) refuse to open such a store. Upgrade every installed `connectors` binary and any
  other tool that opens the store before using a store this release created. No command
  removes them.

### Migration

- `setup checkpoints-enable --confirm one-way` enables durable open checkpoints on an existing
  store; nothing else does, so an existing store keeps working with older releases until its
  owner runs it. Without `--confirm one-way` it refuses `confirmation_required` (exit 2)
  before it takes a lock or opens the store. It holds the owner lifetime lock without
  waiting, so while an owner runs it refuses `lifecycle_conflict` with `next_action =
  stop_owner` and the store unchanged. A store that already has checkpoints, including every
  store `setup init` creates, answers `disposition = already_enabled`. Every result states
  `change = one-way` and `newest_incompatible_release = "0.32.0"`.

### Changed

- Which open verifies what (`docs/local-er-metadata.md`, `contracts/cli/v1alpha1/semantics.md`
  §3): the provider's open of a store with checkpoints starts from the persisted checkpoint,
  and every fresh open the host makes (a command run directly, a second process, the owner
  when it starts, recovery) still reads and verifies the whole store before it answers, so a
  raw edit of the database file made while no handle was open is refused by the first command
  or owner start after it. A handle a process keeps reads only what was appended since. The
  host persists each pooled handle's verified observation as the store's checkpoint.
- A command run while an owner of its own build runs reads the metadata store through it
  instead of opening the store: a new owner `cached` request answers cached-description
  reads from the owner's held handle, and `operations invoke` leaves its admission to the
  owner's admission of the `invoke` request. The owner greeting's authority is read from
  the database without replaying the store. Without such an owner a command opens and
  verifies the store directly, as before. On stores grown by read invokes (release build,
  `read_invoke_cost_by_store_size`), the median per-invoke metadata time is 229 ms at 601
  events, 341 ms at 1,201 and 255 ms at 6,000; a direct open costs 0.9 s, 1.5 s and 6.9 s.
- Due expiries of transient subjects are recorded in batches of at most 32 before the batch
  carrying a write's own change. One batch holding every due expiry ran past the 30-second
  bridge deadline from about 1,200 recorded events (396 expiries took 101.9 s), answered
  `outcome_unknown`, and left the store `metadata_unavailable` until the batch finished.
- A process that keeps a verified handle for the store no longer repeats the physical page
  scan (`quick_check`, foreign keys) on each later open of the same file; every fresh open
  still runs it. Page damage written to the file outside SQLite while a process holds a
  verified handle is therefore accepted by that process until its next fresh open refuses it.
- ESS 0.56.0 (from 0.55.0): the seven ESS crates and the pinned toolchain; it brings Entity
  Runtime Core 0.28.0 through `ess-entity-runtime`.
- Entity Runtime 0.30.2 (from 0.29.0) and Eventlog 0.8.1 (from 0.8.0). One Eventlog is
  linked. The 0.8.1 release notes list changes to its file backend only
  (https://github.com/beyond10x/eventlog/issues/42); this repository uses the SQLite backend. A
  store written by 0.32.0 opens and reads under the new pins (`metadata_store_previous_pin`).
  Entity Runtime 0.30.2 records a batch in time linear in its members on SQLite stores; the
  measurements above were taken on 0.30.1, and the 32-member expiry batch bound is unchanged.

## 0.32.0 — 2026-10-07

### Added

- A `datasource.feed/v1alpha1` profile declares four capabilities: `deletions`
  (`observed | not-observed`), `kind` (`provider-word | fixed-word`, the fixed word stated
  as `kind_word`), `revision` (`opaque | update-time`) and `visibility`
  (`mapped | all-private`), typed `connectors.feed.ProfileCapabilities` in
  `ess/domains/feed.yaml`. The feed suite holds a binding to what its profile declares.
  Before admission it leaves out only the scenarios that give one item two revisions at one
  instant (`update-time`). In every scenario kept it holds each affected expectation on the
  binding's reads to the claim: an expected tombstone becomes an expectation that the item
  is never held deleted (`not-observed`), a listed container's `kind` is held to the stated
  word (`fixed-word`), a read item's revision word to the instant the item took it
  (`update-time`), and a container stored `public` to being listed `private`
  (`all-private`). It names each scenario left out and each expectation changed with the
  capability that did it, beside the number run and the 28 the family defines; all four weak
  values together run 26. The native fixture and the time and
  cursor catalog fixtures declare the strongest capabilities and still run and pass all 28.
  The descriptor's operation is unchanged; the capabilities belong to the profile, not to
  the wire. `listing-omits-direct-conversation` no longer asserts the public container's
  listed visibility, so every visibility capability is held to omitting a direct
  conversation.
- GitLab binds `datasource.feed/v1alpha1` as data, profile `gitlab-merge-requests/1`
  (`adapters/catalog/contracts/feed/v1alpha1/gitlab.md`): `feed.containers` lists the
  projects the token's user is a member of, oldest id first, continued after the last
  project id of a full page (`id_after`); `feed.items` reads one project's merge requests in
  every state, oldest `updated_at` first, resumed from a time watermark on `updated_at`
  (`updated_after`, inclusive). The profile declares `deletions: not-observed`,
  `kind: fixed-word` (`project`), `revision: update-time` and `visibility: all-private`:
  every project is listed `private`, because a public project may keep its merge requests to
  its members and one field cannot tell; `url` is null, because a project rename changes
  `web_url` without changing the merge request's revision. The feed suite runs the 26 of its
  28 scenarios these capabilities select and passes all 26; `revision: update-time` leaves
  out the two that restore an item at an instant it already carried another revision at. The
  binding is checked against recorded GitLab shapes and a stand-in provider through the CLI
  only; it has not been read from a running GitLab.
- A catalog feed declaration may continue its container listing after the key of a full
  page's last record (`containers.cursor.last`, GitLab's `id_after`) instead of the
  provider's own continuation (`cursor.next`), and may state one fixed word for every
  container (`containers.kind_word`) instead of reading one (`containers.kind`). Exactly one
  of each pair; `kind: fixed-word` is now accepted exactly when `kind_word` is declared
  (`contracts/catalog/v1alpha1/semantics.md` section 3.3, `adapters/catalog/spec/ess`).
  Existing declarations load unchanged.

### Changed

- Breaking: `--output json` answers carry JSON values where they carried JSON text
  (#105). `operations invoke` answers the provider result in `result.result` as a JSON
  value; `operations describe`, the `adapters describe` descriptor and the compatibility
  `describe` answer each operation's `input_schema` and `output_schema` as JSON schema
  objects. A caller decodes the answer once. The CLI contract stays `v1alpha1`, so the
  answers change in place, without a new output version. Migration: a caller that
  decoded these fields a second time reads the value directly. The schema digest
  (`schema`) is still the identity an invocation selects;
  `ServiceDescriptor.configuration_schema` is still JSON text.
  `connectors.cli.OperationDescription` and `connectors.cli.OperationInvokeResult` type
  the fields `Json` in `ess/domains/cli.yaml`.
- ESS 0.55.0 (from 0.53.0): the seven ESS crates and the pinned toolchain. 0.55.0 is the
  first release whose `ess generate cli` admits a `Json` result field
  (beyond10x/ess#468); the regenerated CLI contract carries new `src/wire.rs` and
  `src/runtime.rs` bytes. `ess specify validate` now warns `ESS-ENTITY-019` twice, for
  `generation_id` on `connectors.auth_bindings.Acquisition` and `CustodyVersion`; the
  specification stays valid. Entity Runtime stays at 0.26.0.
- Breaking for catalog feed declarations: the `feed` of a
  `connectors-catalog-operations/1` selection file requires `capabilities`, and the engine
  refuses, when the file loads, a claim the declaration does not support:
  `deletions: observed` exactly when `items.deleted` is declared, `kind: provider-word`
  (the shape carries no fixed word yet; it will be `containers.kind_word`),
  `revision: update-time` exactly when
  `items.revision` and `items.updated_at` are one pointer, `visibility: mapped` exactly
  when `containers.visibility` maps a value to `public`
  (`contracts/catalog/v1alpha1/semantics.md` section 3.3). No shipped provider declares a
  feed, so no saved connection's configuration revision moves. Migration: a selection file
  with a `feed` adds the `capabilities` its declaration supports.
- The shipped GitLab selection set declares the feed, so the configuration revision of every
  instance using it moves, and with it the descriptor revision. Migration: print the
  bootstrap again and copy its `configuration_revision` into the adapter entry, run
  `connections revalidate` on each connection of the instance, and issue the instance's
  approval policies again (`docs/local-catalog-provider.md`). Until then the adapter does
  not start and the connection reports `pending`. To read the feed, add `feed.containers`
  and `feed.items` to the adapter's permitted operations.
- Connectors builds on Entity Runtime 0.29.0 (from 0.26.0) and Eventlog 0.8.0 (from the
  unreleased revision `6983cc25`), one copy of each; ESS 0.55.0 still brings Entity Runtime
  Core 0.24.1 through `ess-entity-runtime`. No call site changed. Entity Runtime 0.28.0 keeps
  each committed record of a verified model once rather than three times; 0.29.0 adds
  durable open checkpoints, which Connectors does not enable, so a tracked open still
  verifies the whole store. Stores this version writes stay readable by 0.31.0 and earlier:
  without that enable call Eventlog installs no continuity table, journal or trigger, and
  `tests/metadata_store_previous_pin.rs` checks that a write leaves the store's schema as
  the previous runtime wrote it. The same test opens a committed store that Entity Runtime
  0.26.0 wrote (`tests/fixtures/metadata-store-er-0.26.0/`), reads it and writes to it.

## 0.31.0 — 2026-10-06

### Added

- `operations list --family <contract id>` answers the operations that bind a datasource
  family, for any adapter, including one installed after the consumer
  (`OperationListInput.family` in `ess/domains/cli.yaml`).
- The `datasource.feed/v1alpha1` contract family, and a catalog feed engine: a provider
  declared only as data answers `feed.containers` and `feed.items` through the catalog
  engine. The feed suite has 28 scenarios; a native, a time and a cursor fixture provider
  pass all 28. Not yet: an invoke through a saved connection, and any real provider
  binding.
- `connections launch --adapter --connection --consumer [--args <JSON array>]` runs
  an operator-pinned consumer executable with one saved connection's protected
  document on file descriptor 3, with the caller's stdio, and exits with the
  consumer's status. The owner process reads the credential and hands the consumer a
  sealed memfd; no response, argv, environment or file of the caller holds it, and no
  adapter starts. Consumers are declared under `[consumers]` with a pinned
  `executable` (path, `sha256`, argv prefix), `permissions.connections` (adapter
  aliases; omitted denies) and optional `pass_env` (caller variable name prefixes;
  omitted passes none). `--args` elements are appended verbatim after the pinned
  prefix; a value that is not a JSON array of strings, or holds NUL, is
  `invalid_input`. Lapsed evidence answers `unavailable` at readiness; a locked
  keyring `custody_unavailable`. See `docs/local-consumer-launch.md`.
- Configuration format `connectors-local/3`: `connectors-local/2` plus `[consumers]`.
  `/1` and `/2` files keep loading; `[consumers]` in them is refused, and
  `setup init` still writes `/2`. `connectors.cli.ConfigurationFormat` gains
  `connectors-local/3`.
- GitLab catalog write `issue.create`: `POST /api/v4/projects/{id}/issues`
  (`postApiV4ProjectsIdIssues`, already in the pinned GitLab document and the
  committed bundle) opens one issue from `id` and a `body` GitLab requires a
  `title` in. It is unguarded, as the Drive, Slides and Calendar creates are: nothing
  exists to compare before a create, so the same input approved and sent again
  opens a second issue. Like every write it runs only under private protocol two,
  in the adapter's permitted operations and named by an approval policy; the
  approval binds the whole input by digest. The shipped selection set changed, so
  the configuration revision of every instance using it moves: print the bootstrap
  again and copy its `configuration_revision`, run `connections revalidate`, and
  issue the instance's approval policies again (`docs/local-catalog-provider.md`).

### Changed

- The registry clock floor no longer records an Entity Runtime event on every
  command. Its durable value is the new file `registry-clock.floor` beside
  `metadata.lock`, written under the metadata lock by temporary file, fsync and
  rename; the recorded `connectors.clock.LocalClockFloor` `s:registry` advances only
  to a sample more than 60 s past it, and an unchanged floor is not re-recorded. A
  read invoke appended 4 floor events of 7 before; now none within 60 s of the last
  recorded floor. The regression check is unchanged: a sample below the higher of
  the file and the recorded floor is refused. Migration: none. A store without the
  file (every existing store, on its first command after the upgrade) treats the
  floor as the recorded value plus 60 s, so a command within 60 s of the last one
  before the upgrade answers `metadata_unavailable`; a deleted or corrupt
  file does the same. `connectors.clock.RegistryClockFloorFile` models the file.
- ESS 0.53.0 (from 0.52.0) and AEP 0.68.0 (from 0.65.0): the seven ESS crates, the pinned
  toolchains and the planning store's `protocols` pin; 23 compatible crates.io updates
  (among them tokio 1.53.2, jsonschema 0.58.5). uuid stays at 1.26.1: 1.27.0 requires
  rustc 1.89 and the MSRV is 1.88.0. The generated CLI contract is
  byte-identical under 0.53.0. `ess generate cli` now writes only into output it owns:
  a fresh checkout enrolls `apps/connectors-cli-contract` once with
  `ess generate output adopt` before regenerating (`docs/development.md`); the gate's
  `cli --check` needs no enrollment. The metadata mutation emitter fills the
  `ess-mutation-manifest/4` fields ESS 0.53.0 added, unset, since it writes `/2`.
- A metadata open no longer copies every recorded history beside the Entity Runtime
  complete snapshot it replays; the records are moved out of the snapshot. Peak RSS
  of `read_invoke_cost_by_store_size` (release build, 5 read invokes) fell from
  696 MB to 645 MB at 601 events and from 1,468 MB to 1,371 MB at 1,201 events
  (#103). The rest of the peak is Entity Runtime's verified model, its complete
  snapshot and Eventlog's verified blobs, held once by each open handle.
- The owner process limits glibc to one malloc arena (`mallopt(M_ARENA_MAX, 1)`)
  before it starts any thread, on Linux with glibc; elsewhere nothing changes. Each
  metadata handle runs its own worker threads, and each thread's arena kept what it
  freed. The CLI clears the owner's environment, so `MALLOC_ARENA_MAX` never reached
  it. With the owner's setup applied, peak RSS of `read_invoke_cost_by_store_size`
  fell from 644–785 MB to 557–588 MB at 601 events and from 1,363–1,538 MB to
  1,024–1,118 MB at 1,201 events (3 runs each). That process plays both CLI and
  owner; a real owner process was not measured (#103).
- A read the provider refuses at dispatch now says why: `connectors.cli.Failure` gains the
  optional `service_reason`, beside `service_code` (or on a provider `forbidden`), so a
  Confluence `unauthorized` names `Unauthorized; scope does not match` and a missing token
  scope is told apart from a wrong path. Only the catalog provider supplies one, and only
  from the top-level `message`, `error_description` or `error` string of a JSON refusal
  body; never a header. It is at most 256 bytes, cut back to a whole word, and withheld
  whole when it holds a control, format (Unicode Cf, the TAG block included) or other
  invisible character, an `@` (no email address is carried), a credential-like marker
  (`authorization`, `bearer`, `token=`, …), a token-like run or word, a piece of the
  credential value the adapter derived and sent (checked by the adapter), or a piece of
  the call's own protected document (checked again by the host). Guarded writes and
  connection probes carry none. The private adapter `failed` reply gains the matching
  optional `reason`, allowed only on a failed `invoke`; an owner that predates it refuses
  such a reply. See `contracts/cli/v1alpha1/semantics.md`.
- A catalog read answered `429` honours `Retry-After`: when the header names a delay
  (delta-seconds, or an HTTP-date rounded up to a whole second) and the wait, a second
  request as long as the first one took and a 500 ms margin all end before the
  invocation deadline, the provider waits and sends the read once more, never a third
  time, bounding it by the deadline less the margin (if it does not finish, the first
  `rate_limited` refusal and its delay stand), so a page walk over Jira, Confluence, HubSpot, Zendesk or Google no longer
  fails at the first rate limit. Otherwise, and after a second `429`, the failure
  carries the new optional `connectors.cli.Failure.retry_after_seconds` beside
  `service_code: rate_limited`, so the caller can wait; its absence means the provider
  named no delay the engine could read (no header, another form, two `Retry-After`
  lines that disagree, or more than 4294967295 seconds, which the host also drops when
  a child reports one). The HTTP transport now combines a response's repeated field
  lines into one value joined by `, ` (RFC 9110 §5.3) instead of keeping the last;
  identical repeats count once. Guarded writes and their preflight reads are never sent again
  and carry no delay; a write answered `429` stays `unknown`. The private adapter
  `failed` reply gains the matching optional `retry_after_seconds`, allowed only on a
  failed `invoke` beside `provider_rate_limited`; an owner that predates it refuses
  such a reply.
- An `operations invoke` of a read on a connection whose validation evidence expired,
  while its credential is intact (`connections status` says `pending`), now answers
  `not_granted` at `admission` with `next_action: revalidate_connection` instead of
  `repair_connection`: `connections revalidate` renews the evidence with no credential
  re-entry and the same invoke then succeeds. The invoke still does not revalidate on
  its own. `connectors.cli.NextAction` gains `revalidate_connection`. A credential the
  provider refused or that expired, and a credential below an operation's scopes, keep
  `repair_connection`; consumer launch on lapsed evidence keeps `unavailable`. Catalog
  provider evidence lasts the `auth` object's `evidence_lifetime_ms` (60 s by default;
  `docs/local-catalog-provider.md`). Migration: a client that matches `next_action`
  exhaustively adds the new value.

### Tests

- `read_invoke_cost_by_store_size` reports `peak_rss_mb` per store size, each size
  measured in its own run of the test binary, since a process's peak resident set
  only rises. `CONNECTORS_STORE_COST_INVOKES` sets how many invokes follow the one
  that starts the owner (default 5); `0` profiles one open and one read invoke.
  `CONNECTORS_STORE_COST_OWNER_ALLOCATOR` applies the owner's allocator setup to
  the measuring process.
- `the_owner_allocates_from_one_arena` starts eight threads after the owner's
  allocator setup in a fresh process and counts arenas from `malloc_stats`. With the
  setup, no new arena is created; with glibc's default, eight are.
- Two disposable-custody CLI cases drive an adapter's own `identity_mismatch` through the
  production CLI, owner and a fixture adapter child. During an upgrading
  `connections revalidate` it answers `identity_mismatch` with `next_action`
  `create_connection` and leaves the connection's revision and state unchanged; outside
  an upgrade it answers `repair_connection` and the connection requires reauthorization.
  Until now only the CLI's mapping of a hand-set flag and the registry were covered.

## 0.30.0 — 2026-10-06

### Added

- A connection follows a configuration upgrade of its instance without credential
  re-entry. `connections revalidate` on a connection whose binding names an older
  configuration revision validates the credential already in custody with the new
  provider and publishes the connection under the configured revision when the
  provider authority and profile declaration are unchanged and the provider answers
  the recorded identity. Its instance moves to that revision; every other connection
  of the instance keeps its own until it is revalidated. A rebuilt bundle no longer
  needs a new instance id and a fresh credential.
- `connectors.auth_bindings.Connection` gains the optional `configuration_revision`,
  recorded while a connection's revision differs from its instance's.
- Catalog profiles take an optional `auth.access` read that validation makes after the
  identity read. A `401` or `403` answer refuses the connection as `insufficient_scope`
  instead of connecting it; the Confluence guide declares a v2 page read, because a token
  whose scopes pass the v1 identity read but not the v2 page reads connected as `ready`
  and then answered `unauthorized` with `next_action: repair_connection` on every read
  (#102). Configurations without `access` keep their revision.
- Zendesk `tickets.incremental` accepts `per_page` (1 to 1,000). A full page of 1,000
  tickets can pass the 4 MiB provider response bound and was refused as `capacity`; a
  smaller page keeps a long export walkable. The pinned Zendesk document leaves the
  parameter out of the ticket export, so it is added by a cited amendment,
  `adapters/zendesk/upstream/zendesk-support.amendments.json`; the pinned bytes and their
  digest are unchanged.
- `connectors-build catalog --amendments <file>` applies a `connectors-source-amendments/1`
  file: optional query parameters a vendor documents but its pinned document leaves out,
  bound to the source's SHA-256 and recorded in the bundle's source record.

### Changed

- `connections revalidate` on a connection whose provider authority or profile
  declaration changed still answers `lifecycle_conflict`, now with `next_action`
  `create_connection` instead of `retry_status`: only a new connection helps. Any profile revision change refuses, a
  minimum-scope change included. A different identity answered during an upgrade
  answers `identity_mismatch` with `next_action` `create_connection`, because repair
  refuses the changed binding; outside an upgrade it keeps `repair_connection`.
  A credential the new provider refuses during an upgrade also names
  `create_connection`. None of these invalidates anything. An upgrade advances the
  connection's public revision, because its binding changed.
- `connections revalidate` no longer answers `description_unavailable` before the
  adapter's first launch under a changed configuration. Admission checks the
  connection against the binding it was admitted under, and the request launches an
  on-demand adapter as it did before.

## 0.29.0 — 2026-10-06

### Added

- Catalog provider authentication scheme `oauth2_client_credentials`: the stored
  `{client_id, client_secret}` is exchanged with the client-credentials grant and the
  configured `requested_scopes` at `token_url`, and the access token is sent as
  `Authorization: Bearer`. There is no refresh token, so nothing is refreshed or rotated;
  an expired access token is requested again. `docs/catalog-zendesk.md` declares
  `zendesk.oauth` with it, because Zendesk retires API tokens on 2027-04-30.

### Fixed

- Local metadata cost no longer grows with every recorded event: Entity Runtime 0.26.0 (from
  0.25.1) and the store opened with `CapturePolicy::ProviderTracked`, so reads and batches reuse
  the verified store while SQLite attests it unchanged. Per read invoke, release build: 302 ms at
  55 events, 1.3 s at 601 and 2.3 s at 1,203 (was 578 ms, 12.4 s and 40.2 s), so
  `connections revalidate` and invokes on a grown store no longer pass the 30 s deadline as
  `outcome_unknown`. Every open still verifies the whole store.

## 0.28.0 — 2026-10-05

### Changed

- ESS 0.52.0 (from 0.45.0): the seven ESS crates, the pinned ESS toolchain and the CLI
  contract generated from it. The local metadata authority's synthesized conformance suite
  has 290 scenarios instead of 289: ESS now synthesizes
  `ReviseLocalApprovalPolicy/outcome/exhausted` (beyond10x/ess#251), which the host
  already answers with `RevisionExhausted`.
- Business input with a duplicate object key (`--input-json`, `--input-stdin`,
  `--input-file`) is now refused by the generated CLI decoder as `cli_dynamic_input`
  instead of the owner's `invalid_input` Failure. Exit code 2, empty stdout and no dispatch
  are unchanged. CLI scenario C05 says so.

### Compatibility

- A caller that matches the error code of a duplicate-key refusal must accept
  `cli_dynamic_input` with empty data where it read `failure` with `data.code =
  invalid_input`. No configuration, stored metadata or adapter changes.
- Install ESS 0.52.0 (`b10x upgrade`) or select it with `--ess`/`CONNECTORS_ESS`; the gate
  refuses another version. AEP stays at 0.65.0.

### Verified

- The repository gate with `--msrv` (Rust 1.99.0, 1.88.0 and 1.91.0; ESS 0.52.0, AEP 0.65.0)
  passed: 1289 tests passed, 0 failed, 65 ignored.
- Website typecheck, build (494 public files audited), reference check (45 contract and 100
  reference pages, no drift) and the 15 example tests passed.

### Limits

- No provider, operation or runtime surface is added. MCP delivery, Entity Runtime issue
  51, live Zendesk evidence and the remaining provider plan stay open, as in 0.27.0.

## 0.27.0 — 2026-10-05

### Added

- `datasource.websearch/v1alpha1`, a provider-independent websearch family:
  `websearch.search`, `websearch.fetch` and `websearch.crawl`, all reads. Every
  result states `complete`, `truncation` and `provenance` (instance, profile,
  `received_at`) and bounds each `content`. Modelled as ESS domain
  `connectors.websearch`.
- The `tavily` adapter binds the family as profile `tavily/2026-10` against
  Tavily's pinned OpenAPI document. Credential profile `tavily.api-key` is
  checked with `GET /usage`, which spends no search credit. Setup is in
  `docs/local-tavily.md`.
- `AuthenticatedHttp::post_json` sends a read the provider serves as a POST
  without a write approval. `ScopedHttp` admits it only for the paths an
  adapter's composition fixes, with a 64 KiB request body limit and a 180 s
  timeout ceiling, under the same authority, no-redirect and response bounds as
  `get`. The rule is part of `auth.capability/v1alpha1`. The catalog engine's
  GET-only read rule is unchanged.

### Compatibility

- `post_json` has a default that answers unavailable, so existing adapters
  build unchanged. No configuration changes for existing adapters.

### Verified

- Eight Tavily protocol tests run against a local fake server, covering the
  mapping, refused parameters, byte bounds, error classification and that the
  key appears in no error.
- A live run through the local CLI stored a Tavily key over stdin and answered
  `websearch.search` and `websearch.crawl`, including revalidation after the
  connection's 60 s evidence lifetime. `websearch.fetch` ran against the fake
  server only.

### Limits

- Tavily exposes no account identifier: two keys are not told apart, and a
  repair cannot detect a key from another account. Every read spends credits.
- Tavily gives no page title for `fetch` and `crawl`; `title` is null there.
- Adapter-owned models are still named `connectors_<owner>.<domain>`; the
  rename to `connectors.<owner>.<domain>` is planned, not done.

## 0.26.0 — 2026-10-05

### Added

- The catalog provider reads Zendesk Support: `tickets.incremental`, `users.incremental`
  (cursor-based incremental exports by `start_time`), `organizations.incremental` (the
  time-based export; the pinned document has no cursor export for organizations),
  `ticket.show`, `user.show`, `organization.show` and `ticket.comments` (paged by
  `page[after]`), from the pinned Zendesk Support API document, with an API token as HTTP
  basic `<email>/token:<token>` (profile `zendesk.basic`, identity `zendesk.user` from
  `GET /api/v2/users/me`). See `docs/catalog-zendesk.md`.
- The catalog inventory follows a parameter's local `$ref` to
  `#/components/parameters/<name>`, and reads an exploded `deepObject` query parameter over
  scalar properties as one `name[property]` parameter per property. No other committed
  bundle changes.
- `connectors-build redact` writes a vendor document with example credentials, real-looking
  email addresses and phone numbers replaced (rule `upstream-redaction/2`); the gate refuses
  a redacted pinned source whose digest drifted or that the rule would still change. The
  Zendesk document is pinned redacted.

### Specification

- MCP contracts with document cases, checked by the repository gate: outbound invocation
  results, inbound capability projection, outbound credential lifecycle, inbound mutation
  replay, local composition provenance, and the selected local CLI spelling with its
  static discovery inventory (`docs/local-mcp-cli.md`). None of them is a runtime: the
  CLI has no MCP server, adapter configuration or connection, and compatibility metadata
  stays `mcp: deferred`.

### Compatibility

- No configuration or bundle changes for existing providers. The other committed bundles
  are byte-identical under the new parameter `$ref` and `deepObject` handling.

### Limits

- Zendesk has not been run against a live account. Every read was verified against a local
  HTTPS fixture with synthetic records only; the API-token basic header follows Zendesk's
  guide and is unconfirmed live. Whether organization export pages overlap at their
  `end_time` boundary, and which ticket changes move a ticket into the export, are unchecked.
- The provider does not walk pages, bound `per_page` or `page[size]`, or retry on `429`.
  35 Zendesk operations with `deepObject` parameters stay unsupported; none is shipped.
- MCP delivery, Entity Runtime issue 51, sustained-read acceptance and the remaining
  provider plan stay open.

## 0.25.1 — 2026-10-02

### Fixed

- PostgreSQL SQLSTATE `0A000` now returns `unsupported` instead of `unavailable`.
  Neighboring custom SQLSTATE values retain their existing classification.
- The Google export test fixture flushes its TLS response before closing, fixing
  intermittent truncation at the 4 MiB acceptance boundary. A bounded TLS
  regression detects the missing flush; production response limits are unchanged.

### Verified

- Six real PostgreSQL 17.6 cases cover saved-credential restart, incident reads,
  result bounds, read-only refusals, native invocation-drop cancellation and
  local lifecycle controls. Five use the production CLI; cancellation invokes
  the production adapter directly.
- Four new k3s v1.31.5 cases cover reads across restart, RBAC denial versus empty
  results, continuation scope/revision binding and lifecycle controls. Four
  existing CLI journeys also passed separately.
- All eighteen current GitLab catalog reads returned HTTP 200 in the dedicated
  sandbox, followed by saved-credential reuse across an owner restart. Tags,
  releases and deployments returned empty lists. This replay made no provider writes.
- Catalog acceptance covers ten logical obligations and fifteen historical
  lifecycle/mutation variants, including uncertain effects, approval spend,
  owner recovery and post-effect revocation. Exact-file fault injection exercises
  settlement failure. Production CLI invocations establish original effects;
  some settled replay observations use a same-image host-library helper.
  Results span multiple runs with documented unchanged-source reuse.
- The ignored-test runner classifies these additional provider cases, excludes
  subprocess helpers and reports their Docker, Kubernetes and seccomp prerequisites.

### Limits

- The first GitLab revalidation refused before a later explicit retry succeeded;
  its cause remains unexplained. Empty-list observations do not establish
  nonempty payload behavior.
- PostgreSQL acceptance used plaintext loopback, not TLS. Native cancellation
  timing is a fixture observation, not a universal deadline. Kubernetes
  acceptance does not establish SSAR or remaining execution/Helm workflows.
- Catalog fault cases require Linux x86_64 seccomp user notifications. The
  fixture's revoked-path restoration control is a read-only fsync, not a
  production recovery write. These checks do not claim every variant ran on
  one final executable or establish all failure-cleanup paths.
- The registry-clock candidate was rejected and reverted: it broke the
  same-millisecond revision fence and failed the store-size cost bound.
  Production clock behavior is unchanged. Entity Runtime issue 51, sustained-read
  acceptance, MCP delivery and the remaining provider plan stay open.
- The browser connection-count and missing pre-handshake adversary fixture
  observations recorded in 0.25.0 remain open; this release does not claim a
  passing complete ignored suite.

## 0.25.0 — 2026-10-02

### Added

- `connectors-build ignored` inventories compiled ignored tests, classifies their
  prerequisites and reports executed, failed and skipped cases. Disposable
  fixtures are selected by default; live-provider and timing tests require
  explicit family selection. `--required` fails on missing prerequisites.

### Fixed

- Timed-out metadata work retains the lifecycle lock until its worker has
  finished. Cleanup runs outside the caller's destructor, preserving bounded
  return while preventing a second owner from racing an unfinished batch.
- SQL test fixtures recognize PostgreSQL cancellation requests separately from
  authenticated sessions, retaining exact session counts and rejecting malformed
  control traffic.

### Limits

- Metadata operation cost still grows with event-store size. This release does
  not resolve Entity Runtime issue 51 or complete sustained-read acceptance.
- Provider acceptance and MCP delivery remain work in progress. A skipped
  ignored test is reported as missing evidence, not as a passing provider check.
- The first disposable-suite run exposed an existing browser connection-count
  assertion failure and a missing pre-handshake adversary binary. The command
  reports both and exits unsuccessfully; this release does not claim that all
  ignored fixtures pass.

## 0.24.0 — 2026-10-02

### Added

- Catalog selections can withhold a declared parameter (`withhold` in `operations.json`): the
  operation no longer declares it, `operations describe` does not list it, and an input carrying it
  is refused as `invalid_input` before any request.
- `setup init` with an existing configuration and no metadata database creates the state and
  answers the new disposition `state_initialized`. An existing configuration is never rewritten and
  an existing database is never touched.

### Changed

- GitLab `commits.list` withholds `pagination` and its keyset cursor `page_token`: both are now
  refused as `invalid_input` (they were sent to GitLab before). The provider pages by
  `page`/`per_page` only.

### Compatibility

- A catalog provider binary older than 0.24.0 refuses a GitLab `operations.json` that uses
  `withhold` (selections reject unknown fields). Keep the binary and the selection file at the same
  release.
- Every GitLab catalog configuration's revision changes with the new selection; cached operation
  descriptions go stale and are refreshed by `operations describe`.

## 0.23.0 — 2026-10-01

### Added

- GitLab catalog read `deployments.list`: a project's deployments, each with its `environment.name`
  and the deploy job as `deployable`, filtered by `order_by`, `sort`, `updated_after`/`updated_before`,
  `finished_after`/`finished_before`, `environment` and `status`, paged by `page`/`per_page` (1–100).
  It needs only `read_api` and comes from the pinned GitLab document already in the bundle.

### Changed

- A metadata write that a concurrent commit changed under now fails with `revision_conflict`
  (`stage = publication`, `next_action = retry_explicitly`; nothing was written) instead of
  `metadata_unavailable`. That covers connections and the approval key and policy stores. Guarded
  writes keep their own rule (`next_action = retry_status`). An unreadable store still answers
  `metadata_unavailable`.

### Fixed

- The gate no longer hands its checkout-local temporary directory to cargo and the compiler wrapper,
  so sccache starts from a checkout with a long path. Test binaries get that directory through a Cargo
  runner keyed to the host triple, which a user's own runner for that triple does not override.

### Limits

- Values outside a pinned enum and strings that are not date-times are still sent to GitLab rather
  than refused locally.
- Build scripts get the caller's `TMPDIR`; on Cargo older than 1.89 doctests do too.
- A non-host build target (`CARGO_BUILD_TARGET`) bypasses the gate's runner; the gate and CI set none.

## 0.22.0 — 2026-10-01

### Added

- GitLab catalog reads `commits.list` (one ref's commits, filtered by `ref_name`, `since`, `until`,
  `first_parent`, `path`, `author` and more, paged by `page`/`per_page` with `per_page` 1–100) and
  `repository.compare` (`from`, `to`, `straight`; not paged). A compare GitLab cut short answers with
  `"compare_timeout": true`, which the caller reads to tell it from an empty compare. Both need only
  `read_api`, and both come from the pinned GitLab document already in the bundle.

### Fixed

- A `^C` that flushes typed terminal input before it is read is reported as interrupted, not as
  invalid input. An empty read after `poll` now waits again within the deadline on the terminal,
  standard input and document reads.
- The owner-socket tests reach the socket through a descriptor on the state directory, so the
  test suite and the gate pass from a checkout with a long path, such as a managed worktree.

### Changed

- The CLI specification declares the owner handshake frames: the greeting the CLI sends, the
  owner's reply and the fallback build request, each with its `kind` tag, UUID fields and a
  64-character lowercase-hex build digest. Contract citations point at the current lines. No
  generated CLI contract byte changed.

### Limits

- `commits.list` supports offset paging only; `pagination=keyset` is passed to GitLab unchanged and
  is not supported, because the provider does not follow GitLab's `Link` header.
- Values outside a pinned enum and strings that are not date-times are sent to GitLab rather than
  refused locally.
- A compare body over the provider's 4 MiB response limit answers `capacity` with no body; walk
  `commits.list` to place commits between two tags.
- With `rustc-wrapper = "sccache"` and no sccache server running, the gate from a long checkout
  needs `RUSTC_WRAPPER=` set empty.

## 0.21.1 — 2026-10-01

### Fixed

- `npm run build` in `website/` passes again with the pinned ESS 0.45.0. Its examples step built the
  example model from every domain, and the CLI domain's `connectors-local/1` enum variant is not a Rust
  identifier for the ESS Rust target (failing since 0.18.0). The example model now holds only the domains
  the examples read and their references; wire values are unchanged.
- The repository gate synthesizes the website example model for Rust and web, so a refusal like this one
  fails the gate and CI.

### Limits

- ESS's Rust generator ignores `code:` on enum variants; the WASM example build still runs only in
  `npm run build`.

## 0.21.0 — 2026-10-01

### Added

- Google providers for the catalog: `google-drive`, `google-slides`, `google-calendar` and
  `google-gmail`, compiled from Google Discovery documents pinned from
  `googleapis/google-api-go-client` (BSD-3-Clause). Reads: Drive about, files, export and
  changes; Slides presentations and pages; Calendar calendar list and events; Gmail profile,
  messages, threads, history, labels and attachments. Guarded writes: Drive metadata create,
  update and copy; Slides create and batchUpdate; Calendar insert, patch and delete; Gmail drafts
  create and send (no direct `messages.send`). Guides: `docs/catalog-google-*.md`.
- `connectors-build discovery` projects a Discovery document into OpenAPI 3.0.3, refusing every
  construct outside its rule table by JSON pointer; `connectors-build catalog --derived-from`
  records the derivation in the bundle.
- Auth scheme `oauth2_refresh`: the stored entry is `{client_id, client_secret, refresh_token}`,
  exchanged for an access token per call and cached in memory. `connections connect
  --credential-file <Google Desktop client JSON>` obtains it by browser consent (loopback redirect,
  PKCE S256); without a terminal the consent address is printed as `connectors: consent-url <url>`.
- Catalog selections: query parameters declared as form-exploded arrays take a JSON array (one
  pair per element); `required` marks parameters a provider needs; `rate_limit_reasons` reports a
  quota 403 as `rate_limited`; `body_keys` closes a write body.

### Changed

- An unauthorized `operations invoke` of a read reports `repair_connection`; connect, repair,
  revalidate and guarded writes keep their previous next action.
- An empty text response body is `""`, not `null`.

### Compatibility

- Every GitLab, Jira, Confluence and HubSpot bundle is rebuilt, so their configuration and descriptor
  revisions move: copy the new `configuration_revision` into the adapter entry, connect an
  instance that was already connected under a new instance id, and issue write approval policies
  again.
- A repeated query parameter still accepts the comma-joined string form.

### Limits

- A Google OAuth app in Testing issues refresh tokens that expire after 7 days.
- The engine does not check enum values (for example Calendar `sendUpdates`, Gmail `format`).
- Drive `files.update` on a shared-drive file is not supported yet.
- Not run against live Google yet; the live read of a deck waits on a Desktop OAuth client.

## 0.20.0 — 2026-09-30

### Added

- A catalog native configuration accepts an optional `request_prefix` naming the API-gateway
  part of `api_base` (for example `/ex/jira/<cloud id>`), so service-account API tokens connect
  Jira and Confluence through `https://api.atlassian.com/ex/<product>/<cloud id>/…` with the
  `atlassian.basic` profile (verified live for Jira). Configurations without it keep their
  revision.
- `adapters list` and `operations list` page with `--limit`/`--cursor` and answer `next_cursor`.
  A cursor is bound to the list's source, the adapter and the page limit, expires after 300 s,
  and answers `stale_cursor` once the list changes.

### Changed

- Catalog parameters are declared with their pinned document's type: integers take a number or
  its decimal string, booleans `true`/`false`, strings any string or an integer; other values,
  and non-integer numbers for typed parameters, are refused as `invalid_input` before any
  request. Bundle digests and every catalog provider's descriptor revision change; approval
  policies bound to an earlier revision must be set again.
- A connect, repair or revalidation the owner definitely failed answers the owner's code
  (`unavailable`/`timeout`) at `dispatch` with `retry_explicitly` instead of `outcome_unknown`;
  `outcome_unknown` remains for any reply that is missing, cut short or malformed, and for a
  revalidation the owner stopped waiting for.
- An operation id the adapter does not expose answers `not_found` on describe, invoke and
  approvals prepare; refusals are decided in the order existence, grant, revision. `operations
  describe` checks the profile grant and the id format like invoke, and `operations list` hides
  operations whose profile is not granted.
- The legacy `describe`, `invoke` and `serve` commands accept `--output` before the command word;
  their parse errors are the fixed `cli_parse` refusal (exit 2) and never echo arguments.
- `setup check` reports `next_action: none` for ready metadata; an unknown adapter alias answers
  stage `admission` on every adapter command.
- The CLI contract states the `ess-cli/1` parser and input codes, where the JSON decoder's
  recursion limit takes over from the owner's depth bound, which commands read the business
  document before the alias, `stale_cursor` and pre-publication connect rows, and a 128-byte
  selector bound.

### Compatibility

- Every catalog provider's descriptor revision changes with the typed parameters: cached
  operation descriptions go stale and are refreshed by `operations describe`, and approval
  policies bound to the previous revision must be set again.

## 0.19.0 — 2026-09-30

### Added

- The catalog provider reads HubSpot CRM records: `objects.list` (one object type, paged by
  `after`) and `object.get`, from the pinned CRM Objects `2026-09` document, with a
  private-app access token as a bearer header (profile `hubspot.private-app`, identity
  `hubspot.portal` from the account details). No time filter: search is a POST, which the
  engine does not admit as a read. See `docs/catalog-hubspot.md`.

## 0.18.0 — 2026-09-30

### Added

- The catalog provider reads Confluence Cloud: `pages.changed` (pages newest first by
  modification date, walked to a cutoff), `space.pages`, `page.get` (body in storage
  format) and `page.comments`, from the pinned REST v2 document; `limit` is bounded to
  1–250. See `docs/catalog-confluence.md`.
- Catalog bundles record each operation path below its document's server path; a path or
  operation that declares its own `servers` is named unsupported.

### Changed

- **Breaking:** Jira and Confluence share one auth profile. The Jira profile `jira.basic`
  (identity kind `jira.user`) is now `atlassian.basic` (identity kind `atlassian.account`).
  A configuration that names `jira.basic` must name `atlassian.basic` and connect again.

## 0.17.0 — 2026-09-30

### Changed

- The local owner exits after 10 minutes with no connected client and no work in flight.
  An idle adapter child, an empty recovery sweep or recovery that settles nothing do not
  keep it alive; an attempt that cannot settle stays pending for the next owner. The next
  command starts a new owner, and a command whose connection the exiting owner closes
  starts over instead of failing.
- A provider's refusal of a guarded write reports stage `dispatch` with
  `request_permission` (403) or `none` (404/410); the catalog provider keeps the refused
  status (400/409/412/422 `invalid_input`, 401 `unauthorized`). A host refusal before
  anything was sent reports `admission`. A write whose effect may have happened is never
  offered `retry_explicitly`.
- A provider timeout after the request was sent (including while its answer was being
  read, and on a connection probe), a database statement timeout and the database
  connection limit report `dispatch` / `retry_explicitly`; the host's own deadlines and
  limits stay `admission`.
- The ESS pin moves to 0.45.0 with the `ess-*` libraries. The local metadata conformance
  suite runs 289 scenarios (285 on 0.40.0): it gains 5 wrong-state scenarios and loses
  `ReviseLocalApprovalPolicy/outcome/exhausted` to an ESS-SYNTH-003 refusal present since
  ESS 0.43.0 (beyond10x/ess#251); a host test now checks that outcome.

### Compatibility

- A binary older than this release cannot read a write-attempt record that stores a
  provider refusal, nor an adapter child's `provider_timeout` / `provider_capacity`
  reply. Records it wrote itself still replay.

## 0.16.0 — 2026-09-29

### Added

- The catalog provider accepts an HTTP basic authentication profile: `auth.scheme: basic`
  with `account_label`, and a credential document `{"account", "token"}` entered through
  `--credential-file` or `--credential-stdin`. The provider sends
  `Authorization: Basic base64(account:token)`. Token configurations serialize as before,
  so existing configuration revisions do not move.
- The CLI refuses an owner process that runs a different executable build with
  `owner_build_mismatch` and next action `stop_owner`, including an owner from before
  this handshake. It never stops or replaces the owner itself. A same-build owner at
  capacity still answers `capacity`.
- The shipped GitLab catalog selection adds `projects.list`, `tags.list`,
  `releases.list` and `project.events`, paged by `page`/`per_page`.
- The catalog provider reads Jira Cloud: `issues.search` (JQL, `nextPageToken` paging),
  `issue.comments` and `issue.changelog`, from the pinned platform REST v3 document with
  HTTP basic auth; see `docs/catalog-jira.md`.
- Catalog selections can bound a query parameter
  (`bounds: {"<param>": {"minimum": n, "maximum": n}}`); the shipped GitLab list reads
  bound `per_page` to 1–100 and refuse other or non-integer values as `invalid_input`
  before any request.

### Changed

- A local process replays its metadata store once and then reads back only what was
  appended, instead of replaying every recorded event on every open and write. A read
  `operations invoke` does one full replay instead of eleven; on a 600-event store the
  median per-invoke time fell from 26.1 s to 5.5 s (release build). Per-invoke time still
  grows with the store inside Entity Runtime batch execution.
- `setup init` writes `connectors-local/2`, so an adapter entry that selects its private
  protocol passes `setup check`; existing `connectors-local/1` files load unchanged. The
  postgres and kubernetes guides add `private_protocol = "connectors-private/1"`.
- `invalid_configuration` for a `connectors-local/1` entry carrying `private_protocol`, or a
  `connectors-local/2` entry lacking it, names `configuration_format` and the first such
  entry's `instance_id` in its error data, on every command except `setup init`.
- A provider's own refusal of a read (upstream 403, 404 or 410) is reported at stage
  `dispatch` instead of `admission`. Refusals the host or an adapter raises from its
  configured scope still read `admission`. Adapter children send the new private-protocol
  failure `provider_forbidden`, which a host older than this release cannot read.

### Tests

- The repository gate runs the local metadata authority's synthesized conformance suite
  against the definitions the host embeds: 285 scenarios, all passed, none unsupported
  (previously 212 passed and 73 unsupported, 71 of them kernel invariant violations
  caused by placeholder inputs).
- `PrepareAttempt`, `ReserveKey`, `RecordApprovalRedemption` and `AcknowledgeAnchor`
  declare `fixture_inputs`; the conformance target supplies each named fixture and
  refuses an unknown name as an error rather than a default.
- A kernel invariant violation, or an invariant the kernel cannot observe, during a
  conformance run now fails the scenario instead of counting as unsupported.
- The mutation audit of the component kills 176 of 176 live mutants (88 stillborn).

### Specification

- The `credential_evidence` admission and read-use views expose `request_id`,
  `operation_ref`, `connection_ref`, `custody_version_ref` and `publication_fence`.

## 0.15.1 — 2026-09-29

### Fixed

- After a read use's expiry was recorded, every clock-only observation failed with
  `metadata_unavailable`: `connections status`, `connections list`, and the observation
  before `revalidate` and `operations invoke`. The observation check compared the SQL
  projection, which drops expired read uses and cursors, with the full Entity Runtime
  state. It now makes the same exception the write path already made. The defect came
  in with the Entity Runtime metadata authority in 0.12.0.

### Tests

- `observation_after_a_recorded_read_use_expiry_is_admitted` reproduces the failure.
- `the_same_identity_connects_again_after_revoke` pins that revoke ends one connection,
  not the identity.

## 0.15.0 — 2026-09-29

Hardened with six ESS hardening techniques and a design review of the 13 domains the
host runs on Entity Runtime. Constructs ESS or Entity Runtime cannot yet express are
filed as beyond10x/ess #231-#237 and stay host-enforced.

### Fixed

- Credential custody addresses the `login` Secret Service collection by its object
  path. It read the desktop's `default` alias and required it to resolve to `login`,
  which forced changing a setting every other application depends on. The alias is
  now never read or changed.
- A connection-material retirement batch sorts tied deadlines by version, so the same
  16 rows are chosen every time.
- `clock_exchange_precedes_leases_and_policy_is_rechecked_after_network` sets its own
  clock query timeout and observation width; under load its contended metadata write
  outlasted production's 2 s and 4,000 ms and the test failed with `Unavailable`.

### Specification

- The shared system and the Kubernetes adapter move to source format `ess/15`.
- Guards the host already enforced are now declared and enforced by Entity Runtime:
  a clock floor or registry epoch never goes lower, an approval policy revision is a
  compare-and-set that advances, an issuer revision advance is a compare-and-set to a
  fresh revision, a binding publication refuses a stale publication fence, an
  acquisition completion refuses a result for another target, a required-approval
  dispatch needs its captured subject, a dispatch refuses a generation other than the
  admitted one.
- Creating and updating commands store the inputs they carry (`sets:`) instead of
  leaving the host to choose those fields.
- Entity invariants for the audit anchor, attempt and reservation settlement,
  approval subjects and fingerprints, key validity bounds, cursor page limit, policy
  revision and operation bounds, and credential byte size.
- Views publish the state and fields a conformance suite needs to see; before
  integration, mutation testing killed 122 of 122 mutants against them.
- A `LocalHost` actor in each of the 12 domains the host runs names who may send each
  command.
- A Kubernetes cluster partition declares `namespace: null` with
  `presence: null_when_absent`.
- The three design documents that said twenty entities, no CLI persistence entity and
  no persistent clock record now match the specification.

### Tests

- New Entity Runtime tests for every declared guard and invariant, each seen failing
  with its rule removed.
- 13 metamorphic relations over the host (reopen, migration, replay, revoke isolation,
  refusal leaves views unchanged, namespace separation).
- A determinism test runs one command sequence twice and compares every decision.
- `connectors-build metadata-conformance` runs the component's synthesized suite and
  mutation emissions against the definitions the host embeds.
- A disposable-keyring test proves custody neither reads nor changes the `default`
  alias.

### Website

- `website/.npmrc` allows the git dependency for this project (npm 12 disables git
  dependencies by default).
- The realization example follows the current attempt model (`owner_nonce`,
  `publication_fence`, `request_fingerprint`, settlement fields, the unknown-attempt
  and missing-subject outcomes).

### Known limitations

- 70 synthesized scenarios whose inputs carry nested structs cannot run yet: synthesis
  fills those members with placeholders that the new invariants refuse (beyond10x/ess
  #234). The next release resolves them through fixtures.
- Five wrong-state scenarios on `CompleteAcquisition` and `PublishBinding` are not
  synthesized (ESS-SYNTH-003, #234).

## 0.14.0 — 2026-09-29

### Fixed

- `connectors --version` and `connectors -V` print `connectors <version>` and
  exit 0. They exited 2 with `cli_parse`, unlike every other Beyond10x CLI, which
  broke tools that detect an installed `connectors` by its version.
- Concurrent local writers — CLI commands, connection publication, repair,
  revoke and mutation preparation — wait up to 30 seconds for the metadata
  lifecycle lock, the bound SQLite's own busy wait already had. The approval
  policy and approval key leases and the custody writer locks read the same
  wait. It was two seconds; each writer holds the lock for its whole Entity
  Runtime replay and batch, so on a loaded host a writer queued behind a few
  others answered `metadata_unavailable` while the store was healthy. A holder
  that never releases is still refused, at the new bound.

### Changed

- The pinned tools are releases: ESS 0.40.0 and AEP 0.65.0, taken from `PATH`
  (the Beyond10x plugins install them). The source builds, build receipts and
  the local AEP findings patch are gone. Entity Runtime moves to 0.25.1 and
  Eventlog to 0.6.0; every other Rust dependency moves to its newest release,
  including reqwest 0.13 on rustls with `ring`.

### Compatibility

- Without a configured `ca_file`, HTTPS trust now comes from the platform verifier
  (the operating system trust store) instead of bundled webpki roots. A configured
  CA still replaces the built-in roots.
- `connectors-build toolchain` and `connectors-build aep-toolchain` are removed.
  Install ESS 0.40.0 and AEP 0.65.0 (`b10x upgrade`) or select them with
  `--ess`/`CONNECTORS_ESS` and `--aep`/`CONNECTORS_AEP`.

## 0.13.3 — 2026-09-27

### Specification

- 60 of the 99 open `UNMAPPED` markers are resolved: 11 declared from source, 9 decided, 4 deferred
  to named stories and 36 noted as constructs ESS 0.36 lacks. The 39 MCP markers stay, as
  `story:mcp-domain-model` requires.
- PublishBinding with decision allow on a Revoked connection answers `ConnectionStateConflict`;
  expiring an already Expired cursor answers the new `CursorStateConflict`.

## 0.13.2 — 2026-09-27

### Tests

- Tests hand subprocess and child-process bounds from the test: a preparation that fails only
  after its deadline is retried on a fresh child with a doubled budget and its discarded attempt
  is checked; a child honours a lock wait only from its own parent; keyring custody locks use the
  test-only wait; the terminal test gives its child 120 s and keeps its stderr. Production keeps
  its 2 s bounds.

## 0.13.1 — 2026-09-27

### Specification

- Every system under `ess/` and `adapters/*/spec/ess` declares source format `ess/14`.
- The ESS crates and the pinned ESS toolchain move from 0.35.0 to 0.36.0. No Rust API change was
  needed; the generated Entity Runtime definitions change only in their source and synthesis
  digests.
- `connectors.discovery_state`: publishing a view increments `last_generation` and replaces
  `publication_revision`; retiring a view or a collection replaces `publication_revision`
  (`contracts/discovery/resources/v1alpha1/semantics.md`). Each `ObservationChanged` names the state
  its transition enters instead of a generated value.

### Planning

- AEP moves from 0.60.0 to 0.61.1 for the toolchain, CI and the store's protocols pin. The local
  findings patch applies unchanged onto 0.61.1, which does not contain the correction.

### Tests

- `connectors-host` tests that contend on a lock or a recovery window bound it themselves: a frozen
  clock for the 250 ms audit recovery window and a test-only 120 s lock wait for the 2 s lifecycle,
  approval-policy and approval-key locks. Production keeps both bounds.
  `final_audit_recovery_preserves_every_live_business_result` is no longer ignored, and the gate no
  longer runs it alone. The library suite passed three of three runs at load average 25 to 37.
- New tests kill three model mutants: acquisition expiry, cursor expiry and key publication.

## 0.13.0 — 2026-09-27

The specification and the planning tools move to their newest releases.

### Specification

- Every system under `ess/` and `adapters/*/spec/ess` declares source format `ess/13`.
- `ess/13` requires an explicit source for every emitted payload field. 123 fields in `ess/domains`
  now map to their command input (`input.<field>`, 103) or are declared produced by the host
  (`{generated: true}`, 20). The generated Entity Runtime definitions drop the host-filled slots
  for those fields; all 55 commands remain.
- The ESS crates and the pinned ESS toolchain move from 0.31.0 to 0.35.0. No Rust API change was
  needed.

### Planning

- AEP moves from 0.59.2 to 0.60.0 for the toolchain, CI and the store's protocols pin. The local
  findings patch is rebased onto 0.60.0, which does not contain the correction. `aep --version` now
  prints `aep <version>`, and the toolchain check accepts it.

### Known limitations

- `connectors-host` `final_audit_recovery_preserves_every_live_business_result` fails on a heavily
  loaded machine at this release and at 0.12.0 alike; its recovery runs under a 250 ms bound.

## 0.12.0 — 2026-09-25

Local metadata has one authority. The host's registry, runtime stop state,
mutation attempts, execution audit and approval state are decided by the Entity
Runtime executor and recorded in Eventlog over SQLite; the SQLite file the host
reads is a projection of that record. This is milestone M7 of the ESS evolution,
`story:ess-evolution-er-metadata-adoption`.

### Metadata authority

- Every metadata write runs as an Entity Runtime command batch against an
  Eventlog SQLite provider. Existing stores migrate from metadata schema levels
  1–8 on first admitted write; the legacy source is retained for recovery and its
  digest is checked on every open.
- The ESS domains under `ess/` gain the typed homes the migrated records need, and
  `ess/components.yaml` names the component that owns them. The generated
  `crates/connectors-host/src/local/metadata/entity-runtime-definitions.json` is
  lowered from that model.
- A read-only observation rebuilds its view from the record outside the metadata
  lock and takes the lock back before it acts. When a writer advanced the
  registry clock in that window, the retry now rebuilds while holding the lock,
  so it cannot lose the same race again; before, four concurrent CLI reads could
  lose it eight times in a row and answer `metadata_unavailable`. The locked
  rebuild held the lock 172 ms on average and 254 ms at most in the Kubernetes
  CLI journey, against the unchanged 2-second lock bound.
- A SQLite sidecar (`-wal`, `-shm`, `-journal`) retired by another process between
  listing and checking reads as absent instead of refusing the open. Non-private
  files and symlinks are still refused.
- `connectors_core::read_json`, `canonical()` and `digest()` read and digest JSON
  numbers alike whether or not `serde_json`'s `arbitrary_precision` is enabled,
  which Entity Runtime turns on in every host build.

### Contracts

- The 15 authored scenarios under `contracts/operations/v1alpha1/scenarios`
  supply the inputs the M7 mutation model requires: `request_fingerprint`,
  `owner_nonce` and `publication_fence` on `PrepareAttempt`; `settled_at` and
  `terminal_result_json` on `AbortPrepared`, `RecordCompletion` and
  `RecordRefusal`; `terminal_result_json` on `RecordUncertainty`. Values take the
  shapes the host writes. No input was made optional in the model.

### Gate

- `final_audit_recovery_preserves_every_live_business_result` runs in its own
  step, alone and single-threaded, right after the workspace test lane. Its
  250 ms recovery window is a product bound, and parallel neighbours on a
  4-thread runner consumed it. The step is green only when exactly that one case
  ran and passed.
- The shared ESS boundary check accepts a root `ess/components.yaml` that owns
  only domains the model's manifest lists.

### Pins

- Entity Runtime 0.23.0 (`77aac6ea`), Eventlog 0.4.0 (`70096af8`) and ESS 0.31.0
  (`f7de9f82`); `Cargo.lock` holds one source of each.
- The planning check uses AEP 0.59.2 (`d3d80e9b`) with the retained
  findings patch, which 0.59.2 does not contain.

### Planning

- The planning store moved to Eventlog authority and then to `aep.project/3`, a
  tree store Git merges, rendered as `aep.planning-md/2`. Six review-body digests
  were rebound after those migrations had rewritten home paths and literals in
  the immutable review bodies they name.

## 0.11.0 — 2026-09-14

GitLab has one runtime. The catalog provider serves every operation the native
GitLab adapter carried, from the pinned OpenAPI document and a selection set
reviewed and shipped in the repository, and the native adapter is deleted. This
is the convergence `architecture-decision-record:declarative-http-provider-runtime`
asked for: no handwritten Rust per endpoint for an ordinary HTTP provider.

### Catalog provider

- The repository ships a reviewed selection set per provider under
  `adapters/catalog/providers/<provider>/operations.json`, referenced from a native
  configuration by `operations_file` (format `connectors-catalog-local/2`). The
  GitLab set exposes every operation the native adapter exposes: eleven reads,
  `merge_request.create`, `merge_request.update` and `merge_request.merge`;
  `adapters/catalog/tests/shipped.rs` refuses a set that resolves against the
  committed bundle without one of them.
- A guard carries a list of checks in its preflight and its postflight; each
  compares a JSON pointer in the observed body with an input reference or a
  literal. The merge precondition (open, mergeable, pinned head, pinned pipeline
  successful) is five checks in the selection rather than a Rust handler.
- A selection may declare `"response": "text"` for a read whose source declares
  JSON where the provider answers plain text, as GitLab does for a job trace;
  without it the bundle's declared 2xx media types decide.
- Against the live sandbox, all eleven GitLab reads, a guarded merge with one PUT
  and three guard refusals with none ran through the shipped set; see
  `docs/evidence/gitlab-sandbox-20260913/README.md`.

### Removed

- The native GitLab adapter: the `connectors-gitlab` crate under
  `adapters/gitlab/` with its v3 specification, generated tree, tests, native
  contracts and packaging realization. GitLab has one runtime, the catalog
  provider with the shipped selection set. `adapters/gitlab/upstream/` stays as
  the pinned source the bundle is compiled from.
- The v3 write generator in `crates/connectors-spec` (`src/v3.rs`,
  `tests/write_generation.rs`) and the `connectors.adapter/v3` spec kind; GitLab
  was its only consumer. The v2 generator keeps its tests against the frozen
  fixture `crates/connectors-spec/tests/fixtures/gitlab-v2.json`.
- The standalone GitLab service and its conformance slice: the catalog provider
  runs under the local CLI only, so `connectors-conformance`, `examples/` and the
  live acceptance recipe cover Kubernetes and PostgreSQL. GitLab acceptance is
  the sandbox record under `docs/evidence/gitlab-sandbox-20260913/`.
- `docs/local-gitlab-cli.md`, `docs/gitlab-generation.md` and
  `docs/gitlab-write-failure-matrix.md`; the four `/adapters/gitlab/contracts/*`
  website pages. The CLI binding steps now live in
  `docs/local-catalog-provider.md`.

### Changed

- The repository gate checks the `kubernetes` and `sql` descriptors and the
  `kubernetes`, `sql` and `catalog-provider` library boundaries;
  `connectors-build package` defaults to `adapters/catalog/realizations/local.json`.
- The website walkthrough validates its fixture against the catalog provider's
  declared `issues.list` and shows the provider's status, body and provenance.
- `adapters/catalog/tests/local_runtime.rs` carries the host-child checks the
  native adapter's suite held: spawn against the printed bootstrap, identity and
  scope probes, reads through the shipped set, exact-incarnation stop, and
  refusal of a changed artifact, bootstrap or trust root. The production CLI
  journeys (approval spend, settlement, owner crash, background recovery,
  revocation) that ran with the native adapter as the child are not yet re-run
  with the catalog provider; `story:catalog-cli-journeys` owns that.

### Planning

- `epic:retire-native-gitlab-adapter` records the convergence: GitLab served by
  the catalog provider only, the native adapter removed once every operation it
  carries runs through the catalog with equal or stricter guarantees.
  `story:remove-native-gitlab-adapter` is the deletion.

## 0.10.0 — 2026-09-13

GitLab merge-request create and update now run from the pinned OpenAPI document
through a generic provider, with no adapter code per endpoint. This is the first
release of the catalog track's runtime half; the native GitLab adapter gains a
raced update and nothing else.

### Catalog provider

- `connectors-build catalog` compiles a pinned OpenAPI 3.0 or 3.1 document, JSON
  or YAML, into a digest-verified provider bundle and indexes it. The committed
  GitLab bundle carries all 1,847 operations of `openapi_v3.yaml` with none
  unsupported, and a test refuses a committed bundle a fresh run would not
  reproduce.
- `connectors-catalog-provider` is a new adapter executable behind the same
  private protocol as `connectors-gitlab`. Its configuration selects operations by
  `operationId`, declares each one's effect, names one token-header auth profile
  with declarative identity and scope probes, and may attach a guard: a preflight
  read that refuses before any request when a pinned value already differs, and a
  postflight comparison that leaves the outcome uncertain — never refused — when
  it differs afterwards. Reads are one bound GET; writes are one bound POST, PUT,
  PATCH or DELETE under the host's approval, audit and attempt controls.
- Against the live GitLab sandbox, through the provider: merge-request reads, a
  create that opened MR 10 at its pinned head, a stale pin refused with no request,
  a duplicate create refused by GitLab's 409, an update that retitled MR 10, and a
  create whose branch moved mid-flight, which opened MR 11 at the moved head and
  was classified `unknown`. One request per attempt that reached dispatch.
- `AuthenticatedWrite` gains `send_json` with a `WriteMethod`; `put_json` remains
  as a provided method. The v3 write generator accepts `post` as well as `put`.

### Native GitLab

- `merge_request.update` is a native write under the accepted C14 race boundary:
  preflight read, unguarded PUT, best-effort postflight comparison. The sandbox
  showed the comparison can miss a move: GitLab answered the PUT with the pinned
  head while the branch had already moved. `decision-blocker:gitlab-mr-create-update-head-guard`
  is cleared with that finding recorded.
- `story:gitlab-mr-reads` closes: a fork's merge request whose source project was
  destroyed reads with `source_project_id: null`, and a conflicting change reads
  `detailed_merge_status: conflict`.
- `merge_request.create` was deliberately **not** added to the native adapter.

Full record with identities, commands and outcomes:
[docs/evidence/gitlab-sandbox-20260913](docs/evidence/gitlab-sandbox-20260913/README.md).

### Limitations

- **The catalog bundle carries no request or response schemas.** A write body is
  passed through as supplied and validated only by the provider.
- **One provider has run through the engine.** The handoff specification requires
  a second ordinary HTTP provider and TOML-authored actions through the same
  engine before it is satisfied.
- **The postflight comparison is not detection.** A merge request's recorded head
  is eventually consistent with its branch; a match means no move was observed.
- Helm release reads stay fixture-verified; MCP stays contracts only; one
  instance, one project, one runner. Source release only: no binary, container
  image or website deployment.

## 0.9.0 — 2026-09-13

Every GitLab claim in 0.8.0 was verified against a fixture. This release verifies
them against a dedicated live GitLab, and four of the five GitLab stories close on
that evidence. No source file changed: the code that passed the fixtures is the code
that passed the provider.

### Verified against a live GitLab

- A dedicated GitLab 19.3.2 sandbox, operated by a non-administrator with a
  `read_api` token and project role Developer. The administrator token set the
  sandbox up and ran none of the operations under test.
- All eleven read operations answered with provenance. A pipeline was watched from
  `pending` through `running` to `failed` on one exact commit SHA, its jobs paged,
  and the failed job's trace read with explicit bounded completeness at two byte
  limits.
- A pinned merge-request validation reported `checks_passed: true`, and the same
  pinned request reported `head_changed` after the merge request's head actually
  moved.
- A merge request was merged through the approval chain: authenticated clock,
  signing issuer, published policy, prepared subject and issued proof.
- Two crash shapes were exercised against the provider. With the owner killed on
  the merge PUT, the merge applied and the response was lost; replaying the same
  business key returned the original attempt and the merge endpoint still shows one
  PUT. With the owner killed before the PUT, nothing merged and the replay demanded
  a fresh proof.

Full record with identities, commands and outcomes:
[docs/evidence/gitlab-sandbox-20260913](docs/evidence/gitlab-sandbox-20260913/README.md).

### Documentation

- `docs/local-gitlab-cli.md` now says how to stand up the sandbox, including the
  certificate chain the adapter requires.
- `docs/local-gitlab-merge.md` records that GitLab answers a merge **401**, not
  403, when it has identified the user and that user may not merge into a protected
  branch.
- `AGENTS.md` makes a hosted release page a step of cutting a release, authored by
  the organization bot like every commit and tag.

### Limitations

- **A single self-signed certificate does not work.** The adapter's rustls client
  rejects an end-entity certificate carrying `basicConstraints CA:TRUE`, which curl
  accepts. A CA and a leaf signed by it are required. This is unchanged behaviour,
  newly documented.
- **Merge-request read acceptance is incomplete.** Deleting an open merge request's
  source branch closes it in GitLab 19.3.2, and the mergeability check settles
  faster than a CLI process starts, so neither the nullable deleted-source shape nor
  an unknown merge status could be produced. `story:gitlab-mr-reads` stays open.
- **No crash between GitLab's acknowledgement and the ledger write.** The lost
  response was lost between the owner and the CLI; the ledger already held the
  outcome.
- **Helm release reads are still fixture-verified.** No real cluster has answered
  those four operations.
- **MCP is still contracts only.** No connection, no server, no persisted credential.
- One instance, one project, one runner, one executor. No concurrency and no
  credential expiry under load.
- Source release only: no binary, container image or website deployment.

## 0.8.0 — 2026-09-12

**This release replaces the implementation.** Every source file is new: the
codebase was rebuilt from scratch beginning 2026-09-08 around contract-driven
adapters, an explicit local lifecycle and typed semantic models, and it supersedes
everything up to 0.7.2. Entries below 0.8.0 describe the previous implementation
and are kept for history.

The version line continues rather than restarting. Three pre-release milestones
inside the rewrite were numbered 0.1.0, 0.2.0 and 0.3.0 during development; none
was published, and those numbers already belong to releases of the previous
implementation in this repository. Their content is folded into this entry.

### GitLab

- Persistent local lifecycle: setup, adapter lifecycle, protected connection
  entry, repair, revalidation, terminal revocation and cached operation discovery.
  SQLite holds metadata; a qualified Linux Secret Service collection holds
  credentials. Saved credentials survive CLI, owner and keyring restarts.
- Eleven read operations: projects, issues, repository files, exact-commit
  pipelines and jobs, bounded traces, merge-request inspection and update-window
  collection, and validation of a pinned MR head against a selected successful
  pipeline.
- An approved merge through the local CLI, with local approval policy, protected
  proof issuance, single-use write requests, an explicit private prepare/commit
  transport and authenticated bounded clock checks. A pinned head is checked at
  dispatch and an uncertain outcome is never retried into a second effect.
- Recovery for abandoned and keyed writes in the owner background, exact audit
  acknowledgement recovery, and revoked-merge audit finalization verified across
  owner crash and replay.
- A failed terminal settlement keeps the known provider result rather than
  replacing it, and a connection revoked after a known effect refuses disclosure
  at admission instead of answering `not_attempted`.
- Protected approval-signing key initialization, status, rotation, recovery,
  revocation and retirement.

### Kubernetes and PostgreSQL

- Both reach the local CLI with saved credentials through the same persistent
  lifecycle, verified against real servers — k3s `v1.31.5+k3s1` via k3d and
  `postgres:17` — rather than fixtures.
- A backend-less EndpointSlice reads as empty rather than malformed. Kubernetes
  serialises such a slice with null members, and one Service with no ready
  backends previously failed discovery for every Service beside it.
- Helm release reads: revision history, deployed status, recorded values and
  rendered manifest, with bounded pages, explicit completeness and provenance
  naming the exact release Secret each observation came from. Values and manifests
  are disclosed only as redacted projections, and the default is refusal.

### Catalog

- OpenAPI source ingest with preserved provenance, a deterministic operation
  inventory with named gaps, bundle write and load through a local index, a
  coverage report, and locally authored TOML actions expanding to the same
  template.
- Two writers into one bundle directory keep both index entries. The
  read-modify-write is held under an exclusive lock; before it, concurrent writers
  erased each other's rows while both were told they succeeded.

### Contracts, models and tooling

- Shared service, operations, authentication, datasource, discovery, session and
  media semantics, with explicit compatibility and support boundaries. Native
  contracts, designs and authored ESS models sit with their owning adapters so
  each can be extracted independently.
- Connection, profile, acquisition and custody ownership, execution audit,
  bounded discovery state, historical mediated bindings and reusable immutable
  artifact provenance are modelled alongside the execution and evidence models.
- ESS 0.22.2 and AEP 0.55.0 are pinned by source identity with receipt-checked
  local binaries. All 48 original contract-review findings are resolved, with the
  independent reviews and source evidence retained.
- The gate re-derives every archived upstream source digest — 84 files across six
  manifests. Nothing had previously read one, so every pinned-evidence record in
  the repository was evidence by assertion.

### MCP contracts

- Both MCP specification revisions this repository authors against are pinned —
  `2026-07-28` primary and `2025-11-25` for interoperability — as 54 archived
  files with source URL, uncompressed SHA-256 and byte length.
- A `connectors_mcp` ESS root declares the MCP nouns and the three credential
  kinds the design keeps distinct, with every relation no source answers carried
  as an explicit marker rather than a chosen cardinality.
- A coverage matrix dispositions every revision, transport and capability the pin
  names as supported, explicitly refused or deferred, each with a reason and a
  source line.

### Platform and compatibility

Linux x86_64, Rust 1.88. Existing installed configuration and credentials are not
imported. The initial custody profile requires the qualified GNOME Keyring 50.0
daemon on ext4 with an already-unlocked encrypted login collection; see
[custody qualification](docs/local-secret-service.md).

### Limitations

- **No dedicated GitLab sandbox evidence.** All five GitLab stories remain open on
  that credential. The write controls are verified by disposable CLI journeys
  against a private HTTPS fixture, not against a GitLab server.
- **Helm release reads are fixture-verified.** No real cluster has answered those
  four operations.
- **MCP is contracts only.** No connection is made, no server starts, no credential
  persists and no transport is selected.
- Helm chart rendering, linting, registry access and rollback stay outside
  Connectors pending a decision on running external provider binaries.
- Source release only: no hosted release page, binary, container image or website
  deployment.

## 0.7.2 — 2026-09-07

- Add `connectors inspect upgrade` to report the installed CLI version, embedded catalog schema
  and digest, supported credential-file formats, and hosted session-metadata version. The command
  supports text, compact, JSON and YAML output, needs no configured state or running service, and
  includes source-installation guidance without checking remote releases or changing files.
- Keep the report independent of async runtime startup, including its internal socket creation,
  while preserving normal command dispatch, embedded use and output-error handling.

Existing catalog-schema, credential-file and operation-protocol versions are preserved. The
inspection command provides information; updating the binary remains a separate step.

## 0.7.1 — 2026-09-07

- Add bounded Jira issue search, project inventory and paginated comment reads; Confluence
  page searches with explicit continuation; and GitLab activity, issue, merge-request,
  pipeline, deployment and commit reads. Preserve stable source identities and revisions,
  validate bounds before credential access, retain comment visibility metadata and omit provider
  identity objects.
- Keep the incremental contracts aligned across personal catalog and native hosted adapters,
  including required deployment ordering when update-date filters are used.
- Preserve structured rate-limit advice when incremental reads request pagination headers.
- Keep generated catalog operations callable when their provider has no optional Connection
  remediation metadata, and make expired authentication recovery fail consistently.
- Document complete consumer-contract checks before upgrading a source-built installation.

## 0.7.0 — 2026-09-07

- Catalog write discovery now considers every admitting Connection, so an earlier read-only
  placement cannot hide a writable one. Search and describe report required approval; invoke
  still checks the explicitly selected Connection.
- Default operation, Connection and event commands to the local target regardless of saved hosted
  login. Use `--target hosted` explicitly; incompatible local configuration flags are refused.
- Run bounded operation search, describe, invoke and Connection metadata reads without a daemon
  when its socket is absent. Stateful sessions, activation and event flows still require
  `connectors serve local`; uncertain transport outcomes never trigger a fallback invocation.
- Add `kubernetes.namespace.list` and `kubernetes.workload.list` for activated Connections,
  returning admitted namespaces and Deployments with container images and desired/ready replicas.
- Expose personal GitLab Connections and four source-grounded pipeline-schedule operations:
  list, create, update and delete. Preserve the official request schemas, including inputs and
  omitted versus null fields; mutations require the selected Connection's write admission.
- Treat a consumer closing a successful output pipe as normal completion across output formats.
  Protocol refusals and other output failures remain failures.
- Add Operation v0alpha2 structured `rate_limited` refusals, optional trusted retry delay and
  source-grounded advisory rate metadata. Retain v1 with explicit loss of the new fields;
  neither advice nor version selection resends an invocation.
- Advance the canonical catalog and matching readers to schema 4 for personal OAuth declarations,
  retaining schema 3 request-semantics/rate behavior and frozen schema 2 and 3 artifacts.
- Add explicitly configured GitLab public PKCE and device authorization, token-info verification,
  refresh and durable recovery through one dedicated OAuth store. This initial personal custody
  is unsealed and development-only; private instructions use a terminal or owner-only file.
- Default operations to v0alpha3 with typed `authentication_required`
  refusals. Trusted local setup binds remediation to the intended operation and Connection, then
  stops ready for a separate explicit invocation. `operation --protocol-version v2` retains
  explicit interoperability; no negotiation, automatic session creation or invocation replay.

### Also included since the last published release (v0.6.0)

- Add bounded, read-only GitLab fetch sessions over internal TLS for the admitted default branch
  and exact commit, including Git protocol v2 support and the hosted client operation. Recheck
  identity, grants and project membership; bound session lifetime, depth, requests and bytes.
- Reuse a bounded set of provider HTTP connections while rechecking destination policy and DNS
  for every request.
- Keep concurrent hosted Connect Session expiry terminal after credential verification and custody
  awaits, so an expired session cannot become completed.
- Keep legacy GitLab connections inactive until a verified reconnect binds current authority;
  preserve their metadata and refuse recovery when a credential transaction's grant is absent
  or superseded.
- Refresh all twelve Cargo workspace lockfiles together with the release identity so cold runners
  can fetch and verify the complete locked graphs.

## 0.6.5 — 2026-09-05

- Keep legacy GitLab connections inactive until a verified reconnect binds current authority,
  while allowing the host and unrelated integrations to start. Preserve legacy metadata and
  refuse recovery of credential transactions whose grant is absent or superseded.

## 0.6.4 — 2026-09-05

### Added

- Support Git protocol v2 on the internal fetch proxy, with targeted reference discovery and an
  exact-commit shallow-fetch grammar. Preserve legacy negotiation and the existing control payload.
- Verify the admitted branch and HEAD after filtering provider references; bound capabilities,
  packet framing and streamed pack sections. Reference commands leave the final fetch available,
  and interrupted transfers require a fresh source capability.

### Performance

- Reuse a bounded set of provider HTTP connections while rechecking destination policy and DNS on
  every request. Clients are separated by authority, origin and current admitted addresses;
  credentials and request deadlines remain request-specific.

## 0.6.3 — 2026-09-05

### Fixed

- Re-check a hosted Connect Session's `Pending` state after credential verification and custody
  awaits. Concurrent expiry is now terminal and cannot be overwritten with `Completed`; the ESS
  lifecycle marker for the former race has been retired with a deterministic regression test.

## 0.6.2 — 2026-09-05

### Fixed

- Refresh every satellite workspace lockfile after cutting the release identity, so cold release
  runners can populate each locked dependency graph before executing the sharded gate.

## 0.6.1 — 2026-09-05

### Added

- Add an internal TLS Smart Git byte plane that creates short-lived, read-only fetch sessions for
  one currently admitted GitLab project, provider default branch, and exact commit. Identity,
  Connection, Grant, project membership, branch and commit are revalidated at creation while the
  provider credential remains inside Connectors.
- Add the official hosted-client operation for creating a bounded Git fetch session. Stable
  idempotent locators survive retries while authorization and expiry rotate independently.

### Security

- Bound Git sessions by lifetime, depth, request count, transferred bytes, concurrent actor/global
  sessions, TLS handshakes and idle deadlines. Upload-pack is the only admitted Git service;
  protocol v2 and legacy grants without durable grant provenance fail closed.

## 0.6.0 — 2026-09-05

Every first-level word of the shipped binary moves, and bare `connectors serve` stops starting the
local server: the breaking change the preamble puts in a minor bump.

### Added

- Expose the hosted Slack organization bot's app and bot tokens through the tenant-bound
  administrative credential surface. A deployment can activate that bot without claiming that
  personal Slack OAuth is configured; the personal flow appears only when its paired client
  registration is present.

### Changed

- **`connectors --help` lists eight words, not sixteen.** Ten first-level commands that were five
  different activities in one block are grouped: `setup` (`init`, `connect`, `completions`),
  `inspect` (`doctor`, `providers`, `auth` — which was `auth status`), `session` (`login`, `logout`)
  and `serve` (`local` — which was bare `serve` — `hosted` and `mcp`). `connection`, `event`,
  `operation` and `admin` stay where they were.
- **Every old path but one works for one more release.** `connectors doctor`,
  `connectors auth status`, `connectors serve-hosted --config …` and the rest are rewritten onto
  their new path before the arguments are parsed, produce the same output, and write one line to
  stderr naming where they went. Clap decides the rewrite: the global `-o`/`--output` may stand in
  front of the words or between them in any of its four spellings, and
  `connectors help <old word>` and `connectors auth help` answer as they did. The table that does
  it, `MOVED` in `crates/connectors-cli/src/lib.rs`, is removed in the release after this one. The
  one path not carried is the next entry.
- **`connectors serve` no longer starts the local server; `connectors serve local` does.** This is
  a break, not a deprecated path that still works: bare `connectors serve`,
  `connectors serve --help`, `connectors serve -h`, and `connectors serve` with nothing but global
  options in front of it or behind it — `connectors serve -o json`, `connectors -o json serve` —
  are the `serve` group, a `Commands:` listing as for `setup`, `inspect` and `session`, and exit 2
  without serving and without a note. A script that started the server with bare
  `connectors serve` has to say `connectors serve local` from this release on. `serve` and
  `serve -o json` are one invocation, so one of them starting a server while the other listed
  commands would be two commands under one name, which is the defect this release removed. Only
  `connectors serve --config …` and `connectors serve --state-root …` — the old leaf's own
  options, which the group refuses and `serve local` declares — are still rewritten onto
  `connectors serve local`, with the note.
- The hosted image starts on `connectors serve hosted`. `README.md`, the guides, `Taskfile.yaml`
  and the design pages name the new paths, and the fence that refuses shipped text naming an old
  one now reads all of them rather than Rust sources alone.
- The `connectors` command-line surface is declared in `ess/system/components.yaml`, and the clap
  tree projected from it is committed under `ess/generated/clap/` and held against the parser on
  every run (`docs/design/19-the-cli-surface.md`).

### Removed

- `CLI_TOTAL_LINE_LIMIT`, the cap on the thin frontend's line count in
  `crates/catalog-build/tests/main/architecture_fence.rs`. It was raised at every one of the six
  times it fired and never once moved a line out of the binary; `product_cli_is_a_thin_frontend`
  still bounds what the frontend may link and what it may declare.

### Fixed

- Page the GitLab membership scan used by both project-binding discovery and redemption. A
  repository listed after the first 100 memberships no longer becomes inaccessible when a caller
  opens it, while malformed or unbounded provider pagination still fails closed.
- Accept a scope-omitting Claude Code refresh response only by carrying forward the scopes from the
  previously verified OAuth record. Initial responses without the required inference scope remain
  refused.

## 0.5.11 — 2026-09-04

### Fixed

- Keep delegated GitLab repository reads alive after the two-hour OAuth access token expires.
  GitLab refresh responses may omit `scope`; Connectors now accepts that documented response shape
  and continues to verify the refreshed token's exact scopes through `/oauth/token/info` before
  committing the rotated access and refresh credentials.
- Make the CLI credential-store test create the owner-only state root required by the runtime,
  instead of depending on the hosted runner's `/tmp` permissions and blocking releases in CI.

## 0.5.10 — 2026-09-04

### Changed

- `connectors doctor`, `providers` and `auth status` render as a scannable report rather than a
  JSON dump. A list of records is one aligned row each, led by an ASCII severity marker that
  survives a pipe. The leading columns are laid out to a 120-column budget, spent on content
  rather than on column names, so that the last column *starts* within the first 120 terminal
  columns and everything before it is aligned there. It does not make a row fit 120 columns: the
  last column is never cut, so 66 of the 71 lines `connectors providers` prints are wider than
  that and the longest is 237. `doctor` goes from 26 lines for six checks to 9; `providers` keeps
  every catalogued id whole instead of wrapping at 927 lines.
- `-o compact` no longer drops fields. A record carries every scalar the value holds beside it, at
  every nesting depth, so `healthy` and the `summary` counts survive. An empty listing answers
  with an empty stream rather than a line that parses as a record.
- `-o json` and `-o yaml` are byte-for-byte unchanged. Both adversary passes probed this
  specifically and found no difference.

### Fixed

- `scripts/gate.sh` runs the `crates/connectors-console` workspace. It was in the root workspace's
  `exclude` list and in no lane, so nothing had ever executed its tests; the package now carries
  three test binaries and 80 cases.

## 0.5.9 — 2026-09-04

### Added

- Four read-only Slack operations: `slack-conversations-replies` (a thread's parent and its
  replies, which nothing could reach before), `slack-conversations-list`, `slack-conversations-info`
  and `slack-users-list`. The first three are projected to a model; the workspace directory is
  catalogued and not projected.
- `confluence.service_api_token`, the deployment-owned bearer twin of the personal Basic token.
- `[catalog.usernames]` in the personal configuration: a value-free home for the non-secret user
  half of a `basic` credential, keyed by the credential it joins. `connectors connect --set` writes
  it, and `connectors auth status` reports whether it is present.

  **The section is optional and a configuration without it reads unchanged — but it is a new key,
  and the configuration is `deny_unknown_fields`, so a binary older than this release refuses a file
  that carries one.** Install before writing, not after; observed as a red `connectors doctor` on
  2026-09-04 when a 0.5.3 binary met a file a newer build had written.

### Changed

- **Both Atlassian connectors address the vendor's cloud gateway by cloud id** rather than the
  tenant's own site host, and Confluence's four reads moved from the `api/v2` surface to `rest/api`.
  This is a correctness fix, not a preference: measured on one tenant with a service-account API
  token, a project search returned HTTP 200 and `total: 0` against the site host and HTTP 200 with
  40 results against the gateway, while `api/v2` answered 401. A connector pointed at the old route
  reported an empty world rather than a refusal anyone could act on. `site` is replaced by
  `cloud_id` in both `[[catalog]]` entries.
- `confluence-page-get` now returns the page body, because it sends the expansion that asks for it.
- Both Atlassian connectors declare their service-account mechanism first, so a placement holding
  both a personal and a service-account token authenticates as the service account.
- The Slack user-token declaration no longer requests `im:*` or `mpim:*` scopes; no operation names
  them, and `slack-conversations-list` withholds the parameter that would reach a DM.

### Fixed

- A personal-local `basic` credential could not be assembled at all. The user half resolves through
  the configuration port, and both `CatalogBackend` constructors built a port that could only answer
  endpoint variables — so a stored Atlassian token refused with `not_granted: no stored credential
  satisfies this operation's declared mechanisms` while `auth status` reported it as stored.
- Personal-local Kubernetes served exactly one activated cluster. `cluster_connection` answered the
  first key of a map, so an operator with five authorized contexts saw one in
  `operation describe kubernetes.deployment.status` and got `not_found` from every other — a message
  about the operation for a fault in Connection selection.
- A non-2xx vendor answer carried one sentence for every cause. It now names the HTTP status, and
  401, 403, 404 and 429 each say what to check.
## 0.5.8 — 2026-09-04

### Changed

- Migrate the seventy-three `docs/stories/S-*.md` records into the AEP planning store, so the
  repository has one backlog instead of two that never named each other. Every source file keeps
  its text and gains a backlink to the artifact that now carries it; nothing was deleted.
- The thirty-five stories the sources call `done` are recorded as resting on an assertion rather
  than an observed run, and `aep artifact validate` reports that count on every run.

No crate source changed in this release. The version moves because it is the artifact identity
written into every catalog document, `connectors.lock` and the wire User-Agent, and those move
together or not at all.

## 0.5.7 — 2026-09-04

### Added

- `connectors completions <shell>` prints a completion script for bash, zsh, fish, elvish or
  PowerShell, generated from the same clap command tree that parses the arguments.

### Fixed

- The release gate passes again. `d3707aa` took `integration-gitlab`'s backend past its size
  waiver, which failed every release run from v0.5.3 to v0.5.6 before a binary was built; the
  repository-file path helpers it added now live in their own module.

## 0.5.6 — 2026-09-03

### Fixed

- Canonicalize the Identity repository source URL so downstream Cargo graphs cannot instantiate
  duplicate Identity client types from the same 0.5.6 commit.

## 0.5.5 — 2026-09-03

### Fixed

- Refresh every satellite workspace lockfile after the 0.5.4 dependency and artifact-identity
  changes so the sharded release gate remains reproducible under `--locked`.

## 0.5.4 — 2026-09-03

### Changed

- Upgrade the hosted Identity client from 0.4.0 to 0.5.6 so Connector grants use the current
  Identity contract throughout the deployed stack.

## 0.5.3 — 2026-09-03

### Fixed

- Encode validated repository-relative GitLab file paths as one API path segment, so nested files
  can be read at an exact commit without weakening generic Connector path safety.

## 0.5.2 — 2026-09-03

### Added

- Carry receiver-verified agent, attempt, delegation, Grant, and Grant-revision provenance in the
  admitted principal context so delegated calls cannot collapse into an owner-only identity.
- Add approval-gated GitLab operations for creating an `agentide/…` session branch, atomically
  committing reviewed file actions, and creating or updating the session merge request. These
  publication operations require `api` scope and stay out of the model-exposed tool inventory.

## 0.5.1 — 2026-09-03

### Fixed

- Refresh every satellite workspace lockfile after the 0.5.0 dependency changes, so the release
  gate and the local-identity refusal check remain reproducible under `--locked` on a clean runner.

## 0.5.0 — 2026-09-03

### Added

- Compose the generic catalog adapter into hosted deployments, with per-principal Connect Sessions,
  prepared credential transactions, crash recovery, exact public egress apertures, and catalog-
  derived setup profiles.
- Let a signed-in person connect an Anthropic API key through the generic flow and verify it with
  the catalog-declared Models request before the Connection becomes callable.

### Changed

- Preserve curated GitLab, Slack, and Grafana setup as the authoritative experience while generic
  catalog setup adds providers and credential profiles those integrations do not own.

### Security

- Bind every generic hosted Connection and credential address to its authenticated tenant and
  subject. Two principals never see or resolve one another's stored provider credential.

## 0.4.5 — 2026-09-02

### Added

- Keep SIP in ordinary Connector binaries by default while allowing an embedding product whose
  strict configuration disables SIP to omit the voice dependency graph. A SIP-enabled
  configuration still fails closed when that capability was omitted.

## 0.4.4 — 2026-09-02

### Added

- Add a typed, bounded hosted Catalog client with request correlation and closed-envelope
  validation for product integrations.
- Publish GitLab OAuth-user and personal-token setup profiles when the hosted GitLab backend is
  available, so products can derive self-service controls from runtime capability.

### Changed

- Retire the dormant, unshipped VitePress explorer and its duplicate site projection. Hosted
  Catalog protocol reads and product-owned interfaces are now the supported browsing path.

## 0.4.3 — 2026-09-02

### Added

- Add `connectors admin` for Identity-protected hosted Integration readiness and credential writes,
  with public authority discovery and typed status responses for GitLab, Slack, and Jira.

### Security

- Require the exact administrative audience, scope, and operator-group membership for credential
  changes; accept secret input only through hidden prompts, standard input, or owner-only files,
  and return and audit metadata without credential bytes.

## 0.4.2 — 2026-09-02

### Added

- Add `connectors login`, `logout`, and `mcp`: the native CLI discovers a hosted Connectors
  deployment's neutral Identity authority, completes browser Authorization Code + S256 PKCE login,
  and bridges local stdio MCP to the hosted `/mcp` transport.
- Automatically use the selected hosted deployment for Operation, Connection, and Event commands
  when no explicit personal-local configuration or state root is supplied.

### Changed

- Cache five-minute Identity access tokens in memory by their exact Connector scope, renew them
  inside a 30-second margin, and retry one hosted request with fresh authority after a 401.

### Fixed

- Admit the exact `connectors.approvals.issue` scope used by the hosted approval-issuance endpoint
  through the closed Identity verifier vocabulary.

### Security

- Keep the opaque Identity session only in the operating-system keyring and write only non-secret
  account/deployment selection beneath XDG state. The stdio MCP peer sees neither the session nor
  access tokens, and Connectors requests receive only the least-privilege token for that call.

## 0.4.1 — 2026-09-02

### Added

- Add governed outbound MCP as a generated Connector service. A reviewed profile freezes the full
  remote tool snapshot and assigns local operation identity, prose, and effect; the ordinary
  deployment overlay still owns exposure, risk, approval, grants, endpoint and credential
  bindings. HTTP exchanges stay inside Connection-bound egress and fetch bearer material from the
  Connector secret store per exchange.
- Add a generator-facing service factory contract and deterministic runtime bundle builder. A
  registered factory remains inert until an explicit deployment overlay assigns permanent provider
  identity and complete operation policy/resource bindings; provider and operation collisions,
  incomplete overlays, and catalog/dispatch drift refuse composition.
- Activate generated service bundles as ordinary hosted backends with exact durable Grants,
  explicit operation admission, and readiness reporting for every composed service.
- Add bounded, single-use human approval evidence bound to the authenticated subject, exact
  operation, Connection, description lease, canonical input, and a five-minute maximum lifetime.
- Route hosted GitLab OAuth, PAT verification, project discovery, repository reads, and operation
  dispatch through the exact-origin Connection-bound post-DNS transport.

### Changed

- Carry the optional realm only in receiver-verified principal context. It is absent from service
  operation coordinates, and an absent realm remains distinct from the literal realm `default`.

### Security

- Refuse hosted GitLab unless `connection_bound_post_dns_v1` is declared, and include GitLab in the
  exhaustive source fence that rejects raw HTTP clients, DNS resolution, and outbound sockets from
  credential-bearing Integration adapters.

## 0.4.0 — 2026-09-01

### Added

- Add a projected-Kubernetes-token remote adapter for the shared Secrets service, including
  metadata-only enumeration and atomic put-only prepared generations.
- Preserve the verified owner subject when subscription credentials are created or refreshed.
- Add an idempotent, scope-bounded Vault-to-Secrets migration utility which keeps all secret bytes
  in memory and never deletes or mutates the source.

### Changed

- Hosted credential-bearing integrations select exactly one complete `[secrets]` or `[vault]`
  backend. Provider exchange, refresh, and upstream revocation remain in Connectors.

## 0.3.3 — 2026-09-01

### Fixed

- Complete Claude subscription OAuth from the provider's exact manual-callback value: split its
  `authorization_code#state` form, verify the returned state against the pending browser flow, and
  exchange only the authorization-code component. Missing, mismatched, or multiply delimited state
  is refused before any token-endpoint request.

### Security

- Keep the correction wholly inside Connectors. Identity remains provider- and relying-party-
  agnostic, while Connectors continues to own provider state, PKCE material, and token custody.

## 0.3.2 — 2026-09-01

### Added

- Add a bounded, single-use OAuth2 PKCE connection flow for Claude subscriptions. Connectors keeps
  the verifier and provider tokens in custody; authenticated callers receive only the provider
  authorization URL, an opaque flow id, presence, and attempt-bounded lease results.
- Persist refresh-capable subscription records and refresh them before expiry during serialized
  lease redemption, including refresh-token rotation. Existing manually supplied credentials
  remain readable for compatibility.
- Expose typed start and completion operations through the hosted API, Rust client, and embedded
  OpenAPI document. Credential-bearing requests and responses are bounded and non-cacheable.

### Security

- Provider acquisition and token lifecycle remain wholly inside Connectors. Identity remains
  provider- and service-agnostic, and neither authorization codes, PKCE verifiers, refresh tokens,
  nor provider diagnostics are returned to callers or written to logs.

## 0.3.1 — 2026-09-01

### Fixed

- Teach the complete-history secret scan to distinguish the exact generated catalog-lock
  SHA-256 line shape from credentials, without allowlisting other content in the lock file.
- Admit plain HTTP only for loopback and fully qualified Kubernetes service DNS, so in-cluster
  callers do not route credential custody through an ingress; remote origins remain HTTPS-only.

## 0.3.0 — 2026-09-01

### Added

- **Claude Code subscription custody.** The `claude-code` catalog provider is explicitly
  `custody_only`: it owns one user-bound setup token but publishes no callable service or
  operation. Hosted deployments opt in with `[claude_code] enabled = true`, which requires the
  configured Vault store.
- **Attempt-bounded credential leases.** A new custody component stores the provider credential at
  a tenant/subject-derived address and issues cryptorandom capabilities bound to one exact Harness
  attempt, an expiry no longer than one hour, and a finite use count. Restart revokes every live
  lease; disconnect and credential replacement revoke every lease over the previous value.
- **Typed hosted client and OpenAPI surface.** Presence, connect, disconnect, lease, and redemption
  have bounded client methods and documented HTTP contracts. Credential-bearing responses are
  required to carry `no-store` and `no-cache`; capability and credential diagnostics are redacted
  and their allocations are cleared on drop.

### Changed

- **Breaking pre-deployment wire correction.** Identity authority fields now use the neutral
  `tenant_id`, `principal_kind`, and `deployment_id` vocabulary and accept only the
  `identity_access_v1_` opaque credential format introduced by Identity 0.3.0. The Connector
  session authority likewise uses product-neutral claim names and the
  `b10x-connectors-session+jwt` media type. Compatibility with the inherited former-product
  vocabulary is intentionally not retained.
- A custody-only catalog document now projects an empty summary base URL instead of panicking; it
  still cannot compose a request because it has no service or operation.

### Security

- Creating a provider lease requires the new least-privilege
  `connectors.credentials.lease` Identity scope. Connecting and disconnecting remain self-service
  under `connectors.connections.self`; redemption accepts only the attempt capability and exact
  attempt id, never an Identity session.

## 0.2.1 — 2026-08-25

No product change: `crates/`, `providers/`, `specs/` and `catalog/` are byte-identical to `0.2.0`
apart from the `generator` string every artifact carries. This release is CI, tooling and the
security baseline. The version moved anyway because the version *is* the artifact identity — there
is no way to ship a `generator` that says `0.2.1` without cutting one.

### Added

- **`.github/workflows/release.yml`** — the first CI in this repository. Pushing a `v*` tag runs the
  full repository gate, the history-wide secret scan and the `local-identity` release refusal, then
  builds `connectors` for four targets (x86_64 and aarch64 Linux, x86_64 and aarch64 macOS) and
  publishes a GitHub release with the archives, a `SHA256SUMS` file, and the notes read from this
  file's section for that version.
- **No Windows target, and the reason is recorded.** `connectors` does not compile for
  `x86_64-pc-windows-msvc`: `connectors-config` opens files with `O_NOFOLLOW` and compares the
  effective uid to the owner, `connector-secrets` binds custody to Unix file modes, and the personal
  posture serves on a Unix socket. Supporting Windows means deciding what owner-bound credential
  custody means in terms of ACLs, which is an architecture question rather than a build flag.
- The tag and `[workspace.package] version` must agree, and each built binary must report the tagged
  version from `--version`, or the run fails before an asset is uploaded. The version is the artifact
  identity written into every catalog document's `generator`, so a disagreement would ship binaries
  that misreport themselves.

### Changed

- `scripts/gate.sh` gains `--list-workspaces`, `--workspace <path>` and `--final`. No argument still
  runs everything, unchanged. The flags exist so CI can shard the gate one workspace per runner: the
  eleven workspaces do not share a `target/` directory and need about 39 GB between them, which no
  hosted runner has. CI reads the workspace list from this script rather than keeping a second copy
  that would drift.
- `scripts/check-local-identity-refused.sh` now holds the release workflow to the same rule it
  already held the Dockerfile to: no Cargo feature is selected for a build that ships. The image was
  the only such build when that guard was written; a tag now attaches archives for four targets.
- **History was rewritten** to remove a former brand from commit authorship, messages, paths and
  blobs across all 254 commits, and again to remove a named individual's work address from the one
  commit that carried it. Verified both times by the rewritten `HEAD` tree being byte-identical to
  the original — every substitution had to be a no-op there, and was. Every clone predating
  `2026-08-25` is incompatible and must be re-cloned.
- `.gitleaksignore` regenerated twice as a consequence: a fingerprint names a commit, so a rewrite
  invalidates every entry whose commit it touched. All 87 findings were reclassified from scratch
  rather than carried over by count. `scripts/check-secrets.sh` had been failing since `4520cf47`
  and now exits 0.
- The vendor specification script no longer writes out the address it exists to scrub. The
  script already declined to name two AWS account ids for that reason; the rule now applies to a
  person's name too.
- AGENTS.md gains what this cycle taught: that the gate does not fit on one machine, that an offline
  check still needs a populated registry, what a version cut actually rewrites, why the published
  targets are Unix only, and how to rewrite history and rebaseline the secret scan without
  measuring it circularly.

## 0.2.0 — 2026-08-25

### Added

- **`crates/connector-oauth`** — one authorization-code OAuth implementation, replacing three
  hand-rolled copies. PKCE with S256, single-use state with a TTL bound, authorize-URL
  construction, token-response validation against a declared policy, and refresh timing with a
  configurable skew. Transport-free and clock-free by design: its three callers dial three
  different ways, and a crate that owned HTTP would have dragged a client into every consumer.
  ([S-069](docs/stories/S-069-one-oauth-implementation-not-three.md))
- **`custody_only`** — a provider may declare that it holds a credential and describes no request
  surface at all, so a credential whose *use* belongs to another component can still have an owner,
  an address and a lifecycle here. Every key that could describe an outbound request is refused by
  name, and the refusal reads the declared TOML key rather than the assembled value.
  ([S-070](docs/stories/S-070-a-provider-can-hold-a-credential-it-cannot-spend.md),
  [design 16](docs/design/16-subscription-credential-custody.md))
- The catalog document **publishes** `custody_only`. A consumer must be able to tell a provider
  that happens to have no operations from one whose declaration forbids ever having any; only the
  second is safe to hand a credential whose use belongs elsewhere. Additive, so the document
  `schema_version` stays `2` — an older reader sees no service and no operation, and has nothing to
  call.

### Changed

- `integration-gitlab`, `integration-jira` and `integration-slack` moved onto `connector-oauth`,
  one commit each. Slack shares the state table and nothing else, on purpose: forcing its
  `xoxp-`-prefix token judgement and per-scope charset parser through a shared policy would have
  changed a request that works today.
- **The pending-state table is bounded at 1024 in all three.** It was unbounded, and every connect
  session inserts one. Expired entries are swept before the bound is consulted. A genuine flood
  makes further connect sessions for that integration return `connection_unavailable` until
  entries expire.
- GitLab's refresh response is now length-bounded at 4096, as its exchange response already was.
- Jira's authorize-URL parameter order changed. Key set, values and percent-encoding are
  byte-identical; only the order moved, and order is not significant in a query string.
- `authorize_url` clears an origin's query and fragment rather than appending to them.

### Fixed

- `provider-toml.schema.json` referenced `#/$defs/authRequirements`; the definition is
  `authRequirement`. The document did not compile as a schema, so **every rule downstream of that
  `$ref` validated nothing**, silently. `every_ref_resolves_to_a_declared_def` now catches it.
- `PendingStates::contains`'s documentation claimed to be the answer to `owns_hosted_oauth_state`.
  Using it there turns an expired callback from a refusal into a not-found, because the dispatcher
  finds no claimant — a regression caught during the migration and reverted, which the comment
  would have re-sold to the next reader.
- In GitLab and Jira the fallible inserts now run before the infallible ones, so a refused connect
  session leaves no hosted session that `session_owners` has no row for.

### Documentation

- [Design 16 — subscription credential custody](docs/design/16-subscription-credential-custody.md),
  and stories S-069 through S-074.
- Architecture ruling: platform ADR 0056, which partially supersedes ADR 0014 for custody. ADR
  0014's rule that harness credentials remain in the harness was a rule about custody as well as
  about use; the boundary moved, and the new decision says so rather than reinterpreting the old
  one. Use is unchanged — a harness credential is spent by its harness adapter and by nothing else.

## 0.1.0

The first `beyond10x/connectors` artifact identity. The predecessor differential passed and its
`0.26` line is retired; generator, lock rows and wire User-Agent start again here.
