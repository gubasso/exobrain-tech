# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [5.0.0](https://github.com/gubasso/exobrain-tech/compare/v4.3.0...v5.0.0) - 2026-12-31

### Added

- *(exobrain)* [**breaking**] move git-save config to exobrain config

### Fixed

- *(exobrain/git-save)* leave out a special file

### Other

- *(exobrain/git-save)* run no filter in a search
- *(exobrain/git-save)* name config at its new place
- *(exobrain/git-save)* run setup after each update
- *(exobrain/variables)* share one reader each

## [4.3.0](https://github.com/gubasso/exobrain-tech/compare/v4.2.0...v4.3.0) - 2026-12-31

### Added

- *(exobrain)* let just uninstall take all files
- *(exobrain)* delete all saves on request
- *(exobrain)* remove the created files
- *(exobrain/git-save)* keep an edited script
- *(exobrain/skill)* list the files on the host
- *(exobrain/skill)* name the print command view
- *(exobrain)* give each help page an example
- *(exobrain)* print shell completions and a man page
- *(exobrain)* name the commit in --version
- *(exobrain)* print each error with --json as one object

### Fixed

- *(exobrain/git-save)* skip an empty PATH entry
- *(exobrain/git-save)* find a git for the script
- *(exobrain)* delete the rest of a stopped prune
- *(exobrain/git-save)* leave no gap without a save
- *(exobrain/git-save)* name kept files in --json
- *(exobrain/deny-scan)* find a Greek word in a longer one
- *(exobrain)* keep the detail of a refused call with --json

### Other

- *(exobrain)* run behind the script git too
- *(exobrain/git-save)* keep the check for one save
- *(specs)* record a git for the script
- *(exobrain)* set the data folder only once
- *(exobrain)* try each parser with generated texts
- *(exobrain)* prove an example on each help page
- *(exobrain)* prove the completions and the man page

## [4.2.0](https://github.com/gubasso/exobrain-tech/compare/v4.1.0...v4.2.0) - 2026-12-31

### Added

- *(exobrain/skill)* state when a mark stays
- *(exobrain/skill)* run marked tests early
- *(exobrain/skill)* name an old host landing
- *(exobrain/skill)* loosen the git rules of an agent
- *(exobrain/skill)* plan how old saves go
- *(exobrain/git-save)* add prune for old saves
- *(exobrain/git-save)* lock the saves while a call reads
- *(exobrain/git-save)* save an old state again
- *(exobrain/skill)* guide the setup of git-save
- *(exobrain/git-save)* put a script in front of git
- *(exobrain/git-save)* show the rules in use
- *(exobrain/git-save)* save before a command of a rule
- *(exobrain/git-save)* describe each folder of saves
- *(exobrain/git-save)* name the place and the cause of an error
- *(exobrain/git-save)* name the save that a restore used
- *(exobrain/git-save)* save and restore the work of a repository

### Fixed

- *(exobrain/git-save)* free the space with any setting
- *(exobrain/git-save)* say what protects a gone project
- *(exobrain/git-save)* name the line that keeps saves on
- *(exobrain/git-save)* say what a failed setup left
- *(exobrain/git-save)* list the files of each save
- *(exobrain/skill)* limit gaps in words and self-review
- *(exobrain/skill)* name the hook for .envrc secrets
- *(exobrain/skill)* give a repair a fresh judge
- *(exobrain/git-save)* read saves of a folder with a colon
- *(exobrain/git-save)* save a history with an old flaw

### Other

- *(exobrain)* keep each test out of the user's home
- *(exobrain/skill)* state who names an old landing
- *(exobrain/doctor)* cover a broken host record
- *(exobrain/git-save)* let the reflog hold the file
- *(exobrain/git-save)* find the saves before a move
- *(exobrain/git-save)* cover a prune that meets a change
- *(exobrain/git-save)* prove how old saves go
- *(exobrain/git-save)* name the wrapper that hangs
- *(exobrain/git-save)* start no maintenance in setup
- *(exobrain/git-save)* name one more way past a save
- *(exobrain/git-save)* cover braces, quotes, removal
- *(exobrain/skill)* expect the git-save skill
- *(exobrain/git-save)* add tests for the automatic save
- *(exobrain/git-save)* run setup git with all tools
- *(exobrain/git-save)* restore a file after git restore

## [4.1.0](https://github.com/gubasso/exobrain-tech/compare/v4.0.1...v4.1.0) - 2026-12-29

### Added

- *(exobrain/skill)* offer the direnv loader template
- *(hooks)* refuse a secret in a committed .envrc
- *(exobrain/skill)* point to shared values
- *(exobrain/skill)* add a setup for dev secrets

### Fixed

- *(exobrain/skill)* use docs/ for specs in clean rooms
- *(exobrain/skill)* keep tests to their own things
- *(exobrain/skill)* close the comparison file
- *(exobrain/skill)* compare specs with the source
- *(exobrain/skill)* keep plain values loaded

## [4.0.1](https://github.com/gubasso/exobrain-tech/compare/v4.0.0...v4.0.1) - 2026-12-29

### Fixed

- *(greenfield-migration)* settle a refused log line
- *(greenfield-migration)* allow names that hold a source name
- *(greenfield-migration)* settle code opened by mistake
- *(greenfield-migration)* limit a runner that writes specs

## [4.0.0](https://github.com/gubasso/exobrain-tech/compare/v3.0.0...v4.0.0) - 2026-12-28

### Added

- *(exobrain/deny-scan)* allow an exact name
- *(exobrain/hooks)* [**breaking**] print check findings on stdout
- *(exobrain/deny-scan)* [**breaking**] print matches on stdout

### Fixed

- *(greenfield-migration)* let spec writers add names
- *(greenfield-migration)* except license lines
- *(greenfield-migration)* except exact outside names
- *(greenfield-migration)* ask on kept row gaps
- *(greenfield-migration)* source outside facts
- *(greenfield-migration)* map reviewer-only rules
- *(greenfield-migration)* scan the landed tests
- *(greenfield-migration)* record accepted rows
- *(greenfield-migration)* judge rows no test reaches
- *(greenfield-migration)* isolate the source run
- *(greenfield-migration)* let license texts pass scans
- *(exobrain/clean-room)* split the read log by side

### Other

- *(exobrain/hooks)* wrap the module comment

## [3.0.0](https://github.com/gubasso/exobrain-tech/compare/v2.4.0...v3.0.0) - 2026-12-28

### Added

- *(exobrain/doctor)* [**breaking**] take the category as an argument
- *(exobrain)* add schema_version to JSON output

### Fixed

- *(exobrain/deny-scan)* name each scope of the scan
- *(exobrain/deny-scan)* read each file that the call names
- *(greenfield-migration)* split commits by role
- *(greenfield-migration)* keep host rules out of a design
- *(greenfield-migration)* fit specs to the sdd shape

## [2.4.0](https://github.com/gubasso/exobrain-tech/compare/v2.3.0...v2.4.0) - 2026-12-28

### Added

- *(exobrain/deny-scan)* add whole-word entries

### Other

- *(greenfield-migration)* close gaps in the first steps
- *(greenfield-migration)* keep the other plans and folders

## [2.3.0](https://github.com/gubasso/exobrain-tech/compare/v2.2.0...v2.3.0) - 2026-12-27

### Added

- *(exobrain/skill)* start the clean room with doctor
- *(exobrain/doctor)* check the setup of the skills
- *(exobrain/skill)* land the skills in a scope
- *(exobrain/deny-scan)* scan a path outside git whole

### Fixed

- *(exobrain/skill)* check the host tools of the clean room

### Other

- *(greenfield-migration)* keep tool files out of scans
- *(greenfield-migration)* plan the build with the operator
- *(greenfield-migration)* give each failure a fixer

## [2.2.0](https://github.com/gubasso/exobrain-tech/compare/v2.1.0...v2.2.0) - 2026-12-27

### Added

- *(exobrain/skill)* carry the clean-room role skill
- *(exobrain/deny-scan)* scan tracked files for denied strings

## [2.1.0](https://github.com/gubasso/exobrain-tech/compare/v2.0.2...v2.1.0) - 2026-12-15

### Added

- *(cli/skill)* pick the spell checker by prose language

## [2.0.2](https://github.com/gubasso/exobrain-tech/compare/v2.0.1...v2.0.2) - 2026-12-14

### Other

- update Cargo.lock dependencies

## [2.0.1](https://github.com/gubasso/exobrain-tech/compare/v2.0.0...v2.0.1) - 2026-11-26

### Fixed

- *(store-guard)* retry a gc that prek refuses as in use

## [2.0.0](https://github.com/gubasso/exobrain-tech/compare/v1.2.0...v2.0.0) - 2026-11-22

### Added

- *(cli)* [**breaking**] remove exobrain hooks status
- *(cli/skill)* add exobrain outdated in hook setup
- *(cli)* report a newer CLI and hook sets in outdated
- *(cli)* bound tag reads and walk pages as flake-edit
- *(cli)* warn when a tag-pinned flake input lags
- *(cli)* read lock roots and follows as nix does
- *(cli)* name the age limit in outdated help
- *(cli)* warn when a nixpkgs pin grows old
- *(cli/skill)* offer the hook sets and research hooks
- *(cli/skill)* declare the hook scopes when a project adopts the sets
- *(cli/skill)* give a hook that runs in one runtime a group, never a SKIP

### Fixed

- *(cli/skill)* keep conventional style for a capitalized commit subject
- *(cli/skill)* give projects the committed.toml of the common hook set

### Other

- *(cli)* require a named gap for each verb
- *(cli)* cover outdated roots, follows, and stubs

## [1.2.0](https://github.com/gubasso/exobrain-tech/compare/v1.1.0...v1.2.0) - 2026-11-18

### Added

- *(cli/store-guard)* warn daily about a build folder over 10 GB
- *(cli/skill)* serve the exobrain-hooks-setup agent skill
- *(cli/store-guard)* run prek cache gc once a week per prek store
- *(exobrain/hooks)* hold hook revisions to the sets of a tag

### Other

- *(cli/store-guard)* assert the prek gc race only on prek 0.5.7 to 0.5.11

## [1.1.0] - 2026-11-12

### Added

- *(exobrain/host-check)* check the host tools a project lists

## [1.0.0](https://github.com/gubasso/exobrain-tech/releases/tag/v1.0.0) - 2026-11-11

### Added

- *(exobrain)* add the exobrain CLI with a daily store guard

### Fixed

- *(exobrain)* read a gitfile pointer only from the first byte
