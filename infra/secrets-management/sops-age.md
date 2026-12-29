# SOPS, age and declarative secrets

SOPS encrypts structured configuration files and keeps their structure editable. age provides encryption to recipients. sops-nix brings encrypted secrets into a NixOS configuration, and decrypts them at run time with controlled file ownership and permissions.

## Storage and recipients

Store the encrypted files and the recipient rules in a private Git repository. Private keys and plaintext stay out of it. Use separate recipients and keys per company, environment, and role. Back up the recovery decryption keys independently. Review a change of recipients as carefully as an access change.

Rotation removes the recipient and encrypts the data again. If the underlying secrets were possibly exposed, rotate them too.

## Runtime handling

Keep decrypted content out of Nix store derivations and committed files. Use runtime secret files with narrowly scoped owners, modes, and service configuration. Logs, debug output, and build artifacts never show plaintext. Verify the order of secret generation and the reload behavior of each service.

To give a SOPS file to one command on the machine of a developer, use a design from [Development secrets](./development-secrets.md).

## Gaps

- Git history records ciphertext changes. Nothing records each offline decryption centrally.
- SOPS issues no expiring database or cloud credentials, and it cannot revoke plaintext that was already decrypted.
- It has no runtime credential API for CI workers.
- It does not replace human password sharing or recovery procedures.

Use SOPS for encrypted static and bootstrap configuration. Use a [shared password manager](./human-secrets.md) for human records. Add a [runtime secrets service](./openbao.md) when dynamic credentials, audit, or native CI retrieval justify it.

## Sources

- [SOPS](https://github.com/getsops/sops)
- [age](https://github.com/FiloSottile/age)
- [sops-nix](https://github.com/Mic92/sops-nix)
