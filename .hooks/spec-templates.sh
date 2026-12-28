#!/usr/bin/env sh
# Hold the spec templates of programming/greenfield-migration/ to the shape
# that sdd enforces (docs-specs:a-spec-follows-the-heading-shape).
#
# A template with a placeholder is no valid spec, so no hook of this
# repository judges it. This gate fills each template in a throwaway
# repository, adds the interface contracts that `sdd template
# interface-contract` prints, and runs the hooks that judge a real spec there.
#
# The hooks run through prek from a copy of .pre-commit-config.yaml, so each
# one keeps its own pin and its own arguments: the sdd gates run the sdd of
# the devShell, and markdownlint-cli2 runs in the environment that prek builds.
# The root lint configuration is the default of sdd, which a new project has,
# and not the looser one of this repository.
#
# The optional argument is the folder of the templates, so .hooks/test-gates.sh
# can run the gate on a broken copy.
set -eu

# `git commit` exports these into every hook process, and the throwaway
# repository below is one of its own.
unset GIT_DIR GIT_INDEX_FILE GIT_WORK_TREE GIT_OBJECT_DIRECTORY \
  GIT_ALTERNATE_OBJECT_DIRECTORIES GIT_COMMON_DIR GIT_PREFIX

root=$(cd "$(dirname "$0")/.." && pwd)
templates=${1:-$root/programming/greenfield-migration/templates/specs}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
specs=$work/_docs/specs

fail() {
  echo "spec-templates: $1" >&2
  exit 1
}

# fill <domain> <file> replaces each placeholder. The link to the contract
# becomes a real link, so the relative-links rule judges its target.
# shellcheck disable=SC2016 # The backquotes are Markdown, not a command.
fill() {
  sed -i \
    -e "s|<domain>|$1|g" -e "s|<domain-slug>|$1|g" -e "s|<Domain>|$1|g" \
    -e 's|<rule-slug>|first-rule|g' -e 's|<other-slug>|other-rule|g' \
    -e 's|<A link to `\([^`]*\)`[^>]*>|[The interface contract](./\1) states the form.|' \
    -e 's|<[^<>]*>|example|g' "$2"
}

mkdir -p "$specs" "$work/.spec-driven-docs"
cp -R "$templates/." "$specs/"
[ -f "$specs/SPEC-domain.md" ] || fail "no SPEC-domain.md in $templates"
mv "$specs/SPEC-domain.md" "$specs/SPEC-notes.md"
for domain in notes program; do
  contract=$specs/SPEC-$domain/interface-contract.md
  mkdir -p "${contract%/*}"
  sdd template interface-contract \
    | sed -e '1,/^````markdown$/d' -e '/^````$/,$d' > "$contract"
  [ -s "$contract" ] || fail "sdd printed no interface contract"
  fill "$domain" "$specs/SPEC-$domain.md"
  fill "$domain" "$contract"
done
fill notes "$specs/SPEC-program/overview.md"

cp "$root/.pre-commit-config.yaml" "$work/"
cp "$root/.spec-driven-docs/manifest.json" "$root/.spec-driven-docs/config.yaml" \
  "$work/.spec-driven-docs/"
cp "$root/_docs/.markdownlint-cli2.jsonc" "$work/_docs/"
# MD060 judges the width of a table column, which each fill changes.
cat > "$work/.markdownlint-cli2.jsonc" << 'JSON'
{
  "customRules": ["markdownlint-rule-relative-links"],
  "config": { "relative-links": true, "MD060": false }
}
JSON

cd "$work"
git init -q
git add -A
set -- spec-requirement-parts spec-trailing-section spec-rule-id-unique \
  spec-size-cap markdownlint-cli2
out=$(prek run --all-files --color never "$@" 2>&1) || fail "a filled template fails:
$out"
# A hook that finds no file is skipped and exits 0, so count the passes.
passed=$(printf '%s\n' "$out" | grep -c 'Passed$') || true
[ "$passed" -eq "$#" ] || fail "$passed of $# hooks judged the templates:
$out"
