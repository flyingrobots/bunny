<!-- case-input-sha256: cb1f797cbc8b777f7de671554b1dc8bc413426fb3ce0e863d6202254bb5d2e91 -->

# Case bunny-pr525-r1-e88716d

Decision: READY.

## Case header

```json
{
  "acceptance_criteria": [
    "Issue flyingrobots/bunny#524 acceptance criteria, read from the issue itself.",
    "Cargo.lock changes only what `cargo update -p serde_json` to a version clearing all three advisories strictly requires; no other package version moves.",
    "deny.toml is unchanged; no advisory is ignored or suppressed.",
    "CI on the exact head is green, and its `cargo deny check` step reports advisories ok.",
    "Repository rules hold: docs/PROCESS.md, CONTRIBUTING.md, CODE_STANDARDS.md Rule 12, .repo-respect/README.md; no draft PR.",
    "Every factual claim in CHANGELOG.md, the receipt, the commit messages and the PR description is true at the head."
  ],
  "audience": [
    "Repository owner deciding the merge (flyingrobots)",
    "Downstream users of the published Bunny crates",
    "Authors of other open Bunny pull requests that will merge main afterwards"
  ],
  "author_overlap": "The front office (Claude, Opus 5.5) wrote commit e88716d and the PR body edits R-1 to R-3; commit 0513d8d was written by an earlier agent (Fable 5.2).",
  "authorized_actions": [
    "Read the checkout and git history",
    "Read GitHub PR, issue and Actions data with gh (read only)",
    "Bounded cargo metadata/tree commands with --locked",
    "Write only inside the assigned write directory"
  ],
  "authorized_tools": [
    "Read",
    "Bash (shell command shape rules)",
    "Write (write directory only)"
  ],
  "budget": "About 40 tool calls per investigator; checker about 30.",
  "capabilities": "Fresh subagent contexts; gh read access; Rust 1.100.1 only; no cargo-deny locally.",
  "case_id": "bunny-pr525-r1-e88716d",
  "evidence_locations": [
    "$TMPDIR/case-store/bs525/holmes/HOLMES.md",
    "$TMPDIR/case-store/bs525/watson/WATSON_FIRST.md",
    "$TMPDIR/case-store/bs525/moriarty/MORIARTY.md",
    "CI at head: run 48495986304 (Dojo job 148978277162) and run 48495986323, both headSha e88716d1a2c2eb962fb071de3f65f9b55a03126a, conclusion success",
    "Before: run 48480514043 job 148926657608 on PR #523"
  ],
  "execution": "One simple command per Bash call; no chains, loops, subshells, $( ), heredocs, path variables or file-writing redirection; never rm. gh read only with the login-home prefix. Never modify the subject checkout.",
  "phase": "decision check",
  "plain": true,
  "prior_case": "NONE",
  "requested_decision": "Is this pull request ready to merge at its exact head: does it resolve the three RustSec advisories that fail `cargo deny check` without changing anything else a build links beyond what Cargo strictly required, and do its changelog, receipt, commit trailers and PR description state the change accurately?",
  "review_series": "github:flyingrobots/bunny/pull/525",
  "reviewer_basis": "FRESH_AGENT",
  "round": 1,
  "scope": "The three changed files at the head, the two commit messages, the PR body and title, CI at the head, and the effect of the lockfile change on what workspace builds link. Excluded: other open pull requests' content; the yanked pin-project-lite warning (scoped out by #524).",
  "sealed_basis": {
    "base": "b0d82a4d214b103b15f093fee4f0677787dfb621",
    "checkout": "$TMPDIR/… at HEAD e88716d. Untracked .graft/ and .parley/ are tool state, not the subject.",
    "commits": [
      "0513d8d57b88b77217aa4cf88e641a2e3e046767",
      "e88716d1a2c2eb962fb071de3f65f9b55a03126a"
    ],
    "head": "e88716d1a2c2eb962fb071de3f65f9b55a03126a",
    "local_toolchain": "Rust 1.100.1 only; pinned 1.96.0 absent; cargo-deny absent.",
    "merge_base": "b0d82a4d214b103b15f093fee4f0677787dfb621",
    "pr_body": "Edited twice by the front office after the initial inquiries (R-1 to R-3, then R-4); the edits do not move the head. Current body: $TMPDIR/case-store/bunny-525-body.md",
    "repository": "flyingrobots/bunny"
  },
  "separation": "Holmes, Watson and Moriarty ran concurrently in fresh contexts with separate write directories and no access to sibling output. The checker is a fresh context that did not take part in the inquiries.",
  "target": "Pull request flyingrobots/bunny#525 (branch maint-serde-json-advisories, title 'deps: take serde_json 1.0.157 for RUSTSEC-2026-0649, 0650 and 0659'), closing flyingrobots/bunny#524. Range origin/main...origin/maint-serde-json-advisories: Cargo.lock, CHANGELOG.md, .repo-respect/receipts/2026-12-10-serde-json-advisories.md.",
  "tier": "standard",
  "tier_reason": "A lockfile-only security bump changes the code every build of the workspace links; the decision is a security and compatibility one, and risk overrides the small size.",
  "timestamp": "2026-12-10T07:55:00Z",
  "write_directory": "$TMPDIR/case-store/bs525/checker/"
}
```

## Findings reckoning

- CRITICAL: 0
- HIGH: 0
- MODERATE: 0
- LOW: 4
- INFORMATIONAL: 3
- UNKNOWN: 1

## Why READY is withheld

```json
[]
```

## Findings

```json
[
  {
    "basis": [
      "EXECUTED",
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-1",
    "mechanism": "CI on the exact head e88716d had not finished when Holmes and Moriarty looked (H-F-1, M-A-8), so the acceptance criterion 'CI green at the exact head with advisories ok' was unevidenced.",
    "notes": "Withdrawn as a finding: it was an evidence gap, closed by the completed runs at the exact head. No remaining obligation.",
    "severity": "UNKNOWN",
    "sources": [
      "gh run view 48495986304 -R flyingrobots/bunny --json headSha,conclusion -> headSha e88716d1a2c2eb962fb071de3f65f9b55a03126a, success",
      "Dojo job 148978277162 log: 'advisories ok, bans ok, licenses ok, sources ok' at 07:34:30Z and 'Code Dojo: full gate clean' at 07:40:38Z",
      "gh pr checks 525: all seven checks pass or skip at head"
    ],
    "status": "WITHDRAWN"
  },
  {
    "basis": [
      "SOURCE",
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-2",
    "mechanism": "PR body Impact said serde_json's preserve_order feature is one 'which this workspace enables', broader than the corrected receipt: only wesley-core (used only by bunny-wesley) enables it (W-F-1, M-F-2).",
    "notes": "Repaired by R-1 (PR body edit, head unchanged); the bullet now names wesley-core and bunny-wesley and says where the edge is and is not active. No remaining obligation once the checker confirms the new wording.",
    "severity": "LOW",
    "sources": [
      "PR #525 body before edit (Impact, 'One new edge' bullet)",
      "cargo tree --locked --workspace -e features -i serde_json: preserve_order <- wesley-core <- bunny-wesley",
      "repo:.repo-respect/receipts/2026-12-10-serde-json-advisories.md#L45@e88716d1a2c2eb962fb071de3f65f9b55a03126a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-3",
    "mechanism": "PR body credited the whole PR to one agent and pointed to green CI only at 0513d8d, not the current head (M-F-3, H-F-2).",
    "notes": "Repaired by R-2 (PR body edit): Tests quotes CI at e88716d (run 48495986304) and the closing paragraph names both agents and what each ran.",
    "severity": "LOW",
    "sources": [
      "PR #525 body before edit (Tests and closing paragraph)",
      "git log: e88716d carries a different Agent-Session trailer"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "FOLLOW_UP",
    "id": "F-4",
    "mechanism": "CHANGELOG.md says the advisories are cleared and that no published requirement changed, but does not tell downstream users that Bunny's lockfile does not reach them, so their own lockfiles may keep serde_json 1.0.150 (W-F-2).",
    "notes": "The PR body now states it (R-3). The changelog entry describes Bunny's lockfile accurately and makes no claim about downstream lockfiles; no stated claim is false, so it is a follow-up wording improvement, not a required repair. Changing CHANGELOG.md would move the head.",
    "severity": "LOW",
    "sources": [
      "repo:CHANGELOG.md (Unreleased, Changed, first entry)@e88716d1a2c2eb962fb071de3f65f9b55a03126a"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-5",
    "mechanism": "Authors of other open pull requests are not told to merge main after this lands to clear their failing cargo deny check (W-F-3).",
    "notes": "The PR body Impact now says so (R-3), and the footprint comments already said it.",
    "severity": "INFORMATIONAL",
    "sources": [
      "PR #525 body before edit"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "REPORTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-6",
    "mechanism": "Commit 0513d8d says 1.0.157 is 'the release all three advisories name as fixed'; RUSTSEC-2026-0659 names >=1.0.156 (H-F-3).",
    "notes": "1.0.157 lies inside every advisory's fixed range and is the lowest version clearing all three; the commit cannot be amended under repository rules. No reader takes a wrong action.",
    "severity": "INFORMATIONAL",
    "sources": [
      "git log -1 0513d8d57b88b77217aa4cf88e641a2e3e046767",
      "run 48480514043 log: RUSTSEC-2026-0659 Solution: Upgrade to >=1.0.156"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "EXECUTED"
    ],
    "disposition": "ACCEPTED",
    "id": "F-7",
    "mechanism": "Building bunny-wesley alone now also enables serde_json's and serde_core's alloc feature (M-F-1).",
    "notes": "std is already on in every examined build, and std implies alloc; no behaviour change identified.",
    "severity": "INFORMATIONAL",
    "sources": [
      "moriarty/evidence (cargo tree feature comparison, base vs head lockfile)"
    ],
    "status": "CONFIRMED"
  },
  {
    "basis": [
      "SOURCE",
      "INFERENCE"
    ],
    "disposition": "ACCEPTED",
    "id": "F-8",
    "mechanism": "Repair R-3 introduced a PR-body sentence predicting that a failing branch such as #523 'goes green once main is merged into it'; the evidence supports only that the three advisory errors clear, not the rest of that branch's gate (W-F-4, Watson recall).",
    "notes": "Repaired by R-4 (W-R-1), a second PR body edit with the head unchanged: the bullet now says the branch clears those errors and the rest of its gate is judged on its own.",
    "severity": "LOW",
    "sources": [
      "PR #525 body after the first edit (Impact, 'Other open pull requests' bullet)",
      "watson/WATSON_REPAIRS.md"
    ],
    "status": "CONFIRMED"
  }
]
```

## Rulings

```json
[
  {
    "basis": "Holmes (source, cargo tree, crates.io index checksum) and Moriarty M-A-2 (cargo update --dry-run on the base lockfile) agree by distinct methods.",
    "id": "RU-1",
    "ruling": "Lockfile scope holds: only serde_json moves 1.0.150 -> 1.0.157; the foldhash 0.2.0 edge is required by the preserve_order feature that wesley-core enables; foldhash 0.2.0 was already locked; deny.toml unchanged."
  },
  {
    "basis": "CI logs read by the front office; Moriarty M-A-1 checked the advisory list.",
    "id": "RU-2",
    "ruling": "The three advisories are cleared at the exact head: Dojo job 148978277162 prints 'advisories ok' and 'Code Dojo: full gate clean'; before, job 148926657608 printed 'advisories FAILED'."
  },
  {
    "basis": "gh pr edit changes the description, not commits.",
    "id": "RU-3",
    "ruling": "Repairs R-1, R-2, R-3 are PR body edits only and do not move the head; the case remains bound to e88716d."
  }
]
```

## Path to READY

```json
[]
```

## Batched follow-ups

```json
[
  "F-4"
]
```

## Probe triage

```json
[
  {
    "attempt": "Moriarty M-A-2 (cargo update --dry-run on a copy with the base lockfile)",
    "disposition": "ARCHIVE",
    "id": "P-1",
    "rationale": "One-off evidence for this lockfile change; the maintained check is cargo deny inside Code Dojo."
  },
  {
    "attempt": "Moriarty M-A-3/M-A-4 feature comparisons with cargo tree",
    "disposition": "ARCHIVE",
    "id": "P-2",
    "rationale": "Investigative evidence; no contract to maintain."
  }
]
```

## Coverage matrix

```json
[]
```

## Notes

```json
"Not examined: whether serde_json 1.0.157 actually fixes each bug (relied on RustSec and cargo-deny); local build on the pinned 1.96.0 toolchain (CI built and tested on it). The front office applied R-1 to R-3 from the initial testimonies before Watson's recall; Watson recall (same context as the first deposition, watson/WATSON_REPAIRS.md) checked them, found F-8 in R-3, and proposed R-4, which the front office applied. Repairs: R-1 (F-2) PR_BODY foldhash bullet; R-2 (F-3) PR_BODY Tests section quotes CI at head and closing paragraph names both agents; R-3 (F-4, F-5) PR_BODY Impact bullets for downstream users and other open pull requests; R-4 (F-8, W-R-1) PR_BODY rewording of the other-pull-requests bullet. Follow-up (W-R-2) F-4: a CHANGELOG sentence for downstream users, if the owner wants it."
```

Valid only for the recorded artifacts, environment, and examined scope. Reassess affected claims when these change.
