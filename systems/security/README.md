# Security

> Main doc for security related topic

<!--TOC-->

- [General](#general)
- [Pages](#pages)
- [References](#references)

<!--TOC-->

## General

How to generate a secure password?

For example you can generate a 128 character password (must all be on one line) with:[^1]

```sh
openssl rand -base64 128 | tr -d '\n' > /etc/restic/pw.txt
```

## Pages

- [crash files](./crash-files.md): why a developer machine stores no core dump, how to turn the storage off with systemd, and what stays in the journal.
- [kitty remote control](./kitty-remote-control.md): why a kitty password is no guard against an agent, and the `socket-only` guard with a denied socket.

## References

[^1]: https://github.com/erikw/restic-automatic-backup-scheduler "github erikw /
    restic-automatic-backup-scheduler"
