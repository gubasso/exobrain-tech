# Minikube

Minikube runs a local Kubernetes cluster for learning and tests. It simulates a cluster on a workstation. It is a development environment, and a working Minikube cluster is no proof of a production deployment.

The default Minikube cluster is a single-node cluster. One virtual machine or container, according to the driver, runs the control plane and the worker roles together. [Kubernetes concepts](./kubernetes.md) explains those roles.

## Commands

```text
minikube start --driver=<driver>
minikube status
minikube dashboard
minikube service <service>
```

- `<driver>` selects how Minikube runs the node, for example `virtualbox`.
- `minikube status` reports the state of the local cluster.
- `minikube dashboard` opens the Kubernetes web dashboard.
- `minikube service` opens a Service in a browser. `--url` prints its address instead. Use it for a `LoadBalancer` Service, whose external IP stays `<pending>` on Minikube. `kubectl expose deployment` names the Service after the Deployment by default.

## Images

The local cluster does not use the images of the workstation implicitly. Push the image to a registry that the cluster reaches, or load the local image into the cluster explicitly.

## Sources

- [Minikube](https://minikube.sigs.k8s.io/docs/)
- [Install tools](https://kubernetes.io/docs/tasks/tools/)
