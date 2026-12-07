# 12 — Decide repo visibility: public GitHub repo vs. "private fork" intent

Status: needs-triage
Blocked-by:

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## Problem

The divergence PRD is titled "Diverge from usagi — private fork" and says
"`origin` is the private fork only". The crate is `license =
"LicenseRef-Proprietary"`, `publish = false`, and `CHANGELOG.md` says
"Relicensed proprietary". But `adamico/nekomata` on GitHub is **public**
(checked 2026-12-07: `visibility=public`), and the repo has no `LICENSE` file.

So the full source is publicly readable while being declared proprietary, with
no license text telling readers what they may do with it.

Distribution currently *depends* on the repo being public. These all fetch from
it without authentication:

- `scripts/install.sh` / `scripts/install.ps1`: the script itself is fetched
  from `…/raw/main/scripts/…`, then resolve `releases/latest` and download from
  `releases/download/<version>`.
- `nekomata update` (`src/update.rs`, `RELEASES_API`).
- Export template downloads (`src/templates.rs`, `DEFAULT_TEMPLATE_BASE`;
  overridable with `NEKOMATA_TEMPLATE_BASE`, `--template-url`,
  `--template-path`).

## Options

1. **Keep the repo public, own it.** Add a `LICENSE` stating the proprietary
   terms (e.g. all rights reserved, source-available), and reword the PRD /
   CHANGELOG away from "private". Distribution works as-is.
2. **Make the repo private, publish binaries elsewhere.** Source becomes
   private, so unauthenticated users can no longer fetch release assets, the
   install scripts, `nekomata update` or templates. Needs a separate public
   release channel: a public "releases-only" repo (then repoint `RELEASES_API`,
   `DEFAULT_TEMPLATE_BASE`, `GITHUB_REPO` in both install scripts), itch.io
   (`scripts/push_itch.rb` already exists), or other hosting.
3. **Make it private, single-user only.** Fine if nekomata is only for the
   maintainer: install/update/templates then only work with an authenticated
   token, or via `--template-path` and local builds. Document that the
   unauthenticated paths are dead.

## Acceptance criteria

- [ ] Visibility decision recorded in this file (and the PRD if it changes).
- [ ] Repo state, `LICENSE`/Cargo metadata and CHANGELOG wording agree with it.
- [ ] If the release source moves: `src/update.rs`, `src/templates.rs` and both
      install scripts point at the new source, and an install from a clean
      machine works.

## Blocked by

None — needs a maintainer decision first.
