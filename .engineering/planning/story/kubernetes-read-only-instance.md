---
format: aep.planning-md/3
id: story:kubernetes-read-only-instance
kind: story
status: draft
title: A read-only Kubernetes connector instance reads pods, namespaces and an application's state
summary: An instance of the existing Kubernetes connector is declared read only, answers pods, namespaces and the state of one application, and refuses a write operation name.
relations:
- informed_by: story:parity-kubernetes-reads
- informed_by: story:kubernetes-real-read-acceptance
revision: 2
---
## Outcome

An instance of the Kubernetes connector can be configured read only, as one declared property, and answers
three reads through `connectors invoke kubernetes/<cluster> ...`: the pods of a namespace, the namespaces,
and the state of an application. Every operation of such an instance is a read. A write operation name is
refused, by name, whether or not the configuration admitted it.

## Source

An adopter needs read-only Kubernetes reads through connectors: pods list, namespaces list and an
application's state. Its installation has no Kubernetes instance today.

A Kubernetes connector already exists (`adapters/kubernetes`, `docs/local-kubernetes-cli.md`, the README's
support table, 15 operations). This story is therefore about what is missing for the acceptance below, not
about a new connector, and the one-connector-per-service rule holds (a read-only instance is a mode of the
existing definition, never a second connector or a per-direction provider). What exists and what does not:

- Pods: `resources.list` with `{"namespace":"x","kind":"pods"}` answers (`parity-kubernetes-reads`,
  `kubernetes-real-read-acceptance`). There is no operation id `pods.list`; the acceptance names one, so the
  story decides whether the id is added or the adopter's call uses `resources.list`.
- Namespaces: `namespaces.list` exists and reads each configured namespace by its exact name, never the
  cluster list.
- An application's state: only `custom_resources.list` exists. It lists one configured namespaced
  collection a page at a time and is advertised only while `custom_resources` names a collection; there is no
  read of one named custom resource, so the `status` of one application (for example an Argo CD
  `Application`) cannot be asked for by name. Cluster-scoped custom resources are not read.
- Read only: the instance admits operations by the `operations` list of its permission set, and an operation
  left out is refused at `operations describe` and at invocation. But the same definition holds a
  write (`pods.exec`, behind the `pod_exec` flag; the local binding advertises up to fourteen reads and
  that one write) and plans more (the draft `served-kubernetes-restart-scale-and-delete`, the rollout
  restart of the mutation contract), and nothing declares an instance read only: a later edit of
  `operations` or of a flag can admit a write on an instance that was meant to read.

The planning store was searched for Kubernetes stories (`parity-kubernetes-reads`,
`kubernetes-real-read-acceptance`, `kubernetes-helm-release-reads`, `parity-kubernetes-exec*`,
`served-kubernetes-*`); none covers a read-only declaration or a read of one custom resource.

## Scope

- `adapters/kubernetes/spec/` and `contracts/reads/`: the read of one named custom resource of a configured
  collection (its `status` bounded and projected like the other reads), spec first, validated with `ess`.
- `adapters/kubernetes/src/` and `adapters/kubernetes/generated/descriptor.json`: the instance property that
  makes the instance read only; the pod read under the id the story chooses.
- The composition and the local CLI where an operation is admitted or refused by name, so a write operation
  name is refused for a read-only instance with the same refusal as an unadmitted operation.
- `docs/local-kubernetes-cli.md` and the Kubernetes onboarding page: a read-only worked configuration with
  the three reads above.

## Acceptance

- With a read-only Kubernetes instance named `cluster`, `connectors invoke kubernetes/cluster pods.list
  --input-json '{"namespace":"x"}'` answers with the pods of that namespace from a cluster (a disposable
  cluster or a recorded provider fixture, as the existing Kubernetes acceptance does).
- `namespaces.list` and the read of one application's state answer on the same instance; the application read
  returns the named custom resource's `status` and names the resource it came from.
- `connectors operations list` for the read-only instance names only read operations, and each of the
  instance's operations is a read (no create, update, delete, exec or port-forward).
- A write operation name (`pods.exec`, or any other name of a mutation) is refused by
  `connectors invoke` and `operations describe` on that instance, naming the operation and the read-only
  property, also when the configuration lists it in `operations` or sets its flag; such a configuration is
  refused when it loads.
- The same instance without the read-only property behaves as today.

## Not in this story

- A second Kubernetes connector or a read-only provider split from the existing one.
- Cluster-scoped custom resources, Secret reads, and any new write.
