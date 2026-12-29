# shellcheck shell=bash
# <name>.env comes from project-env, or from a subfolder of it whose folders are
# all part of the path of the project, its own folder included, in the same
# order. <name> and each part of the path count up to the first "@", so the
# worktrees of a project share one file. Two matches load nothing. The walk
# compares names as text, and reads only the path, with no git. A name that
# ends in .secrets loads nothing, because <name>.env is then the encrypted file
# of another project. direnv runs `__main__ source_env <path of .envrc>`, so $2
# is that path here. $PWD is the folder of the caller, such as a subfolder.
_load_project_env() {
  local _root=${XDG_CONFIG_HOME:-$HOME/.config}/project-env _rest=${1#/} _part _dir
  local -A _dirs=(["$_root"]=1)
  local -a _watch=() _found=()
  [[ -d $_root && -x $_root ]] || return 0
  while [[ $_rest == */* ]]; do
    _part=${_rest%%/*} _rest=${_rest#*/}
    _part=${_part%%@*}
    [[ -n $_part ]] || continue
    for _dir in "${!_dirs[@]}"; do
      if [[ ! -d $_dir/$_part ]]; then
        _watch+=("$_dir/$_part")
      elif [[ -x $_dir/$_part ]]; then
        _dirs["$_dir/$_part"]=1
      fi
    done
  done
  # The last part is the name.
  [[ -n $_part && $_part != *.secrets ]] || return 0
  for _dir in "${!_dirs[@]}"; do
    _watch+=("$_dir/$_part.env")
    if [[ -f $_dir/$_part.env ]]; then _found+=("$_dir/$_part.env"); fi
  done
  watch_file "${_watch[@]}"
  if ((${#_found[@]} > 1)); then
    log_error "project-env: more than one file matches, so none loads: ${_found[*]#"$_root"/}"
  elif ((${#_found[@]})) && [[ -r ${_found[0]} ]]; then
    source_env "${_found[0]}"
  fi
}
_load_project_env "${2:-}"
unset -f _load_project_env
