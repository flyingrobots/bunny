# Watson recall: repairs and probe triage, bunny-pr525-r1-e88716d

Role: Watson, recall phase. Plain voice. The first deposition (WATSON_FIRST.md) is frozen and left unchanged. This is the same context that wrote it, continued; I read Holmes and Moriarty only after freezing it.

## Material read in recall

- holmes/HOLMES.md, moriarty/MORIARTY.md, case.json (provisional adjudication, F-1 to F-7, R-1 to R-3 described in notes).
- Current PR #525 body (`gh pr view 525 --json body -q .body`), after the front office's edits. Head unchanged at e88716d1a2c2eb962fb071de3f65f9b55a03126a.
- `gh pr checks 525`: Determinism macos-26, ubuntu-latest, windows-latest pass; Dojo / Ubuntu x64 pass; Perf / before and after pass; WebAssembly / Headless Node pass; CodeRabbit and `Perf / ${{ matrix.name }}` skipping.
- Dojo job 148978277162 log (run 48495986304), filtered with grep: line 1452 `advisories ok, bans ok, licenses ok, sources ok` at 07:34:30Z (ANSI colour codes stripped in reading); `Code Dojo: full gate clean` at 07:40:38Z. I did not separately confirm that run's headSha; case.json records it as e88716d and the checks list is for the current PR head.

No builds or cargo commands run.

## Do the applied PR-body edits resolve the findings?

### F-2 (W-F-1, M-F-2): foldhash edge scope. Resolved.

New bullet: "Only `wesley-core`, which only `bunny-wesley` depends on, enables that feature, so the edge is active in `bunny-wesley` builds and in workspace-wide builds, where Cargo unifies features. It is not active in a core crate built alone."

- "Only wesley-core enables it; only bunny-wesley depends on wesley-core": matches Holmes H-C-6 (EXECUTED, cargo tree) and Moriarty M-A-5. SUPPORTED (REPORTED by two investigators, distinct runs of the same tool).
- "Not active in a core crate built alone": Moriarty checked one case (`-p bunny-num --target wasm32-unknown-unknown`). The general statement for every core crate on every target is an extrapolation, but it follows from the first sentence: if only wesley-core enables preserve_order and core crates do not depend on bunny-wesley, no core crate alone can enable it. SUPPORTED by INFERENCE. No repair needed.
- The bullet now matches the receipt's Known risks line. The disposition ACCEPTED (repaired, no remaining obligation) is right.

### F-3 (H-F-2, M-F-3): attribution and CI evidence at the wrong head. Resolved.

- Tests section now cites run 48495986304 job 148978277162 at the full head SHA and quotes `advisories ok ...` and `Code Dojo: full gate clean`. Both lines are in that job's log (checked above). SUPPORTED.
- "Every other check on the head (`Determinism` on three systems, `WebAssembly / Headless Node`, `Perf / before and after`) also passed": matches `gh pr checks 525`. The two skipped checks are not named as passing. SUPPORTED.
- "CI's pinned Clippy passed": the Dojo log shows the Clippy steps ran before `full gate clean`; that the runner used 1.96.0 is from Moriarty M-A-7 (Determinism jobs) and the toolchain pin, not checked by me for the Dojo job. Acceptable; SUPPORTED by INFERENCE.
- Closing paragraph names both agents and says what the second ran for e88716d. Consistent with the two commits' different Agent-Session trailers. What the second agent ran is self-reported; not verifiable by me (REPORTED).
- Remaining stale line: "A review by separate reviewers follows in a comment." That is a promise, not a claim about the head; harmless. ACCEPTED disposition is right.

### F-4 (W-F-2): downstream users and the changelog. PR body resolved; changelog not changed.

New PR-body bullet: Bunny's lockfile does not reach downstream projects; a project with serde_json 1.0.150 in its own lockfile keeps it until it runs `cargo update -p serde_json` itself. True as general Cargo behaviour (a dependency's Cargo.lock is not used by dependents). "Until it runs `cargo update -p serde_json` itself" is slightly narrow (a plain `cargo update`, or any lockfile regeneration, also moves it) but not wrong in effect. SUPPORTED.

The audience for this finding is downstream users, and they read CHANGELOG.md, not PR bodies. So the PR-body edit informs the merging owner but does not reach the reader the finding is about.

Is FOLLOW_UP the right disposition under the adverse-consequence rule? Yes, on balance:

- (a) Contract or acceptance criterion: criterion 6 asks that every factual claim in CHANGELOG.md be true. Every claim in the entry is true (Holmes H-C-16). No criterion requires the changelog to give downstream guidance. Not met.
- (b) A named audience would take a wrong action: the chain (downstream user reads "to clear RUSTSEC-..." and concludes they are covered, so does not update) is an inference about reading, not an established behaviour. The entry says "The lockfile takes ..." and "which failed `cargo deny check` in Code Dojo", which places the change in Bunny's own lockfile and gate. A downstream user who runs cargo-deny or cargo-audit on their own project gets the advisory regardless. The wrong action is plausible but not established. Not met to the CONFIRMED standard.
- (c) Integrity/security loss: none caused by this change; the downstream exposure exists with or without this PR.

So FOLLOW_UP is correct. It would become a required repair only if the repository's changelog convention requires downstream-action notes for security lockfile updates; Holmes cites a prior tokio/RUSTSEC lockfile entry as precedent for this placement and form, which suggests it does not. Changing CHANGELOG.md would also move the head, which matters for the review series.

### F-5 (W-F-3): other open pull requests. Resolved, with one overstatement introduced.

New bullet: "after this merges, a branch that fails `cargo deny check` on these advisories, such as flyingrobots/bunny#523, goes green once `main` is merged into it."

The part that is supported: merging main clears these three advisory errors (same lockfile as the head, where `advisories ok` printed). The part that is not: "goes green". Issue #524 says the steps after `cargo deny check` had not run on any branch since the advisories were published; on #523 they still have not run. Whether #523, or any other branch, then passes the rest of the gate depends on that branch's own changes. The bullet states a forecast about other branches' whole CI as a fact. (W-F-4 below.)

This does not undo the resolution of F-5: other authors are now told what to do.

### F-6, F-7: no change, agree with ACCEPTED

F-6 (commit wording "the release all three name as fixed"): commits cannot be amended under repository rules; the PR body's Listing 2 shows the exact bounds. ACCEPTED is right. F-7 (alloc feature added in a bunny-wesley-alone build): Moriarty shows it is redundant under std. ACCEPTED is right.

### F-1: WITHDRAWN is right

CI at the exact head is green, checked above.

## New finding from the edited body

**W-F-4.** Status CONFIRMED (that the claim exceeds its evidence); whether it is false is UNRESOLVED. Severity LOW. Basis SOURCE (PR body, issue #524 "Acceptance" second bullet, `gh pr checks 525`) and INFERENCE. Related: acceptance criterion 6 (PR description claims true at the head). Impact: author of #523 or another failing PR reads "goes green once main is merged" → merges main expecting a green gate → if a later gate step fails for their own reasons, they may misattribute it or be surprised; minor. Origin INTRODUCED (by edit R-3). Intentionality NO. Disposition: FOLLOW_UP by the adverse-consequence rule (the wrong action is mild and its trigger is a hypothesis), but the fix is one phrase in the PR body and does not move the head, so the front office may reasonably take it in this change.

## Repair Menu

Ordered by decision necessity, then yield per effort. None is required for the decision.

| ID | Finding | Type | Concrete edit | Audience | Disposition | Scope | Effort | Acceptance check | Validation |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| W-R-1 | W-F-4 | PR_BODY | In the "Other open pull requests" bullet, replace "goes green once `main` is merged into it" with "clears these three advisory errors once `main` is merged into it; the rest of its gate then runs for the first time since the advisories were published". | Authors of other open PRs; owner | FOLLOW_UP | THIS_CHANGE or FOLLOW_UP (front office's choice; no head move) | Under 5 minutes | Body no longer predicts a green gate for other branches; every remaining claim traces to the head's CI or the issue. | PROPOSED. The replacement's claims: "clears these three advisory errors" follows from RU-2 (same lockfile); "runs for the first time" restates issue #524's Acceptance bullet. |
| W-R-2 | F-4 | CHANGELOG | Append to the entry: "Bunny's lockfile does not reach dependent projects; a project that depends on Bunny keeps whichever `serde_json` its own `Cargo.lock` holds until it updates it." | Downstream users of published Bunny crates | FOLLOW_UP | FOLLOW_UP (moves the head; can ride the next changelog edit) | Under 10 minutes plus a new receipt line and CI run | Entry text tells a downstream reader the change does not cover their lockfile; repo-respect and commit-message checks pass. | PROPOSED. Claim is standard Cargo behaviour (dependency lockfiles are ignored by dependents); I did not check the repository's changelog style rules for such sentences. |
| W-R-3 | F-4 | PR_BODY (optional precision) | "until it runs `cargo update -p serde_json` itself" could read "until it updates `serde_json` in its own lockfile". | Owner | ACCEPTED (cosmetic; no wrong action) | N/A | Trivial | N/A | Not required; listed only so it is not lost. |

## Probe triage

I ran no probes. I agree with the provisional triage:

- P-1 (Moriarty M-A-2, `cargo update --dry-run` on the base lockfile): ARCHIVE. It verifies one lockfile transition; the maintained contract (no advisory in the lockfile) is already enforced by `cargo deny check` in Code Dojo, which is the right maintained test and is already promoted.
- P-2 (Moriarty M-A-3/M-A-4/M-A-5, `cargo tree -e features` comparisons): ARCHIVE. No maintained contract states which features each crate unifies, and the comparison script depends on two lockfiles. Moriarty's note that std staying on under preserve_order depends incidentally on wesley-core enabling serde_json `default` is a fact worth knowing, but a maintained test for it would assert third-party feature wiring and break on unrelated upstream changes; maintenance cost exceeds value. If the owner wants it guarded, a RETAIN_IN_SPECIALIZED_SUITE destination would be a dependency-feature snapshot, not a unit test; I do not recommend it.

No faulty probes to archive with corrections.

## Effect on the draft decision

No finding I hold is CRITICAL, HIGH, REQUIRED_REPAIR or INVESTIGATE. W-F-4 adds a LOW FOLLOW_UP (or a quick THIS_CHANGE body edit). The draft READY decision is not contradicted by the reader assessment. case.json's `followups` should list W-F-4 (once given a global ID) beside F-4 if it is not fixed now.

## Limits

- I did not verify the Dojo run's headSha myself; I relied on case.json and the PR checks listing.
- I did not read the repository's changelog conventions beyond what Holmes reports.
- The agents' self-reported local runs in the closing paragraph are unverifiable from history.
