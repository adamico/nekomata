# Changelog

Release history for nekomata, generated from Conventional Commits by
[git-cliff](https://git-cliff.org) (`just changelog`); do not edit by hand.
Pre-fork history (upstream usagi releases through 1.1.0-dev) lives in
`git log` and the upstream repository.

## [1.1.0] - 2026-06-04

### Added

- **sfx:** audio-thread callback synth engine
- **seq:** step sequencer on the synth engine
- **pattern:** make envelope shape explicit, drop sustain inference

### Fixed

- **pattern:** tag dispatched voices with owning pattern id
- **bundle:** correct bundle extension to .neko (was .nekomata)
- **font:** re-bake bundled monogram.png with nekomata-font zTXt keyword
- **release:** stop staging deleted UNLICENSE file

### Changed

- **audio:** **Breaking:** separate synth namespace and simplify seq bus logic
- rename seq to pattern for clarity
- move progress.txt to usagi-agent-config
- unify patch pipeline on PatchOpts/resolve()
- move audio dispatch into pattern_registry::advance
- rename engine usagi -> nekomata

### Documentation

- drop symlink/agent-config-repo references
- add FORK.md recounting the divergence rationale
- **diverge:** name the fork nekomata, unblock rename issue 01
- **diverge:** record web build validation of the rename
- **diverge:** record end-to-end web validation + rename lesson
- **diverge:** file issues 04 (dispose companion repo) and 05 (tar vuln)

### Chores

- remove progress.txt from version control
- exclude progress.txt symlink from git tracking
- remove one-time migration script
- diverge from usagi — sever upstream, relicense private
- absorb usagi-agent-config into the repo
- clean slate — drop upstream contributing/license remnants
- regen THIRD_PARTY_LICENSES with proprietary header
- **release:** prep v1.1.0 release artifacts
