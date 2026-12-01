# Build, test and generate

Run these commands from the repository root. For service configuration and invocation,
see [Run connector services](running-services.md).

Rust 1.88.0 remains the checked minimum for independent libraries. The local
Eventlog-backed CLI/host runtime is checked on Rust 1.91.0. The full
test/generation gate uses the ESS pin in
[`crates/connectors-spec/toolchain.json`](../crates/connectors-spec/toolchain.json)
and the Rust toolchain, rustfmt and Clippy included, that [`rust-toolchain.toml`](../rust-toolchain.toml) pins.
Planning validation uses the separate [AEP executable pin](../crates/connectors-build/aep-toolchain.json).
The protocol document pin in `.engineering/project.yaml` selects governance documents;
it does not identify an installed executable.
`--msrv` additionally checks the pure workspace surface on installed Rust 1.88.0
and the Eventlog-backed runtime roots on installed Rust 1.91.0; `connectors-tool-contracts` is left
out there, because its `b10x-tool-contract` dependency needs Rust 1.98. The Rust gate runs
formatting, descriptor drift, offline builds/tests/Clippy, the lint of the host and the CLI
for a Windows target ([below](#the-windows-lint)), library dependency
boundaries, the [shared ESS provider boundary](../adapters/README.md),
independent compilation of each internal adapter's model, the release-binaries check of the guides
(`connectors-build release-binaries`, below), the website examples model synthesis
(`connectors-build examples` without its WASM build), the drift check of the documentation
site's generated pages (`connectors-docs generate --check`), the drift check of each published
tool contract (`connectors-tool-contracts generate --check`) and AEP validation. It uses a task-owned temporary directory under
`.local/tmp`. The owner tests bind and connect Unix sockets inside it through a descriptor
on the state directory (`/proc/self/fd/<fd>/owner.sock`), as the host does, so a long
checkout path, such as a managed worktree under `~/.local/state/worktree/trees/…`, does not
push a socket path past `SUN_LEN`. The ignored Secret Service tests still give `dbus-daemon`
an absolute bus path and need a short `TMPDIR`. Only test binaries run under the gate's
temporary directory: the gate passes it to them through a Cargo runner for the host triple
that `rustc -vV` reports (`--config target."<host>".runner = ["sh", "-c",
"export TMPDIR=\"$0\"; exec \"$@\"", "<root>"]`), so neither the root nor a test binary's
path is parsed as an assignment or as shell text. Cargo, the compiler, a configured compiler
wrapper and build scripts keep the caller's `TMPDIR`; on Cargo older than 1.89 doctests do
too. An sccache server started during the gate therefore binds its startup socket under the
caller's `TMPDIR`, and a long checkout path does not push it past `SUN_LEN`; keep that
`TMPDIR` short. During the gate this runner replaces any runner the user configures for the
host: a command-line `--config` outranks `CARGO_TARGET_<TRIPLE>_RUNNER` and
`[target.<triple>] runner` in a configuration file, and Cargo does not consult
`[target.'cfg(…)'] runner` for a target whose triple has a runner. `CARGO_TARGET_DIR` selects the build output base; the MSRV check uses
its `msrv/` subdirectory (default `target/msrv`).

On macOS the default `TMPDIR` lies under `/var`, a symbolic link to `/private/var`, and the
host refuses a configuration or state path with a symbolic link in any component, so tests that
run `setup` under it answer `invalid_configuration`. Run the host and CLI tests there with
`TMPDIR` set to a directory whose path has no symbolic link, as
[`.github/workflows/macos-host.yml`](../.github/workflows/macos-host.yml) does with the
runner's temporary directory.

The gate's test step is `cargo nextest run --workspace` under
[`.config/nextest.toml`](../.config/nextest.toml): every test runs in its own process, a test
still running at 60 s is killed and fails, and the gate prints the ten slowest tests from
`target/nextest/default/junit.xml` and the step's time (its budget is 120 s). The build runs
before it (`--no-run`) and is not counted. nextest runs no doctests; `cargo test --workspace
--doc` runs them after. Install cargo-nextest to run the gate locally (`cargo install
cargo-nextest --locked`, or the release archive CI pins). The runner above reaches test binaries
under nextest too, through the same `--config`. A package with `autotests = false` builds its
integration tests into `tests/main.rs`, one module per file; declare a new file there, or
`every_integration_test_file_is_built` fails.

The gate prints one line when a step ends and a closing table with one row per step and their
sum:

```text
gate: step ran 449.2 s: build of the workspace
…
gate: time per step
gate:    449.2 s  build of the workspace
…
gate:   3084.6 s  sum of 27 steps
```

The numbers above are an example. Without `--msrv` the gate has 27 steps: 8 of them are the
library-boundary builds, one per package, and 4 belong to the test step (the build of the test
binaries, the metadata baseline suite, the tests, the doctests).

A run that an error ended prints the table too; the step that did not end has `(ended by an
error)` after its name. The time `cargo run` takes to build `connectors-build` itself is before
the first step and in no row. `connectors-build ignored` prints the same lines with the prefix
`ignored:` on standard error, because its report is its standard output; its rows are the build
of the test binaries, the listing of the ignored tests, the ignored tests and the report.

Mutation emission of the local metadata authority takes minutes, so no test runs it.
`connectors-build metadata-conformance emissions` writes the component's precedence-swap
emission manifest and the all-class emission manifests of `connectors.oauth2` and
`connectors.approval_issuers` to `crates/connectors-build/generated/metadata-emissions`, after
checking each emission the way the tests did (the pinned `ess` reads it, every mutant suite has
its recorded digest, a separate synthesis reports the same refusals, no refused scenario is in
the baseline suite). `inputs.json` beside them records the digest of the ESS crates in
`Cargo.lock`, the `ess` pin, every file under `ess/` and the generator;
`the_committed_metadata_emissions_are_current` fails when it differs, and names what changed.
Regenerate then, one part per pool job: a part took 8 to 27 minutes on this workstation in November 2026, depending on load, and a pool
job may name at most 30 minutes, so the whole run does not fit one job. Build `connectors-build`
first, then run each of `--part component`, `--part connectors.oauth2` and
`--part connectors.approval_issuers` as
`slot --timeout 30m target/debug/connectors-build metadata-conformance emissions --part <part>`;
each part also rewrites `inputs.json`. The synthesized baseline suite
(12 MB) is not committed: the gate synthesizes it once per digest into
`target/metadata-emissions/<digest>/suite.json` before the tests run, and every test process
reads that file. A test run outside the gate with no cached file synthesizes it in the first test
that needs it.
The [`slow`](../.github/workflows/slow.yml) workflow runs it with `--check`, which writes
nothing and fails on any differing byte, when one of those inputs changes. A new ESS pin works
the same way: its crates change the digest, and the files are regenerated with it.

[`.github/workflows/rust-gate.yml`](../.github/workflows/rust-gate.yml) runs this
gate without `--msrv` on every pull request and every push to `main`. It installs
the toolchain [`rust-toolchain.toml`](../rust-toolchain.toml) pins with the target `x86_64-pc-windows-gnu`,
installs the package `gcc-mingw-w64-x86-64` for the [Windows lint](#the-windows-lint),
installs the pinned ESS and AEP releases after
checking each archive against its release's `SHA256SUMS`, installs cargo-nextest 0.9.143 after
checking its archive against the SHA-256 the workflow pins, fetches the locked
dependencies and runs `cargo run --locked --bin connectors-build -- gate`. It reads the
repository with `contents: read` only and carries no credential. The `--msrv`
checks remain local.

The gate and the step of the ignored tests are started with `--bin connectors-build`, not
`-p connectors-build`. Cargo resolves features for the packages a call selects. `-p` selects
one package, so the crates it shares with the rest of the workspace are built with fewer
features, and the gate's build of the workspace compiles them a second time (the forge,
2026-11-24: 40 crates, 250 s). This workspace has no root package, so `--bin` selects every
member and builds the one program with the features of the workspace. The gate starts
`connectors-docs` and `connectors-tool-contracts` the same way. A test of
`crates/connectors-build` fails when one of these calls selects a package.

The host's internal Entity Runtime/Eventlog adapter replays the complete recorded store
once per process and store; later opens and writes in that process read back
only what was appended since. Every verified read and every batch execution
still costs time that grows with the store, so a long-lived fixture can make
unoptimized dev/test binaries exhaust the synchronous bridge's 30-second
operation deadline. Both dev (including the actual CLI) and test profiles use
`opt-level = 1`; debug assertions and overflow checks remain enabled. The
release profile and the bridge deadline are unchanged.

## The Windows lint

After the Linux lint the gate lints `connectors-host` and `connectors` for a Windows target:

```sh
cargo clippy --locked --offline -p connectors-host -p connectors --all-targets --target x86_64-pc-windows-gnu -- -D warnings
```

It is the lint step of
[`.github/workflows/windows-host.yml`](../.github/workflows/windows-host.yml) with `--offline`
and the target added; `the_windows_lint_is_the_forges_lint_for_the_gnu_target` fails when the
two differ in a package or a flag. Code under `#[cfg(windows)]`, and code that is dead on
Windows only, fails in the local gate and no longer first on the forge.

The machine that runs the gate needs two things for it:

- the Rust target `x86_64-pc-windows-gnu` on the toolchain `rust-toolchain.toml` pins
  (`rustup target add x86_64-pc-windows-gnu`, run in the checkout);
- the C compiler `x86_64-w64-mingw32-gcc` on `PATH`, because the build scripts of `ring` and
  `libsqlite3-sys` compile C for the target (package `gcc-mingw-w64-x86-64` on Debian and
  Ubuntu, `mingw-w64-gcc` on Arch Linux).

The gate looks for both when it starts. When one is missing it ends non-zero and names it
(`gate: the windows lint needs …`); it does not skip the step.
`the_host_probe_finds_what_the_windows_lint_needs` is the same check as a test, on Linux.
The check runs `x86_64-w64-mingw32-gcc` by that name. The build scripts read
`CC_x86_64_pc_windows_gnu`, `TARGET_CC` and `CC` first, so on a machine that sets one of them
the check and the lint can use different compilers.

Clippy does not link, and `x86_64-pc-windows-gnu` is not the forge's
`x86_64-pc-windows-msvc`: a link error, an error of the MSVC C runtime and every test result
still show only in the forge's job "host and CLI on windows-latest". The gate has no such
step for macOS.

## Pinned tools

The repository pins released tool versions, not source builds: ESS 0.97.4 in
[`crates/connectors-spec/toolchain.json`](../crates/connectors-spec/toolchain.json)
and AEP 0.80.0 in [`crates/connectors-build/aep-toolchain.json`](../crates/connectors-build/aep-toolchain.json).
Use the `ess` and `aep` executables the Beyond10x plugins install (`b10x upgrade`
keeps them current). The Cargo dependencies select Entity Runtime 0.33.1 and the
Eventlog release it builds on (0.9.4); ESS 0.97.4, like 0.56.0 through 0.97.3, additionally brings
Entity Runtime Core 0.28.0 through `ess-entity-runtime`. The CLI binding stays
`ess-cli/1` with all three globals, so the committed `ess-cli-plan/1` plan keeps its
bytes; ESS 0.57.0 and later generate a CLI runtime that reads an `ess-cli-plan/2` plan's optional
`config` and `output` globals too.

Since ESS 0.53.0, `ess generate cli` writes only into output it owns, recorded in a
git-ignored `.ess-output/` ledger beside each generated destination
(`apps/connectors-cli-contract`, `crates/connectors-core/generated/operation-types`
and the four `adapters/mcp/generated/*` packages). A fresh checkout has the
generated bytes but no ledger. `connectors-build cli`, `service-metadata` and
`mcp-bindings` (without `--check`) enrol the committed bytes themselves, then
regenerate, so a source change regenerates in a fresh checkout with no manual step.
They adopt a destination whose bytes equal what the pinned ESS generates from the
working-tree or committed (`HEAD`) source. Bytes that equal neither are stale against the
source, which is why you regenerate: when every file of the destination is committed and
unmodified, the command replaces it (`git restore <destination>` brings the old bytes
back). Uncommitted or edited bytes are never overwritten: the command refuses with
"unowned output destination", the differing files and the exact `generate output adopt`
command; inspect the differing bytes and keep hand-written ones. `--check`, which the gate
runs, needs no ledger.

The gate selects `--ess`, then `CONNECTORS_ESS`, then `ess` on PATH, and likewise
`--aep`, then `CONNECTORS_AEP`, then `aep` on PATH. Both flags belong to
`connectors-build` itself and come before the subcommand
(`cargo run --locked --bin connectors-build -- --aep <path> gate`); after it, as in
`gate --aep <path>`, they are refused as unknown arguments. A candidate is accepted
only when its `--version` names the pinned release exactly; an explicit selection
that does not refuses without fallback. Resolution never installs or replaces a
binary.

Do not transcribe a `review-result` into a `verification-report` (practice stopped
2026-09-15). Record findings in the review-result itself, in its findings block;
author a `verification-report` only when a story or a gate actually consumes it.
The 52 existing drafts under `.engineering/planning/verification-report/` stay as
history and are neither deleted nor rewritten.

Regenerate in any checkout with the same commands; set `CONNECTORS_ESS` to the pinned
`ess` release when it is not on PATH:

```sh
cargo run --locked -p connectors-build -- cli
cargo run --locked -p connectors-build -- service-metadata
cargo run --locked -p connectors-build -- mcp-bindings
```

Only where a refusal names a destination whose bytes you have checked are generated, adopt
by hand with the command it prints, from a reference generated into a new empty directory.
Preserve an adoption refusal and inspect the differing bytes; never overwrite them to
manufacture an ownership record.

The gate selects authored Cargo workspace members for formatting. `cargo fmt --all`
also follows excluded path dependencies, including generated CLI sources; use the
gate or `cargo fmt --package <authored-package>` to preserve generated bytes.

```sh
mkdir -p .local/tmp
TMPDIR="$PWD/.local/tmp" CARGO_BUILD_JOBS=2 cargo run --locked --bin connectors-build -- gate --msrv
```

Normal builds consume checked-in generated files and need neither ESS nor networked
vendor-source refresh. GitLab is served by the catalog provider from a bundle compiled
with `connectors-build catalog`; see [the catalog provider guide](local-catalog-provider.md).
There is no v2 adapter generator: `connectors-spec` compiles `connectors.adapter/v1`
documents and holds the pinned ESS toolchain record.

Shared public operation metadata and protected curation types come from
`ess/domains/service_wire.yaml`. Regenerate them with
`cargo run --locked --offline -p connectors-build -- service-metadata`; add
`--check` to compare without replacing output. The repository gate performs this
comparison. The generated package under `crates/connectors-core/generated/operation-types`
owns structural serialization; the core metadata codec checks cross-field rules.
The protected owner binds curation to the exact executable selection and cached
bootstrap before returning a coherent metadata/revision snapshot.
Neither check proves a receiver enforces the declared execution limits or admits
an operation, and neither changes the closed legacy operation codec.

The native MCP launch grammar, local server configuration types and the shared
session supervision projection under `adapters/mcp/generated/` come from
`adapters/mcp/spec/` and `ess/domains/sessions.yaml`. Regenerate them with
`cargo run --locked --offline -p connectors-build -- mcp-bindings`; `--check`
compares, and the repository gate performs that comparison.

Each internal adapter's default `service` feature adds its standalone executable and host
wiring. To embed only its contract implementation, disable default features:

```sh
cargo build --locked -p connectors-kubernetes --lib --no-default-features
```

The same command works for `connectors-sql` and `connectors-catalog-provider`. These libraries
depend on shared contracts/SDK and their protocol dependencies, with no host,
client, or sibling internal adapter dependency. The generic client and federation host have
no internal adapter dependencies. A new provider supplies an `Adapter` implementation and
configuration; it requires no provider switch in the shared client or host.

## Release binaries

[`release-binaries.yml`](../.github/workflows/release-binaries.yml) packages the binaries its
build job's `BINARIES` lists: `connectors`, `connectors-catalog-provider`, `connectors-grafana`,
`connectors-prometheus`, `connectors-loki`, `connectors-kubernetes` and `connectors-sql`. Its
`cargo build` and `Package` steps iterate that list. This paragraph, the README and the site's
getting-started page each name every listed binary; the `release_binaries` tests of
`connectors-build` fail when one of the three lacks a name.
`connectors-build release-binaries`, which the gate runs,
reads the list and refuses a guide that runs an installed binary outside it. The guides are
`README.md`, the Markdown files directly under `docs/` and the authored pages under
`website/docs/`. A guide runs an installed binary where, in a fenced `sh`, `shell`, `bash`, `zsh`
or `console` block, a workspace binary's bare name starts a command, or a path into an extracted
archive (`connectors-$version-$target/<name>`) names it; `target/release/<name>` is a source
build and is not one. Every listed name must be a workspace binary. To ship another binary, add
it to `BINARIES`, then document it.

```sh
cargo run --locked -p connectors-build -- release-binaries
```

The `x86_64-unknown-linux-musl` archive is built with `musl-gcc` (Ubuntu's `musl-tools`) for the C
in `ring` and the bundled SQLite. Before it is packed,
[`deploy/release/check-static.sh`](../deploy/release/check-static.sh) checks that each binary is
statically linked and answers `--version` in a plain `alpine:3` container. The pull-request
workflow [`musl-static.yml`](../.github/workflows/musl-static.yml) runs the same build and check
when `Cargo.lock`, `rust-toolchain.toml` or `.cargo/` changes. With `musl-tools` and Docker
installed, the check runs locally:

```sh
rustup target add x86_64-unknown-linux-musl
cargo build --locked --release -p connectors --target x86_64-unknown-linux-musl
deploy/release/check-static.sh check target/x86_64-unknown-linux-musl/release "$(target/x86_64-unknown-linux-musl/release/connectors --version | cut -d' ' -f2)" connectors
```

The workflow's image job copies every executable of the two glibc Linux archives into
`linux-amd64/` and `linux-arm64/` of a build context and builds
[`deploy/images/connectors/Dockerfile`](../deploy/images/connectors/Dockerfile) for both
platforms; a binary added to `BINARIES` is in the image with no further change. The Dockerfile
compiles nothing, so the same context builds it locally from a source build:

```sh
mkdir -p .local/image/linux-amd64
cp target/release/connectors target/release/connectors-catalog-provider .local/image/linux-amd64/
docker buildx build --platform linux/amd64 --load -t connectors:candidate \
  -f deploy/images/connectors/Dockerfile .local/image
docker run --rm connectors:candidate --version
```

## Ignored tests

`connectors-build ignored` inventories every compiled default-feature workspace
test executable with Rust's `--ignored --list`, then runs each selected test by
its exact name. Unknown classifications refuse all execution. The `gate`
command does not run it.

`--only-prerequisite` narrows the selected families to tests whose every
prerequisite is one it names: `provider` (`CONNECTORS_TEST_CATALOG_PROVIDER`) or
`cli` (`CONNECTORS_TEST_CLI`), both supplied by workspace compilation, or `custody`
(the qualified Secret Service and `dbus-daemon`, which the job installs). A test with
no prerequisite also qualifies. On a host whose installed GNOME Keyring is another
release than the qualified one, the private fixture starts the binary that
`CONNECTORS_TEST_GNOME_KEYRING_DAEMON` names, extracted from the archive the job
downloads and checked against the same digests. With `--required` an empty selection still refuses.
The `repository gate` job of [`rust-gate.yml`](../.github/workflows/rust-gate.yml)
runs, after the gate, on every pull request and push to `main`:

```sh
cargo run --locked --bin connectors-build -- ignored --required --only-prerequisite provider
```

Its report names each selected test and its outcome; today these are the three
tests of `apps/connectors/tests/definition_connect_question.rs` and
`describe_of_a_definition_needs_no_connection` in
`apps/connectors/tests/adversary_d218_u1.rs`.

The `ignored CLI journeys` job of the same workflow runs on every pull request, in
an Arch Linux container with the pinned `gnome-keyring` 50.0-1 package (one of the
two daemon builds [Secret Service custody](local-secret-service.md) qualifies; the
job `custody on GNOME Keyring 51.1` runs the custody fixtures against the other):

```sh
cargo run --locked --bin connectors-build -- ignored --required --only-prerequisite provider,cli,custody
```

A red journey, a missing prerequisite or an unclassified test fails the pull
request. It leaves out the tests that need Chrome, the pre-handshake owner
executable or seccomp `USER_NOTIF`; the job prints each selected test that did
not pass.

The lane `slow` ([`slow.yml`](../.github/workflows/slow.yml)) runs the `slow_lane_` tests:
tests that wait in real time and are therefore not in the gate. One rule classifies them by
name: an ignored test whose function name (the part after the last `::`) starts with
`slow_lane_` belongs to the family `timing` and has no prerequisite. Such a test needs no entry
in [`ignored.rs`](../crates/connectors-build/src/ignored.rs) and no change of the workflow; an
exact entry of that file is matched first, and any other new ignored test is still unknown.
The gate's ignored step does not select the family. A test that leaves the gate because of its
wait is added under such a name with `#[ignore]`.

The workflow starts for a pull request and for a push to `main` that changes a file under
`crates/`, `apps/` or `adapters/`, or one of the files that decide the build profile and the
toolchain (`Cargo.toml`, `.cargo/`, `rust-toolchain.toml`), besides the inputs of the metadata
emissions (`ess/`, `Cargo.lock`) and the workflow file itself. After the step that permits
unprivileged user namespaces, which the tests that start the CLI in the jail need, and the
install of the pinned cargo-nextest, it runs:

```sh
cargo run --locked --bin connectors-build -- ignored --family timing --required --only-prerequisite provider
cargo nextest run --release --locked -p connectors-sdk --no-tests fail release_build_
```

The first command runs the `slow_lane_` tests only: an entry of `ignored.rs` in the family
`timing` has a prerequisite the lane does not supply (the Secret Service and the CLI). With
`--required` it fails when there is no `slow_lane_` test. A `slow_lane_` test gets 60 s. Every
entry of `ignored.rs` keeps 600 s, the `timing` entry among them too: it waits 60 s for
evidence to lapse. A test still running at its limit is ended with its process group and
counts as failed; its outcome says "see log". Two steps that run after a failed command too
print each selected test that did not pass with the end of its log, and keep the report and
the logs as the artifact `ignored-slow-lane`.
The second command runs, in a build without `debug_assertions`, the tests of `connectors-sdk`
whose name holds `release_build_`. With `--no-tests fail` zero such tests fail the step: then
`--release` resolved to a profile with `debug_assertions`.

A test that a `cfg` keeps off a platform (`#[cfg(unix)]`, `#![cfg(unix)]`,
`#[cfg(target_os = "linux")]` and the like) does not compile there, so no binary
on that platform lists it. The report's `platform_gated` field names each such
test from a scan of the test targets' sources: package, target, libtest name,
the platforms it runs on (`linux`, `macos`, `windows`) and the count. The scan
decides only `unix`, `windows`, `target_os` and `target_family`; tests a macro
expands to are not seen. A scanned test that runs on the current platform but is
missing from its compiled binary's list refuses the command.

```sh
cargo run --locked --bin connectors-build -- ignored --inventory
cargo run --locked --bin connectors-build -- ignored
cargo run --locked --bin connectors-build -- ignored --required
```

The default `disposable` family runs private custody, CLI and loopback browser
fixtures. Workspace compilation supplies the current production CLI and catalog
provider paths. Custody requires `/usr/bin/dbus-daemon` and the exact qualified
GNOME Keyring artifact described in [Secret Service custody](local-secret-service.md).
Browser fixtures require `google-chrome-stable` on PATH. The compatibility fixture
also requires `CONNECTORS_ADVERSARY_PRE_HANDSHAKE`, an executable from before the
owner handshake change. Unavailable prerequisites are reported by test name.
Use `--required` for a release family: missing prerequisites, empty selection,
test failures and zero-test successes refuse acceptance. An ordinary exploratory
run may finish with explicit prerequisite skips; it is not release acceptance.

Live sandboxes and timing probes require explicit family selection, regardless
of which credentials happen to be present:

```sh
cargo run --locked --bin connectors-build -- ignored --family live --required
cargo run --locked --bin connectors-build -- ignored --family timing --required
cargo run --locked --bin connectors-build -- ignored --family disposable,live,timing,deferred --inventory
```

The `live` family includes the public Roughtime interoperability check and the
prepared PostgreSQL and Kubernetes sandboxes. PostgreSQL requires
`CONNECTORS_PG_SANDBOX=127.0.0.1:port`, `CONNECTORS_PG_CONTAINER` naming the owned
PostgreSQL 17.6 fixture with local `psql`, and Docker on PATH. Kubernetes requires
`CONNECTORS_K8S_SANDBOX`, `CONNECTORS_K8S_CA` and `CONNECTORS_K8S_TOKEN`; its new
provisioning cases also require a private `CONNECTORS_K8S_KUBECONFIG` file and
`/usr/bin/kubectl`. CLI journeys need custody and the production CLI; native
PostgreSQL future-drop cancellation needs only its database observation fixture.
Selecting `live` authorizes those existing tests;
the runner does not provision sandboxes. The `deferred` family holds the cases
that record a known gap; [`ignored.rs`](../crates/connectors-build/src/ignored.rs)
lists them, and each one's ignore reason names its limitation or follow-up story.
They cover CLI contract invariants that ESS does not carry, a required catalog
body key given as null, a required query parameter given as an empty string, and
an owner bounded read that outlives a lost MCP stdio session. It also holds eleven
CLI and host journeys that fail on `main` in the CI journeys container as well, deferred
by `story:main-failing-ci-journeys` until that story fixes them, so the required
`--only-prerequisite provider,cli,custody` job does not select them. The eight timing
measurements of `connectors-host` and of `apps/connectors/tests/cold_owner_start.rs` are
`deferred` too, held by `story:eight-timing-tests-have-no-job-and-none-ends-within-60-s`;
their ignore reasons say "run explicitly". Select the family
explicitly to observe their current result. Subprocess helpers are always
excluded from top-level execution; their owning parent tests invoke them.

The two catalog settlement-failure cases additionally require Linux x86_64 with
seccomp `USER_NOTIF` and the supported notification ABI. The runner queries those
capabilities without installing a filter. The fixtures must then be permitted to
install a listener on their own CLI descendants and inspect those processes' file
descriptors; a runtime policy refusal is an explicit test failure. The filter
returns `EIO` only for the fixture's selected metadata files during the armed
settlement window, and continues ordinary system calls outside it.

The JSON report defaults to `.local/ignored-suites.json`; `--report <path>` selects
another destination. It records every fully qualified test name, family,
selection, outcome and skip reason, plus exact inventory, selected, executed,
skipped, failed, missing-prerequisite and unknown counts. Raw test output lives
beside it in the corresponding `.logs` directory, keyed by the SHA-256 of the
fully qualified name. Inventory mode executes no tests and cannot be combined
with `--required`. Each executed fixture has a ten-minute deadline; its owned
process group is stopped and reaped on success, failure, timeout or runner error,
with a bounded cleanup wait. A subprocess that deliberately creates a separate
session escapes that group and remains the fixture's shutdown responsibility.
Temporary
fixture files default to `.local/tmp`. For long managed checkouts, supply
`--tmpdir <short-directory>`: an actual directory owned by your user with mode
700, without symlinks. Custody checks refuse overly long temporary paths and
report this option as the missing prerequisite. The runner creates and removes
its own subdirectory there; the supplied directory, reports and logs remain.

## Live read loop

`connectors-build live-read-loop` is the sustained live acceptance run. For a bounded time, it
runs a declared set of reads through the `connectors` command line against live connections the
operator names. It issues no `connections revalidate` and takes no other step between calls.
It runs on demand on the operator's host, never in CI and never in the gate.

The reads are a `connectors-live-read-loop/1` file kept outside the repository, because it names
live connections. Each read names its instance in an `adapter` field, which the loop
passes as the deprecated `--adapter` selector:

```sh
jq -n '{format: "connectors-live-read-loop/1", reads: [
  {name: "slack-channels",
   adapter: "slack-bot",  # the instance, passed as the deprecated --adapter
   connection: "conn_…", operation: "conversations.list", input: {limit: 20}}]}' \
  > ~/connectors-live/reads.json
```

Each read is resolved once with `operations describe` (retried in the next round if that fails),
which names its connector, instance, schema and revision. It is then invoked every round with
`invoke <connector>/<instance> <operation>` and those values; those are the only two commands the
loop issues. A call is answered only when it exits 0 with `{"ok":true}`, any provider `status`
in the result is 2xx and the provider body is not `{"ok":false}`. Anything else is unanswered:
a refusal, a timeout, a non-JSON answer, or an exit status that contradicts the envelope.

```sh
cargo run --locked -p connectors-build -- live-read-loop \
  --reads ~/connectors-live/reads.json --report ~/connectors-live/report-$(date +%Y%m%dT%H%M%S).json \
  --connectors target/release/connectors --duration-seconds 600
```

`--config` and `--state-dir` are passed through to `connectors`. `--pause-seconds` (default 10)
sets the pause between rounds, and `--call-timeout-seconds` (default 60) sets when a call is
killed and counted unanswered. A round that has started finishes.

The `connectors-live-read-loop-report/1` report must be a new file outside the repository; both
conditions are checked before the first call. For every call, it records the read, phase,
round, start, latency, outcome and, for an unanswered call, the refusal: the envelope's `error`
object or a description of what happened instead. It never records an input, a result or any
other output. Per-read summaries and totals follow, along with the distinct commands issued
and the number of revalidations. The command fails when any call went unanswered, when any read
was never answered or when anything revalidated, and it still writes the report.

## Documentation website

The Docusaurus site under `website/` builds Connectors' own documentation site on the shared
Docs System shell: hand-written concepts, guides and pages on internal adapters, generated reference pages
and status, and Rust/WASM examples. Node is needed for the site, not for ordinary Cargo builds.
Follow [website setup and checks](../website/README.md).

`connectors-docs` generates the derived pages (the CLI reference, the crate list, the contract
and ESS model reference that `website/publication.json` selects, and the status page with its
data) and checks them; `connectors-build` builds the examples and audits a production build:

```sh
cargo run --locked -p connectors-docs -- generate
cargo run --locked -p connectors-docs -- generate --check
cargo run --locked -p connectors-build -- examples
cargo run --locked -p connectors-build -- docs-audit
```

`generate` needs the pinned ESS release, selected like the gate's (`--ess`, then
`CONNECTORS_ESS`, then `ess` on PATH). `--check` writes nothing and fails on a missing, stale,
hand-edited or orphaned generated file and on a page that breaks the page rules. `examples`
requires the installed `wasm32-unknown-unknown` Rust target and the example workspace's locked
dependencies in the Cargo cache. `docs-audit` checks an existing website production build. None
of them contacts a provider or deploys anything. The live preview starts with `npm start` from
`website/`.

The `Documentation validation` workflow (`.github/workflows/pages.yml`) runs the generated-page
check, the docs crate's tests and the site build on every pull request and push, binds the built
site to its commit with `connectors-docs provenance`, and on a push to `main` uploads it as the
artifact `b10x-project-site`. It deploys nothing.
