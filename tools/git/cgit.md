# cgit

cgit is a read-only web browser for the Git repositories on a server. It shows source trees, history, commit diffs, branches, tags, and snapshots. It has no issue tracker and no merge workflow. Gitolite keeps the authorization of SSH writes.

## Private browsing

Host the CGI application behind a reverse proxy. Limit network access to trusted private peers or a private subnet. Tailscale is one option for that layer, and [private service ingress](../../infra/networking/private-service-ingress.md) describes the design.

A member of the private network can still lack the rights to a repository. Add a repository visibility filter that reads a trusted mapping from identity to repository, or use separate views or another authorization layer. A private endpoint is no reason to list every repository.

The cgit configuration can list repositories and apply filters. Verify the cgit build and the authentication approach that you deploy. Give the web process access only to the Git data that it reads. The web process accepts no push and reads no Gitolite administration data.

Test each route on its own, with an authorized identity and with an unauthorized one:

- the repository index
- each repository route
- snapshots
- raw file views
- each HTTP clone route

## Releases and documentation

An annotated Git tag carries release notes, a target object, and an optional signature. cgit shows tags and the Markdown source of documents. A tag annotation can hold the locations and checksums of release artifacts. Verify how the deployed version renders these links. cgit has no release asset database. A generated documentation site or release catalog can read Git as its source. [Git-native release distribution](../../workflows/git-release-distribution.md) covers the release side.

## Trade-offs

cgit is small, and its maintenance scope is narrow. It has no forge collaboration and no integrated mapping from identity to repository access. Test private reachability and per-repository access, and assume neither. Another browser or a forge is the better fit when browsing and review must work together.

## Sources

- [cgit project and cgitrc manual](https://git.zx2c4.com/cgit/)
- [Gitolite](./gitolite.md)
- [Private service ingress](../../infra/networking/private-service-ingress.md)
