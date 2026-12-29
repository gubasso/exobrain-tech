# Task: host

1. Ask the user where secrets are loaded today, for the names of the variables, and for a present folder of personal values. The user can look alone, in a terminal outside the agent session, because this command prints values:

   ```sh
   grep -nEi 'token|secret|key|passw' ~/.bashrc ~/.zshrc ~/.config/direnv/direnvrc
   ```

2. Ask for three choices. Recommend what the user already has.
   - The place for personal values. The user decides the folder and the file names, and the owner page shows one example. It lies outside each checkout and outside `/nix/store/`, which [every user of the system can read](https://nix.dev/manual/nix/latest/store/secrets).
   - The loader for plain values: none, the present loader of the user, one line in the `direnvrc` of the user, or the loader of the template for direnv and sops.
   - The secret tool, from the table of the owner page, with its limit.
3. Create the place: `mkdir -p -m 700 <folder>`. The user creates the files in it.
4. Set up the loader. direnv loads [`direnvrc` before every `.envrc`](https://github.com/direnv/direnv/blob/master/man/direnv.1.md#files). One line there loads one file of plain values, the same one for every project:
   - [`dotenv_if_exists "<file>"`](https://github.com/direnv/direnv/blob/master/man/direnv-stdlib.1.md#dotenv_if_exists-dotenv_path) reads plain `NAME=value` lines.
   - [`source_env_if_exists "<file>"`](https://github.com/direnv/direnv/blob/master/man/direnv-stdlib.1.md#source_env_if_exists-filename) serves a user who wants shared files. It runs the file as shell code, so each value needs `export`.

   In Home Manager, [`programs.direnv.stdlib`](https://github.com/nix-community/home-manager/blob/master/modules/programs/direnv.nix) holds the text of `direnvrc`.

   To pick the file by project, offer the template as one choice. Read its `README.md` and `direnvrc.sh`, and add the text of `direnvrc.sh` unchanged. It reads only `project-env/` in the configuration folder of the user, so that folder is then the place. Write no other loader of this kind.

   To share values between projects, a value file names a shared file with `source_env`, and one `sops exec-env` runs inside another. The owner page shows both forms under "Values that several projects use".
5. Link the documentation of the secret tool. The user installs it, creates the key, and configures it.
6. Give the user this list for the move of the present secrets, with the names filled in:
   1. Put each secret into the secret tool, for example with `sops edit <file>`.
   2. Delete it from the old place. In a managed file, delete it in the source and activate.
   3. Open a new terminal and make sure that `[ -z "${NAME+x}" ] && echo unset` prints `unset`. For a variable from direnv, do this in a project with an `.envrc`.
   4. Start the command that needs the secret in the command form of the owner page.
   5. Replace the secret at its service, if a program in the old shell was not trusted with it.
