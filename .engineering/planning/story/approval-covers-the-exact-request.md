---
format: aep.planning-md/3
id: story:approval-covers-the-exact-request
kind: story
status: draft
title: An approval covers the exact request the adapter will send
summary: A read returns, for a write operation, the formatted request body and the idempotency key an approval must cover, so a proof matches what the adapter sends.
relations:
- informed_by: story:local-approval-binding
- informed_by: story:approval-proof-check-for-outside-writes
- informed_by: story:person-bound-write-approval
revision: 1
---
## Outcome

For each write operation, a read returns the exact request an approval of that write must cover: the request body formatted as the adapter will send it, and the idempotency key it will send. An approver can then issue a proof over what the adapter sends, not over a reconstruction of it. The read contacts no provider, reads no credential, issues no proof and spends nothing.

## Source

An adopter wants an approver to be able to issue a proof that matches exactly what the adapter will send. Today the approver sees a subject and a digest, and has to trust that the business input they approved becomes the request on the wire.

What exists today, read from the tree at `dda2351a5`:

- `connectors approvals prepare` returns `ApprovalPreparation`: `subject`, `subject_sha256`, `presentation` and `approval_policy` (`ess/domains/delegation.yaml`, `connectors.delegation.ApprovalPreparation`; `contracts/service/local-mutations.md`, "approvals prepare takes the selected adapter ..."; `docs/local-approvals.md`).
- The subject names the target (instance, operation, connection, contract, profile, descriptor revision, configuration revision), the authority, origin, route, canonicalization, approval mode and `input_sha256`, a digest of the canonical business input (`CanonicalApprovalSubject`). It holds no request body: the approver sees a digest of the input, not the request the adapter builds from it.
- The presentation holds four members: instance, operation, connection and descriptor revision (`connectors.delegation.Presentation`). It shows no body, path, query or headers.
- The idempotency key is not in the subject. It is an optional opaque 1 to 256 byte option of `invoke` (`--idempotency-key`, `contracts/service/local-mutations.md`, `docs/local-gitlab-merge.md`), named when the write runs. A proof approves one input; the key that accompanies it is chosen by the caller afterwards and no approval covers it.
- `approvals issue` reconstructs the subject independently and signs it. It adds no request material (`docs/local-approvals.md`).

So `approvals prepare` answers "which operation on which connection with an input of which digest", and not "which request will leave". The mapping from the business input to the outgoing request (body serialization, path and query expansion, adapter-added members) is done by the adapter at invocation and has no read before it.

Existing stories checked, none covers this:

- `story:local-approval-binding` (implemented): verification of the canonical proof and its one-use spend; the subject's content is its ESS model, with no request rendering.
- `story:approval-proof-check-for-outside-writes` (draft, merged 2026-11-30): a `verify` verb for a proof of an action that is not a connectors operation; it adds no read of the outgoing request.
- `story:person-bound-write-approval` (draft): who may issue a proof, not what the proof covers.
- The planning store was searched for the exact request, a rendered or formatted body, a request preview and an approver's view of a write; no story names it.

## Scope

- A read verb under `approvals` (or an option of `approvals prepare`; the story decides the form) that takes the same selectors and input as `approvals prepare` and returns the formatted request body and the idempotency key the invocation will send. The CLI binding is `ess/domains/cli.yaml` and `apps/connectors/spec/cli.yaml`, with the generated CLI and its help.
- What an approval covers: the story decides whether the subject gains a digest of the formatted request and of the idempotency key, so that an approver's proof is refused when the adapter would send anything else. `contracts/service/delegation.md` and `ess/domains/delegation.yaml` own the subject; specify first and validate with `ess`. A change to the subject changes what existing proofs verify as, and the story states that compatibility decision.
- The key: either the read returns a key the invocation must then use, or a key the caller supplies is returned back with the request. The story decides which, and what a write without a key does (`contracts/service/local-mutations.md`, standing grants and keyless writes).
- How an adapter exposes its formatted request without sending it: the catalog engine's request building and the native adapters, kept independent of one another (`adapters/README.md` boundary gate). No provider vocabulary enters the shared model.
- A credential, header or secret never appears in the returned request; the story names what is redacted and how the approver can tell.
- `docs/local-approvals.md` and the onboarding or concept page on approvals, with a worked example of an approver reading the request and issuing a proof for it.

## Acceptance

Each line is observable and first written as a failing test, against a real signed proof and a fixture provider.

- For a write operation of a fixture connector, the new read returns the request body byte for byte as the invocation then sends it; a test captures the bytes the fixture received and compares them to the read's answer.
- The read returns the idempotency key the invocation will send; the fixture receives that key.
- The read contacts no provider and reads no credential, publishes no proof file, reserves no business key and spends no approval; a test shows the fixture received no request and the state directory is unchanged.
- A proof issued over the request the read returned admits the invocation that sends it, and exactly one such write is made.
- A proof whose covered request differs from the one the adapter would send (a changed body member, a changed key) is refused by a named code before any provider call; each difference is its own test.
- No credential or secret header appears in the read's answer; a test fails when a fixture credential value occurs anywhere in it.
- A read operation given to the verb is refused by a named code.
- With `--output json` the answer is a closed document; the CLI contract fixtures and the generated help carry the verb.

## Not in this story

- Who may issue a proof (`story:person-bound-write-approval`) and the check of a proof for a write outside connectors (`story:approval-proof-check-for-outside-writes`).
- A standing grant's coverage of keyed writes.
- Any change to how a write is classified, retried or recovered after it is sent.
