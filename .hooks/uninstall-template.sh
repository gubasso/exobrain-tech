#!/usr/bin/env bash
# Run the uninstall script of programming/cli-design/templates/uninstall/
# (ADR-executable-artifacts-in-the-library).
#
# Each case installs a made-up program, `demo`, in a throwaway home, runs the
# script there, and looks at what is left. PATH holds only stubs of the package
# managers and links to the few tools that the script needs, so no case reaches
# the real home or a real package manager. The cases run side by side.
#
# The optional argument is the root of the tree to judge. .hooks/test-gates.sh
# passes a throwaway tree to see the check fail.
#
# The run at the end calls each `case_` function by its name in a variable,
# which shellcheck does not follow.
# shellcheck disable=SC2329
set -u

root=${1:-$(cd "$(dirname "$0")/.." && pwd)}
template=$root/programming/cli-design/templates/uninstall/uninstall.sh
unset "${!XDG_@}"

[[ -f $template ]] || {
  echo "FAIL uninstall-template: missing $template"
  exit 1
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
export HOME=$work/no-home
out=''
mkdir "$work/tools"
for tool in awk bash env grep head readlink rm rmdir sed sha256sum; do
  ln -s "$(type -P "$tool")" "$work/tools/$tool"
done

# --- The fixture -------------------------------------------------------------

# stub <file> writes a command that logs its folder and its arguments, and then
# runs the lines on stdin.
stub() {
  mkdir -p "${1%/*}"
  {
    echo '#!/usr/bin/env bash'
    echo "echo \"\$PWD: \${0##*/} \$*\" >> '$home/log'"
    cat
  } > "$1"
  chmod +x "$1"
}

# created <path> writes a file and names it in the list.
created() {
  mkdir -p "${1%/*}"
  echo "content of ${1##*/}" > "$1"
  sha256sum "$1" >> "$list"
}

# install <case> [<folder of the program>] makes a home with the program, two
# files of a skill, the list, and the script.
install() {
  home=$work/$1/user
  bin=${2:-$home/.cargo/bin}
  list=$home/.local/state/demo/created-files
  script=$home/.local/share/demo/uninstall.sh
  skill=$home/.claude/skills/demo-setup
  mkdir -p "$home/stubs" "${list%/*}" "${script%/*}"
  : > "$home/log"
  stub "$bin/demo" < /dev/null
  created "$skill/SKILL.md"
  created "$skill/references/more.md"
  sed "s/^name=.*/name='demo'/" "$template" > "$script"
  sha256sum "$script" >> "$list"
}

# with_cargo makes cargo own the program, in a package with another name.
with_cargo() {
  touch "$home/.cargo/.crates.toml"
  stub "$home/stubs/cargo" << 'STUB'
at=$PWD
while :; do
  for file in "$at/rust-toolchain.toml" "$at/.cargo/config.toml"; do
    [[ -e $file ]] && echo "HOSTILE $file" >> "$HOME/log"
  done
  [[ -n $at ]] || break
  at=${at%/*}
done
case $1 in
  install) printf 'other v1.0.0:\n    other\ndemo-cli v2.0.0 (/src/demo):\n    demo\n' ;;
  uninstall) rm "$HOME/.cargo/bin/demo" ;;
esac
STUB
}

# with_nix makes `demo` a program of the Nix store. <store path> is what the
# profile holds.
with_nix() {
  rm "$bin/demo"
  ln -s "$(readlink -f "$(type -P shfmt)")" "$bin/demo"
  stub "$home/stubs/nix" << STUB
case \$4 in
  list) printf 'Name:               \e[1mdemo-entry\e[0m\nStore paths:        /nix/store/x-first $1\n' ;;
  remove) rm '$bin/demo' ;;
esac
STUB
}

# with_receipt <install prefix> makes the shell installer own the program.
with_receipt() {
  receipt=$home/.config/demo-cli/demo-cli-receipt.json
  mkdir -p "${receipt%/*}"
  printf '{"binaries":["demo"],"install_layout":"flat","install_prefix":"%s","version":"1.0.0"}\n' \
    "$1" > "$receipt"
}

command_line() {
  env -i ${more_env:+"$more_env"} HOME="$home" PATH="$home/stubs:$bin:${more_path:-$home/none}:$work/tools" bash "$script"
}

# run [<answer>] puts the output in `out` and the exit code in `code`.
run() {
  out=$(command_line <<< "${1:-y}" 2>&1)
  code=$?
}

# --- The checks --------------------------------------------------------------

bad() {
  printf 'FAIL uninstall-template: %s: %s\n%s\n' "$case" "$1" "${out:-}"
  failed=1
}
says() { [[ $out == *"$1"* ]] || bad "the output does not say: $1"; }
exits() { [[ $code == "$1" ]] || bad "exit code $code, and not $1"; }
stays() { for f in "$@"; do [[ -e $f || -L $f ]] || bad "$f is gone"; done; }
gone() { for f in "$@"; do [[ ! -e $f && ! -L $f ]] || bad "$f is still there"; done; }
logged() { grep -qxF -- "$1" "$home/log" || bad "no call: $1, but: $(< "$home/log")"; }
asks_after() { [[ ${out%%Uninstall demo?*} == *"$1"* ]] || bad "the question comes before: $1"; }
removes_more='This command can also remove what no list names, such as stored login tokens.'
all_gone() { gone "$skill" "${list%/*}" "${script%/*}"; }

# --- The install sources -----------------------------------------------------

case_cargo() {
  install "$case"
  with_cargo
  run
  exits 0
  all_gone
  gone "$bin/demo"
  asks_after "Reads the packages of cargo with $home/stubs/cargo"
  asks_after "run    $home/stubs/cargo uninstall --root $home/.cargo demo-cli"
  asks_after "delete $skill/SKILL.md"
  asks_after "End each agent session"
  asks_after 'What the program runs in the background ends too.'
  asks_after "run    $bin/demo uninstall --yes"$'\n         '"$removes_more"
  logged "/: demo uninstall --yes"
  [[ $out != *'shell profile'* ]] || bad 'it names the shell profile for cargo'
  logged "/: cargo uninstall --root $home/.cargo demo-cli"
}

case_shell_installer_in_the_cargo_folder() {
  install "$case"
  with_cargo
  stub "$home/stubs/cargo" < /dev/null
  with_receipt "$home/.cargo"
  touch "$home/.cargo/env" "$home/.cargo/env.fish"
  run
  exits 0
  all_gone
  gone "$bin/demo" "$receipt"
  asks_after "delete $receipt"
  stays "$home/.cargo/env" "$home/.cargo/env.fish"
  says "can read it: $home/.cargo/env"
  says "can read it: $home/.cargo/env.fish"
}

case_shell_installer_in_a_flat_folder() {
  install "$case" "$work/$case/user/.local/bin"
  with_receipt "$bin"
  touch "${receipt%/*}/env.sh" "${receipt%/*}/env.fish"
  run
  exits 0
  all_gone
  gone "$bin/demo" "$receipt"
  stays "${receipt%/*}/env.sh" "${receipt%/*}/env.fish"
  says "can read it: ${receipt%/*}/env.sh"
  says "can read it: ${receipt%/*}/env.fish"
  [[ $out != *"can read it: $bin/env"* ]] || bad 'it names a file that is not there'
}

case_receipt_of_another_folder() {
  install "$case"
  with_receipt "$home/elsewhere"
  run
  exits 0
  stays "$bin/demo" "$receipt"
}

case_nix_profile() {
  install "$case"
  with_nix "$(readlink -f "$(type -P shfmt)" | cut -d/ -f1-4)"
  run
  exits 0
  all_gone
  gone "$bin/demo"
  asks_after "Reads the Nix profile with $home/stubs/nix"
  logged "/: nix --extra-experimental-features nix-command flakes profile remove demo-entry"
}

case_profile_of_nix_env() {
  install "$case"
  with_nix "$(readlink -f "$(type -P shfmt)" | cut -d/ -f1-4)"
  touch "${bin%/bin}/manifest.nix"
  run
  exits 0
  all_gone
  stays "$bin/demo"
  says 'run nix-env --uninstall demo-entry'
  ! grep -q 'profile remove' "$home/log" || bad 'nix changed the profile of nix-env'
}

case_nix_configuration() {
  install "$case"
  with_nix /nix/store/x-home-manager-path
  run
  exits 0
  all_gone
  stays "$bin/demo"
  says "delete the entry shfmt-"
  ! grep -q 'profile remove' "$home/log" || bad 'nix removed something'
}

case_nix_configuration_with_an_empty_profile() {
  install "$case"
  with_nix none
  stub "$home/stubs/nix" < /dev/null
  run
  exits 0
  all_gone
  stays "$bin/demo"
  says "delete the entry shfmt-"
}

case_nix_fails() {
  install "$case"
  with_nix none
  stub "$home/stubs/nix" <<< 'exit 1'
  run
  exits 0
  all_gone
  stays "$bin/demo"
  says 'a source that the script does not know'
  [[ $out != *'delete the entry'* ]] || bad 'it names an entry although nix failed'
}

case_unknown_source() {
  install "$case" "$work/$case/user/bin"
  run
  exits 0
  all_gone
  stays "$bin/demo"
  says "The program stays: $bin/demo"
}

case_program_gone() {
  install "$case"
  local outside=$work/$case/outside/c
  created "$outside"
  rm "$bin/demo"
  run
  exits 0
  all_gone
  says 'The program: not on PATH'
  stays "$outside"
  asks_after "keep   $outside: it is outside the home folder"
  says "This file stays: $outside: it is outside the home folder"
  [[ $out != *"$removes_more"* ]] || bad 'it speaks of a command that does not run'
  [[ $out != *'The command of demo decides'* ]] || bad 'it names a command that does not run'
}

case_two_copies() {
  install "$case"
  with_cargo
  more_path=$home/second
  stub "$more_path/demo" < /dev/null
  run
  exits 0
  stays "$more_path/demo"
  asks_after "keep   $more_path/demo, another copy on PATH"
}

case_the_package_manager_fails() {
  install "$case"
  with_cargo
  sed -i 's/uninstall) .*/uninstall) exit 3 ;;/' "$home/stubs/cargo"
  run
  exits 1
  stays "$bin/demo" "$list" "$script"
  says "This command failed: $home/stubs/cargo"
  with_cargo
  run
  exits 0
  all_gone
  gone "$bin/demo"
  says "gone   $skill/SKILL.md"
  [[ $out != *"keep   $skill"* && $out != *'This file stays'* ]] ||
    bad 'a deleted file counts as one that stays'
}

case_the_program_must_stay() {
  install "$case"
  with_cargo
  with_units 0
  stub "$bin/demo" <<< 'echo "the wrapper cannot move" >&2; exit 3'
  run
  exits 1
  stays "$bin/demo" "$list" "$script" "$skill/SKILL.md" "$units/demo.service"
  says $'the wrapper cannot move\n\nNothing was removed. demo must stay, for the reason above.'
  ! grep 'systemctl\|cargo uninstall' "$home/log" || bad 'it went on although the program must stay'
}

case_the_command_of_the_program_fails() {
  install "$case"
  with_cargo
  stub "$bin/demo" <<< 'exit 2'
  run
  exits 0
  all_gone
  gone "$bin/demo"
  says 'The command of demo failed. The script goes on with the list.'
}

case_a_project_with_its_own_cargo_files() {
  install "$case"
  with_cargo
  mkdir -p "$home/project/.cargo" "$home/project/sub"
  touch "$home/project/rust-toolchain.toml" "$home/project/.cargo/config.toml"
  cd "$home/project/sub" || return
  HOME=$home "$home/stubs/cargo" probe
  [[ $(grep -c HOSTILE "$home/log") == 2 ]] || bad 'the stub does not see the files of the project'
  : > "$home/log"
  run
  exits 0
  gone "$bin/demo"
  ! grep HOSTILE "$home/log" || bad 'cargo read a file of the project'
  ! grep -v '^/: ' "$home/log" || bad 'a program did not start in /'
}

# --- The files of the list ---------------------------------------------------

case_edited_file() {
  install "$case"
  echo mine >> "$skill/SKILL.md"
  run
  exits 0
  stays "$skill/SKILL.md"
  gone "$skill/references" "$list" "$script"
  says "This file stays: $skill/SKILL.md: its content is not the one that the program wrote"
}

case_entries_that_are_not_safe() {
  install "$case"
  local outside=$work/$case/outside
  mkdir -p "$home/real" "$home/folder" "$outside"
  created "$home/real/a"
  created "$outside/c"
  created "$home/real/d"
  ln -s "$home/real/a" "$home/linked-file"
  ln -s "$home/real" "$outside/into-home"
  local sum_a sum_d
  sum_a=$(sha256sum < "$home/real/a")
  sum_d=$(sha256sum < "$home/real/d")
  sed -i "\|$home/real/|d" "$list"
  {
    echo "${sum_a%% *}  $home/linked-file"
    echo "${sum_d%% *}  $home/folder/../real/d"
    echo "${sum_d%% *}  real/d"
    echo "${sum_d%% *}  $outside/into-home/d"
    echo "${sum_d%% *}  $home/folder"
    echo "${sum_a%% *}  $home/real/d"
  } >> "$list"
  run
  exits 0
  stays "$home/linked-file" "$home/folder" "$outside/c" "$home/real/a" "$home/real/d"
  gone "$skill" "$list" "$script"
  says "gone   real/d"
  for text in "$home/linked-file: $home/linked-file is a link" \
    "$home/folder/../real/d: it is not a direct path" \
    "$outside/c: it is outside the home folder" \
    "$home/folder: it is not a plain file" \
    "$home/real/d: its content"; do
    says "open   $text"
    says "This file stays: $text"
  done
}

# answer_after <command>... runs the command between the question and the yes.
answer_after() {
  local line='' part from to
  coproc ASK { command_line 2>&1; }
  exec {from}<&"${ASK[0]}" {to}>&"${ASK[1]}"
  while [[ $line != *'[y/N]'* ]] && IFS= read -r -t 20 -n 1 -d '' part <&"$from"; do
    line+=$part
  done
  "$@"
  echo y >&"$to"
  out=$line$(cat <&"$from")
}

# move_and_link <folder> <new place> leaves a link to the new place.
move_and_link() {
  mkdir -p "${2%/*}"
  mv "$1" "$2"
  ln -s "$2" "$1"
}

case_a_folder_becomes_a_link_after_the_question() {
  install "$case"
  answer_after move_and_link "$skill" "$home/moved"
  asks_after "delete $skill/SKILL.md"
  stays "$home/moved/SKILL.md" "$home/moved/references/more.md" "$skill"
  says "$skill/SKILL.md: $skill is a link"
}

case_the_real_path_changes_after_the_question() {
  install "$case"
  answer_after move_and_link "$home/.claude" "$home/dotfiles/claude"
  stays "$skill/SKILL.md"
  says "$skill/SKILL.md: its real path is not the one of the plan"
}

case_folders_of_the_user_are_links() {
  install "$case"
  with_units 0
  move_and_link "$home/.config/systemd" "$home/dotfiles/systemd"
  move_and_link "$home/.config" "$home/dotfiles/config"
  move_and_link "$home/.claude/skills" "$home/dotfiles/demo/skills"
  run
  exits 0
  all_gone
  gone "$home/dotfiles/systemd/user/demo.service" "$home/dotfiles/demo/skills/demo-setup"
  stays "$home/.config" "$home/.config/systemd" "$home/.claude/skills" "$home/dotfiles/demo/skills"
  asks_after "delete $skill/SKILL.md, which is $home/dotfiles/demo/skills/demo-setup/SKILL.md"
  asks_after "delete $units/demo.service, which is $home/dotfiles/systemd/user/demo.service"
  logged "/: systemctl --user disable --now -- demo.service"
}

case_a_skill_is_a_link_to_its_source() {
  install "$case"
  move_and_link "$skill" "$home/src/setup"
  run
  exits 0
  stays "$skill" "$home/src/setup/SKILL.md" "$home/src/setup/references/more.md"
  says "This file stays: $skill/SKILL.md: $skill is a link"
}

case_the_folder_of_the_program_is_a_link() {
  install "$case"
  move_and_link "$home/.local/share/demo" "$home/src/data"
  run
  exits 0
  stays "$home/src/data/uninstall.sh"
  says "This file stays: $script: $home/.local/share/demo is a link"
}

case_a_link_leads_outside_the_home() {
  install "$case"
  local outside=$work/$case/outside
  move_and_link "$home/.claude" "$outside/claude"
  run
  exits 0
  stays "$outside/claude/skills/demo-setup/SKILL.md"
  says "$skill/SKILL.md: it is outside the home folder, at $outside/claude"
}

case_the_home_is_a_link() {
  install "$case"
  with_cargo
  move_and_link "$home" "$work/$case/real"
  run
  exits 0
  all_gone
  gone "$bin/demo"
}

case_the_program_deletes_a_file_outside_the_home() {
  install "$case"
  local outside=$work/$case/outside/c
  created "$outside"
  stub "$bin/demo" <<< "rm '$outside'"
  run
  exits 0
  all_gone
  gone "$outside"
  asks_after "open   $outside: it is outside the home folder. The command of demo decides."
  [[ $out != *"keep   $outside"* ]] || bad 'it promises to keep a file that the command can delete'
  [[ $out != *'This file stays'* ]] || bad 'a file that is gone counts as one that stays'
}

case_a_file_of_the_user_in_a_folder() {
  install "$case"
  echo mine > "$skill/references/notes.md"
  run
  exits 0
  stays "$skill/references/notes.md"
  gone "$skill/SKILL.md" "$skill/references/more.md"
}

case_a_file_that_the_user_writes_in() {
  install "$case"
  : > "$home/.local/share/demo/notes"
  run
  exits 0
  stays "$home/.local/share/demo/notes"
  gone "$script" "$skill"
}

case_folders_of_other_programs() {
  install "$case"
  rm "$bin/demo"
  run
  stays "$home/.claude/skills" "$home/.local/state" "$home/.local/share"
}

case_the_program_deletes_its_files_first() {
  install "$case"
  stub "$bin/demo" <<< "rm -r '$skill' '$list'"
  run
  exits 0
  all_gone
  [[ $out != *'This file stays'* ]] || bad 'a deleted file counts as one that stays'
}

case_configuration_and_state() {
  install "$case"
  mkdir -p "$home/.config/demo"
  touch "$home/.config/demo/config.toml" "$home/.local/state/demo/demo.log"
  run
  exits 0
  stays "$home/.config/demo/config.toml" "$home/.local/state/demo/demo.log"
  gone "$list"
  says 'What is left of your configuration and other state, such as stored login tokens, stays in these folders:'
  local end=${out##*tokens, stays in these folders:}
  [[ $end == *"$home/.config/demo"*"$home/.local/state/demo"*"$home/.local/share/demo"* ]] ||
    bad 'the end does not name the three folders'
}

# --- The systemd units -------------------------------------------------------

# with_units names a service and a path unit in the list. The stub of systemctl
# logs if the file of the unit is still there, and ends with <exit code>.
with_units() {
  units=$home/.config/systemd/user
  created "$units/demo.service"
  created "$units/demo.path"
  stub "$home/stubs/systemctl" << STUB
[[ -n \${5:-} && -f $units/\$5 ]] && echo "file of \$5 is there" >> '$home/log'
exit $1
STUB
}

case_units_of_a_program_that_is_gone() {
  install "$case"
  rm "$bin/demo"
  with_units 0
  run
  exits 0
  all_gone
  gone "$units/demo.service" "$units/demo.path"
  for unit in demo.service demo.path; do
    asks_after "run    $home/stubs/systemctl --user disable --now -- $unit"
    logged "/: systemctl --user disable --now -- $unit"
    logged "file of $unit is there"
  done
  # The list names the service first, and the path unit must still go first.
  local calls plan=${out%%Uninstall demo?*}
  calls=$(grep ': systemctl' "$home/log" | sed 's/.* //')
  [[ $calls == $'demo.path\ndemo.service\ndaemon-reload' ]] || bad "wrong order: $calls"
  [[ $plan == *'-- demo.path'*'-- demo.service'*'--user daemon-reload'* ]] ||
    bad 'the plan has another order'
}

case_units_outside_the_home() {
  install "$case"
  rm "$bin/demo"
  with_units 0
  local outside=$work/$case/outside
  move_and_link "$home/.config" "$outside"
  run
  exits 0
  all_gone
  stays "$outside/systemd/user/demo.service" "$outside/systemd/user/demo.path"
  for unit in demo.service demo.path; do
    asks_after "run    $home/stubs/systemctl --user disable --now -- $unit"
    logged "/: systemctl --user disable --now -- $unit"
  done
  [[ $out != *'daemon-reload'* ]] || bad 'the plan names a reload'
}

case_units_of_another_configuration_folder() {
  install "$case"
  rm "$bin/demo"
  with_units 0
  more_env=XDG_CONFIG_HOME=$home/other
  run
  exits 0
  all_gone
  gone "$units/demo.service" "$units/demo.path"
  for unit in demo.service demo.path; do
    asks_after "run    $home/stubs/systemctl --user disable --now -- $unit"
    logged "file of $unit is there"
  done
}

case_units_are_links_of_the_user() {
  install "$case"
  with_units 0
  for unit in demo.service demo.path; do move_and_link "$units/$unit" "$home/src/$unit"; done
  stub "$home/stubs/systemctl" <<< "[[ \$2 != disable ]] || rm \"$units/\$5\""
  run
  exits 0
  stays "$home/src/demo.service" "$home/src/demo.path"
  gone "$units/demo.service" "$units/demo.path"
  asks_after '--user daemon-reload'
  logged "/: systemctl --user daemon-reload"
}

case_an_edited_unit() {
  install "$case"
  with_units 0
  echo mine >> "$units/demo.service"
  echo mine > "$units/other.service"
  created "$home/.claude/skills/demo-setup/example.service"
  run
  exits 0
  stays "$units/demo.service" "$units/other.service"
  gone "$units/demo.path"
  logged "/: systemctl --user disable --now -- demo.path"
  logged "/: systemctl --user disable --now -- demo.service"
  logged "/: systemctl --user daemon-reload"
  says "This file stays: $units/demo.service: its content"
  [[ $(grep -c 'systemctl --user disable' "$home/log") == 2 ]] || bad 'systemctl got another unit'
  [[ $out != *'-- other.service'* && $out != *'-- example.service'* ]] ||
    bad 'the plan names a unit that the script does not stop'
}

case_only_edited_units() {
  install "$case"
  with_units 0
  echo mine >> "$units/demo.service"
  echo mine >> "$units/demo.path"
  run
  exits 0
  stays "$units/demo.service" "$units/demo.path"
  logged "/: systemctl --user disable --now -- demo.service"
  ! grep 'daemon-reload' "$home/log" || bad 'a reload ran although each unit file stays'
  [[ $out != *'daemon-reload'* ]] || bad 'the plan names a reload'
}

case_a_unit_changes_after_the_question() {
  install "$case"
  with_units 0
  stub "$home/stubs/systemctl" <<< "echo mine >> \"$units/\${5:-none}\""
  run
  exits 0
  stays "$units/demo.service" "$units/demo.path"
  ! grep 'daemon-reload' "$home/log" || bad 'a reload ran although each unit file stays'
}

case_systemctl_fails() {
  install "$case"
  with_cargo
  with_units 1
  run
  exits 1
  stays "$units/demo.service" "$units/demo.path" "$skill/SKILL.md" "$bin/demo" "$list" "$script"
  says "systemctl did not stop these units:"
  says "  $units/demo.path"
  says "  $units/demo.service"
  says "The script itself deleted nothing. Stop each unit, and run $script again."
  says 'If systemd does not run here, delete each unit file above, and run the script again.'
  ! grep 'daemon-reload\|cargo uninstall' "$home/log" || bad 'it went on after the failure'

  # systemctl still fails, so only the missing unit files let this run pass.
  rm "$units/demo.service" "$units/demo.path"
  : > "$home/log"
  run
  exits 0
  all_gone
  gone "$bin/demo"
  logged "/: demo uninstall --yes"
  ! grep ': systemctl' "$home/log" || bad 'it stops a unit with no file'
}

case_systemctl_works_in_the_second_run() {
  install "$case"
  with_cargo
  with_units 1
  run
  exits 1
  stub "$home/stubs/systemctl" < /dev/null
  run
  exits 0
  all_gone
  gone "$units/demo.service" "$units/demo.path" "$bin/demo"
  [[ $(grep -c ': demo uninstall --yes' "$home/log") == 2 ]] ||
    bad 'the second run does not call the command of the program'
}

case_one_unit_does_not_stop() {
  install "$case"
  with_units 0
  stub "$home/stubs/systemctl" <<< '[[ ${5:-} != demo.path ]]'
  run
  exits 1
  stays "$units/demo.service" "$units/demo.path" "$skill/SKILL.md" "$list" "$script"
  says "  $units/demo.path"
  logged "/: systemctl --user disable --now -- demo.service"
  [[ ${out##*did not stop these units:} != *"$units/demo.service"* ]] ||
    bad 'it names a unit that stopped'
}

case_the_reload_fails() {
  install "$case"
  with_units 0
  stub "$home/stubs/systemctl" <<< '[[ $2 != daemon-reload ]]'
  run
  exits 0
  all_gone
  gone "$units/demo.service" "$units/demo.path"
  says 'systemd did not read its units again. The script goes on.'
}

case_no_systemctl() {
  install "$case"
  with_units 0
  rm "$home/stubs/systemctl"
  run
  exits 0
  all_gone
  gone "$units/demo.service"
  says 'There is no systemctl to stop demo.service. The script goes on.'
}

# --- The stops ---------------------------------------------------------------

# refuses says that nothing changed, and that the output names what is known.
refuses() {
  exits 1
  stays "$skill/SKILL.md" "$script" "$bin/demo"
  says "$list"
  says "$script"
  says "$bin/demo"
  [[ $out != *'Uninstall demo?'* ]] || bad 'it asks although it has no list'
  [[ ! -s $home/log ]] || bad "it ran: $(< "$home/log")"
}

case_no_list() {
  install "$case"
  rm "$list"
  run
  refuses
}

case_empty_list() {
  install "$case"
  : > "$list"
  run
  refuses
  stays "$list"
}

case_broken_list() {
  install "$case"
  echo 'no checksum here' >> "$list"
  run
  refuses
  stays "$list"
}

case_list_with_no_permission() {
  install "$case"
  chmod 000 "$list"
  run
  refuses
  stays "$list"
}

case_the_answer_is_no() {
  install "$case"
  with_cargo
  run n
  exits 1
  stays "$skill/SKILL.md" "$list" "$script" "$bin/demo"
  says 'Nothing changed.'
  ! grep uninstall "$home/log" || bad 'a removal ran'
}

case_a_template_with_no_name() {
  install "$case"
  cp "$template" "$script"
  run
  exits 1
  stays "$skill/SKILL.md" "$list" "$script" "$bin/demo"
}

# --- The run -----------------------------------------------------------------

mapfile -t cases < <(declare -F | sed -n 's/^declare -f case_/case_/p')
((${#cases[@]} > 0)) || {
  echo 'FAIL uninstall-template: no case found'
  exit 1
}
for case in "${cases[@]}"; do
  (
    failed=0
    "$case"
    exit "$failed"
  ) > "$work/$case.out" 2>&1 &
  pids[$!]=$case
done

status=0
for pid in "${!pids[@]}"; do
  if wait "$pid"; then
    echo "ok: ${pids[pid]#case_}"
  else
    cat "$work/${pids[pid]}.out"
    status=1
  fi
done
exit "$status"
