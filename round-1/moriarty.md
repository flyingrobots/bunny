# Moriarty: falsification testimony

Case bunny-pr525-r1-e88716d, round 1, head e88716d1a2c2eb962fb071de3f65f9b55a03126a, base b0d82a4d214b103b15f093fee4f0677787dfb621. Phase: initial inquiry. Plain voice.

## Execution and isolation basis

- Read-only on the subject checkout. All probes were `cargo tree` and `cargo update --dry-run` (no compilation), `git diff/show/log`, `gh` reads, `curl` of the crates.io sparse index, and `diff`/`grep` of the local Cargo registry sources.
- One throwaway copy, `basecopy/`, in my write directory: `cp -R` of the head checkout with `Cargo.lock` replaced by the base lockfile. Verified by `diff` that the two lockfiles differ only in the `serde_json` block.
- No build was run, so no `--target-dir` was created; `cargo clean` had nothing to clean. `cargo tree` writes no target directory. Network: crates.io index, GitHub API reads. Local Rust 1.100.1, not the pinned 1.96.0. No cargo-deny locally.
- Evidence: `evidence/observations.txt` (summary of every observation with the source), `evidence/*.base.txt` / `*.head.txt` (resolved package+feature sets), `compare_trees.sh` (the script that produced them).
- Already knew: nothing about this repository beyond the packet.

## Attempts

| ID | Hypothesis | Method / oracle | Outcome |
| --- | --- | --- | --- |
| M-A-1 | 1.0.157 does not clear all three advisories, or another advisory names it | rustsec/advisory-db `crates/serde_json` via gh API; 0659 file read; CI log at 0513d8d (same lockfile) | NOT_REPRODUCED. Only 0649, 0650, 0659 exist; patched bounds >=1.0.157/>=1.0.156. Run 48492023040 log line 1594: `advisories ok, bans ok, licenses ok, sources ok`; line 5593 `full gate clean`. |
| M-A-2 | `cargo update -p serde_json` moves more than serde_json, or a lower version suffices | `cargo update -p serde_json --dry-run` on basecopy; crates.io index | NOT_REPRODUCED. Output: `Updating serde_json v1.0.150 -> v1.0.157`, one package. 1.0.157 is the minimum clearing 0649/0650 and the highest published; not yanked; index cksum equals the lockfile checksum. |
| M-A-3 | 1.0.157 changes serde_json's feature implications so builds silently lose `std` (map hasher falls back to foldhash, weaker HashDoS resistance) | Diff of serde_json 1.0.150 vs 1.0.157 Cargo.toml: `preserve_order` no longer implies `std`; indexmap now `default-features = false`. `cargo tree -e features` base vs head over five scenarios | NOT_REPRODUCED. In every scenario `std` stays on wherever `preserve_order` is on (wesley-core also enables `default`), so `map.rs` keeps `std::collections::hash_map::RandomState`. indexmap keeps `default,std` via wesley-core and toml_edit. The safeguard is incidental: it depends on wesley-core enabling serde_json `default`. |
| M-A-4 | "No other package ... changes" hides feature-set changes in some build | Same tree comparison | CONFIRMED_FINDING (M-F-1, informational). Workspace-wide host and wasm builds: only the serde_json version line differs. `-p bunny-wesley` alone: serde_json gains `alloc`, and one serde_core 1.0.228 unit gains `alloc`. serde_core's `alloc` only adds `extern crate alloc`, already implied under `std`. |
| M-A-5 | Receipt's corrected foldhash claim is still wrong (e.g. foldhash active in `wasm-pack test` of a core crate) | `cargo tree -p bunny-num --target wasm32-unknown-unknown` | NOT_REPRODUCED. serde_json resolves with `alloc` only; no foldhash in the tree. Receipt text at head is accurate. |
| M-A-6 | Generated JSON artifacts change bytes | Source diff: serde_json `src/ser.rs` identical between versions | NOT_REPRODUCED by source; output path for serialization unchanged. Deserializer changes (de.rs, raw.rs, read.rs) are the fixes. Gate step `code-dojo-generated` passed in CI at 0513d8d (REPORTED via the run's `full gate clean`). |
| M-A-7 | Pinned toolchain 1.96.0 cannot build 1.0.157 | Index rust_version; CI at 0513d8d | NOT_REPRODUCED. rust_version 1.71; Determinism jobs ran rustc 1.96.0 and the run concluded success. |
| M-A-8 | CI at the exact head is green | `gh pr checks 525`, run list | INCONCLUSIVE. Run 48495986304 at e88716d was in progress when observed (Dojo, Windows, WebAssembly pending; Determinism ubuntu/macos SUCCESS). e88716d differs from 0513d8d only by one receipt line, so the green run at 0513d8d bears on the lockfile, but the acceptance criterion names the exact head. |
| M-A-9 | PR body / CHANGELOG / commits overstate something | Read against the evidence above | CONFIRMED_FINDING (M-F-2, M-F-3), both low. |

## Findings

**M-F-1** INFORMATIONAL, CONFIRMED, basis SOURCE+EXECUTED (cargo tree). Lockfile change also changes the resolved feature set of serde_json and serde_core in a `-p bunny-wesley`-alone build (adds `alloc`). Trigger: building bunny-wesley alone. Consequence: none identified; `alloc` is redundant under `std` in both crates. CHANGELOG/PR say "no other package version moves", which stays true. Evidence: `evidence/wesley-alone.{base,head}.txt`. Disposition: ACCEPTED candidate / no action. Origin: INTRODUCED (by the upstream release, exposed here).

**M-F-2** LOW, CONFIRMED, basis SOURCE. The PR body's Impact section still says serde_json's `preserve_order` feature is one "which this workspace enables", unqualified, next to a bullet listing the `wasm-bindgen-test` path. Commit e88716d corrected exactly this overstatement in the receipt but not the PR body. Read literally it is true for workspace-wide builds, but an owner could infer foldhash is linked in all builds. Trigger: reader takes the body as the scope of the new edge. Audience: repository owner. Disposition: FOLLOW_UP (edit body to match receipt line 45). Next check: none.

**M-F-3** LOW, CONFIRMED, basis SOURCE. The PR body says it "was prepared by an AI agent (Fable 5.2)" and promises a green-CI comment and a separate review; the head commit came from a different agent session (takeover disclosed only in a later PR comment), and the promised green-evidence comment quotes 0513d8d, not the head. Consequence: provenance and CI evidence in the body point at the previous head. Audience: repository owner. Disposition: FOLLOW_UP. Bears on acceptance criterion "every factual claim in the PR description is true at the head" only weakly; the statements were true when written.

No finding on the lockfile itself: version, checksum, single moved package, advisory coverage, toolchain floor and the receipt's corrected foldhash claim all held under attack.

## Faulty-probe corrections

None. One display confusion (a `grep -h` over two files whose order I misread) was resolved by re-running with `-H`; no conclusion depended on the misreading.

## Limits and untried vectors

- `cargo deny check` not run locally (not installed); advisory clearance rests on the advisory-db contents and the CI log at 0513d8d, which has the identical lockfile. The advisory DB is read at run time; a new advisory published later would change the result.
- CI at e88716d not complete when observed. Not waited on.
- No local compilation or test run; I did not reproduce the receipt's listed local checks.
- Did not examine whether Bunny's own code is exposed to the three advisories (issue #524 says not examined; out of scope).
- Did not examine `--all-features` per individual crate beyond the five scenarios, nor non-wasm cross targets.
- Did not check the Codex review state beyond its summary comment, which reports a usage-limit failure, not findings.
