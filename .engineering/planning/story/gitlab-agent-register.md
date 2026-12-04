---
format: aep.planning-md/3
id: story:gitlab-agent-register
kind: story
status: draft
title: A GitLab agent for Kubernetes is registered and installed as governed operations
summary: Agent and token create on a project, then a namespace-scoped install with ServiceAccount, Role and RoleBinding, each a write under an issued approval
relations:
- serves: vision:independent-contract-adapters
revision: 2
---
Requested by a downstream consumer, 2026-12-04. Verified against connectors 0.81.0: the `gitlab` instance lists 28 operations, all reads; the `kubernetes` instance lists `resources.list` (read), and the local CLI binding's only write is `pods.exec`.

## Outcome

A project's deployments to a cluster run from CI through a GitLab agent for Kubernetes. The agent is registered and installed by governed operations, never by a shell. Two operations on two connectors:

| connector | operation | effect | upstream |
|---|---|---|---|
| `gitlab` | `cluster_agent.register` | write | create a cluster agent on a project (`POST /projects/:id/cluster_agents`) and create its token (`POST /projects/:id/cluster_agents/:agent_id/tokens`) |
| `kubernetes` | `agent.install` | write | in one namespace: the agent Deployment and its token Secret, a ServiceAccount, a Role and a RoleBinding to `ClusterRole` `admin` |

Inputs of `cluster_agent.register`: project id or path, agent name. The token is not returned. It goes to a custody target named by configuration, as `key.create` of the OpenRouter connector does (docs/catalog-openrouter.md, "Creating a key").

Inputs of `agent.install`: namespace (must be in `write_namespaces`), agent name, ServiceAccount name, a reference to the custody connection holding the token, the KAS address, a list of extra Role rules (API group, resources, verbs). The token Secret is created from custody without the token entering the caller's process.

Rights the two operations need:

- GitLab: a token with `api` scope and Maintainer on the project.
- Cluster: create and patch Deployment, Secret, ServiceAccount, Role and RoleBinding in the one namespace. No ClusterRole or ClusterRoleBinding verbs.

The agent config file `.gitlab/agents/<name>/config.yaml` (`ci_access.projects`, `impersonate`) stays an ordinary repository commit and is not an operation.

## Acceptance

- With no write enabled, both descriptors are byte-identical to today's. A test pins it.
- `cluster_agent.register` called twice with one idempotency key creates one agent and one token. A fixture sees the exact two requests.
- The token never appears in the result, the audit record or the ledger. A test searches all three.
- `agent.install` outside `write_namespaces` is refused before any request (the fixture sees zero requests).
- `agent.install` creates no ClusterRoleBinding and no object outside its namespace. A test tries each and sees zero requests.
- After `agent.install`, the project's `cluster_agents` entry reports a connection, read back by an existing read.

## Out of scope

- Helm chart rendering beyond the objects above.
- The deploy job that uses the agent.
- Token rotation and agent removal.
