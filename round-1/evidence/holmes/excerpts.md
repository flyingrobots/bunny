# Holmes evidence excerpts (case bunny-pr525-r1-e88716d)

Raw logs were saved by the harness outside the write directory (gh output too large to show inline):

- Green Dojo log, run 48492023040 job 148964974579 (head 0513d8d, merge ref 6dc9131 of 0513d8d into b0d82a4d):
  [local harness path redacted by the front office]/bz9r1o95f.txt (627.6 KB)
- Failing Dojo log, run 48480514043 job 148926657608 (PR #523 head 88688e7c):
  [local harness path redacted by the front office]/bqmkhhcst.txt (199.2 KB)
- crates.io sparse index for serde_json (curl https://index.crates.io/se/rd/serde_json, retrieved 2026-12-10):
  [local harness path redacted by the front office]/b1j7vmcd3.txt (284.3 KB)

No SHA-256 digests were computed for these files (no hashing command was run); treat them as unhashed.

## E1. Green run, head 0513d8d (lockfile identical to e88716d)

```text
151:  HEAD is now at 6dc9131 Merge 0513d8d57b88b77217aa4cf88e641a2e3e046767 into b0d82a4d214b103b15f093fee4f0677787dfb621
213:  info: syncing channel updates for 1.96.0-x86_64-unknown-linux-gnu
900:  Code Dojo: generated contract artifacts match bunny-wesley
1105: Code Dojo: cargo deny check
1106: warning[duplicate]: found 2 duplicate entries for crate 'foldhash'
1546: warning[yanked]: detected yanked crate (try `cargo update -p pin-project-lite`)
1594: advisories ok, bans ok, licenses ok, sources ok
5593: Code Dojo: full gate clean
```

## E2. Failing run, PR #523 head 88688e7c

```text
1106: warning[duplicate]: found 2 duplicate entries for crate 'foldhash'   (pre-existing)
1512: ID: RUSTSEC-2026-0649   1552: Solution: Upgrade to >=1.0.157
1601: ID: RUSTSEC-2026-0650   1627: Solution: Upgrade to >=1.0.157
1676: ID: RUSTSEC-2026-0659   1695: Solution: Upgrade to >=1.0.156
1786: advisories FAILED, bans ok, licenses ok, sources ok
```

`git diff --stat b0d82a4d 88688e7c -- Cargo.lock deny.toml` printed nothing (exit 0): identical.

## E3. crates.io index, serde_json 1.0.150..1.0.157

Highest 1.0.x version present: 1.0.157 (no 1.0.158+). 1.0.157: yanked false,
cksum debc07d7854b58dfc9e9b75c1ed833dbc8fa7e5a1458fc0c7e33d217567eb9cc (equals
the new Cargo.lock checksum). 1.0.150 cksum e8014e44... equals the old one.
From 1.0.154 on, `foldhash ^0.2` is an optional normal dependency and
`indexmap` changes to default_features=false.

Local registry copy serde_json-1.0.157/Cargo.toml: rust-version = "1.71";
preserve_order = ["indexmap", ..., "dep:foldhash"].

## E4. cargo tree at head (local cargo 1.100.1, --locked --offline, no build)

`cargo tree --workspace -e features -i indexmap`: serde_json feature
"preserve_order" is enabled only by wesley-core; indexmap features "default"
and "std" are enabled independently by wesley-core and toml_edit, so the
indexmap default_features=false change in serde_json does not change the
unified indexmap feature set where preserve_order is active.

`cargo tree --workspace -e normal,build,dev -i wesley-core`:
```text
wesley-core v0.3.0-alpha.4
└── bunny-wesley v0.7.1
```

## E5. CI at exact head e88716d (as of ~07:40Z 2026-12-10)

Run 48495986304 (Code Dojo) headSha e88716d1a2c2eb962fb071de3f65f9b55a03126a:
status in_progress; Determinism / ubuntu-latest success; Dojo / Ubuntu x64,
Determinism macos/windows, WebAssembly / Headless Node in_progress.
Run 48495986323 (Perf) in_progress.

`git diff --stat 0513d8d e88716d`: only the receipt, 1 line changed.

## E6. Review threads

GraphQL reviewThreads: one thread (CodeRabbit, receipt), isResolved true, isOutdated true.
origin/main head: b0d82a4d214b103b15f093fee4f0677787dfb621 (unchanged from base).
