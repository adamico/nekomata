# Changelog

Release history for nekomata, generated from Conventional Commits by
[git-cliff](https://git-cliff.org) (`just changelog`); do not edit by hand.
Pre-fork history (upstream usagi releases through 1.1.0-dev) lives in
`git log` and the upstream repository.

## [1.2.0] - 2026-12-07

### Added

- open-source relicence, full manual in init, cat art and diverge follow-ups (#17)
- **export:** ship license notices in every export zip (#22)

### Fixed

- **tracker:** align Status/Blocked-by vocab with ralph fs picker
- **deps:** patch RustSec advisories (zip 9, rustls, serde_json, libz-sys) (#4)

### Documentation

- removed fork obsolete doc
- remove obsolete quickstart video and playlist links
- add issues for syncing version references, automating changelog, pruning README_DEV, and extending glossary
- add initial ideas for audio, video, ECS, entity management, events, physics, UI, and scene management
- updated ideas doc
- **changelog:** add synth and pattern sequencer entries (#3)
- rename CONTEXT.md to GLOSSARY.md for mattpocock-skills v1.3.2 (#8)
- **agents:** move issue tracker from .scratch to GitHub Issues (#9)
- licence ADR, catmark rename, custom font keyword fix (#21)
- re-record demo screenshots with the nekomata title

### Chores

- remove Homebrew formula and tap tooling
- **deps:** bump tar from 0.4.45 to 0.4.46 (#2)
- added ralph ACTIVE feature tracking
- fix ralph
- **branding:** sweep upstream identity refs
- ignore ralph active feature
- remove inherited usagi website, relocate install scripts and images (#5)
- enable mattpocock-skills plugin at project scope (#7)
- source mattpocock-skills from upstream marketplace [skip ci]
- disable bundled skills at project scope [skip ci]
- add an interactive release checklist script (#23)
- **deps:** regenerate third-party licence notices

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

### Chores

- remove progress.txt from version control
- exclude progress.txt symlink from git tracking
- remove one-time migration script
- diverge from usagi — sever upstream, relicense private
- absorb usagi-agent-config into the repo
- clean slate — drop upstream contributing/license remnants
- regen THIRD_PARTY_LICENSES with proprietary header
- **release:** prep v1.1.0 release artifacts
