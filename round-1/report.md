## Decision: READY at `e88716d1a2c2eb962fb071de3f65f9b55a03126a`

Tier: **standard** (Holmes, Watson first reading and recall, Moriarty, fresh checker). A lockfile-only security bump changes the code that every build of the workspace links, so the decision is a security and compatibility one. The small diff does not lower the risk.

No finding requires a repair. No CRITICAL, HIGH or MODERATE finding was raised.

## What was established

- **Lockfile scope.** Only `serde_json` moves, 1.0.150 to 1.0.157, with one new `foldhash 0.2.0` edge. `foldhash` 0.2.0 was already locked through `hashbrown` 0.16.1. Holmes read the source, `cargo tree` and the crates.io index checksum. Moriarty ran `cargo update --dry-run` on the base lockfile and saw one package move. The checker re-read the diff against `origin/main`.
- **`deny.toml`** is unchanged. No advisory is ignored.
- **CI at the exact head is green.** Dojo job [148978277162](https://github.com/flyingrobots/bunny/actions/runs/48495986304/job/148978277162) printed `advisories ok, bans ok, licenses ok, sources ok` and `Code Dojo: full gate clean`. Before the change, job [148926657608](https://github.com/flyingrobots/bunny/actions/runs/48480514043/job/148926657608) printed `advisories FAILED`.
- **Feature scope.** Only `wesley-core` enables `preserve_order`, the feature that pulls in `foldhash`, and only `bunny-wesley` depends on `wesley-core`. The receipt states this correctly.
- **Rules.** The commit subjects, the `Repo-Respect-Receipt:` trailers, the receipt fields, the branch name and the changelog placement all follow the rules. The pull request is not a draft.

## Findings repaired during the review (PR description only; the head did not move)

- **F-2 (LOW).** The PR description said this workspace enables `preserve_order`, which was broader than the evidence. It now names `wesley-core` and `bunny-wesley`.
- **F-3 (LOW).** The PR description credited one agent and quoted CI only at `0513d8d`. It now quotes CI at the head and names both agents.
- **F-5 (INFORMATIONAL) and F-8 (LOW).** The PR description now tells the authors of other open pull requests that merging `main` clears these advisory errors. It no longer promises that their whole gate passes.

## Accepted, no action

- **F-6 (INFORMATIONAL).** Commit `0513d8d` says all three advisories name 1.0.157. RUSTSEC-2026-0659 names >=1.0.156. 1.0.157 clears all three.
- **F-7 (INFORMATIONAL).** Building `bunny-wesley` alone now also enables `alloc` in `serde_json`. `std` is already on, so nothing changes.

## Batched follow-ups

- **F-4 (LOW).** The `CHANGELOG.md` entry does not tell downstream users that Bunny's lockfile does not reach their projects. A downstream user may keep 1.0.150 until they run `cargo update -p serde_json`. The PR description now says this. A changelog sentence would move the head, so it is left as a follow-up.

## Not examined

- Whether 1.0.157 fixes each bug. The review relied on RustSec and cargo-deny.
- A local build on the pinned 1.96.0 toolchain. CI built and tested on 1.96.0.
- The local validation runs listed in the PR description. They are reported by the earlier agent and cannot be rerun from history.
- Whether `main` is green after the merge. That is a post-merge check.

This decision is valid only while the head and `main` stay as recorded. A new advisory against any locked crate would change the `cargo deny` result.
