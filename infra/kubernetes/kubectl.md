# kubectl

kubectl is the API client of Kubernetes. It sends instructions to a cluster. It acts on the current kubeconfig context with the credentials of that context. It runs on a workstation or on any host with a kubeconfig, and it does not need to run on a cluster node. The [install tools page](https://kubernetes.io/docs/tasks/tools/) installs it.

The commands below are reference examples with placeholders, not a deployment recipe. [Kubernetes concepts](./kubernetes.md) explains the objects that they change.

## Inspect

Confirm the target context before a command changes state.

```text
kubectl config current-context
kubectl get nodes
kubectl get <objects>
kubectl delete <object> <name>
```

- `<objects>` names a kind, such as `pods`, `deployments` or `services`. `kubectl get` lists the objects of that kind.
- `kubectl delete` deletes one named object.

## Create and expose a Deployment

```text
kubectl create deployment <name> --image=<image>
kubectl expose deployment <name> --type=<type> --port=8080
kubectl create service clusterip <name> --tcp=<port>:<target-port>
kubectl scale deployment/<name> --replicas=3
```

- `kubectl create deployment` creates a Deployment whose Pods run a container from `<image>`. The image must sit in a registry that the cluster reaches, because the cluster does not search the workstation for it.
- `kubectl expose deployment` creates a Service for the Pods of the Deployment and takes the selector from it. `<type>` is `ClusterIP`, `NodePort` or `LoadBalancer`, which the [service types](./kubernetes.md#service-types) table describes.
- `kubectl create service` creates a Service directly, with no Deployment to copy a selector from. Its type is a subcommand in lowercase: `clusterip`, `nodeport` or `loadbalancer`.
- `kubectl scale` changes the desired number of replicas. After it, `kubectl get pods` lists three Pods.

## Update a Deployment

A CI workflow builds and pushes a new image when the code of the application changes. Point the Deployment at the new image to deploy that version.

```text
kubectl set image deployment/<name> <container>=<image>:<tag>
kubectl rollout status deployment/<name>
kubectl rollout history deployment/<name>
kubectl rollout history deployment/<name> --revision=<revision>
```

- `<container>` is the name of the container in the Pod template. The dashboard or `kubectl describe deployment/<name>` shows it.
- `<image>:<tag>` is the image that the registry holds, for example `example/app:v2`. The cluster updates only when the reference differs from the current one. The same tag again starts no rollout.
- `kubectl rollout status` follows the progress of the update.
- `kubectl rollout history` lists the revisions of the Deployment. `--revision` adds the details of one revision.

## Roll back a Deployment

A typo in the image name or tag, or an image missing from the registry, leaves the rollout stuck. The new Pods cannot pull the image. End the rollout and return to a prior revision.

```text
kubectl rollout undo deployment/<name>
kubectl rollout undo deployment/<name> --to-revision=<revision>
```

- `kubectl rollout undo` with no revision undoes the latest rollout.
- `--to-revision` returns to the named revision.
- A rollback restores the Pod template only. Data and migrations need their own recovery.

## Apply a manifest

The declarative approach describes the objects in a YAML file and applies the file. Keep the file in version control and review it like code.

```text
kubectl apply -f <name>.yaml
```
