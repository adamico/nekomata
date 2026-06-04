# Triage Labels

The skills speak in terms of five canonical triage roles. This repo uses a
**local markdown** issue tracker, so "labels" are recorded as the value of the
`Status:` line near the top of each issue file under
`.scratch/<feature-slug>/issues/`.

| Role in skills    | `Status:` value   | Meaning                                  |
| ----------------- | ----------------- | ---------------------------------------- |
| `needs-triage`    | `needs-triage`    | Maintainer needs to evaluate this issue  |
| `needs-info`      | `needs-info`      | Waiting on reporter for more information |
| `ready-for-agent` | `ready`           | Fully specified, ready for an AFK agent  |
| `ready-for-human` | `ready-for-human` | Requires human implementation            |
| `wontfix`         | `wontfix`         | Will not be actioned                     |

When a skill mentions a role (e.g. "apply the AFK-ready triage label"), set the
issue file's `Status:` line to the corresponding value from this table.

The `ready-for-agent` role maps to the bare value **`ready`** because that is the
literal token ralph's filesystem backend (`pick_next_issue`) scans for; `done`
marks completion. The other states are intentionally neither `ready` nor `done`,
so ralph leaves them for a human.

## `Blocked-by:` format

ralph parses `Blocked-by:` as a comma-separated list of **issue-number stubs**
(e.g. `Blocked-by: 01, 03` → must find `issues/01.md` and `issues/03.md` both at
`Status: done`). To express "no blockers", leave the value **empty**
(`Blocked-by:`) or omit the line — never write `Blocked-by: none`, which ralph
treats as a dependency on a nonexistent `none.md` and marks the issue blocked.
