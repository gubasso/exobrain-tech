# Exobrain Tech

This repository is a public technical knowledge base. The KB is the library, the content itself. It is the knowledge product, and it lives in the top-level knowledge folders. `crates/` holds the programs that the repository ships to the projects that follow its rules, starting with the `exobrain` CLI. `_docs/` holds the repository governance and the metadata about both. It is not the product itself.

## KB Index

This index is the one page that states what belongs in each top-level knowledge folder. The filesystem owns which folders exist. A new top-level folder gets its entry here in the change that adds it.

- [programming/](./programming/) - language-agnostic software craft: architecture, CLI design, testing, [the place and cost of tests, linters, and other checks](./programming/testing/check-classification.md), specs, project bootstrap, and [agent integration](./programming/agent-integration/README.md), with [the git rules of a coding agent](./programming/agent-integration/git-safeguard.md#the-recommendation).
- [languages/](./languages/) - guidance for one programming language each, such as Bash, Python, Rust, and Nix.
- [platforms/](./platforms/) - application platforms and their ecosystems, such as blockchains and the web.
- [infra/](./infra/) - cloud, containers, Kubernetes, devops, networking, identity, secrets, storage, servers, and operations.
- [systems/](./systems/) - operating systems, shells, desktop, email, security, and local system notes.
- [tools/](./tools/) - individual developer tools, such as Git, Nix, editors, and AI tooling.
- [data/](./data/) - databases and data engineering.
- [workflows/](./workflows/) - repeatable work patterns and operating procedures that cross tools and subjects.
- [company-tech-stack/](./company-tech-stack/README.md) - named, reusable company technology stacks that compose the knowledge folders into deployable reference architectures.

## Uncategorized Notes

- [workflows/general-notes.md](workflows/general-notes.md) - staging area for uncategorized general notes and link collections from the original main index of the KB. Promote each entry into the knowledge folder that owns its subject when it matures.

## Host requirements

The devshell of `flake.nix` supplies every other tool. [`host-requirements.toml`](./host-requirements.toml) lists each host tool that a recipe, a hook, or a script calls. The host also supplies the coreutils and the standard ELF loader, `/lib64/ld-linux-x86-64.so.2`. On NixOS, nix-ld supplies the loader.

## Contributing

[`CONTRIBUTING.md`](./CONTRIBUTING.md) holds the setup, the checks, and the workflow of a change.

## License

The [Creative Commons Attribution 4.0 International](LICENSE) license (CC BY 4.0) covers the knowledge content. The [MIT License](LICENSE-MIT) covers the software under `crates/`. Copyright 2026 Gustavo Basso.
