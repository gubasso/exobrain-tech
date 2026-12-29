#!/usr/bin/env bash
# Run the direnv loader of infra/secrets-management/templates/direnv-sops/
# (ADR-executable-artifacts-in-the-library).
#
# The host direnv supplies its own functions through `direnv stdlib`. Each case
# calls them as direnv does, `__main__ source_env <path of .envrc>`, with a
# throwaway home and fake values, so no case needs an allowed `.envrc`. A
# direnv whose functions change what $2 holds in direnvrc fails the cases. The
# command line inside the direnv binary stays unchecked.
#
# The optional argument is the root of the tree to judge. .hooks/test-gates.sh
# passes a throwaway tree to see the check fail.
set -eu

root=${1:-$(cd "$(dirname "$0")/.." && pwd)}
loader=$root/infra/secrets-management/templates/direnv-sops/direnvrc.sh
status=0

[ -f "$loader" ] || {
  echo "FAIL direnvrc-template: missing $loader"
  exit 1
}
command -v direnv > /dev/null || {
  echo "FAIL direnvrc-template: host tool direnv is missing"
  exit 1
}

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
home=$work/home
values=$home/.config/project-env
projects=$home/Projects

# value <file> <word> [<line before it>] writes a file of plain values.
value() {
  mkdir -p "$(dirname "$values/$1")"
  printf '%s\nexport FROM=%s\n' "${3:-}" "$2" > "$values/$1"
}

# run <project> [<folder of the caller>] prints what direnv logs, and then the
# value that the .envrc of the project sees.
run() {
  mkdir -p "$projects/$1"
  # shellcheck disable=SC2016
  printf 'echo "FROM=${FROM:-none} SHARED=${SHARED:-none}"\n' > "$projects/$1/.envrc"
  # shellcheck disable=SC2016
  { (cd "${2:-$projects/$1}" && env -i HOME="$home" PATH="$PATH" \
    bash -c 'eval "$(direnv stdlib)" && __main__ source_env "$1"' _ \
    "$projects/$1/.envrc" > /dev/null) || echo "exit status $?"; } 2>&1
}

# expect <case> <output> <text>... needs each text in the output.
expect() {
  local name=$1 got=$2 text
  shift 2
  for text in "$@"; do
    [[ $got == *"$text"* ]] && continue
    printf 'FAIL direnvrc-template: %s: no "%s" in:\n%s\n' "$name" "$text" "$got"
    status=1
    return 0
  done
  echo "ok: $name"
}

# silent <case> <project> needs the same output as a run with no loader.
silent() {
  local got want
  got=$(run "$2")
  mv "$home/.config/direnv/direnvrc" "$work/direnvrc"
  want=$(run "$2")
  mv "$work/direnvrc" "$home/.config/direnv/direnvrc"
  if [[ $got == "$want" && $got == *'FROM=none SHARED=none'* ]]; then
    echo "ok: $1"
  else
    printf 'FAIL direnvrc-template: %s: the loader is not silent:\n%s\n' "$1" "$got"
    status=1
  fi
}

mkdir -p "$home/.config/direnv"
cp "$loader" "$home/.config/direnv/direnvrc"

silent 'a missing values folder loads nothing' demo

value demo.env demo
value client-a/shop.env shop-a 'source_env ../_shared/base.env'
value client-b/shop.env shop-b
value other/lone.env lone
value both.env both
value client-a/both.env both-a
value vault.secrets.env secret
value bot.env bot 'source_env ./_shared/gone.env'
mkdir -p "$values/_shared"
echo 'export SHARED=base' > "$values/_shared/base.env"

expect 'a project directly in the values folder' "$(run demo)" 'FROM=demo '
expect 'a project in a subfolder of its path' "$(run client-a/shop)" 'FROM=shop-a SHARED=base'
silent 'a subfolder outside the path loads nothing' lone
expect 'a worktree takes the file of its project' "$(run demo@feat-x)" 'FROM=demo '
expect 'two matches load nothing, and the message names both' "$(run client-a/both)" \
  'FROM=none ' 'more than one file matches' ' both.env' 'client-a/both.env'
silent 'a name that ends in .secrets loads nothing' vault.secrets
expect 'the lines after a missing shared file run' "$(run bot)" \
  '_shared/gone.env does not exist' 'FROM=bot '
expect 'the caller stands in another folder' \
  "$(run client-a/shop "$projects/demo")" 'FROM=shop-a '

exit "$status"
