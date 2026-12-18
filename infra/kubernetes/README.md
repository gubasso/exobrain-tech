# Kubernetes

Kubernetes is an infrastructure domain of its own. It covers workload scheduling, application reconciliation, networking, service discovery, storage, security and cluster operations. Containers and images are the primitives below it, and [containers](../containers/README.md) documents them.

- [Kubernetes concepts](./kubernetes.md) explains the control plane, worker nodes, core objects, Service types, images and packaging.
- [kubectl](./kubectl.md) holds the command surface: inspect, create, expose, scale, update, roll back and apply.
- [Minikube](./minikube.md) runs a local single-node cluster for learning and tests.
- [Deployment architecture study](./deployment-architecture-study.md) defines a comparison and a proof of concept for a later decision on Kubernetes, with self-managed lightweight clusters and managed clusters.

Select Kubernetes when the benefits of orchestration justify its operational complexity. Treat cluster operations, application state and recovery as separate responsibilities.
