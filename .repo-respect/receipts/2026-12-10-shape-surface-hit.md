# Receipt: Shape Surface Hit

Task:
flyingrobots/bunny#421. In `bunny-optics`, build a `SurfaceHit` for an analytic shape (a sphere
or any other) from a hit point, a unit outward normal and the arriving ray, with a start-point
rule under `bunny-shape-surface-hit/1`, so that a ray leaving the surface never meets the same
shape again at distance zero, on either side. Texture coordinates on shapes are out of scope
(flyingrobots/bunny#414).

Files read:
- `CONTRIBUTING.md`, `.repo-respect/README.md`, `docs/PROCESS.md`
- `crates/bunny-optics/src/shading.rs` and `src/shading/` (`hit.rs`, `surface.rs`, `frame.rs`,
  `wide.rs`, `light.rs`, `dielectric.rs`, `refusal.rs`)
- `crates/bunny-optics/src/point.rs`
- `crates/bunny-query/src/trace/sphere.rs` (`bunny-ray-sphere/1`) and `src/trace.rs`
- `crates/bunny-linalg/src/lib.rs` (`FixedUnitVec3`)
- `crates/bunny-optics/tests/start_point_tests.rs`, `tests/exact/mod.rs`,
  `tests/optics_docs_claims_tests.rs`
- `docs/topics/optics/README.md` and `test-plan.md`
- `xtask/src/topic_docs.rs`, `xtask/src/repo_respect.rs`, `xtask/src/code_dojo.rs`
- flyingrobots/bunny#319 and its receipt `2026-11-14-optics-start-point-two-steps.md`;
  flyingrobots/bunny#375

Files edited:
- `docs/topics/optics/test-plan.md` (OPTICS-REQ-180 to -185, OPTICS-TP-350 to -357, the sphere
  segment oracle)
- `.repo-respect/receipts/2026-12-10-shape-surface-hit.md`

Topic docs:
`docs/topics/optics/test-plan.md`; `README.md` once the behaviour exists.

Generated artifacts:
None.

Checks run:
In progress; see the pull request.

Known risks:
In progress; see the pull request.

Human reviewer:
@flyingrobots
