# Decision check: bunny-pr525-r1-e88716d

Plain voice. Phase: decision check. Checked at about 2026-12-10T08:00Z.

## Reviewer basis

- Actual basis: FRESH_AGENT. A fresh context with no part in the inquiries, the repairs, commit e88716d or the PR body edits.
- Prior exposure: none to this repository, PR or issue before this check. I read the packet, the draft case, HOLMES.md, WATSON_FIRST.md, WATSON_REPAIRS.md and MORIARTY.md, then checked the underlying evidence myself.
- Author overlap: none. The front office wrote e88716d, the body edits and the draft case.

## What I ran (all EXECUTED in this check)

| # | Command (shortened) | Result |
| --- | --- | --- |
| X1 | `gh pr view 525 --json body,headRefOid,isDraft,title,author,state` | headRefOid `e88716d1a2c2eb962fb071de3f65f9b55a03126a`; OPEN; not draft; author flyingrobots; body read in full. |
| X2 | `gh run view 48495986304 --json headSha,conclusion,status` | Code Dojo, completed, success, headSha e88716d1a2c2eb962fb071de3f65f9b55a03126a. |
| X3 | `gh run view 48495986323 --json ...` | Perf, completed, success, same headSha. |
| X4 | `gh pr checks 525` | Determinism x3, Dojo / Ubuntu x64, Perf / before and after, WebAssembly / Headless Node pass; CodeRabbit and `Perf / ${{ matrix.name }}` skipping. |
| X5 | Dojo job 148978277162 log, grep | 07:34:25Z `Code Dojo: cargo deny check`; 07:34:30Z `advisories ok, bans ok, licenses ok, sources ok` (ANSI codes stripped); 07:40:38Z `Code Dojo: full gate clean`. No `FAILED` or `error[` lines. |
| X6 | Failing job 148926657608 log, grep | serde_json 1.0.150; RUSTSEC-2026-0649 and 0650 `>=1.0.157`; 0659 `>=1.0.156`; `advisories FAILED`. |
| X7 | `git ls-remote origin refs/heads/main`; `git merge-base origin/main e88716d` | Both b0d82a4d214b103b15f093fee4f0677787dfb621. main has not moved. |
| X8 | `git diff --stat b0d82a4d e88716d` | Three files: receipt (+50), CHANGELOG.md (+7), Cargo.lock (+3 -2). |
| X9 | `git diff b0d82a4d e88716d -- Cargo.lock deny.toml` | Only the serde_json block: version 1.0.150 -> 1.0.157, checksum, new `"foldhash 0.2.0"` dependency line. deny.toml: no diff. Identical to PR body Listing 1. |
| X10 | `git grep hashbrown` in base Cargo.lock | hashbrown 0.16.1 already depends on `foldhash 0.2.0` at base. |
| X11 | `cargo tree --locked --workspace -e features -i serde_json` (online; `--offline` failed for want of cached crates, downloads went to the cargo registry cache, not the checkout) | serde_json 1.0.157; `preserve_order` enabled only by wesley-core, which only bunny-wesley depends on; `alloc` via wasm-bindgen-test dev dependency of the core crates; `default`/`std` via bunny-gpu, bunny-wesley, wesley-core. |
| X12 | `git grep serde_json` in crate manifests | bunny-gpu `"1"`, bunny-wesley `"1.0"`. |
| X13 | `git grep wesley` in xtask | xtask runs `cargo run --locked -p bunny-wesley`, so "and so `xtask generate`" holds. |
| X14 | `gh run view 45347347329` | Code Dojo, push to main at b0d82a4d, 2026-11-24T07:21Z, success. |
| X15 | `gh run list --workflow "Code Dojo" --limit 15` | No Code Dojo run on main since 45347347329. #523's branch has one Code Dojo run, the failing 48480514043. |
| X16 | `gh issue view 524` | Acceptance and scope read in full. |
| X17 | `git log b0d82a4d..e88716d` | Both commit messages and trailers read. |
| X18 | `git status --short` on the checkout | Only `?? .graft/`. No tracked file changed by my commands. |

Not run: cargo-deny (absent), any build or test, the pinned 1.96.0 toolchain, Moriarty's `cargo update --dry-run` (I relied on the diff in X9 plus the tree in X11 instead). Commit-subject and receipt-field conformance I did not re-derive from code_dojo.rs/repo_respect.rs; I read the receipt and it carries eight headed fields matching Holmes's list.

## Per-ID results

### Decision obligations and findings

| ID | Result | Evidence and reason |
| --- | --- | --- |
| F-1 (CI at head, WITHDRAWN) | HOLDS | X2, X3, X4, X5: both runs at the exact head succeeded; the Dojo log prints `advisories ok` and `full gate clean`. The gap is closed. |
| F-2 (foldhash scope in body, repaired by R-1) | HOLDS | X11 confirms only wesley-core enables `preserve_order` and only bunny-wesley pulls wesley-core. The current body bullet matches. "Not active in a core crate built alone" follows: no core crate depends on bunny-wesley in X11. |
| F-3 (attribution, CI at old head, repaired by R-2) | HOLDS | Body Tests section cites run 48495986304 job 148978277162 at the full head SHA; quoted lines match X5; the "every other check also passed" list matches X4 (skipped checks are not claimed). Closing paragraph names both agents; matches the two Agent-Session trailers (X17). What each agent ran locally remains REPORTED. |
| F-4 (CHANGELOG silent on downstream lockfiles, FOLLOW_UP) | HOLDS | Every sentence in the CHANGELOG entry is true (X9, X11, X12). No contract or acceptance criterion requires downstream guidance there; the wrong-action chain is plausible, not established. FOLLOW_UP is the correct disposition under the adverse-consequence rule, and it is listed under Batched follow-ups. |
| F-5 (other PR authors not told, INFORMATIONAL) | HOLDS | Current body has the "Other open pull requests" bullet. |
| F-6 (commit 1 "all three name as fixed") | HOLDS | X6: 0659 names >=1.0.156. 1.0.157 is inside every fixed range. Commits cannot be amended under repository rules. No wrong action follows. |
| F-7 (alloc feature in bunny-wesley-alone build) | HOLDS as REPORTED | I did not rerun the per-package comparison. X11 is consistent (std is on wherever preserve_order is). |
| F-8 (R-3 overstated "goes green", repaired by R-4) | HOLDS | Current bullet: "clears those errors once `main` is merged into it; the rest of its gate then runs past that step for the first time and is judged on its own." The forecast of green is gone. "For the first time" is true for #523 (X15: one Dojo run, the failing one). For an arbitrary branch it is broader than W-R-1's "since the advisories were published", but no reader takes a wrong action from it. Informational only; no finding raised. |

### Rulings

| ID | Result | Evidence |
| --- | --- | --- |
| RU-1 (lockfile scope) | HOLDS | X9, X10, X11. The `cargo update --dry-run` part is REPORTED (Moriarty M-A-2); the diff itself shows only serde_json moves. |
| RU-2 (advisories cleared at head) | HOLDS | X5, X6. |
| RU-3 (repairs are body-only; head unchanged) | HOLDS, with a wording gap | X1 headRefOid is still e88716d. The ruling names only R-1 to R-3; R-4 was also a body-only edit, and the head is still unchanged after it. Proposed erratum below. |

### Required repairs

None are open. No finding is REQUIRED_REPAIR, so the adverse-consequence test has nothing to fail. R-1 to R-4 were PR-body edits; I source-checked every factual claim in the current body (next section).

### Current PR body, claim by claim

| Claim | Result | Evidence |
| --- | --- | --- |
| Cargo.lock moves one package, serde_json 1.0.150 -> 1.0.157; Listing 1 is the whole diff | HOLDS | X9 |
| No manifest, source, deny.toml or gate change | HOLDS | X8, X9 |
| Listing 2 failing step, run 48480514043 on #523 | HOLDS | X6, X15 |
| main at b0d82a4d holds 1.0.150; its last Code Dojo run 45347347329 on 2026-11-24 passed; none since | HOLDS | X7, X10 context, X14, X15 |
| Published crates: bunny-gpu `"1"`, bunny-wesley `"1.0"`, unchanged | HOLDS | X8, X12 |
| Downstream lockfiles are not reached | HOLDS | Standard Cargo behaviour; no manifest change |
| Every build from this lockfile links 1.0.157: bunny-gpu, bunny-wesley (and so xtask generate), wasm-bindgen-test dev dependency | HOLDS | X11, X13 |
| One new edge, no new package; preserve_order only via wesley-core; foldhash 0.2.0 already locked via hashbrown 0.16.1 | HOLDS | X9, X10, X11 |
| rust-version 1.71 below pinned 1.96.0 | HOLDS as REPORTED | Holmes/Moriarty index reads; CI on 1.96.0 succeeded (X2) |
| Other open PRs: clears these errors after merging main | HOLDS | Same lockfile as head (X9), advisories ok at head (X5) |
| Tests: green evidence at head, Listing 3 lines, other checks passed | HOLDS | X2-X5 |
| Local validation list and the Clippy 1.100 lint | UNRESOLVED (REPORTED) | Self-reported; not reproducible from history. Not decision-critical: CI at head ran the full gate on the pinned toolchain. |
| Two agents, who wrote which commit | HOLDS | X17 |

### Acceptance criteria (draft case header)

| Criterion | Result |
| --- | --- |
| 1. Issue #524 acceptance: `advisories ok` and `full gate clean` in Dojo / Ubuntu x64 | HOLDS for the PR's pre-merge run, with main still at the merge base (X5, X7). The issue's Definition of Done, "green on main after the merge", is a post-merge fact and cannot be checked now. It is not a merge precondition. |
| 2. Lockfile moves only what cargo strictly required | HOLDS (X9, X10, X11) |
| 3. deny.toml unchanged | HOLDS (X9) |
| 4. CI green at exact head with advisories ok | HOLDS (X2-X5) |
| 5. Repository rules; no draft | HOLDS for not-draft, Closes line, branch name (X1). Commit subject and receipt-field conformance: HOLDS as REPORTED by Holmes (source reading); the receipt has eight headed fields (X8 diff). |
| 6. Every factual claim in CHANGELOG, receipt, commits, PR body true at head | HOLDS, apart from F-6's accepted imprecision in an unamendable commit message. Receipt Known risks matches X11. |

### Probe dispositions

| ID | Result | Reason |
| --- | --- | --- |
| P-1 ARCHIVE | HOLDS | One-off lockfile transition; the maintained contract is `cargo deny check` in Code Dojo, already in the gate. |
| P-2 ARCHIVE | HOLDS | No maintained contract on third-party feature unification; a test would track upstream wiring. |

No probe is promoted, so no validation gate applies.

### Coverage

The coverage matrix is empty. Stateful code review does not apply to a lockfile-only change; an empty matrix is correct. Stated exclusions (whether 1.0.157 actually fixes each bug; local build on 1.96.0) are visible in the case notes and are not decision-critical: the decision rests on cargo-deny and CI at head.

### Decision

Draft decision: READY.

| Check | Result |
| --- | --- |
| No CRITICAL or HIGH finding | HOLDS (0 and 0) |
| No REQUIRED_REPAIR or INVESTIGATE open | HOLDS (F-1 WITHDRAWN; others ACCEPTED or FOLLOW_UP) |
| Findings reckoning counts | HOLDS: LOW F-2, F-3, F-4, F-8 (4); INFORMATIONAL F-5, F-6, F-7 (3); UNKNOWN F-1 (1, withdrawn) |
| Batched follow-ups list F-4 | HOLDS |
| Path to READY empty, "Why READY is withheld" empty | HOLDS |

## Proposed errata (do not change testimony)

- CK-E-1: RU-3 should read "Repairs R-1 to R-4 are PR body edits only". Basis X1. Affects no decision.
- CK-E-2: Case notes or limits should state that the issue's Definition of Done ("Dojo / Ubuntu x64 green on main after the merge") is a post-merge check outside this decision. Affects no decision.
- CK-E-3 (optional): the sealed basis names untracked `.parley/`; at check time only `.graft/` is present. Immaterial.

## New hypotheses

None returned for investigation.

## Recommendation

Issue as drafted: READY for PR #525 at head e88716d1a2c2eb962fb071de3f65f9b55a03126a, with errata CK-E-1 and CK-E-2 recorded. The decision is valid only while the head and main (b0d82a4d) stay where they are; a new advisory published against any locked crate before merge would change the cargo-deny result. The merge itself remains the owner's decision.
