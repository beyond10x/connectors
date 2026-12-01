---
format: aep.planning-md/3
id: verification-report:connectors-v0810-release-scope
kind: verification-report
status: accepted
title: Scope of connectors 0.81.0
summary: What 0.81.0 holds, what a consumer reads and what is known open at the release
relations:
- serves: vision:independent-contract-adapters
revision: 2
transitions:
- {from: "draft", to: "accepted", at: "2026-12-01T09:45:17Z", actor: "human:operator", revision: 2}
---
## Scope of connectors 0.81.0

Cut on 2026-12-01 after pull request 323 merged as `2a10c4f42`, on the operator's standing order
to cut a release when merged work a user sees is not in the last release. `main` holds five merges
after `v0.80.0`: pull requests 319, 320 and 321 (planning drafts only) and the two below.

- Pull request 322 (`f39758a2d`): one Secret Service transfer session per process. Every handle
  of a process that names the same socket shares one checked bus connection and one session,
  opened at the first `GetSecret` or `CreateItem` only and closed with `Session.Close` when the
  process ends its work, after a failed transfer, and when the last handle of an unshared
  connection drops it. `tests::session_reuse` counts the calls on the fixture's bus: six reads in
  one process took six `OpenSession` and six `Close` before, one and one after; a search-only
  sequence took one `OpenSession` before, none after.
- Pull request 323 (`2a10c4f42`): Secret Service custody admits the Arch Linux
  `gnome-keyring 1:51.1-1` daemon, SHA-256
  `29cb44793218cbda04694fc11d6cdd8bac6cc69f2347be03e5c356c5455f9c00`, beside 50.0-1. It is the
  reason for a minor version: a supported platform build is added. The CI job
  `custody on GNOME Keyring 51.1` runs the Secret Service tests against it.

## What a consumer reads

- On a host with GNOME Keyring 51.1, credential reads that answered `custody_unavailable` at
  stage `custody` are admitted. On 50.0 nothing changes.
- No command, option, answer member, failure code or persisted record changes; a store 0.81.0
  wrote stays readable by 0.80.0.
- An owner started by an earlier build is refused with `owner_build_mismatch` until
  `setup owner-stop` retires it, as after every upgrade.

## Evidence

- Pull request 322 head `93baee024`: every check green, `ignored CLI journeys` ran the four
  `tests::session_reuse` tests.
- Pull request 323 head `48fe66afd`: every check green, `custody on GNOME Keyring 51.1` 20 of 20.

## Known at the release

- The CLI's journeys still run against 50.0 only; 51.1 is checked by the custody suite.
- A process killed by a signal does not send `Session.Close`; the daemon drops the session with
  the closed connection.
- Not changed from 0.80.0: the write-try cost (story:a-write-try-costs-less-than-450-ms-in-the-owner,
  `draft`) and the forge's test step over its 120 s budget.
