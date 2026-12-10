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
  `wide.rs`, `light.rs`, `dielectric.rs`, `refusal.rs`, `specular.rs`)
- `crates/bunny-optics/src/point.rs`, `src/lib.rs`, `crates/bunny-optics/README.md`
- `crates/bunny-query/src/trace/sphere.rs` (`bunny-ray-sphere/1`) and `src/trace.rs`
- `crates/bunny-linalg/src/lib.rs` (`FixedUnitVec3`)
- `crates/bunny-optics/tests/start_point_tests.rs`, `tests/exact/mod.rs`,
  `tests/optics_docs_claims_tests.rs`
- `docs/topics/optics/README.md` and `test-plan.md`
- `xtask/src/topic_docs.rs`, `xtask/src/repo_respect.rs`, `xtask/src/code_dojo.rs`
- flyingrobots/bunny#319 and its receipt `2026-11-14-optics-start-point-two-steps.md`;
  flyingrobots/bunny#375

Files edited:
- `crates/bunny-optics/src/shading/shape_hit.rs` (new: `SurfaceHit::from_shape`,
  `try_from_shape`, `SHAPE_START_STEPS`, `SHAPE_SURFACE_HIT_ID`)
- `crates/bunny-optics/src/shading/hit.rs` (the facing normal and an optional plane offset, so a
  shape hit shares the type; the far-side start point of a shape hit)
- `crates/bunny-optics/src/shading.rs`, `src/lib.rs` (module and re-exports)
- `crates/bunny-optics/src/shading/dielectric.rs`, `src/shading/refusal.rs` (rustdoc only)
- `crates/bunny-optics/tests/shape_surface_hit_tests.rs` (new: OPTICS-TP-350 to -357)
- `docs/topics/optics/README.md` (Shape Surface Hits; the status list; the dielectric's start
  point)
- `docs/topics/optics/test-plan.md` (OPTICS-REQ-180 to -185, OPTICS-TP-350 to -358, the sphere
  segment oracle, shape-hit mutation checks)
- `crates/bunny-optics/README.md`, `CHANGELOG.md`
- `.repo-respect/receipts/2026-12-10-shape-surface-hit.md`

Topic docs:
`docs/topics/optics/README.md#shape-surface-hits` and `docs/topics/optics/test-plan.md`. The
start-point bound and the distances the sphere cases check were stated in the test plan in the
first commit (bed9548), before the tests (82b931e) and the code.

Generated artifacts:
None.

Checks run:
All in the `flyingrobots/rust-dev:1.96.0` container through devrun; nothing built on the host.
- Red at 82b931e: `cargo test --locked -p bunny-optics --test shape_surface_hit_tests`, all
  eight failing on the stub's refusal (output on the pull request).
- `cargo fmt --all -- --check`; `cargo clippy --locked -p bunny-optics --all-targets
  --all-features -- -D warnings`; `cargo test --locked -p bunny-optics` (every test passes).
- Mutation calibration: see the test plan's shape-hit mutation checks.
- `cargo run --locked -p xtask -- topic-docs`; `code-dojo-commit-msg` on each commit message.
- The full gate is listed on the pull request.

Known risks:
- The rule is proven and tested for spheres only. The chapter argues that the outside rows hold
  for any convex surface and every row for a flat one; cylinders and other kernels need their
  own cases when a caller uses them.
- Inside a sphere of radius below 256 raw units (about `6e-8` units) a start point can end on
  the wrong side; no fixed rule can avoid that for a radius of 1 raw unit.
- The facing is decided by the rounded unit normal, so within its rounding of a tangent ray it
  can differ from the kernel's `front_face`. The start point and frame then agree with each
  other, not with the kernel.
- A shape hit's side test uses the unit normal, so for a light within the rounding of `n` of the
  tangent plane its light sample can differ from a triangle's with the same frame.
- `SurfaceHit` grows by the `Option` around the plane offset; triangle hits keep their bits.

Human reviewer:
@flyingrobots
