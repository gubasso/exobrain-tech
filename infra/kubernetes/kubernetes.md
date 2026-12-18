# Kubernetes concepts

Kubernetes reconciles the desired state of workloads with the observed state of the cluster. A cluster runs on one node or on many nodes. A production cluster has topology and recovery requirements that a local learning cluster does not have.

[kubectl](./kubectl.md) holds the command surface. [Minikube](./minikube.md) holds the local learning cluster.

## Cluster architecture

- The control plane serves the Kubernetes API and runs the scheduling and reconciliation components. Course material calls the node that runs it the master node.
- A worker node runs the scheduled Pods with kubelet and a compatible container runtime.
- kubelet runs on each worker node. It manages the Pods and their containers, and it monitors the health of each Pod.

## Core objects

- A Pod is the unit that Kubernetes schedules. It holds one or more containers.
- The containers of a Pod share a network namespace and the volumes that the Pod declares. They reach each other on `localhost`.
- A Pod has a cluster-internal IP address. The address changes when a controller replaces the Pod.
- A Pod behaves like a plain container for data. Pod-local data is ephemeral unless the Pod declares persistent storage.
- A Deployment manages ReplicaSets and the desired number of replicas of a stateless workload. One Deployment controls many Pods, and one cluster runs many Deployments.
- StatefulSets and other controllers serve workloads that a Deployment does not fit.
- A Service gives a group of Pods one stable address and selects the Pods that receive its traffic. A Service is internal to the cluster by default, and its type can expose it externally.
- A Volume attaches storage to a Pod. PersistentVolumes and PersistentVolumeClaims manage storage resources and the claims on them. Storage class, attachment, durability and backup depend on the implementation.
- ConfigMaps and Secrets hold configuration. Kubernetes Secrets need an access policy and an encryption policy.

## Service types

| Type           | Reach                                                    | Behavior                                                                                                                                                                             |
| -------------- | -------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `ClusterIP`    | Inside the cluster only                                  | The default type                                                                                                                                                                     |
| `NodePort`     | External, at the IP address of a worker node             | Opens a port on the nodes. Network policy and firewalls decide who reaches it                                                                                                        |
| `LoadBalancer` | External, at an address that the load balancer generates | Distributes incoming traffic evenly across all Pods of the Service. It works only where the infrastructure integrates a load balancer. Minikube shows the external IP as `<pending>` |

## Images and registries

A container in a Pod runs from an image that the cluster pulls. The cluster does not run on the workstation that sends the command, so it does not search that workstation for an image by name. The image must sit in a registry that the nodes reach, or a local cluster must load it explicitly.

A changed image reference in the Pod template starts a rollout. The same tag pushed again does not change the reference, so the Deployment does not update. Prefer immutable image digests and reviewed configuration to mutable tags.

A rollback restores a prior Deployment revision. Data recovery and schema migrations need their own handling.

## Packaging and declarative state

- A manifest declares objects in a YAML file, and `kubectl apply` reconciles the cluster with it. This is the declarative approach. The imperative commands of [kubectl](./kubectl.md) change objects one at a time.
- Helm packages related Kubernetes manifests as charts with values. It acts as a package manager for Kubernetes.
- A GitOps controller reconciles the cluster with versioned desired state.
- Use Helm or GitOps when they reduce operational complexity. Check cluster APIs, security and chart provenance first.
- A manifest generator, such as the Kubernetes YAML Generator of Octopus, drafts a manifest from a form.
- Kubermatic Kubernetes Platform automates the operation of thousands of Kubernetes clusters across multi-cloud, on-premises and edge environments, according to its vendor.

## Sources

- [Kubernetes concepts](https://kubernetes.io/docs/concepts/)
- [Install tools](https://kubernetes.io/docs/tasks/tools/)
- [Helm](https://helm.sh/docs/)
- [What is Helm, by Harness](https://harness.io/blog/continuous-delivery/what-is-helm/)
- [Kubernetes YAML Generator, powered by Octopus](https://k8syaml.com/)
- [Kubermatic](https://www.kubermatic.com/)
