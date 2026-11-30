---
format: aep.planning-md/3
id: story:approval-proof-check-for-outside-writes
kind: story
status: draft
title: A command checks an approval proof for a write that is not a connectors operation
summary: connectors approvals verify checks a proof for a named outside action and subject against the policy's approvers, exits non-zero with a named reason, and performs no write.
relations:
- informed_by: story:local-approval-binding
- informed_by: story:person-bound-write-approval
revision: 1
---
## Outcome

A command checks an approval proof for a write that is not a connectors operation. A program outside connectors
(a git push, a merge request merge, a workspace removal) asks `connectors approvals verify --action <name>
--subject <id> --proof <file>`; the command exits 0 when the proof is valid, unexpired and was issued for that
action and subject by an approver the policy names, and exits non-zero with a reason otherwise. The command
performs no write itself: it reads the proof and the policy and answers.

## Source

An adopter wants the same human-issued approval for writes that connectors does not carry out: a git push, a
merge request merge, the removal of a workspace. Those programs would require the proof connectors already
requires for its own writes, instead of each inventing a second approval mechanism beside it.

What exists today: `connectors approvals prepare` and `approvals issue` build and sign a proof for an exact
reconstructed subject of one connectors write (connection, operation, schema, descriptor revision, input), and
verification and one-use spend exist only as private Rust ports inside the invocation path
(`docs/local-approvals.md`, `docs/local-approval-binding.md`; `story:local-approval-binding`). `connectors
approvals` has no verb that checks a proof, and a subject is the subject of a connectors operation, so an outside
action and its target have no place in it. Self-issuance is a known gap of the existing proof: issuance "makes no
claim about an independent human review", and an agent running as the owner's OS user can issue its own proof
(`story:person-bound-write-approval`, draft). The self-issued refusal of this story therefore depends on how that
story names an approver; this story fixes the check's contract and states what it can refuse today.

The planning store was searched for `approvals verify`, `approval proof`, `outside` and the approval stories
(`local-approval-binding`, `local-approval-keys`, `person-bound-write-approval`,
`standing-write-approval-for-unattended-agents`, `contracts-federated-approval`); none covers a check of a proof
for an action that is not a connectors operation.

## Scope

- `contracts/service/delegation.md` and `ess/domains/delegation.yaml`: a subject for a named outside action and an
  opaque subject identifier, specified first and validated with `ess`; no provider vocabulary enters the shared
  model.
- The `approvals` command group (`ess/domains/cli.yaml`, the generated CLI and its help): the `verify` verb, its
  options `--action`, `--subject`, `--proof`, its exit codes and its refusal reasons, one stable name per reason.
- The policy that names approvers and the actions they may approve; how an outside action is admitted by policy
  (`approvals policy-set` today lists connectors write operations only).
- `docs/local-approvals.md` and the onboarding or concept page that explains approvals, with a worked example of a
  caller requiring a proof before its own write.
- Issuing a proof for an outside action: `approvals issue` needs a subject for it, so the story adds the smallest
  issuing form its tests need (the story decides the form).
- One-use spend of an outside proof is a decision of this story: the check either spends the proof or states
  that it does not, and the acceptance below holds for the chosen answer.

## Acceptance

- `connectors approvals verify --action <name> --subject <id> --proof <file>` exits 0 for a proof that is valid,
  unexpired, issued for that action and that subject, and signed by an approver the policy names; its output
  names the action, the subject and the approver.
- It exits non-zero with a named reason for each of: a proof issued for a different action, a proof issued for a
  different subject, an expired proof, a self-issued proof, an approver the policy does not name, an unreadable or
  malformed proof file. Each reason is a distinct stable name, tested one by one against a real signed proof.
- The command performs no write: it makes no provider call, issues no proof, publishes no file, and changes no
  policy or key state; a test shows the state directory unchanged after each run, success included.
- A proof issued for a connectors write operation is refused as a proof of an outside action, and the reverse.
- With `--output json` the answer is a closed document with the verdict and the reason name.

## Not in this story

- The person-bound issuance of `story:person-bound-write-approval`.
- Running the outside write, and any change to how connectors admits its own writes.
- A hosted or networked verifier; the check is local.
