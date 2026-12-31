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
# it is a plain file, its real folder is below the home folder, and the checksum
# is right. A folder on the way can be a link, such as ~/.config, but not the
# file itself and not a folder with the name of the program. The script looks
# again directly before each delete. A small gap stays between that look and the
# delete, so end each agent session before you run the script.
#
# If the command of the program ends with exit code 3, the program must stay, and
# the script stops before it changes anything.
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

# look <path> [<checksum>] sets `real` to the real path of the file, and `why`
# to the reason why the script cannot delete it. An empty `why` means it can.
edited='its content is not the one that the program wrote'
look() {
  local at=$home part parts sum
  why='' real=''
  [[ $1 == "$home"/* ]] || why='it is outside the home folder'
  [[ $1/ != *//* && $1/ != */./* && $1/ != */../* ]] || why='it is not a direct path'
  [[ -z $why ]] || return
  IFS=/ read -r -a parts <<<"${1#"$home"/}"
  for part in "${parts[@]}"; do
    at+=/$part
    if [[ -L $at && ($at == "$1" || $part == "$name" || $part == "$name"-*) ]]; then
      why="$at is a link"
      return
    fi
  done
  real=$(readlink -f -- "${1%/*}")/${1##*/}
  if [[ ! -e $1 ]]; then
    why='it is not there'
  elif [[ $real != "$real_home"/* ]]; then
    why="it is outside the home folder, at $real"
  elif [[ ! -f $real ]]; then
    why='it is not a plain file'
  elif [[ -n ${2:-} ]]; then
    sum=$(sha256sum <"$real")
    [[ ${sum%% *} == "$2" ]] || why=$edited
  fi
}

# delete_file <path> <checksum, or empty> <real path in the plan> deletes one
# file, and then each folder that this leaves empty and that belongs to the
# program by its name. rmdir refuses a folder that still holds something.
delete_file() {
  local folder=${1%/*}
  look "$1" "$2"
  if [[ -z $why ]]; then
    if [[ $real != "$3" ]]; then
      why='its real path is not the one of the plan'
    else
      rm -f -- "$real" || why='the delete failed'
    fi
  fi
  if [[ -n $why && $why != 'it is not there' ]]; then
    kept+=("$1") reasons+=("$why")
    return
  fi
  while [[ /${folder#"$home"/}/ == */"$name"[/-]* && $folder != "$home" ]]; do
    rmdir -- "$folder" 2>/dev/null || return
    folder=${folder%/*}
  done
}

# is_unit <path> [<checksum>] says if a systemd unit of the user is at the path,
# in any folder systemd/user, and sets `why` as look does. The service of a unit
# stops also where the script cannot delete the file.
is_unit() {
  [[ ${1%/*} == */systemd/user && (-e $1 || -L $1) ]] || return
  look "$@"
  return 0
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
    if [[ -n $entry && -e ${folder%/bin}/manifest.nix ]]; then
      # `nix profile remove` changes such a profile, and nix-env then refuses it.
      source="a profile of nix-env. To remove it, run nix-env --uninstall $entry"
    elif [[ -n $entry ]]; then
      source='a Nix profile'
      remove=("${tool_call[@]}" remove "$entry")
    elif [[ $text != *"$store"* ]]; then
      source="a Nix configuration. To remove it, delete the entry ${store#*-} there"
    fi
    return
  fi

  root=${folder%/bin}
  tool=$(on_path cargo | head -n 1)
  if [[ $folder == */bin && -f $root/.crates.toml && -n $tool ]]; then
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

  for file in "$config_home"/*/*-receipt.json; do
    [[ -f $file && -r $file ]] || continue
    text=$(<"$file")
    [[ $text == *"\"binaries\":[\"$name\"]"* ]] || continue
    root=$(sed -n 's/.*"install_prefix":"\([^"\\]*\)".*/\1/p' <<<"$text")
    root=${root%/}
    [[ -n $root && ($folder == "$root" || $folder == "$root/bin") ]] || continue
    look "$program"
    [[ -z $why ]] || continue
    real_program=$real
    look "$file"
    [[ -z $why ]] || continue
    real_receipt=$real
    source='the shell installer'
    receipt=$file
    # The layout `flat` puts its files beside the receipt. The other layouts and
    # the older installers put them in the folder of the installation.
    leftovers=("${file%/*}/env.sh" "${file%/*}/env.fish" "$root/env" "$root/env.fish")
    return
  done
}

main() {
  (($# == 0)) || { say "usage: uninstall.sh, with no argument" >&2 && exit 64; }
  [[ $name =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]] || stop "The script holds no name of a program."
  local home real_home why real
  home=${HOME:-}
  home=${home%/}
  [[ $home == /* ]] || stop "HOME names no home folder. The script deletes nothing."
  real_home=$(readlink -f -- "$home")

  # A file in a project can choose what cargo runs, and cargo looks for it from
  # the current folder upward. So every program below starts in the folder /.
  cd / || exit 1

  local config_home state_home data_home list script program copy i answer code
  local systemctl reload='' script_at='' source='' receipt='' real_program real_receipt
  local -a sums=() paths=() reals=() kept=() reasons=() copies=() remove=() tool_call=()
  local -a units=() services=() running=() leftovers=()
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
    is_unit "${paths[i]}" "${sums[i]}" || continue
    # systemctl itself removes a link in place of a unit file.
    [[ -n $why && ! -L ${paths[i]} ]] || reload=1
    if [[ ${paths[i]} == *.service ]]; then services+=("$i"); else units+=("$i"); fi
  done
  units+=("${services[@]}")
  if ((${#units[@]} > 0)); then
    say "" "Units of systemd:"
    for i in "${units[@]}"; do
      say "  run    ${systemctl:-systemctl} --user disable --now -- ${paths[i]##*/}"
    done
    [[ -z $reload ]] || say "  run    ${systemctl:-systemctl} --user daemon-reload, after the delete"
  fi

  say "" "Files that $name created:"
  for i in "${!paths[@]}"; do
    look "${paths[i]}" "${sums[i]}"
    reals[i]=$real
    [[ ${paths[i]} == "$script" ]] && script_at=$i
    if [[ ! -e ${paths[i]} && ! -L ${paths[i]} ]]; then
      say "  gone   ${paths[i]}"
    elif [[ -z $why && $real == "${paths[i]}" ]]; then
      say "  delete ${paths[i]}"
    elif [[ -z $why ]]; then
      say "  delete ${paths[i]}, which is $real"
    elif [[ -n $program ]]; then
      say "  open   ${paths[i]}: $why. The command of $name decides."
    else
      say "  keep   ${paths[i]}: $why"
    fi
  done
  look "$list"
  local real_list=$real
  say "  delete $list"

  say "" "The program: ${program:-not on PATH}"
  if [[ -n $program ]]; then
    say "  run    $program uninstall --yes" \
      "         This command can also remove what no list names, such as stored login tokens."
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

  say "" "What the program runs in the background ends too." \
    "End each agent session before you go on."
  printf 'Uninstall %s? [y/N] ' "$name"
  read -r answer || answer=''
  say ""
  [[ $answer == [yY] || $answer == [yY][eE][sS] ]] || stop "Nothing changed."

  if [[ -n $program ]]; then
    "$program" uninstall --yes </dev/null
    code=$?
    ((code != 3)) || stop "" "Nothing was removed. $name must stay, for the reason above."
    ((code == 0)) || say "The command of $name failed. The script goes on with the list." >&2
  fi
  # A service can run on after its program is gone, so stop the units first. If
  # one does not stop, its unit file is the only way left to stop it.
  for i in "${units[@]}"; do
    is_unit "${paths[i]}" "${sums[i]}" || continue
    if [[ -z $systemctl ]]; then
      say "There is no systemctl to stop ${paths[i]##*/}. The script goes on." >&2
    elif ! "$systemctl" --user disable --now -- "${paths[i]##*/}" </dev/null; then
      running+=("  ${paths[i]}")
    fi
  done
  ((${#running[@]} == 0)) || stop "" "systemctl did not stop these units:" "${running[@]}" \
    "The script itself deleted nothing. Stop each unit, and run $script again." \
    "If systemd does not run here, delete each unit file above, and run the script again."
  for i in "${!paths[@]}"; do
    [[ $i == "$script_at" ]] || delete_file "${paths[i]}" "${sums[i]}" "${reals[i]}"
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
    delete_file "$program" '' "$real_program"
    [[ -e $program ]] || delete_file "$receipt" '' "$real_receipt"
  fi

  delete_file "$list" '' "$real_list"
  if [[ -n $script_at ]]; then
    delete_file "$script" "${sums[script_at]}" "${reals[script_at]}"
  else
    kept+=("$script") reasons+=('the list does not name it')
  fi

  say "The uninstall of $name is finished."
  for i in "${!kept[@]}"; do
    [[ -e ${kept[i]} || -L ${kept[i]} ]] && say "This file stays: ${kept[i]}: ${reasons[i]}"
  done
  if [[ -n $program && -e $program ]]; then
    say "The program stays: $program" "  It comes from ${source:-a source that the script does not know}."
  fi
  for i in "${leftovers[@]}"; do
    [[ -e $i ]] && say "This file of the shell installer stays, because a line in your shell profile can read it: $i"
  done
  say "What is left of your configuration and other state, such as stored login tokens, stays in these folders:" \
    "  $config_home/$name" "  $state_home/$name" "  $data_home/$name"
}

main "$@"
exit
