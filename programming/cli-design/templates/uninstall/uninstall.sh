#!/usr/bin/env bash
# Uninstalls one program: the files that it created, and the program itself.
#
# This is a template. The program carries it, writes its own name in the line
# `name=`, and puts the result in $XDG_DATA_HOME/<name>/uninstall.sh. Only that
# line differs between two programs.
#
# The program also writes the list of every file that it created, this script
# included, in $XDG_STATE_HOME/<name>/created-files. The list has the form of
# sha256sum: 64 hexadecimal digits, two spaces, and the full path. It names no
# file that the user is meant to write in.
#
# The list is input, not truth. The script deletes a path of the list only if
# it is a plain file below the home folder, no link stands on its way there,
# and the checksum is right. It looks again directly before each delete. A
# small gap stays between that look and the delete, so end each agent session
# before you run the script.
#
# Exit codes: 0 finished, 1 stopped before the end, 64 wrong call.
set -u
export LC_ALL=C

name='{{name}}'

say() { printf '%s\n' "$@"; }

stop() {
  say "$@" >&2
  exit 1
}

# folder_of <variable> <default below the home folder>
folder_of() {
  local value=${!1:-}
  [[ $value == /* ]] || value=$home/$2
  say "${value%/}"
}

# on_path <command> prints each full path where PATH finds the command.
on_path() { type -aP -- "$1" | grep '^/'; }

# link_on <path> prints the first link on the way from the home folder.
link_on() {
  local at=$home part parts
  IFS=/ read -r -a parts <<<"${1#"$home"/}"
  for part in "${parts[@]}"; do
    at+=/$part
    [[ -L $at ]] && say "$at" && return
  done
  return 1
}

# why_it_stays <path> [<checksum>] prints nothing if the script can delete it.
why_it_stays() {
  local link sum
  if [[ $1 != "$home"/* ]]; then
    say 'it is outside the home folder'
  elif [[ $1/ == *//* || $1/ == */./* || $1/ == */../* ]]; then
    say 'it is not a direct path'
  elif link=$(link_on "$1"); then
    say "$link is a link"
  elif [[ ! -e $1 ]]; then
    say 'it is not there'
  elif [[ ! -f $1 ]]; then
    say 'it is not a plain file'
  elif [[ -n ${2:-} ]]; then
    sum=$(sha256sum <"$1") || sum='unreadable'
    [[ ${sum%% *} == "$2" ]] || say 'its content is not the one that the program wrote'
  fi
}

# delete_file <path> [<checksum>] deletes one file, and then each folder that
# this leaves empty and that belongs to the program by its name. rmdir refuses
# a folder that still holds something.
delete_file() {
  local why folder=${1%/*}
  why=$(why_it_stays "$@")
  [[ $why == 'it is not there' ]] && why=''
  if [[ -n $why ]] || ! rm -f -- "$1"; then
    kept+=("$1: ${why:-the delete failed}")
    return
  fi
  while [[ $folder == "$home"/* && /${folder#"$home"/}/ == */"$name"[/-]* ]]; do
    link_on "$folder" >/dev/null && return
    rmdir -- "$folder" 2>/dev/null || return
    folder=${folder%/*}
  done
}

# unit_of <path> [<checksum>] prints the name of a systemd unit of the user, if
# the script can delete its file.
unit_of() {
  case $1 in
    "$config_home"/systemd/user/*/* | "$data_home"/systemd/user/*/*) return 1 ;;
    "$config_home"/systemd/user/*.* | "$data_home"/systemd/user/*.*) ;;
    *) return 1 ;;
  esac
  [[ -z $(why_it_stays "$@") ]] && say "${1##*/}"
}

# read_list fails if one line has another form, or if there is no line.
read_list() {
  local line
  [[ -f $list && -r $list ]] || return 1
  while IFS= read -r line || [[ -n $line ]]; do
    [[ $line =~ ^[0-9a-f]{64}\ \ . && $line != *[[:cntrl:]]* ]] || return 1
    sums+=("${line%% *}")
    paths+=("${line:66}")
  done <"$list"
  ((${#paths[@]} > 0))
}

# find_source looks for the tool that installed the program. It sets `remove`
# to the command that removes it, or `receipt` to the file of the shell
# installer, or neither. `source` says in words what it found.
find_source() {
  local real store tool entry folder=${program%/*} root text file
  real=$(readlink -f -- "$program")

  if [[ $real == /nix/store/* ]]; then
    store=${real#/nix/store/}
    store=/nix/store/${store%%/*}
    tool=$(on_path nix | head -n 1)
    [[ -n $tool ]] || return
    say "Reads the Nix profile with $tool"
    tool_call=("$tool" --extra-experimental-features 'nix-command flakes' profile)
    # An empty profile prints nothing, so only the exit code tells of a failure.
    text=$("${tool_call[@]}" list </dev/null) || return
    entry=$(awk -v store="$store" '
      { gsub(/\033\[[0-9;]*m/, "") } # nix prints the name in bold
      $1 == "Name:" { name = $2 }
      /^Store paths:/ { for (i = 3; i <= NF; i++) if ($i == store) print name }
    ' <<<"$text" | head -n 1)
    if [[ -n $entry ]]; then
      source='a Nix profile'
      remove=("${tool_call[@]}" remove "$entry")
    elif [[ $text != *"$store"* ]]; then
      source="a Nix configuration. To remove it, delete the entry ${store#*-} there"
    fi
    return
  fi

  root=${folder%/bin}
  if [[ $folder == */bin && -f $root/.crates.toml ]]; then
    tool=$(on_path cargo | head -n 1)
    if [[ -n $tool ]]; then
      say "Reads the packages of cargo with $tool"
      entry=$("$tool" install --list --root "$root" </dev/null | awk -v bin="$name" '
        /^[^ ]/ { package = $1 }
        /^ / && $1 == bin { print package }
      ' | head -n 1)
      if [[ -n $entry ]]; then
        source='cargo install'
        remove=("$tool" uninstall --root "$root" "$entry")
        return
      fi
    fi
  fi

  for file in "$config_home"/*/*-receipt.json; do
    [[ -f $file && -r $file ]] || continue
    text=$(<"$file")
    [[ $text == *"\"binaries\":[\"$name\"]"* ]] || continue
    root=$(sed -n 's/.*"install_prefix":"\([^"\\]*\)".*/\1/p' <<<"$text")
    root=${root%/}
    [[ -n $root && ($folder == "$root" || $folder == "$root/bin") ]] || continue
    [[ -z $(why_it_stays "$program")$(why_it_stays "$file") ]] || continue
    source='the shell installer'
    receipt=$file
    env_file=$root/env
    return
  done
}

main() {
  (($# == 0)) || {
    say "usage: uninstall.sh, with no argument" >&2
    exit 64
  }
  [[ $name =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]] || stop "The script holds no name of a program."
  home=${HOME:-}
  home=${home%/}
  [[ $home == /* ]] || stop "HOME names no home folder. The script deletes nothing."

  # A file in a project can choose what cargo runs, and cargo looks for it from
  # the current folder upward. So every program below starts in the folder /.
  cd / || exit 1

  local config_home state_home data_home list script program copy i why answer
  local systemctl unit script_sum='' source='' receipt='' env_file=''
  local -a sums=() paths=() kept=() copies=() remove=() tool_call=() units=() services=()
  config_home=$(folder_of XDG_CONFIG_HOME .config)
  state_home=$(folder_of XDG_STATE_HOME .local/state)
  data_home=$(folder_of XDG_DATA_HOME .local/share)
  list=$state_home/$name/created-files
  script=$data_home/$name/uninstall.sh
  mapfile -t copies < <(on_path "$name")
  program=${copies[0]:-}

  read_list || stop \
    "The list of the created files is missing, empty, broken, or not readable." \
    "The script deletes nothing. These are the files that it knows:" \
    "  the list:    $list" \
    "  the script:  $script" \
    "  the program: ${program:-not on PATH}"

  systemctl=$(on_path systemctl | head -n 1)
  [[ -z $program ]] || find_source

  # The services come last. A path unit that still watches can see the removal
  # and start its service again.
  for i in "${!paths[@]}"; do
    unit=$(unit_of "${paths[i]}" "${sums[i]}") || continue
    if [[ $unit == *.service ]]; then services+=("$i"); else units+=("$i"); fi
  done
  units+=("${services[@]}")
  if ((${#units[@]} > 0)); then
    say "" "Units of systemd:"
    for i in "${units[@]}"; do
      say "  run    ${systemctl:-systemctl} --user disable --now -- ${paths[i]##*/}"
    done
    say "  run    ${systemctl:-systemctl} --user daemon-reload, after the delete"
  fi

  say "" "Files that $name created:"
  for i in "${!paths[@]}"; do
    why=$(why_it_stays "${paths[i]}" "${sums[i]}")
    [[ ${paths[i]} == "$script" ]] && script_sum=${sums[i]}
    if [[ -z $why ]]; then
      say "  delete ${paths[i]}"
    elif [[ $why == 'it is not there' ]]; then
      say "  gone   ${paths[i]}"
    else
      say "  keep   ${paths[i]}: $why"
    fi
  done
  say "  delete $list"

  say "" "The program: ${program:-not on PATH}"
  if [[ -n $program ]]; then
    say "  run    $program uninstall --yes"
    if ((${#remove[@]} > 0)); then
      say "  run    ${remove[*]}"
    elif [[ -n $receipt ]]; then
      say "  delete $program" "  delete $receipt"
    else
      say "  keep   $program"
    fi
    say "  It comes from ${source:-a source that the script does not know}."
    for copy in "${copies[@]:1}"; do
      [[ $copy == "$program" ]] || say "  keep   $copy, another copy on PATH"
    done
  fi

  say "" "End each agent session before you go on."
  printf 'Uninstall %s? [y/N] ' "$name"
  read -r answer || answer=''
  say ""
  [[ $answer == [yY] || $answer == [yY][eE][sS] ]] || stop "Nothing changed."

  if [[ -n $program ]] && ! "$program" uninstall --yes </dev/null; then
    say "The command of $name failed. The script goes on with the list." >&2
  fi
  # A service can run on after its program is gone, so stop the units first.
  for i in "${units[@]}"; do
    unit=$(unit_of "${paths[i]}" "${sums[i]}") || continue
    "${systemctl:-systemctl}" --user disable --now -- "$unit" </dev/null \
      || say "The script did not stop $unit. It goes on." >&2
  done
  for i in "${!paths[@]}"; do
    [[ ${paths[i]} == "$script" ]] || delete_file "${paths[i]}" "${sums[i]}"
  done
  for i in "${units[@]}"; do
    [[ -e ${paths[i]} ]] && continue
    "${systemctl:-systemctl}" --user daemon-reload </dev/null \
      || say "systemd did not read its units again. The script goes on." >&2
    break
  done

  if ((${#remove[@]} > 0)); then
    "${remove[@]}" </dev/null || stop "" \
      "This command failed: ${remove[*]}" \
      "The list and the script stay. Run $script again."
  elif [[ -n $receipt ]]; then
    delete_file "$program"
    [[ -e $program ]] || delete_file "$receipt"
  fi

  delete_file "$list"
  if [[ -n $script_sum ]]; then
    delete_file "$script" "$script_sum"
  elif [[ -e $script ]]; then
    kept+=("$script: the list does not name it")
  fi

  say "The uninstall of $name is finished."
  if ((${#kept[@]} > 0)); then
    say "These files stay:" "${kept[@]/#/  }"
  fi
  if [[ -n $program && -e $program ]]; then
    say "The program stays: $program" "  It comes from ${source:-a source that the script does not know}."
  fi
  if [[ -n $env_file ]]; then
    say "The shell installer can also leave $env_file and a line in your shell profile." \
      "  Other programs can use them, so both stay."
  fi
  say "If you have a configuration or other state, such as stored login tokens, it stays in these folders:" \
    "  $config_home/$name" "  $state_home/$name"
}

main "$@"
exit
