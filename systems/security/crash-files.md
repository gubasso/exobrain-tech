# Crash files

A crash file, also called a core dump, is [an image of the memory of a process](https://www.freedesktop.org/software/systemd/man/latest/systemd-coredump.html). So it can hold a login or a token that the program had in memory. On a developer machine, store none.

By default, systemd stores each crash file in `/var/lib/systemd/coredump/` and [deletes it after a few days](https://www.freedesktop.org/software/systemd/man/latest/systemd-coredump.html). The steps below stop the storage and delete the files that exist.

## Prerequisites

- systemd handles the crashes: `cat /proc/sys/kernel/core_pattern` prints a line with `systemd-coredump` or `systemd/coredumpd`.
- An account that can use `sudo`.

## Steps

1. Create the folder for the configuration.

   ```sh
   sudo mkdir -p /etc/systemd/coredump.conf.d
   ```

2. Write [the drop-in](https://www.freedesktop.org/software/systemd/man/latest/coredump.conf.html), a small file that overrides the main configuration.

   ```sh
   printf '[Coredump]\nStorage=none\n' | sudo tee /etc/systemd/coredump.conf.d/60-no-storage.conf
   ```

   ```text
   [Coredump]
   Storage=none
   ```

3. If `systemctl is-active systemd-coredumpd.service` prints `active`, reload that service. It [reads the configuration only when it starts](https://www.freedesktop.org/software/systemd/man/latest/coredump.conf.html).

   ```sh
   sudo systemctl reload systemd-coredumpd.service
   ```

4. Print the configuration [with all its drop-ins](https://www.freedesktop.org/software/systemd/man/latest/systemd-analyze.html). The last `Storage=` line applies, and it must be `none`.

   ```sh
   systemd-analyze cat-config systemd/coredump.conf
   ```

   ```text
   # /etc/systemd/coredump.conf.d/60-no-storage.conf
   [Coredump]
   Storage=none
   ```

5. Delete the stored files. The command asks no question, and the files do not reach the trash.

   ```sh
   sudo find /var/lib/systemd/coredump -type f -delete
   ```

6. Make sure that no file is left. The command prints nothing.

   ```sh
   sudo find /var/lib/systemd/coredump -type f
   ```

## The price

[`coredumpctl debug`](https://www.freedesktop.org/software/systemd/man/latest/coredumpctl.html) opens a stored crash file in a debugger. With no stored file, you cannot debug a crash afterwards. To debug one, remove the drop-in, reload the service as in step 3, and cause the crash again.

## What stays

- The journal keeps an entry for each crash. Its field [`COREDUMP_ENVIRON`](https://www.freedesktop.org/software/systemd/man/latest/systemd-coredump.html) can hold the environment variables of the program, and `Storage=none` does not change that. A secret that the program [fetches at the time of use](../../infra/secrets-management/development-secrets.md#a-fetch-at-the-time-of-use) is in no variable.
- Crash files from an earlier `Storage=journal` stay [in the journal](https://www.freedesktop.org/software/systemd/man/latest/coredump.conf.html), and step 5 does not delete them.
- systemd still [writes the crash file to the disk for a short time](https://www.freedesktop.org/software/systemd/man/latest/coredump.conf.html), because it reads the stack trace from it. If you also set `ProcessSizeMax=0`, systemd keeps only the log entry, with no stack trace.
