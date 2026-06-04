# 04 — Dispose of the absorbed companion repo

Status: ready-for-human
Blocked-by: none

## Parent

`.scratch/diverge-from-usagi/PRD.md`

## What to do

The `adamico/usagi-agent-config` companion repo was fully absorbed into this
repo (commit `cd50ae6`): CONTEXT.md, docs/adr, docs/agents, .scratch, .ralph.conf
are now tracked directly here; the symlinks are dissolved. The companion repo is
now redundant and its old README still describes the obsolete symlink workflow.

- Delete (or archive) the GitHub repo `adamico/usagi-agent-config`. Outward-facing
  and irreversible — human decision.
- Remove the local clone at `/Users/kc00l/usagi-agent-config` once nothing else
  references it. Note: `.ralph-logs` and `progress.txt` in the nekomata repo were
  de-symlinked to real local files, so deleting the clone won't break ralph.
- Double-check no other clone/tooling still symlinks into the companion path.

## Acceptance criteria

- [ ] Companion GitHub repo deleted or explicitly archived.
- [ ] Local companion clone removed; no broken symlinks left in the nekomata repo.
- [ ] No tooling references `usagi-agent-config` anymore.

## Blocked by

None — human go-ahead on the irreversible GitHub delete.
