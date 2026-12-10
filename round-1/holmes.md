# HOLMES — case bunny-pr525-r1-e88716d

Role: Holmes, initial inquiry, standard tier. Plain voice. Fresh context; no sibling output seen.
Target: flyingrobots/bunny#525 at head e88716d1a2c2eb962fb071de3f65f9b55a03126a, base/merge-base b0d82a4d214b103b15f093fee4f0677787dfb621.

## Reading and execution basis

Read: the packet; issue #524; PR #525 title, body, commits, files, comments, review threads; the full diff b0d82a4d..e88716d; both commit messages; CODE_STANDARDS.md Rule 12; docs/PROCESS.md lines 20-169; CONTRIBUTING.md (grep); xtask/src/code_dojo.rs lines 893-967 (commit-message checker); xtask/src/repo_respect.rs required receipt fields; CHANGELOG.md section headings and prior lockfile entries; serde_json 1.0.157 Cargo.toml from the local registry; the crates.io sparse index entry for serde_json; the failing Dojo log (run 48480514043) and the green Dojo log at 0513d8d (run 48492023040), by grep.

Executed (this case): `cargo tree --locked --offline` twice against the subject manifest (read-only resolution, no build, no target directory created); `git diff`/`git log` read-only; `curl` of the crates.io index; read-only `gh`. No compilation, no tests, no cargo-deny (not installed). No build directory was created, so no `cargo clean` was needed.

Not inspected: RustSec advisory texts themselves (only cargo-deny's rendering in CI logs); the serde_json 1.0.150→1.0.157 source changes; CI at the exact head (still running).

Prior knowledge: none of this repository beyond the packet.

Evidence: evidence/excerpts.md (E1-E6). Raw logs are in harness tool-result files named there; not hashed.

## Claims

| ID | Proposition (scoped) | Source | Assessment | Basis | Evidence |
| --- | --- | --- | --- | --- | --- |
| H-C-1 | Base lockfile holds serde_json 1.0.150 and cargo-deny failed on it with RUSTSEC-2026-0649/0650 (fix >=1.0.157) and 0659 (fix >=1.0.156). | Issue, PR, commit 1 | SUPPORTED | SOURCE (CI log) | E2 |
| H-C-2 | #523's failing head had Cargo.lock and deny.toml identical to main b0d82a4d. | Commit 1, issue | SUPPORTED | EXECUTED (git diff) | E2 |
| H-C-3 | The PR's Cargo.lock change moves only serde_json 1.0.150→1.0.157, changes its checksum, and adds one edge `foldhash 0.2.0`; no other package entry changes. | PR body, CHANGELOG, commit 1 | SUPPORTED | SOURCE (diff) | diff b0d82a4d..e88716d |
| H-C-4 | 1.0.157 is the minimum version clearing all three advisories and is also the highest published 1.0.x, so `cargo update -p serde_json` would select it; it is not yanked and its index checksum equals the new lock checksum. | Acceptance criterion 2 | SUPPORTED | SOURCE (index) + INFERENCE | E3 |
| H-C-5 | The foldhash edge is strictly required: 1.0.157's preserve_order feature includes dep:foldhash, and preserve_order is enabled in this workspace. foldhash 0.2.0 was already locked. | PR body, CHANGELOG | SUPPORTED | SOURCE + EXECUTED (cargo tree) | E3, E4, E2 line 1106 |
| H-C-6 | preserve_order is enabled only by wesley-core, which only bunny-wesley depends on (receipt Known risks, commit 2). | Receipt, commit 2 | SUPPORTED | EXECUTED (cargo tree) | E4 |
| H-C-7 | serde_json 1.0.154+ takes indexmap with default_features=false (not mentioned by the PR); in this workspace indexmap default/std remain enabled by wesley-core and toml_edit, so the unified indexmap feature set does not change where preserve_order is active. | Omission check | SUPPORTED | SOURCE + EXECUTED (cargo tree) | E3, E4 |
| H-C-8 | serde_json 1.0.157 declares rust-version 1.71, below pinned 1.96.0. | Receipt, PR body | SUPPORTED | SOURCE | E3 |
| H-C-9 | deny.toml is unchanged; no advisory ignored. | Acceptance criterion 3 | SUPPORTED | SOURCE | diff touches 3 files only |
| H-C-10 | With this lockfile, Dojo on the pinned 1.96.0 toolchain printed `advisories ok` and `Code Dojo: full gate clean`, including the generated-artifact check, workspace tests, doctests and WebAssembly steps. Shown for head 0513d8d (merge ref 6dc9131), whose Cargo.lock equals e88716d's. | Issue acceptance, PR comment | SUPPORTED for 0513d8d | SOURCE (CI log) | E1, E5 |
| H-C-11 | CI on the exact head e88716d is green. | Acceptance criterion 4 | UNRESOLVED | SOURCE (run status) | E5: run 48495986304 in progress |
| H-C-12 | The foldhash duplicate warning is not introduced by this PR. | Omission check | SUPPORTED | SOURCE (both logs) | E1, E2 line 1106 |
| H-C-13 | Both commit subjects satisfy the Rule 12 / code_dojo subject checker (scope `deps`, lowercase summary, no period, ≤72 chars) and carry the Repo-Respect-Receipt trailer naming the added receipt. | Acceptance criterion 5 | SUPPORTED | SOURCE + INFERENCE (checker logic applied by reading, not executed) | code_dojo.rs#L893-L967 |
| H-C-14 | The receipt contains all eight fields required by REQUIRED_RECEIPT_FIELDS. | Acceptance criterion 5 | SUPPORTED | SOURCE | repo_respect.rs#L17-L25, receipt diff |
| H-C-15 | Branch `maint-serde-json-advisories` matches PROCESS.md `maint-slug`; PR is not draft; PR names `Closes flyingrobots/bunny#524`. | Acceptance criterion 5 | SUPPORTED | SOURCE | PROCESS.md#L31-L35, PR JSON isDraft=false |
| H-C-16 | CHANGELOG entry sits in `[Unreleased]` → `### Changed`, matching the precedent for the tokio/RUSTSEC-2026-0386 lockfile entry; every statement in it is true. | Acceptance criterion 6 | SUPPORTED | SOURCE | CHANGELOG.md#L568-L575, #L1664 |
| H-C-17 | Published crates' dependency requirements are unchanged (no manifest touched). | PR body, CHANGELOG | SUPPORTED | SOURCE | diff |
| H-C-18 | Local validation commands listed in the PR body and receipt passed on Rust 1.100.1, and `cargo update` printed only the serde_json line. | PR body, receipt | UNRESOLVED (REPORTED) | REPORTED | Not reproducible from history; consistent with H-C-3 and E1 |
| H-C-19 | The sole review thread (CodeRabbit, receipt foldhash wording) is resolved and its concern is addressed by e88716d. | PR state | SUPPORTED | SOURCE | E6, receipt Known risks |
| H-C-20 | Commit 1: 1.0.157 is "the release all three advisories name as fixed". | Commit 1 | SUPPORTED with imprecision | SOURCE | E2: 0659 names >=1.0.156; 1.0.157 is inside every fixed range but is not the version 0659 names. See H-F-3. |
| H-C-21 | PR body: "This pull request was prepared by an AI agent (Fable 5.2)." | PR body | UNRESOLVED / incomplete at head | SOURCE + REPORTED | Commit e88716d has a different Agent-Session; packet header says a different agent wrote it. See H-F-2. |
| H-C-22 | The yanked pin-project-lite warning is out of scope per issue #524 and does not fail the gate. | Packet scope | SUPPORTED | SOURCE | Issue "Out of scope"; E1 line 1546 warning with advisories ok |

## Findings

### H-F-1 — CI at the exact head has not finished

- Related: H-C-11; acceptance criterion 4.
- Status: CONFIRMED (that it is pending at inspection, about 07:40Z). Basis: SOURCE (gh run view).
- Impact: merge before completion → owner merges on evidence from 0513d8d, not e88716d. Head differs only by one receipt line, so a lockfile-driven failure is unlikely (INFERENCE), but the criterion names the exact head and runners/RustSec DB can change.
- Severity: UNKNOWN until the run completes. Prevalence: N/A. Origin: N/A (timing). Intentionality: N/A. Disclosure: DISCLOSED in the PR status comment ("CI ... at e88716d" pending).
- Disposition: INVESTIGATE. Next check: `gh run view 48495986304 -R flyingrobots/bunny` and 48495986323; confirm `advisories ok` and `Code Dojo: full gate clean` in the Dojo log at headSha e88716d.
- Decision relevance: acceptance criterion 4 is open until this completes.

### H-F-2 — PR body attributes the whole PR to one agent; the head commit came from another

- Related: H-C-21; acceptance criterion 6.
- Status: CONFIRMED that the two commits carry different Agent-Session trailers and that the body does not mention the takeover; the model identity "Fable 5.2" itself is not verifiable. Basis: SOURCE.
- Impact: reader of the PR body → believes one agent prepared everything and that the Validation list covers the head → minor misattribution. The takeover is disclosed in the 07:28Z PR comment.
- Severity: INFORMATIONAL (disclosed in a comment; no wrong action follows). Origin: INTRODUCED. Intentionality: NO (stale after takeover). Disclosure: DISCLOSED in comment, UNDISCLOSED in body.
- Disposition: FOLLOW_UP. Next check: none needed; optional one-line body edit.
- Decision relevance: does not prevent merge; criterion 6 is met in substance.

### H-F-3 — Commit 1 says all three advisories "name" 1.0.157 as fixed

- Related: H-C-20; acceptance criterion 6.
- Status: CONFIRMED. Basis: SOURCE (CI log E2).
- Impact: none adverse; 1.0.157 clears all three and is the minimum that does. The wording is imprecise for RUSTSEC-2026-0659 (>=1.0.156).
- Severity: INFORMATIONAL. Origin: INTRODUCED. Intentionality: NO. Disclosure: N/A.
- Disposition: ACCEPTED. Basis: repository rules forbid amending; the statement is not false in effect; the PR body and CHANGELOG are exact.
- Decision relevance: none.

No other findings. In particular: the lockfile change is minimal (H-C-3..H-C-5), deny.toml is untouched (H-C-9), the indexmap default-feature change in serde_json does not alter this workspace's build (H-C-7), and the receipt, commit subjects, trailers, branch name and changelog conform (H-C-13..H-C-16).

## Observations outside scope

- The footprint comment reports a CHANGELOG.md textual conflict with PR #452 (author not checked). Authors of later PRs will need to merge main; ordinary changelog conflict. Not examined further (other PRs excluded).
- Downstream exposure of Bunny's own serde_json use to the advisories was not examined (issue #524 also says so). Downstream users resolve serde_json themselves; this PR changes no published requirement.

## Coverage limits

- No local build or test; the pinned 1.96.0 toolchain and cargo-deny are absent locally. All build/test/deny evidence is from CI logs at 0513d8d.
- Raw CI logs and the index file were not hashed.
- Advisory content (whether 1.0.157 truly fixes the bugs) was taken from cargo-deny's RustSec rendering, not from the serde_json source.

## Next checks

1. Re-read CI at e88716d when complete (H-F-1).
