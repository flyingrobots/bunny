# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added

* `bunny-num`: `FixedAngle::tan()` returns a checked Q32.32 tangent within one raw unit.
  It returns `None` at a pole or when the mathematical result is out of range.
  Refs flyingrobots/bunny#244.

* `bunny-geom`: 2D ray queries and point in polygon under `bunny-planar/1`, a
  second slice of flyingrobots/bunny#149. `FixedRay2::intersects_aabb`,
  `intersects_circle` and `intersects_segment` decide a closed hit exactly on
  the direction's raw value as given (slab fractions; the discriminant
  `|d|^2 r^2 - (w x d)^2` in 256 bits; Cramer's rule with the parallel and
  collinear cases specified); grazing and endpoint contacts hit. `hit_aabb`,
  `hit_circle` and `hit_segment` return a `RayHit2`: `Miss`, `At(t)` with the
  least exact parameter rounded once, ties to even (the circle root from an
  exact 256-bit integer square root), or `Beyond` when it rounds above
  `i64::MAX`. `FixedPolygon2` borrows a vertex slice (`no_std`, no `alloc`)
  and `classify_point` returns `PolygonLocation::Inside`, `Boundary` or
  `Outside` from exact `orientation2` signs, by the nonzero winding rule;
  degenerate and self-intersecting input is accepted, not detected.
  `docs/topics/planar-geometry/` (PLANAR-REQ-010 to -015, PLANAR-TP-013 to
  -022). Refs flyingrobots/bunny#149.

* `bunny-codec`: binary STL import under `bunny-binary-stl-triangle-mesh/1`.
  `parse_binary_stl` reads an 80-byte header (not interpreted), a little-endian
  `u32` triangle count and 50-byte records into a borrowed, fully validated
  `StlMesh` with Q32.32 `StlVertex` positions, converted by
  `FixedQ32_32::try_from_f32` unchanged. The length must be exactly
  `84 + 50 n` (computed in `u64`; shorter, truncated or trailing bytes are
  refused); NaN, infinite and out-of-range coordinates are typed `StlError`s
  naming the triangle, vertex and axis. Stored vertex order is kept, triangle
  `i` is `(3i, 3i+1, 3i+2)` with no welding, the stored normal and attribute
  byte count are ignored, degenerate triangles are kept. ASCII STL is out of
  scope. `docs/topics/binary-stl/` (STL-REQ-001 to -007, STL-TP-001 to -022
  and -030). Closes flyingrobots/bunny#127.

* Runnable examples for downstream users, each with in-memory inputs and a
  test module pinning its output to independently derived values:
  `bunny-codec` `decode_compressed_mesh` and `mesh_hash` (the latter needs
  the default `mesh-hash` feature), `bunny-broadphase` `bvh_ray_query` and
  `bunny-geom` `float_boundary`. The gate's `--all-targets` Clippy and test
  commands build them and run their tests; see `docs/CODE_DOJO.md#examples`.
  Closes flyingrobots/bunny#131.

* `bunny-geom`: 2D primitives and exact queries under the contract identity
  `bunny-planar/1` (`PLANAR_CONTRACT_ID`), a first slice of
  flyingrobots/bunny#149. `FixedSegment2`, `FixedRay2`, `FixedAabb2` and
  `FixedCircle2`, with `new` and `try_new` refusing as the 3D constructors do
  (`GeomError::InvalidAabbBounds`, `NegativeSphereRadius`,
  `InvalidRayDirection`; no variant added). Exact closed-boundary queries over
  the full raw range: `FixedAabb2::contains_point`, `overlaps` and
  `closest_point` (an inverted box is empty, `None`);
  `FixedCircle2::contains_point`, `overlaps_circle` and `overlaps_aabb`
  (squared distances in 256 bits; a negative radius is empty); and
  `FixedSegment2::contains_point` and `intersects` from the exact
  `orientation2` signs. `FixedSegment2::closest_point` clamps the exact
  parameter and rounds each coordinate once, ties to even, within half a raw
  unit. The predicates' private 256-bit integer
  moves to `crates/bunny-geom/src/wide.rs` to be shared, unchanged.
  `docs/topics/planar-geometry/` (PLANAR-REQ-001 to -009, PLANAR-TP-001 to
  -012). Refs flyingrobots/bunny#149.

* `bunny-geom`: exact separating-axis tests under the contract identity
  `bunny-sat/1` (`SAT_CONTRACT_ID`), first slice of flyingrobots/bunny#147.
  `sat_obb_obb` (two `FixedObb3`) and `sat_triangle_aabb` (a `FixedTriangle3`
  and a `FixedAabb3`) return `SatClass`: `Separated { axis }` at the first
  candidate axis whose projections are disjoint, `Touching { axis }` at the
  first whose projections share one end point, or `Overlapping`. The axes
  (`ObbAxis`: the three face normals of each box, then the nine edge cross
  products; `TriangleAabbAxis`: the three box faces, the triangle face, then
  the nine edge cross products) are raw integer vectors, never normalised,
  and exactly zero axes are skipped. Exact for every accepted input: 256-bit
  intermediates for the boxes, the exact predicates for the triangle; no
  refusal, no overflow, no `alloc`. Degenerate triangles and flat or point
  boxes are classified, and an inverted box is the box with the same corners.
  The minimum translation axis is not in this slice.
  `docs/topics/convex-collision/` (SAT-REQ-001 to -005, SAT-TP-001 to -013).

* `bunny-codec`: an encoder for the Bunny compressed mesh profile v1 that
  `decode_compressed_mesh` reads. `encode_compressed_mesh` returns the stream
  as a `Vec<u8>` of exactly its length (one allocation);
  `encode_compressed_mesh_into` writes it to the front of a caller buffer and
  allocates nothing; `encoded_compressed_mesh_len` gives the length. The index
  width is the caller's `IndexBufferLayout` variant, so the bytes depend on the
  records alone: every encoded mesh decodes to its input, and the committed
  fixture's records encode to its committed bytes. Meshes the decoder would
  refuse are refused with `CompressedMeshEncodeError`, in a stated order. The
  profile, the decoder and the fixture are unchanged.
  `docs/topics/compressed-mesh/` (CMESH-REQ-001 to -007, CMESH-TP-001 to
  -013). Closes flyingrobots/bunny#124.

* `bunny-geom`: transform-aware bounds that contain the exact image. `FixedAabb3::transformed_bounds`, `from_transformed_points` (a mesh by its vertex slice), `from_transformed_triangle` and `from_transformed_sphere` return the smallest raw box containing the exact image under a `FixedAffine3`: the floor and ceiling of exact wide-integer extremes, under 1 raw outside per face, with no intermediate range check and `BoundsError` refusals (`InvertedBox`, `NoPoints`, `NegativeRadius`, `OutOfRange` exactly when a face leaves `i64`). The sphere's reach is decided in 256-bit integers with no square root rounded. `docs/topics/transform/` (TRS-REQ-020 to -023, TRS-TP-050 to -060). Refs flyingrobots/bunny#119.

* `bunny-mesh`: topology validation under the contract identity
  `bunny-mesh-topology/1` (`MESH_TOPOLOGY_CONTRACT_ID`). `validate_topology`
  reports index-degenerate triangles, geometrically degenerate triangles
  (collinear or coincident positions, decided exactly in `i64` on the `u16`
  coordinates with no tolerance), exact and flipped duplicate faces, and
  boundary, winding-inconsistent and non-manifold edges. It returns them as
  `TopologyFinding` records in one total order (kind, then fields), each kind
  with a fixed `TopologySeverity`. It does not allocate: the caller provides
  `n` `FaceSlot`s and `3 n` `EdgeSlot`s of scratch and an output slice, and a
  `TopologyReport` counts every finding, so a short output is detectable.
  Refusals (`TopologyError`) reuse `IndexBufferLayout::is_valid` unchanged.
  The Stanford bunny fixture has 10 exact and 73 flipped duplicate faces, 60
  boundary edges and 141 non-manifold edges. `docs/topics/mesh-topology/`
  (MTOPO-REQ-001 to -007, MTOPO-TP-001 to -016). Closes
  flyingrobots/bunny#122.

* `bunny-geom`: `FixedFrustum`, six `FixedPlane3` values (left, right, bottom,
  top, near, far) each with its front facing into the frustum, the inside the
  closed set in front of or on all six, held as given. `contains_point`
  returns `Option<bool>`; `classify_aabb` returns `Option<FrustumClass>` and
  `classify_sphere` `Result<FrustumClass, FrustumSphereError>` (`Inside`,
  `Intersecting`, `Outside`) by one rule over the six `PlaneSpan` answers: a
  `Behind` plane is `Outside` even when another plane overflows, then overflow
  is `None` (`FrustumSphereError::Overflow` for spheres), then a straddled plane
  is `Intersecting`. `Outside` and `Inside` are exact in the rounded distances;
  `Intersecting` is conservative and includes shapes near an edge or corner
  that meet no frustum point. Spheres compare `D^2 2^64` with `R^2 |N|^2`
  exactly in 256 bits, with no square root; a negative radius is
  `NegativeRadius`. `from_clip_matrix` extracts the planes `r3 + r0`,
  `r3 - r0`, `r3 + r1`, `r3 - r1`, `r2` and `r3 - r2` of a clip matrix for the
  `[0, 1]` depth range, exactly and unnormalised, `None` on overflow; each
  computed distance is within 3/2 raw units of the exact clip inequality. See
  `docs/topics/frustum/` (FRUSTUM-REQ-001 to -007, FRUSTUM-TP-001 to -016).
  Additive. Refs flyingrobots/bunny#146.

* `bunny-geom`: exact geometric predicates under the contract identity
  `bunny-predicates/1` (`PREDICATES_CONTRACT_ID`). `orientation2(a, b, c)`
  (`CounterClockwise`, `Clockwise`, `Collinear`, in the canonical `+Y`-up
  plane) and `orientation3(a, b, c, d)` (`Front`, `Behind`, `Coplanar`, the
  right-hand normal side) return the sign of the exact determinant for every
  representable input, `i64::MIN` and `i64::MAX` included. The exact values
  are `doubled_signed_area2` and `sextupled_signed_volume3`, an
  `ExactDeterminant` held in a private 256-bit integer; `signed_area2_rounded`
  and `signed_volume3_rounded` round them once to Q32.32, ties to even, `None`
  outside `i64`, and round a nonzero value of at most half a raw unit to zero.
  `barycentric2(p, a, b, c)` returns exact numerators over a positive
  denominator (`None` for a zero-area triangle), with an exact
  `TriangleLocation` (`Outside`, then `OnVertex`, `OnEdge`, `Inside`), the
  closed and open containment forms, and `weights_rounded`, each weight rounded
  once and their sum within one raw unit of 1.0. `barycentric3_coplanar` does
  the same for a point exactly in the plane of a 3D triangle and refuses one
  that is not. See `docs/topics/predicates/`. Closes flyingrobots/bunny#145.
* `bunny-linalg`: unit quaternions under `bunny-quaternion/1`
  (`QUATERNION_CONTRACT_ID`). `FixedUnitQuat` stores `(x, y, z, w)`, `w` the
  scalar part, and every value has raw `x^2 + y^2 + z^2 + w^2` within
  `[(2^32 - 1)^2, (2^32 + 1)^2]` (`QUAT_LENGTH_SQUARED_MIN_RAW` and `_MAX_RAW`).
  `try_from_unit` accepts exactly that band (`QuatError::NotUnit` otherwise);
  `try_normalize` rounds each exact `r / |p|` once to nearest, accepts every
  nonzero input including the extremes of the raw range and refuses only
  zero (`QuatError::Zero`). `a * b` is the exact Hamilton product normalised
  in one rounding and applies `b` first. `rotate_vec3` rounds the exact
  `q v q* / |q|^2` once per component (within 1/2 raw of the exact rotation,
  `None` on overflow); `to_mat3` likewise, with lengths within 1, dot products
  within 2 and the determinant within 3 raw units. `from_axis_angle(axis,
  angle)` halves the signed angle toward zero. `conjugate`, `Neg` and
  `canonical` are exact. No rounding of the contract can meet an exact half.
  `docs/topics/quaternion/` (QUAT-REQ-001 to -010, QUAT-TP-001 to -017).
  Closes flyingrobots/bunny#109.

* `bunny-broadphase`: a uniform grid broadphase under `bunny-uniform-grid/1`.
  `uniform_grid_pairs(boxes, cell_size, keys, pairs)` reports every pair of
  overlapping `FixedAabb3` boxes (closed: touching counts) exactly once, as
  `(lower index, higher index)` in ascending lexicographic order, the form and
  order of `sweep_and_prune`, with which it agrees on every tested input. A
  cell is `floor(raw / cell_raw)` on each axis, exact for the whole raw range
  (`GridCellSize::cell_of`); a box occupies the cells of its min to its max
  inclusive. Candidates come from sorting (cell, box) `GridKey`s in caller
  scratch, whose exact size `grid_key_count` computes with overflow detected;
  there is no hashing and no allocation. A short pair buffer holds the first
  pairs in order and `GridPairReport` counts them all. Typed refusals
  (`UniformGridError`) for non-positive cell sizes, inverted boxes, key count
  overflow and short key scratch. `docs/topics/uniform-grid/` (GRID-REQ-001
  to -009, GRID-TP-001 to -015). Closes flyingrobots/bunny#121.

* `bunny-perf`: benchmark cases for the areas flyingrobots/bunny#130 names that
  had none. `num/try_from_f32` and `num/to_f32` (group `convert`);
  `mesh/quantize_vertex`, `mesh/dequantize_vertex` and `mesh/hash` (group
  `mesh`); `codec/ply_ascii_decode`, `codec/ply_binary_decode`,
  `codec/obj_decode` and `codec/compressed_decode`, each one whole decode of a
  seeded 4 096-vertex height field (group `codec`); and
  `broadphase/sweep_and_prune` over 27 648 seeded boxes (group `sweep`). Every
  input is built before timing from a fixed seed, and tests check that it is
  the same bytes on every construction and that each decode reads the whole
  mesh back. The `mesh` and `codec` groups take `bunny-mesh` and `bunny-codec`
  as optional dependencies outside `default`; `cargo xtask perf` builds them,
  and its `BASE_CRATES` now lists both crates. No timing was measured.
* `bunny-broadphase`: `refit_bvh(nodes, prim_indices, primitives)` gives a
  built BVH new boxes for its primitives without changing its topology or
  primitive order: every node's bounds become exactly the raw per-axis union of
  its children's (a leaf: of its listed primitives' new boxes), so nothing is
  rounded, and inverted boxes are taken as both builders take them. Both
  builders store children after their parent (now stated and tested), so refit
  is one pass from the last node to the first, with no scratch, no recursion
  and no allocation. The buffer is validated whole before anything is written,
  so a refusal (`RefitError`: children out of range or not after their parent,
  a leaf range outside `prim_indices`, a leaf count other than interior plus
  one, a box count other than the listed slots, a primitive with no box)
  leaves it unchanged. On seeded corpora and motions that degrade the tree,
  every search gives the same answer on refitted and rebuilt trees, equal to a
  test of every primitive; refit preserves correctness, not quality, which is
  not measured. A compact tree is re-converted after a refit
  (BVH-REQ-020 to -026, BVH-TP-040 to -057). Refs flyingrobots/bunny#120:
  insertion, removal and rebuild on degradation remain.

* `bunny-linalg`, `bunny-geom` and `bunny-query`: a default `std` feature, as
  `bunny-num` has. With default features off each crate is `#![no_std]` and
  needs only `core` (no `alloc`), with every public item and the same bits;
  the default build is unchanged. Each depends on the Bunny crates below it
  with `default-features = false`, and its `std` feature turns theirs on. The
  error types implement `core::error::Error`, which `std::error::Error`
  re-exports. `docs/topics/no-std/` lists every `std` use the three crates had
  (all `core` items under the same name: `fmt`, `ops`, `cmp`, `error`,
  `array::from_fn`), and `code-dojo-no-std` builds, lints and tests each with
  default features off for `thumbv7em-none-eabihf`, `wasm32-unknown-unknown`
  and the host (NOSTD-REQ-010 to -013, NOSTD-TP-010 to -017). Closes
  flyingrobots/bunny#156.

* `bunny-linalg`: matrix-side unprojection under `bunny-unproject/1`.
  `Viewport::try_unproject(coordinate, clip_from_view, view_from_world)` maps a
  continuous viewport coordinate in the closed viewport to a world-space
  `ViewportRay`: origin at NDC depth 0 (the near plane), direction to the
  depth-1 point, not normalized. The viewport map, the projection (divide
  included) and the view are inverted exactly in 512-bit integers, so each
  component is the exact value rounded once to nearest, ties to even, and
  equals the general inverse of `clip_from_world` bit for bit before that
  rounding. Only the two shapes `try_perspective` and `try_orthographic`
  produce (any entries) and affine views are accepted. Typed `UnprojectError`
  refusals: `OutsideViewport`, `UnsupportedProjection`, `SingularProjection`,
  `PointAtInfinity`, `PointBehindCamera`, `UnsupportedView`, `SingularView`,
  `Overflow`, `DegenerateRay`. Its rays agree with `PinholeCamera::ray` and
  `OrthographicCamera::ray` within a measured `2^6` raw. Refs
  flyingrobots/bunny#150.

* `bunny-geom`: geometry-level shape types `FixedLine3`, `FixedTriangle3`,
  `FixedCapsule3` and `FixedObb3`, refusing with a new `#[non_exhaustive]`
  `ShapeError` (`GeomError` is unchanged). The line is a point and a
  `FixedUnitVec3`, normalized by the ray's rule. The triangle keeps vertex
  order; `is_degenerate` is the exact zero test of the raw cross product over
  the full range (65-bit edges, 129-bit products compared as sign and `u128`
  magnitude, no rounding), `new` accepts degenerate triangles and `try_new`
  refuses them. The capsule is a segment and a radius; `try_new` refuses a
  negative radius and accepts zero radii and zero-length segments. The
  oriented box is a centre, a `FixedMat3` of axis columns and half extents;
  `try_new` refuses negative half extents, column lengths more than 11 raw
  units from one and column dot products beyond 12 raw units, exactly, the
  `bunny-rotation/1` column contract, so the rotation and look-rotation
  constructors' matrices are accepted. Each new shape, and `FixedSegment3` and
  `FixedPlane3`, gains a `try_from_float` built on the existing component
  conversions. Additive: no existing item changes. See
  `docs/topics/shape-library/` (SHAPE-REQ-001 to -008, SHAPE-TP-001 to -012).
  Refs flyingrobots/bunny#115.

* `bunny-geom`: classify a segment, a triangle or an AABB against a
  `FixedPlane3`. `classify_segment`, `classify_triangle` and `classify_aabb`
  return `Option<PlaneSpan>` (`Front`, `Behind`, `Straddling`, `Coplanar`),
  each defined by the existing point rule `classify` at the endpoints, vertices
  or eight corners; a shape touching the plane from one side takes that side,
  and `None` means a vertex's signed distance overflows. `classify_aabb`
  evaluates two corners, chosen per axis by the sign of the normal component,
  and equals the eight-corner result bit for bit, `None` included (seeded
  sweeps of 70 000 boxes, ends of the range included). Inverted boxes are the
  box with the same corners; degenerate triangles are classified, not refused.
  Additive: `classify`, `clip_segment` and `clip_polygon` are unchanged. See
  `docs/topics/plane-clipping/` (PC-REQ-014 to -019, PC-TP-025 to -037). Closes
  flyingrobots/bunny#162.

* `bunny-num`: inverse lerp, remap and an exact checked clamp under
  `bunny-lerp/1`. `FixedQ32_32::inverse_lerp(a, b, x)` is
  `round_half_even((x - a) * 2^32 / (b - a))` on raw values: exactly `0` at
  `a` and `1.0` at `b`, extrapolating, `None` for `a == b` or a result outside
  Q32.32. `lerp(a, b, inverse_lerp(a, b, x))` is exactly `x` when
  `|b - a| <= 1.0` and `inverse_lerp(a, b, lerp(a, b, t))` exactly `t` when
  `|b - a| >= 1.0`, each within a stated bound otherwise.
  `FixedQ32_32::remap(x, [in_lo, in_hi], [out_lo, out_hi])` rounds its exact
  step once from a `u128` product (within half a raw unit whatever the
  ranges), is exact at both ends, equals `lerp` and `inverse_lerp` on unit
  ranges, and is `None` for `in_lo == in_hi` or a result outside Q32.32.
  `x.checked_clamp(lo, hi)` is exact and `None` when `lo > hi`. Refs
  flyingrobots/bunny#111.

* `bunny-linalg`: conservative bounds for `bunny-curve/1`. `CurveBounds3 {
  min, max }` is a closed box with `contains`. `CubicBezier3::control_bounds()`
  is the per-axis minimum and maximum of the control points, exact, and
  contains every `at(t)` as rounded, with no widening (a lerp with `t` in
  `[0, 1]` cannot round outside its ends). `CubicBezier3::split_bounds(t)`
  widens each half's control box by a derived 3 raw units and clips it to the
  control box, so it contains the original's evaluations on that half's range;
  `None` outside `[0, 1]`. `CatmullRom3::control_bounds()` is the union of the
  segments' control boxes, not the box of the points. Closes
  flyingrobots/bunny#152.

* `bunny-geom`: box helpers on `FixedAabb3` under `bunny-bounds/1`
  (`BOUNDS_CONTRACT_ID`). `from_points(&[FixedVec3])` and `from_triangle` are
  each axis's exact minimum and maximum (no points is `BoundsError::NoPoints`);
  `merge` is the smallest box containing both; `expand(margin)` and
  `expand_axes` move each face by the margin, exact in `i128`, refusing
  `InvertedBox`, then `ShrinkInvertsBox`, then `OutOfRange`, never saturating;
  `from_sphere` is `centre -/+ r` (`NegativeRadius`, `OutOfRange`);
  `bounding_sphere` rounds each midpoint once, ties to even, and takes the
  ceiling of the exact root to the farthest corner, so it contains all eight
  corners (`OutOfRange` above `i64::MAX`). Every helper refuses an inverted box,
  as `FixedAabb3::try_new` does. `bunny-mesh`: `mesh_bounds` bounds the vertices
  a mesh's triangles use (`MeshBoundsError::EmptyMesh`, `IndexOutOfRange {
  triangle }`). Dedicated tests pin the existing `union_aabb`,
  `TraceSphere::bounds` and `TraceTriangle::bounds` as they behave today. Closes
  flyingrobots/bunny#151.

* `bunny-geom` and `bunny-linalg`: ray, box and normal transforms under a
  `FixedAffine3`, the remainder of flyingrobots/bunny#108.
  `FixedRay3::checked_transform` maps the origin as a point and the unit
  direction as a vector into a `TransformedRay3`, not renormalised, so the
  image of the point at `t` is the transformed ray at the same `t` (within
  `3/2 (1 + |t|)` raw); `try_into_ray` renormalises. `FixedAabb3::checked_transform`
  is the per-axis hull of the eight corners mapped by `checked_transform_point`,
  each face within 3/2 raw of the exact hull. Both return the typed
  `TransformError` (`InvertedBox`, `OutOfRange`, `DegenerateDirection`).
  `FixedAffine3::checked_transform_normal` maps a normal by the inverse
  transpose of the linear part, within 3/2 raw of the exact product of the
  rounded inverse, `None` when the inverse does not exist or the product
  overflows. The transform chapter documents what a non-uniform scale does to
  normals and bounds.

* Code Dojo: a rustdoc step in the full gate (`code-dojo-rustdoc` on its own)
  runs `cargo doc --locked --workspace --no-deps --all-features` with
  `RUSTDOCFLAGS="-D warnings"`, so a broken intra-doc link fails CI
  (flyingrobots/bunny#467).

* `bunny-linalg`: uniform Catmull-Rom splines under `bunny-curve/1`, part 2.
  `CatmullRom3::new(points, closed)` borrows a `&[FixedVec3]` (no allocation)
  and returns `CatmullRomError::TooFewPoints` for fewer than 2 points (3
  closed), `AllPointsEqual`, or `ControlPointOutOfRange { segment }`. Open
  splines duplicate their end points as phantom neighbours; closed ones wrap.
  `segment(i)` and `to_beziers()` give each segment as a `CubicBezier3` with
  inner control points `(6 P1 + P2 - P0) / 6` and `(6 P2 + P1 - P3) / 6`, each
  rounded once to nearest, ties to even. `at(u)` and `derivative_at(u)` split
  `u` in `[0, segment_count]` into segment and fraction (the end owned by the
  last segment) and evaluate through `CubicBezier3`: within 15/8 and 9/2 raw
  units of the exact spline, exactly every point at whole `u`, tangents
  bit-equal at joints where defined, `None` outside the range. Closes
  flyingrobots/bunny#309.

* `bunny-optics`: an orthographic camera under the identity
  `bunny-orthographic-camera/1` (`ORTHOGRAPHIC_CAMERA_ID`).
  `OrthographicCamera::new(&OrthographicSpec)` takes the pinhole camera's
  inputs with the tangent replaced by `half_height`, half the view
  rectangle's height in `(0, 256]` (`ORTHOGRAPHIC_HALF_HEIGHT_LIMIT_RAW`), and
  derives the pinhole camera's basis bit for bit. `ray(sample)` looks along
  the unit `forward` from `position + o`, with
  `o_i = round((a h R_i + b h U_i) / (height 2^64))` to nearest, ties to even,
  from the exact numerator: within half a raw unit. Each invalid input is its
  own `OrthographicError`, including a view whose rounded corner leaves the
  trace domain. A projection round-trip check carries points along pinhole
  and orthographic rays through `FixedMat4::try_look_at`, `try_perspective`
  or `try_orthographic` and `Viewport` back to their samples, within a bound
  derived for each case and below `2^-10` pixel; the conventions agree. The
  optics chapter now proves the camera basis orthogonal within
  `2.6 * 2^32` raw-squared units and the pinhole camera's forward corner check
  unreachable, and shows the thin-lens forward check deciding an extreme
  aperture. No existing output changes. The thin lens was already done
  (flyingrobots/bunny#364). Closes flyingrobots/bunny#257.

* `cargo xtask perf --evidence <file>` writes every round of both sides (case,
  side, round, p50, p95, p99) and the build identity (base reference, full base
  and candidate SHAs, target triple, flags, and whether the working tree was
  dirty by `git status --porcelain`) to a new `bunny-perf-evidence/1` JSON
  Lines file, from which the report table can be recomputed exactly. It refuses
  an existing path and non-finite numbers. The performance chapter documents
  every field and says evidence lives under `docs/topics/performance/evidence/`,
  linked from each new ledger entry; existing entries are unchanged. Without
  the option the command prints, appends and exits as before. Each line kind
  is defined by a JSON Schema (draft 2020-12) in
  `schemas/bunny/perf-evidence/v1/build.schema.json` and `round.schema.json`;
  the tests validate every line the writer produces against them.
  Closes flyingrobots/bunny#238.

* `bunny-optics`: a directional light from two angles or from any nonzero
  vector, under the identity `bunny-light-direction/1`
  (`LIGHT_DIRECTION_ID`). `DirectionalLight::from_angles(azimuth, elevation,
  irradiance)` points toward `(cos e cos a, sin e, cos e sin a)`, from
  `FixedAngle::sin_cos` with each product rounded once to nearest, ties to
  even: azimuth 0 and elevation 0 along `+x`, a positive azimuth toward `+z`
  (the right-hand rule about `-y`), a positive elevation toward `+y`; every
  angle is accepted and a light below the horizon is valid.
  `DirectionalLight::from_direction(v, irradiance)` divides each `v_i 2^32` by
  the exact largest magnitude, rounded once to nearest, ties to even, so the
  largest component is exactly `+-1.0` and the result is a light
  `DirectionalLight::new` accepts. From angles each component is within
  `5 sqrt(3) + 1/2 + 10^-8` (below 9.161) raw units of the exact scaled
  direction and the angle's sine below `4.55 x 2^-32`; at the poles the
  direction is exactly `(0, +-1, 0)` for every azimuth. The zero vector is
  refused with the new `LightDirectionError::ZeroDirection`, an out-of-range
  irradiance with `LightDirectionError::Light`. `DirectionalLight::new` and
  `bunny-diffuse-shading/1` are unchanged. Closes flyingrobots/bunny#313.

* `bunny-linalg`: translate, rotate and scale composition under the contract
  identity `bunny-transform/1` (`TRANSFORM_CONTRACT_ID`).
  `FixedAffine3::from_trs(translation, rotation, scale)` is `T * R * S`: a point
  is scaled, then rotated, then translated, and each linear entry `R_ij s_j` is
  rounded once to nearest, ties to even, within 1/2 raw unit.
  `rotate_about_point(pivot, rotation)` and `scale_about_point(pivot, scale)`
  are `T(p) * R * T(-p)` and `T(p) * S * T(-p)`: the translation `p - R p` is
  within 3/2 raw units (1/2 for a scale) and the pivot maps onto itself
  exactly. Each returns `None` on overflow and has no other refusal; zero and
  negative scales are accepted. The chapter also bounds both groupings of a
  product of three transforms by the existing `checked_mul_affine`. Normals
  under a non-uniform scale are out of scope. Closes flyingrobots/bunny#312.

* `bunny-num`: back, circ and bounce eases under `bunny-ease/1`, part 2, in
  `bunny_num::ease`. `back_in`, `back_out` and `back_in_out(overshoot, t)` are
  GSAP's back for any Q32.32 overshoot (`BACK_DEFAULT_OVERSHOOT` is 1.70158,
  raw 7 308 230 452), and `bounce_in`, `bounce_out` and `bounce_in_out` are
  GSAP's four-piece bounce with breakpoints `1/2.75`, `2/2.75` and `2.5/2.75`:
  each exact rational is rounded once to nearest, ties to even, within half a
  raw unit. Circ takes the floor of an exact 128-bit square root, with nothing
  rounded before it: `circ_in` is `2^32 - isqrt(2^64 - t_raw^2)`, `circ_out`
  is its reflection `isqrt(2^64 - (2^32 - t_raw)^2)`, and `circ_in_out` is
  `2^31 - isqrt(2^62 - t_raw^2)` below `1/2` and the reflection of that from
  `1/2`, so `circ_in_out(1/2)` is exactly `1/2`. Each is within one raw unit
  on a stated side; for `circ_in` at raw `t` 4 294 920 955 that is 0.58 raw
  units, where rounding `1 - t^2` first would give 54.58. The ends are
  exact, the out and in-out reflections hold bit for bit and circ is
  non-decreasing; back and bounce are not monotone. `t` outside `[0, 1]` is
  `None`. Closes flyingrobots/bunny#305.

* `bunny-num`: power eases and steps under the contract identity
  `bunny-ease/1` (`EASE_CONTRACT_ID`), in `bunny_num::ease`. `power_in(n, t)`
  is `t^n`, `power_out(n, t)` is `1 - (1 - t)^n` and `power_in_out(n, t)` is
  `2^(n-1) t^n` below `1/2` and `1 - 2^(n-1) (1 - t)^n` from it, for `n` in
  `2..=5`: each exact rational is held in a 256-bit intermediate and rounded
  once to nearest, ties to even, within half a raw unit. The ends are exact,
  each ease is non-decreasing, `power_out(n, t) == 1 - power_in(n, 1 - t)` and
  `power_in_out(n, 1 - t) == 1 - power_in_out(n, t)` bit for bit, and
  `power_in_out(n, 1/2) = 1/2`. `steps(n, t)` is `floor(n t) / n` rounded once.
  `t` outside `[0, 1]`, `n` outside `2..=5` (or `0` for `steps`) are `None`.
  Closes flyingrobots/bunny#304.

* `bunny-linalg`: cubic Bezier curves under the contract identity
  `bunny-curve/1` (`CURVE_CONTRACT_ID`), part 1. `CubicBezier3 { p0, p1, p2,
  p3 }` has `at(t)`, the de Casteljau recurrence over `FixedVec3::lerp`
  (`bunny-lerp/1`) in a stated order, six lerps per component, within 3/2 raw
  units of the exact cubic and exactly `p0` and `p3` at the ends;
  `derivative_at(t)`, 3 times the de Casteljau quadratic of the checked
  differences, within 3 raw units, exactly `3 (p1 - p0)` and `3 (p3 - p2)` at
  the ends and `None` when a difference or the product by 3 overflows; and
  `split(t)`, the de Casteljau halves sharing `at(t)` bit for bit. Every
  function returns `None` for `t` outside `[0, 1]`. Closes
  flyingrobots/bunny#308.

* `bunny-num`: sine eases under `bunny-ease/1`, part 3. `ease::sine_in(t)` is
  `1 - cos(t pi/2)`, `sine_out(t)` is `sin(t pi/2)` (as `1 - sine_in(1 - t)`,
  the same bits) and `sine_in_out(t)` is `(1 - cos(t pi)) / 2`, the halving
  rounded once to nearest, ties to even, below `1/2` and reflected from it.
  Each reads `FixedAngle::sin_cos` at an exact angle (`t_raw 2^30` or
  `t_raw 2^31` units) and is within one raw unit, the bound `sin_cos`'s own
  one raw unit gives; over every `t = k / 2^20` the largest errors measured
  are 0.500 047 raw (in and out) and 0.750 004 raw (in-out). The ends are
  exact, `sine_in_out(1/2) = 1/2`, and both reflections hold bit for bit.
  `t` outside `[0, 1]` is `None`. Closes flyingrobots/bunny#306.

* `bunny-linalg`: rotations from a `FixedAngle` under the contract identity
  `bunny-rotation/1` (`ROTATION_CONTRACT_ID`). `FixedMat3::rotation_x`,
  `rotation_y` and `rotation_z` copy `FixedAngle::sin_cos` into the axis
  matrices: exactly `0`, `1` and `-1` at multiples of a quarter turn, zero dot
  products, lengths within 3/2 raw units and the determinant within 3 of one.
  `rotation_axis_angle(axis: FixedUnitVec3, angle)` evaluates Rodrigues'
  formula on the axis as given, each entry exact in `i128` over `2^64` and
  rounded once to nearest, ties to even: within `3/2 + 2^-30` raw units of the
  formula and `19/2 + 2^-28` of the exact rotation, with lengths within 11,
  dot products within 12 and the determinant within 15 raw units, dominated by
  the axis length `FixedUnitVec3` allows. Positive angles follow the right-hand
  rule with column vectors, as `try_look_rotation` does; angle zero is the
  identity, the negated angle the transpose, and `rotation_axis_angle(UNIT_Y,
  a)` is `rotation_y(a)`, exactly. Closes flyingrobots/bunny#311.

* `bunny-optics`: the ray footprint at a triangle hit under the contract
  identity `bunny-ray-footprint/1` (`RAY_FOOTPRINT_ID`).
  `PinholeCamera::footprint(sample, surface)` and
  `ThinLensCamera::footprint(sample, lens_sample, surface)` return
  `(du/dx, dv/dx)` and `(du/dy, dv/dy)` as `TextureDerivatives`: the change
  of the texture coordinates of a `TexturedTriangle` from where the sample's
  ray meets the triangle's plane to where the camera's rays through the same
  sub-pixel offset one column right and one row down meet it (past the image
  edge by the same image-plane formula; the thin lens holds its lens point
  fixed). Each component is the exact difference, computed in 320-bit
  integers, rounded once to nearest with ties to even. A neighbouring ray
  parallel to the plane, meeting it behind the origin or giving a derivative
  outside Q32.32 returns `RayFootprint::Unbounded` with its `FootprintAxis`
  and `UnboundedReason`; a degenerate triangle, a sample or lens sample
  outside its range, and a hit ray parallel to the plane or with the plane
  not ahead return a `RayFootprintError`. Closes flyingrobots/bunny#383.

* `bunny-num`: `FixedAngle::atan`, `asin`, `acos` and signed conversions out.
  `atan(x)` is exactly `atan2(x, 1.0)`, within `1/2 + 2^-9` angle units, strictly
  inside a quarter turn either side of zero. `asin(x)` and `acos(x)` take
  `|x| <= 1.0` and return `None` otherwise; they run the `atan2` kernel on the
  legs `|x|` and the floor square root of `1 - x^2`, both with 32 bits more than
  Q32.32, and are within `2/3` of an angle unit (measured worst `0.648`). They are
  exact at `0` and `±1.0`, and `asin(x) + acos(x)` is exactly a quarter turn.
  `to_turns_signed`, `to_degrees_signed` and `to_radians_signed` read the angle in
  `[-1/2, 1/2)` turn and round once like the unsigned forms, which they equal below
  a half turn. Golden vectors, independent oracles and mutation checks; tangent
  is not included. Refs flyingrobots/bunny#244.

* `bunny-num`: conversions out of `FixedAngle` and `FixedAngle::atan2`.
  `to_turns` (`[0, 1]`) and `to_degrees` (`[0, 360]`) are the exact value
  rounded once to Q32.32, ties to even; `to_radians` multiplies by
  `round(2 pi 2^61)` and is within `1/2 + 2^-30` raw units of the exact radians.
  `to_turns(from_turns(t))` is exactly the fractional part of `t`.
  `atan2(y, x)` is the angle of `(x, y)` counter-clockwise from `+x`, within
  `1/2 + 2^-9` angle units by 72 integer CORDIC steps over a compile-time
  table, `None` only at the origin, exactly `HALF_TURN` on the negative x axis,
  exact on the axes and diagonals, and bit-exact under conjugation, mirroring,
  swapping and doubling. Each has golden vectors and an independent 124-bit
  oracle. Refs flyingrobots/bunny#244.

* `bunny-num`: a default `std` feature. With default features off the crate is
  `#![no_std]` and needs only `core`, with every public item and the same
  bits; the default build is unchanged. `FloatConversionError` implements
  `core::error::Error`, which `std::error::Error` re-exports. Code Dojo's full
  gate and the new `code-dojo-no-std` command build `bunny-num
  --no-default-features` for `thumbv7em-none-eabihf`, `wasm32-unknown-unknown`
  and the host, and lint and test it. Closes flyingrobots/bunny#198.

* `bunny-num` and `bunny-linalg`: exact interpolation and ratios under the
  contract identity `bunny-lerp/1` (`LERP_CONTRACT_ID`).
  `FixedQ32_32::lerp(a, b, t)` is `a + round_half_even((b - a) * t / 2^32)`
  on raw values from an exact `i128` step: exactly `a` at `t = 0` and `b` at
  `t = 1.0`, monotone in `t` (strictly when `|b - a| >= 1.0`), extrapolating
  outside `[0, 1]`, and `None` only when the result is outside Q32.32.
  `FixedQ32_32::from_ratio(n, d)` rounds `n * 2^32 / d` to nearest for `u32`
  operands, `None` for `d = 0` or a result of `2^31` or more.
  `FixedVec3::lerp` and `lerp_channels` (three `FixedQ32_32` channels, no
  colour space assumed) apply the scalar lerp per component. Closes
  flyingrobots/bunny#303.

* `bunny-linalg`: `FixedMat3::try_look_rotation(forward, up)`
  (`bunny-look-rotation/1`), the rotation whose columns are right, true up and
  back, so an object's local `-Z` maps onto `forward` in the right-handed frame
  of the coordinate law. It shares the look-at basis with `try_look_at`: exact
  `i128` cross products, each component normalized to within `1/2 + 2^-26` raw
  units (half away from zero), columns orthonormal within 2 raw units and rows
  within 3 (length) and 4 (dot). A zero `forward` returns `CoincidentEyeTarget`;
  a zero `up`, or one exactly parallel to `forward` or to its rounded
  direction, returns `ParallelUp`. `try_look_at` is unchanged. Closes
  flyingrobots/bunny#310.
* `bunny-query`: `ShapeFrame`, the rigid frame an analytic shape is placed
  with, under the contract identity `bunny-shape-frame/1`
  (`SHAPE_FRAME_ID`). `ShapeFrame::new` takes three right-handed unit axes
  (exact pairwise dot products at most `2^-24`) and an origin in the trace
  domain; `to_object` maps a `TraceRay` into object space and `to_world` a
  normal back, each component one exact `i128` dot product rounded once to
  Q32.32, ties to even. A direction lengthened past the kernels' limit by the
  rotation is divided by `2^k` (`k` 0 or 1) inside that one rounding, not
  refused; the returned `ObjectRay` carries `k`, and `world_distance`
  (`floor(t / 2^k)`) and `object_distance` map hit distances and limits
  between the rays. Results outside the trace domain or Q32.32 are typed
  `ShapeFrameError` refusals. Closes flyingrobots/bunny#357.

### Changed

* Planning: Bunny now plans its work with Taskalisk, and GitHub Issues are the
  only plan. `ROADMAP.md`, `docs/BEARING.md` and `docs/goalposts/` are removed.
  Their live content now lives in GitHub issues: ROADMAP #529, milestones
  #530 to #534, a `Workstream: Lumen kernels` container #535, and the
  goalpost issues converted to workstreams or closed. `AGENTS.md` is new and holds the rules for
  agents and contributors, including draft pull requests as the claim on a
  task. `docs/PROCESS.md` and `CONTRIBUTING.md` describe the Taskalisk
  workflow, and `.github/ISSUE_TEMPLATE/` holds the issue templates. The
  compressed mesh byte profile that lived in the v0.4.0 GP3 goalpost note is
  now `docs/topics/compressed-mesh/profile-v1.md`, and the code and tests that
  cite it point there.
* The lockfile takes `serde_json` 1.0.157 (was 1.0.150) to clear
  RUSTSEC-2026-0649, RUSTSEC-2026-0650 and RUSTSEC-2026-0659, which failed
  `cargo deny check` in Code Dojo. No other package version moves; with
  `preserve_order` on, `serde_json` now also links `foldhash` 0.2.0, which the
  lockfile already held. No published crate's dependency requirements changed.
  Closes flyingrobots/bunny#524.

* `bunny-optics` docs (flyingrobots/bunny#299): the optics chapter now says the
  facing guarantee `d . N < 0` is about the exact plane normal, not the frame's
  rounded unit normal (a grazing witness has `d . n = +65 823 548` raw squared);
  that `SurfaceHit::new` refuses a hit off the arrival side, not every hit the
  kernel did not report; which functions of other crates the shading identity
  inherits without a version; that the pinhole camera has no identity string;
  and the rule for sample indices past 1 023. Three pinning tests
  (`OPTICS-TP-270` to `-272`). No behaviour change.

* Ray-tracing documentation: the contract now states that `TraceRay::box_entry`
  accepts a box whose minimum is above its maximum (an x range of 6 to 5 raw
  returns `Some(6)`); `compact_bvh`'s `NotATree` is documented as a count of
  interior nodes and not a check that the nodes are a tree; the Numeric
  Constitution's overflow audit lists the trace kernels' floor rounding and
  saturation. Two tests pin the first two (`TRACE-TP-317`, `TRACE-TP-318`).
  flyingrobots/bunny#295.

* Tests: the four zero-allocation tests (`bunny-broadphase` `bvh_allocation_tests`
  and `bvh_sah_allocation_tests`, `bunny-codec` `ply_allocation_tests` and
  `ply_ascii_allocation_tests`) count allocations of the measuring thread only,
  with `allocation-counter` in place of the process-wide `dhat` count, so the
  test harness or another thread can no longer fail them by chance. Each keeps
  its exact zero assertions. `thread_scoped_allocation_tests` proves a foreign
  thread's allocations are ignored and the thread's own are counted. The
  `dhat` dev-dependency is removed and `Cargo.lock` loses it and its
  dependencies. Closes flyingrobots/bunny#439.

* `bunny-perf`: the `--stats` profile takes its node, box and leaf counts from
  `compact_closest_hit_counted` and `compact_any_hit_counted` instead of
  replicating them in the harness; the replica stays for the per-stage triangle
  counters, the child counts and the recorded calls the kernel replays need.
  The printed tables are unchanged, and `--stats` now needs the `trace_counted`
  group. No kernel changed.

### Fixed

* `bunny-query`: `closest_points_segments` returns the closest points of a
  zero-length segment and of exactly parallel segments
  (flyingrobots/bunny#506). **Behaviour change**, for exactly two kinds of
  input; every other input gives the same bits as before, checked against a
  frozen copy of the previous routine on 100 000 seeded pairs of
  non-degenerate, non-parallel segments:
  1. **A zero-length second segment** (`p2 == q2` raw). The answer is now the
     mirror of the call with the point first. Before, it was `p1` whatever
     the point. In the seeded sweep that was outside the bound on 2 045 of
     4 000 cases, up to about 24 units away; the other 1 955 keep their bits.
     Example: for `(0,0,0)-(2,0,0)` and the point `(1,1,0)`, the first point
     was `(0,0,0)` and is now `(1,0,0)` (raw `[4294967296, 0, 0]`).
  2. **Exactly parallel or collinear segments whose rounded `a e - b^2` is not
     zero.** They now take the parallel rule that pairs with a zero rounded
     denominator always took. Before, some answers were not a closest pair, up
     to about 0.8 units from every closest pair. In the sweep, 54 of 216 changed
     parallel answers and 60 of 576 changed collinear answers were wrong; the
     rest move to another closest pair, by rounding or along the overlap.
     Example: `(-237815078086, 116379279042, -166771290285)-(-237815078086,
     93027424914, -166771290285)` against `(-270306501171, 122193399589,
     -218072046061)-(-270306501171, 91057594085, -218072046061)` (raw) gave
     the two ends `q1` and `q2`, whose y differ by 1 969 830 829 raw, and now
     gives `p1` and `(-270306501171, 116379279045, -218072046061)`.

  A zero-length first segment, two points, and parallel pairs with a zero
  rounded denominator are unchanged. The rustdoc states the roundings and,
  below `2^45` raw, the raw-unit bound for a point against a segment and for
  parallel segments. The signature is unchanged. New chapter
  `docs/topics/closest-point/` (CLOSEST-REQ-010 to -014, CLOSEST-TP-020 to
  -028).

* Docs: the optics chapter no longer repeats the `### Orthonormal Frame`
  heading (flyingrobots/bunny#346), and the release-packaging chapter says
  that packaging does not build documentation and names the gate step that
  does, `code-dojo-rustdoc` (flyingrobots/bunny#155).

* Broken intra-doc links in `bunny-query` (`ray/prepared.rs`) and
  `bunny-broadphase` (`compact.rs`, `compact_hit.rs`) now resolve, so `cargo doc`
  with warnings denied is clean (flyingrobots/bunny#467).
* `bunny-query`: the sphere kernel's normal is corrected under the same
  identity, `bunny-ray-sphere/1`, now public as `RAY_SPHERE_ID`.
  **Breaking for the type:** `SphereHit::normal` returns a `FixedUnitVec3`, not
  a `FixedVec3`; a caller that wants the vector calls `.into_inner()`. No crate,
  bench or example in the workspace calls it. The value is the outward unit
  normal at the exact (unrounded) root, normalized by Bunny's unit-vector rule
  (the prescale to `[2^61, 2^62)` and `FixedUnitVec3::new` that triangle
  surfaces use). Each component is within `1/2 + 2^-24` raw units of the exact
  unit normal, for every admitted radius, and it is never zero. The rule it
  replaces (the offset at the floored distance over the radius, floored) was
  documented as "within a few raw units of 1.0", which held only for a radius
  near 1.0 or larger: at a radius of 0.01 its length was `2^32 + 56` raw units
  and at a radius of 1 raw unit it could be the zero vector. The normal's test
  oracle no longer repeats the kernel's formula: it checks the bound against
  the exact rational offset, a positive dot product with it and unit length,
  and named tests now put a root exactly on `t_min`, on `t_max` and one raw unit
  past each. The identity is kept because the contract merged on 2026-11-16
  (flyingrobots/bunny#375), is in no release and has no caller. Distances and
  facing are unchanged. Closes flyingrobots/bunny#422.

* `xtask`: the `repo_respect` tests no longer read `GITHUB_BASE_REF` or
  `CODE_DOJO_BASE_REF` through the code under test. The base ref is resolved
  once at the entry points and passed down, so the tests pass on a stacked pull
  request whose base branch is absent from their temporary repository.

* `bunny-perf` builds with each feature group alone. Helpers shared by several
  groups (`Seeds`, `PERF_SEED`, the `black_box` and `case` imports, `BATCH`) are
  now gated on the groups that use them, so the `cargo xtask perf` per-group
  fallback no longer reports a buildable group as new. The full gate runs the
  new `code-dojo-perf-groups` check, which builds the harness once per group
  alone and once with all groups. Closes flyingrobots/bunny#272.

* `bunny-optics`: the rounding of the incidence cosine in
  `bunny-specular-reflection/1` is now tested. The rule is the documented one:
  the exact `-(u . n)`, in units of `2^-64`, rounded once to nearest raw unit
  with ties to even. Before this, a kernel that floored the cosine passed
  every case. Five constructed hits on planes with non-axis normals now pin it
  at cosines below 0.38: one `2^-64` unit under a tie, on three ties and one
  unit over a tie. An oracle that shares no code with the crate derives each
  expected value. The kernel already followed the rule, so no output changes
  and the contract id stays `bunny-specular-reflection/1`. Closes
  flyingrobots/bunny#423.

* `cargo xtask perf`: the regression gate no longer trips on one lucky round. A
  case fails only when its floor p50 (the lowest across rounds, or the
  second-lowest from five rounds) and its median p50 both slow past the
  threshold, so one fast base round no longer fails an unrelated change (pull
  request 252: best +20.2 % against medians 0.1 % apart) and one fast head
  round no longer hides a real regression. The performance chapter describes
  the rule. Closes flyingrobots/bunny#254.

* Code Dojo's dependency check holds every crate a deterministic crate
  depends on (normal and build edges, workspace and all features) to the
  scanned set: another deterministic crate at its own directory, or a
  crates.io crate on a reviewed allow list (`sha2` and its nine dependencies,
  today's whole registry graph). Any other path crate, such as a new workspace
  crate or `bunny-perf`, is `unscanned-dependency`, and any other crate, from
  crates.io, git or another registry, `unlisted-dependency`; before, only 14
  banned names were checked. Neither can be waived in a manifest. A
  deterministic crate may no longer have a build script (`build-script`),
  inside its directory or not (`build = "../../scripts/x.rs"` was accepted
  and its file never scanned), nor a target path outside its directory
  (`target-outside-crate`), and every workspace member must be a
  deterministic, generator or tooling crate (`unclassified-crate`). Main
  passes unchanged. Closes flyingrobots/bunny#349.

* Code Dojo's `blanket-nursery` check parses the manifests as TOML
  (`toml_edit`, already in the lockfile through `bunny-wesley`'s `toml`; the
  lockfile gains only the edge from `xtask`), so `nursery.level = "deny"`, a
  header with spaces around the dots, inline `clippy` and `lints` tables and
  quoted keys are found; before, only one `nursery = ..` key per line was. It
  reads every Rust file of a core crate and bans the group at every scope, on
  a module, item or statement as well as the crate (`#[deny(clippy::nursery)]`
  on a function was accepted before), and the `rustflags` of a Cargo
  configuration in the repository. Nothing on main sets the group. Closes
  flyingrobots/bunny#350.

* Code Dojo's `float-boundary` bans the float types in core under every
  spelling: `core::ffi::c_double` and `c_float` (also from `std::os::raw`,
  `std::ffi` or `libc`), `f16` and `f128`, and every name a core crate binds
  to a float with `type` or a renamed `use`, resolved across the core crates,
  so a waiver on `pub type Scalar = f32;` no longer hides every use of
  `Scalar`. On main this found 18 findings on uses of `Scalar` in the f32 DTO types
  (`Vec2`, `Vec3`, `Sphere3`, `bunny_num::is_finite`) and their validation,
  including a float comparison; they now carry waivers and no code changed.
  Test code is decided by the module tree: a file is test code only when
  every declaration reaching it is under `cfg(test)`, or when nothing reaches
  it and it is under the crate's `tests/` directory. Before, any path with a
  `tests` component was test code, so `src/tests/float.rs` compiled into the
  library by `pub mod tests;` was not checked for floats, panics or
  indexing. Closes flyingrobots/bunny#348.

* Code Dojo closes five ways a review found to bring host access or unscanned
  code into a deterministic crate. In a `macro_rules!` transcriber a
  metavariable may no longer stand next to `::`, as a macro or method name,
  or inside an attribute other than a `doc` value (`macro-metavariable`), so
  `std::time::$t::now()`, `$m!($p)` and `#[path = $p]` fail the gate;
  `$crate` and matchers are accepted. `include!`, `include_str!`,
  `include_bytes!`, `env!` and `option_env!` are recognised under every path
  rooted at `std`, `core` or `alloc`, the preludes included
  (`std::prelude::v1::include`), and a `use` of a banned one is reported.
  `std::backtrace`, `std::panic::Location`, `file!` and the backtrace-style
  functions are `std-env`, `std::arch`, `core::arch` and the CPU
  feature-detection macros a new `host-cpu` rule, `std::random` is `random`,
  the rest of `std::os` but `std::os::raw` a new `host-platform` rule, and
  `io::Error::last_os_error` is `std-process`. Every module and macro at the
  roots of `std`, `core` and `alloc` in the 1.96.0 documentation is
  classified, checked by a test against the documentation, and a path through
  an unclassified one is a new `unclassified-std` finding. 47 seeded forms,
  2 caught before (under other rules); nothing on main is affected. The
  earlier entry's "`include!` is banned in every spelling" was not true of
  the prelude spellings until now. Closes flyingrobots/bunny#347.

### Added

* `bunny-optics`: the point light, `bunny-point-light/1` (`POINT_LIGHT_ID`).
  `PointLight::new(position, intensity)` takes a position in the trace domain
  and a radiant intensity per channel; `PointLight::irradiance` gives
  `intensity * cos / d^2` with the cosine normalized once and the division by
  the exact squared distance and the product each rounded once to nearest,
  ties to even. `SurfaceHit::point_light_sample` returns a `LightSample` whose
  shadow ray runs toward the light with its largest component exactly 1.0 and
  whose new `shadow_t_max` is one raw unit short of the light, so an occluder
  counts exactly when it is nearer than the light; a directional light's
  sample reports `SHADOW_T_MAX`, so a renderer queries both alike. A point at
  most 1/128 unit (`MIN_LIGHT_DISTANCE_RAW`, raw `2^25`) from the light is
  refused with `PointLightError::TooNear`, not divided by zero. No existing
  output changes. Closes flyingrobots/bunny#365.

* `ThinLensCamera` (`bunny-thin-lens/1`, `THIN_LENS_ID`) in `bunny-optics`:
  a `ThinLensSpec` (a pinhole `CameraSpec`, an aperture radius and a focus
  distance) gives rays from a point of the lens disc through each sample's
  focus-plane point. `ray(sample, lens_sample)` takes the lens point from one
  sampler pair the caller chooses, mapped by `lens_disc_point` (radius
  `sqrt(u (1 - 2^-28))`, angle `v` turns; strictly inside the unit disc). The
  direction is the pinhole direction minus the lens offset over
  `focus * 2^k`, rounded once, so each ray passes its focus-plane point within
  `focus * 2^k * (3/2 + 2^-17)` raw units on each axis; with aperture 0 every
  ray equals `PinholeCamera::ray` bit for bit by the same arithmetic.
  A non-positive focus distance, a negative aperture, a lens reaching outside
  the trace domain and an unrepresentable lens are refused with
  `ThinLensError`. `PinholeCamera` output is unchanged. Closes
  flyingrobots/bunny#364.

* `bunny-query`: `TraceCylinder` and `TraceRay::hit_cylinder`, the
  trace-domain ray-cylinder kernel under the contract `bunny-ray-cylinder/1`
  (`RAY_CYLINDER_ID`).
  The cylinder is in object space, about the `+Y` axis, with a radius and two
  cap heights. A hit has the form of `SphereHit` (a distance in multiples of
  the ray direction, rounded down, `front_face`, and the outward normal as a
  `FixedUnitVec3`, taken at the exact hit and unit for every radius): the
  nearest of the side and the two cap discs, or from an origin inside the
  exit. Every comparison between a cap crossing and a side root is exact in
  256-bit integers. Where the side meets a cap at the same exact distance the
  cap is reported, with its normal. `TraceCylinder::new` refuses a radius that
  is not positive, a radius or cap outside the trace domain, or a bottom cap
  not below the top cap, with `TraceCylinderError`. Closes
  flyingrobots/bunny#360.

* `bunny-optics`: texture coordinates at a hit and bilinear texel weights,
  `bunny-texture-bilinear/1` (`TEXTURE_BILINEAR_ID`). `interpolate_uv`
  interpolates a triangle's vertex coordinates at a hit's
  `BarycentricNumerators`, each component rounded once to nearest with ties
  to even (exact for every accepted weight). `bilinear(uv, [width, height],
  [wrap_u, wrap_v])` returns a `BilinearTaps`: four texels `[column, row]` and Q32.32
  weights that sum to exactly 1.0, with texel `i`'s centre at
  `(i + 1/2) / size`, `TextureWrap::Repeat` or `Clamp` per axis, two corner
  weights rounded once and the other two their exact complements; at a texel
  centre that is exactly a raw value that texel is the first tap with weight
  1.0 (elsewhere neither the first tap nor the largest weight is
  sure to be the nearest texel). Closes flyingrobots/bunny#367.

* `bunny-query`: `TraceBox`, `TraceBoxError`, `BoxHit` and `TraceRay::hit_box`,
  the trace-domain ray-box kernel for an axis-aligned box under the contract
  `bunny-ray-box/1` (public constant `RAY_BOX_ID`). A hit has the form of `SphereHit`: a distance in multiples
  of the ray direction, rounded down, `front_face` (true at the entry, false at
  the exit from an inside origin) and the outward face normal, a unit vector
  along one axis. Crossings are exact fractions; contact is inclusive; an edge or
  corner hit reports the lowest axis (x, y, z); a ray parallel to a slab is
  decided by its origin lying in the closed slab. `TraceBox::new` refuses a
  corner outside the trace domain or a minimum above a maximum with
  `TraceBoxError`. `ray_intersects_aabb` and `box_entry` are unchanged. Closes
  flyingrobots/bunny#359.

* `bunny-query`: `TraceDisc` and `TraceRay::hit_disc`, the trace-domain ray-disc
  kernel under the contract `bunny-ray-disc/1`. The disc lies in the plane
  `z = height`, centred on the `z` axis; a tilted disc is traced through the
  shape frame. The ray meets the plane at the floor of the true distance in
  raw units, then the exact hit point is tested against the radius by exact
  integer comparison (the rim is inside). A ray parallel to the plane misses,
  including one lying in it. The disc is two-sided: `DiscHit::front_face` is
  true on the `+z` side, and `DiscHit::normal` is the exact unit axis
  `FixedUnitVec3::UNIT_Z`. The identity is public as `RAY_DISC_ID`.
  `TraceDisc::new` refuses a height or radius outside
  the trace domain, or a radius that is not positive, with `TraceDiscError`.
  Closes flyingrobots/bunny#363.

* `bunny-optics`: `bunny-srgb8-decode/1` (`SRGB8_DECODE_IDENTITY`).
  `srgb8_to_linear` gives the linear light of an 8-bit sRGB code from a fixed
  256-entry table, each entry the exact sRGB decode rounded to nearest in raw
  Q32.32. Closes flyingrobots/bunny#366.

* `bunny-query`: `TraceSphere` and `TraceRay::hit_sphere`, the trace-domain
  ray-sphere kernel under the contract `bunny-ray-sphere/1`. A hit has the
  form of `TriangleHit` (a distance in multiples of the ray direction, rounded
  down, and `front_face`, true when the ray enters from outside) plus the
  outward normal. The discriminant is exact in 256-bit integers and its square
  root is the exact floor, so the distance is the floor of the true distance.
  `TraceSphere::new` refuses a centre or radius outside the trace domain, or a
  radius that is not positive, with `TraceSphereError`. `ray_intersects_sphere`
  is unchanged. Closes flyingrobots/bunny#358.

* The ASCII PLY profile `bunny-ascii-ply-triangle-mesh/2`
  (`parse_ascii_ply_v2`, `parse_ascii_ply_v2_with_limits`,
  `ASCII_PLY_PROFILE_V2_ID`) returns per-vertex texture coordinates: a
  vertex element that declares `s` and `t`, or `u` and `v`, with a float
  type has them converted by `bunny-decimal-q32-32/1` and returned by
  `AsciiPlyMesh::texture_coordinates` as `AsciiPlyTextureCoordinate { u, v }`
  (`has_texture_coordinates` says whether they are there). A lone name of a
  pair, names from both pairs, a repeated name or an integer type is
  `UnsupportedProperty` at the last texture name's line. A file without the
  four names reads to the same mesh as under `/1`. `/1` (`parse_ascii_ply`)
  is unchanged and not deprecated: it still skips those columns unchecked.
  Closes flyingrobots/bunny#369.

* `bunny-optics`: the perfect mirror, `bunny-specular-reflection/1`
  (`SPECULAR_REFLECTION_ID`). `SurfaceHit::specular_reflection` and
  `try_specular_reflection` give the continuation ray from the hit's start
  point along the exact reflection of the incoming direction about the frame
  normal (normalized once, each component within one raw unit of the exact
  unit vector) and its throughput, Schlick's Fresnel term per channel from a
  base reflectance, as a `SpecularSample` (`ray`, `throughput`).
  `schlick_fresnel` is public for the rough-metal and glass samplers: the
  exact `(1 - cos)^5` and the sum are each rounded once, within one raw unit
  of the exact formula, and at normal incidence the throughput is the base
  reflectance exactly. A ray arriving from below the face and a grazing
  reflection that stays under the exact plane are refused with two new
  `SecondaryRayError` variants, `ArrivesBelowSurface` and
  `ReflectionBelowSurface`. No existing output changes. Closes
  flyingrobots/bunny#370.

* `bunny-optics`: the smooth dielectric, `bunny-dielectric/1`
  (`DIELECTRIC_ID`). `SurfaceHit::dielectric_scatter` and
  `try_dielectric_scatter` give the reflected or the refracted continuation
  ray at a boundary between two refractive indices, chosen by one sampler
  value, as a `DielectricScatter` (`Reflected` or `Refracted`, each a
  `SpecularSample`). A `DielectricBoundary` holds the index outside the
  triangle's front face and the index behind it, each in `1.0..=8.0`
  (`MAX_REFRACTIVE_INDEX_RAW`, else `RefractiveIndexError`); the hit's facing,
  now public as `SurfaceHit::front_face`, decides which the ray arrives
  through. Total internal reflection is decided by one exact 256-bit integer
  comparison. `dielectric_reflectance` gives a `DielectricReflectance`:
  `Total`, or `Partial` with the exact unpolarized Fresnel formula rounded
  once, within one raw unit; it is the probability of reflection, so each
  branch's throughput is exactly 1.0. The refracted direction is within one
  raw unit of Snell's law about the frame normal, and its ray starts at the
  nearest point strictly on the far side of the exact plane, at most five
  raw-unit steps from the hit's start point. A slab with parallel faces
  returns the original direction within `1 + 6 h / c` raw units (index ratio
  `h`, rarer-side cosine `c`). Two new `SecondaryRayError` variants,
  `ChoiceOutsideUnitInterval` and `RefractionAboveSurface`. The radiance
  factor of a refraction is not applied: a camera path that refracts from
  index `a` into index `b` multiplies its throughput by `(a / b)^2` to carry
  radiance, and the factors cancel on a path that enters a medium and leaves
  it. Rough transmission, dispersion and absorption are not modelled. No
  existing output changes. Closes flyingrobots/bunny#372.

* `bunny-optics`: the GGX rough conductor, `bunny-ggx-conductor/1`
  (`GGX_CONDUCTOR_ID`). `SurfaceHit::ggx_reflection` and `try_ggx_reflection`
  draw a microfacet normal from the GGX distribution of the normals visible
  from the incoming ray (Heitz 2018) from one sampler pair, reflect the ray
  about it, and weight the sample by Schlick's Fresnel term times the
  height-correlated Smith ratio `G2 / G1`. The result is a `GgxScatter`:
  `Reflected(SpecularSample)`, or `Absorbed` when the direction does not
  leave the surface, which is a result and not a refusal. `GgxConductor`
  holds the base reflectance and the roughness, the distribution's width
  `alpha` in `2^-16..=1.0` (`MIN_GGX_ROUGHNESS_RAW`); any other value is a
  `GgxRoughnessError`. Every square root, product, division and
  normalization has one stated rounding, and the Smith ratio is within
  `1/2 + 2^-11` raw units of the exact formula at the rounded cosines. At
  the minimum roughness a sample with `u <= 1/2` is within `33 alpha` of the
  mirror's direction (derived). With `F = 1` the mean weight is the
  single-scattering albedo, below one and falling with roughness
  (`1 - ln 2` at roughness 1.0 and normal incidence); `2^16` stratified
  samples are within `2^-11` of it, a measured tolerance. `reflect` is now
  public: the unit vector along the exact reflection of a direction about
  any normal, the one reflection the mirror and this sampler share. No
  existing output changes. Closes flyingrobots/bunny#371.

* `bunny-broadphase`: `compact_closest_hit_counted` and
  `compact_any_hit_counted` return the result of `compact_closest_hit` and
  `compact_any_hit` together with a `TraversalCounts` record of the search's
  work: box tests, boxes entered, popped entries skipped, interior and leaf
  visits, primitive tests and the deepest stack. They make the same primitive
  calls and return the same results and errors as the uncounted functions,
  which keep their output and measured cost; `TraversalCounts` adds with
  saturation and keeps the larger peak. `bunny-perf` gains the
  `trace_counted` group (`trace/closest_hit_compact_counted`,
  `trace/any_hit_compact_counted`) and a test that the counts equal the
  profile replica's on every benchmark ray. Closes flyingrobots/bunny#335.

### Changed

* The core crates follow Rule 10 of `CODE_STANDARDS.md`: `bunny-num`,
  `bunny-linalg`, `bunny-geom`, `bunny-query`, `bunny-broadphase` and
  `bunny-mesh` no longer deny `clippy::nursery` as a group, and instead deny
  `missing_const_for_fn`, `redundant_pub_crate` and `use_self` by name, with
  reasons, as `bunny-optics` does. No library had a finding under the whole
  group, so no code changes. Code Dojo's new `blanket-nursery` check
  (`docs/topics/lint-policy/`) fails the full and pre-commit gates on a blanket
  `deny`, `warn` or `forbid` of the group in a core crate's `lib.rs`, its
  manifest or the workspace's. `docs/RUST_CODE_STANDARDS.editors-edition.md`,
  an older copy of the standards, is now a pointer to `CODE_STANDARDS.md`
  (flyingrobots/bunny#284).

### Added

* Code Dojo regenerates `bunny-wesley`'s contract artifacts and compares them
  with the committed files, in the full gate and the pre-commit gate. A
  committed DTO or manifest that differs from what the generator writes now
  (including after a schema edit that was not regenerated) fails the gate,
  naming the file, its first differing line and
  `cargo run --locked -p xtask -- generate`; before, a one-byte change passed
  every test. The pre-commit gate compares the staged schema and artifacts, so
  it judges what the commit records; each run regenerates in its own scratch
  directory. `cargo run --locked -p xtask -- code-dojo-generated` runs the
  step alone, which takes 0.03 s once the generator is built. `xtask generate`
  now runs the generator with `--locked` (flyingrobots/bunny#286).

### Fixed

* Review follow-ups, no output changes (flyingrobots/bunny#351). A test pins
  the compact searches' interior-visit bound at exactly `nodes.len()`
  (TRACE-TP-421); loosening it by one passed every test before. The
  `smooth_normal` bound now states the shared-normal case: the step returns
  its input, which a `FixedUnitVec3` holds to within one raw unit of unit
  length, so each component is less than 2 raw units from the exact unit
  vector along it (the worst case, `(2^32 + 1, 92 681, 0)`, is 1.999 98,
  OPTICS-TP-099), and `None` is said to follow the shift. `FixedAngle`'s final
  rounding is shown to reach exact ties, six of which are pinned
  (AT-TP-009); rounding ties away from zero passed every test before. The
  ray-tracing chapter and the performance ledger say `compact_any_hit` was
  measured 6 % to 7 % faster with the shared counting loop, cause not
  established, where they called the uncounted cost unchanged, and drop the
  citation of an x86-64 reading they did not record. The release-packaging
  table says `packaged-tests` checks the tests. `smooth_normal`,
  `compact_closest_hit_counted` and `parse_ascii_ply_with_limits` have
  compiling examples, and the contract-generation chapter states which
  generator outputs the regeneration check compares.

* The BVH depth contract is stated and tested; no library code changes. The
  six searches hold at most `d + 1` of their 64 stack entries on a tree of
  depth `d` (the root at depth 0), so every tree of depth at most 63 is searched
  completely, and a deeper one gives the complete answer or `StackOverflow`,
  never another answer; "equals a test of every primitive" now says so.
  `compact_bvh`'s `TooDeep` means more than 64 interior subtrees waiting at
  once, not depth: every tree of depth at most 64 converts. `build_bvh_sah`
  reaches its cap of 60 inside the trace domain (70 collinear points, a capped
  leaf of 10), and its depth tests now compare with literals, so changing
  `SAH_MAX_DEPTH` or the build stack fails them. `build_bvh` has no cap and
  exceeds 63 inside the trace domain (94 collinear points build a tree 90 deep;
  94 thin triangles, 70); its documentation now says so and recommends
  `build_bvh_sah` for ray tracing (flyingrobots/bunny#293).

* Code Dojo's dependency check lists the deterministic crates' graph over
  normal and build edges, with the workspace's features and with
  `--all-features`, so a banned crate behind an optional dependency that no
  workspace crate enables, or one used as a build-dependency, now fails the
  gate. A fixture-workspace test runs the check through `cargo tree`. Main
  still passes: no deterministic crate has a build script or
  build-dependencies. Closes flyingrobots/bunny#322.

* The published `bunny-codec` package no longer contains a test that cannot
  compile: `tests/ply_ascii_stanford_tests.rs` is excluded together with the
  Stanford fixture it reads with `include_bytes!`. `bunny-contract` had the same
  fault, with `tests/generated_version_tests.rs` reading the generated files at
  the repository root, and is fixed the same way. `scripts/publish-crates.sh
  packaged-tests`, now part of `verify` and so of the release workflow, packages
  every crate, unpacks the archives side by side with the sibling crates patched
  to the unpacked copies, and runs `cargo check --tests` over them; on the old
  manifests it fails and names both tests. No library code changes
  (flyingrobots/bunny#283).

### Fixed

* The ASCII PLY chapter states what the reader does at three points where it said
  otherwise; no code changes. A face element before the vertex element, or before `x`, `y`
  and `z` are all declared, is `MissingVertexElement` at its `element face` line (not the
  `end_header` line). A face count that is not a run of digits (`+3`, `3.0`, `x`) is
  `InvalidIndex`, and a run of digits other than 3 is `NonTriangularFace`; `03` is accepted
  as 3. New tests pin these, the certain-overflow and certain-underflow shortcuts of the
  decimal conversion (changing `CERTAIN_OVERFLOW_MAGNITUDE` from 11 to 12 passed every test
  before) and the type check of skipped vertex properties (removing it passed every test
  before) (flyingrobots/bunny#323).

### Changed

* `TraceRay::from_ray` now accepts a unit direction with a component of `2^32 + 1`
  raw (`FixedUnitVec3::try_from_unit` allows the length to be one raw unit off, so
  `(2^32 + 1, 0, 0)` is a unit vector), and so returns `None` only for an origin
  outside the trace domain, as its documentation said. Before, it returned `None`
  for that vector and its negation on every axis. This is additive: a `None` becomes
  a `Some`; no `TraceRay` that was prepared before changes, and `TraceRay::new` keeps
  its bound of 1.0. The width argument in `docs/topics/ray-tracing/README.md` was
  redone for the larger component and holds with at least nine bits to spare. A test
  also counts that `FixedUnitVec3::new` never produces a component above `2^32`
  (flyingrobots/bunny#292).

### Added

* `bunny-codec`'s `parse_ascii_ply_with_limits(input, &AsciiPlyLimits)` refuses an ASCII
  PLY input whose declared vertex count, declared face count or line length (bytes
  without the terminator, blank lines included) is past an inclusive limit, with an
  `AsciiPlyLimitedError::Limit` naming the limit, the maximum, the observed value and
  the line; counts are refused before any body line is read. `AsciiPlyLimits::DEFAULT`
  is `2^24` vertices, `2^24` faces and 4096-byte lines; `UNLIMITED` is `usize::MAX`
  for each. `parse_ascii_ply` is not changed: a differential test over 20 000
  generated valid and invalid inputs shows the new function with unreachable limits
  returns the same meshes and the same errors, and the reader already used constant
  memory and linear time, so the limits refuse early rather than close a resource
  hole. Text in skipped vertex columns is still counted, never parsed. A Lumen caller
  keeping its retired reader's protection passes
  `AsciiPlyLimits::new(1 << 20, 1 << 20, 256)` (flyingrobots/bunny#300).

* `TRACE_UNIT_DIRECTION_LIMIT_RAW` (`2^32 + 1`) in `bunny-query`: the bound on
  direction components that `TraceRay::from_ray` applies.

* `bunny-perf`'s `smooth` group times smooth shading per hit on 1 024 closest
  hits on the benchmark sphere: `shade/smooth_normal` (the shipped
  interpolation from exact numerators), `shade/smooth_normal_divided` (a
  replica of the rejected alternative with two floored `barycentrics`
  weights), and `shade/smooth_hit_shading` beside `shade/flat_hit_shading_mesh`
  on the same hits. A test checks that the replica and `smooth_normal` agree
  within both bounds. Ledger entry 13 records the cost; closes
  flyingrobots/bunny#289.

* `bunny-optics` tests pin the boundary of `SurfaceHit`'s beyond-reach guard
  on each axis and sign: a hit point one raw unit outside the trace domain steps
  inside (`Some` from `new`, `Ok` from `try_new`, start point hand computed), and
  one two raw units outside is refused by both (`HitPointOutsideTraceDomain`).
  Before them, moving the fast path's guard one raw unit inward passed every
  test, and the diagnostic path's guard moved outward did too. The fast path's
  guard moved outward changes no output and is recorded as an equivalent mutant.
  No library function changes (flyingrobots/bunny#324).

* `bunny-optics` tests pin the start point's two-step case and its tie rule:
  kernel-reported hits that take zero, one and two steps (a regular-octahedron
  face, whose equal normal components are the proof's worst case, and a general
  triangle), five hits on planes whose largest normal components tie, and a
  generated check of 100 000 rays against the rule with an exact plane test.
  Before them only the comparison with the retained 0.7.1 code caught a
  one-step limit, and nothing caught the highest axis on a tie. The optics
  chapter no longer says that two steps were never needed: 1 808 of 99 616
  generated hits needed two. No library function changes
  (flyingrobots/bunny#288).

* `bunny-optics` tests pin the three rounding rules of
  `bunny-diffuse-shading/1` that had none: the light cosine rounds to nearest,
  and `round_shift` (cosine and hemisphere direction) and the frame division
  round ties to even. Exact ties with even and odd truncations, in both signs
  where the sign is observable, and the nearest inputs either side of a tie,
  including frame-division ties on real triangles found by search.
  OPTICS-TP-042 now asserts the exact ties-to-even result instead of "within
  half a raw unit". Before them, flooring the cosine or rounding either kind of
  tie away from zero passed every test. No library function changes
  (flyingrobots/bunny#298).

* `bunny-query` tests check `TraceRay::hit_triangle` against an independent
  signed-volume oracle in 256-bit integers (TRACE-TP-315): 40 000 generated
  cases on and within three numerator units of every edge and vertex, with
  domain-corner, scaled, long-direction, grazing and degenerate families, and
  asserted minimum counts of each kind. Before it, relaxing the edge rule by one
  numerator unit failed only the comparison with the frozen copy of the kernel.
  TRACE-TP-005 and TRACE-TP-203 now count their three crossings. No library
  function changes (flyingrobots/bunny#294).

* `bunny-optics`'s `SmoothHit::bounce` samples the bounce around the shading
  normal and returns a `SmoothBounce`: `Ray` when the direction is strictly
  above the exact geometric plane (`SmoothHit::is_above_surface`, an exact
  integer sign), `BelowSurface` otherwise, with no ray traced and a zero
  contribution. This loses energy at strongly tilted shading normals, by design
  of `bunny-smooth-shading/1`. The `smooth_normal` oracle now sums exactly with
  big integers, so determinants up to `2^117` and every `rho` are checked
  against the stated bound. Part of flyingrobots/bunny#289.

* `bunny-num` tests pin the exact ties-to-even result at every rounding site:
  `checked_mul` and `Mul`, `checked_div`, `Div` and `FixedDivisor`, and float
  ingress and egress, with hand-derived raw values for both signs, both
  neighbour parities, near-ties and operands at the widest intermediates. Before
  them no `bunny-num` test failed when multiplication or float conversion rounded
  ties away from zero or truncated. No library function changes. See the new
  `docs/topics/fixed-point-rounding/` chapter (flyingrobots/bunny#287).

* `bunny-optics`'s `SmoothHit` (`bunny-smooth-shading/1`, `SMOOTH_SHADING_ID`)
  shades a `SurfaceHit` with the `smooth_normal` of its triangle's vertex
  normals at the hit's exact weights. The frame faces the arrival side by the
  sign of an exact dot product with the face's exact plane normal (flipped when
  negative), and falls back to the geometric frame when that product is zero, a
  vertex normal is missing or the normals cancel. `light_sample` keeps the
  geometric shadow ray and side test and takes the cosine against the shading
  normal, clamped at zero. The `SurfaceHit`, its start point and
  `bunny-diffuse-shading/1` are unchanged. Part of flyingrobots/bunny#289; see
  `docs/topics/optics/README.md#smooth-shading`.

* `bunny-query`'s `TriangleHit::barycentric_numerators` returns the exact `u`,
  `v` and `det` (each below `2^117`) that the triangle test decided the hit
  with, as a `BarycentricNumerators`, which `BarycentricNumerators::new` also
  builds from any point on a triangle. `barycentrics` is unchanged.
  `bunny-optics`'s `smooth_normal` (`bunny-smooth-normal/1`,
  `SMOOTH_NORMAL_ID`) interpolates three vertex normals with those weights:
  a normal shared by every weighted vertex is returned unchanged; otherwise the
  weights are shifted right by a common amount (floored) until `det` is below
  `2^62`, combined exactly and normalized once, each component within
  `1 + 2^-26 / rho` raw units of the exact interpolation's unit vector, and
  `None` when the normals cancel. Every rounding has a golden input on its
  boundary. No existing output changes. Part of flyingrobots/bunny#289; see
  `docs/topics/optics/README.md#smooth-normal`.

* `bunny-optics` computes area-weighted vertex normals for an indexed triangle
  mesh: `VertexNormals::new(&positions, &triangles)` (`bunny-vertex-normals/1`,
  `VERTEX_NORMALS_ID`) sums the exact `i128` cross products of each vertex's
  faces and normalizes once, as `TriangleSurface::new` does, so each component is
  within one raw unit of the exact unit vector and the result does not depend on
  face order, a cyclic rotation of a face's corners or vertex labels (reversing a
  face's winding negates its contribution). A vertex with no face or a zero sum
  has `None`; positions outside the trace domain, an out-of-range index or more
  than `MAX_NORMAL_TRIANGLES` (`2^32`) triangles return a `VertexNormalError`.
  No existing output changes. The `bunny-perf` group `normals` times a build
  (`shade/vertex_normals`). Part of flyingrobots/bunny#289; see
  `docs/topics/optics/README.md#vertex-normals`.

* `bunny-mesh` and `bunny-codec` have a `mesh-hash` feature, on by default.
  In `bunny-mesh` it provides `compute_mesh_hash`, the only item that uses
  `sha2`; `bunny-codec` uses none of it and forwards the feature. With default
  features on, both crates' public items and dependency graphs are unchanged.
  With `default-features = false`, neither crate reaches a crates.io crate and
  every `bunny-codec` reader (`parse_ascii_ply`, `parse_decimal_q32_32`,
  `parse_binary_ply`, `parse_obj_text`, `decode_compressed_mesh`) is still
  available. The full gate lists both crates' dependency graphs with default
  features off and fails on a third-party crate, then lints, tests and
  wasm-checks them in that configuration (flyingrobots/bunny#291).

* `bunny-codec` reads ASCII PLY triangle meshes: `parse_ascii_ply` accepts
  `format ascii 1.0` with `x`, `y`, `z` and any other scalar vertex properties
  (skipped by their declaration) and `list uchar int vertex_indices` faces, and
  returns a borrowed, validated `AsciiPlyMesh` with Q32.32 positions
  (`AsciiPlyVertex`), forward iterators, and `AsciiPlyError` values that carry a
  kind and a 1-based line number. Decimal coordinates convert to Q32.32 exactly,
  with integer arithmetic only, by the rule `bunny-decimal-q32-32/1`: the exact value
  times 2^32, rounded to nearest with ties to even; `parse_decimal_q32_32` exposes
  it with typed errors `Invalid`, `Overflow` (decided after rounding) and `TooLong`
  (more than 28 significant digits for a value of magnitude in [1e-10, 1e10)).
  LF and CRLF line endings, blank lines, header comments and trailing whitespace each
  have a stated rule; see `docs/topics/ascii-ply/` (flyingrobots/bunny#247). The
  binary PLY reader is unchanged.

* Code Dojo enforces every rule of Echo's `ban-nondeterminism` scan under
  Echo's rule IDs (`time-system`, `time-instant`, `thread-sleep`,
  `host-parallelism`, `random`, `host-callback`, `network`,
  `unordered-container`, `hand-hashed-table`, `json-serialization`,
  `wasm-serde`, `std-env`, `std-fs`, `std-process`) in the core crates,
  `bunny-codec` and `bunny-contract`, tests included. The rules resolve
  paths through `use` declarations, so renamed imports, module aliases,
  `use` groups and glob imports are caught, and they read macro bodies.
  The full gate also rejects banned crates (`rand`, `js-sys`,
  `serde_json` and others) in those crates' normal dependency graphs.
  `docs/CODE_DOJO.md` maps each Echo rule to its Code Dojo rule
  (flyingrobots/bunny#279).

* `bunny_optics::SurfaceHit::try_new`, `SurfaceHit::try_bounce_ray` and
  `ShadingFrame::try_cosine_direction` return `Result<_, SecondaryRayError>`
  and say why an input was refused. `SecondaryRayError` (`#[non_exhaustive]`)
  has one variant per cause, each carrying the values the check saw:
  `HitPointUnrepresentable { distance }`, `HitPointOutsideTraceDomain { point }`,
  `NotOnArrivalSide { point }`, `StartOutsideTraceDomain { start }`,
  `SampleOutsideUnitInterval { sample }` and the defensive
  `BounceRayRefused { origin, direction }`. They are the diagnostic path: the
  existing `Option` functions stay the fast path, with their 0.7.1 bodies and
  cost, and a caller asks the `try_` form for the reason only after a `None`.
  A differential test over generated inputs (a fixed and a fresh seed) shows
  that each fast form returns `Some(x)` exactly when its `try_` form returns
  `Ok(x)` and that both keep every output of the 0.7.1 code, retained in the
  tests (flyingrobots/bunny#280).

### Fixed

* Code Dojo enforces what `CODE_STANDARDS.md` Rule 4 says beyond Echo's
  rule list: the `Path` methods that read the filesystem (`exists`,
  `metadata`, `canonicalize` and seven more), `std::os::<platform>::fs`,
  `io`, `prelude`, `net` and `process`, `std::os::fd`, `std::path::absolute`
  and `std::io::pipe` are findings, terminal input is a new `host-input`
  rule, and doc tests are scanned like other code. The docs compare the list
  with Lumen's gate. Part of flyingrobots/bunny#321.

* Code Dojo names every item of `std::thread` and `std::time` deliberately
  instead of matching whole-segment prefixes, checked by a test against the
  pinned toolchain's documentation: `sleep_ms`, `sleep_until`, `park`,
  `park_timeout`, `park_timeout_ms` and `yield_now` are now `thread-sleep`
  findings and `SystemTimeError` a `time-system` one. In core crates any name
  ending in `_f32` or `_f64`, also in a `use` declaration, is a
  `float-boundary` finding, so
  `d.mul_f64(d.as_secs_f64())` and `Duration::from_secs_f64(..)` no longer
  pass with no float token; six float DTO conversions in `bunny-linalg` and
  `bunny-geom` that the gate could not see before now carry waivers. A waiver
  between a doc comment and `fn` now covers the function. Part of
  flyingrobots/bunny#321.

* Code Dojo no longer lets code or host files into a deterministic crate
  unscanned through `include!`, `#[path]` or included data: `include!` is
  banned in every spelling (`include-source`; the prelude spellings and
  macro-built calls only since flyingrobots/bunny#347), a
  `#[path]` module (also under a nested `cfg_attr` or emitted by a macro)
  must name a `.rs` file inside the crate directory that the gate scans, and
  `include_str!`/`include_bytes!` must name a literal path inside it
  (`include-data`). `env!` and `option_env!` are now `std-env` findings, as
  in Lumen's gate; the `bunny-contract` test that reads `CARGO_PKG_VERSION`
  and the committed generator outputs carries waivers. Part of
  flyingrobots/bunny#321.

* Code Dojo waivers are comments only. `dojo: allow` text inside a string,
  raw-string or byte-string literal, a doc comment, a `#[doc]` attribute or a
  macro's tokens no longer waives anything, and a comment with two clauses
  waives neither rule. A waiver on a line of its own now covers the item,
  statement, field, variant or match arm that starts below it, every line of
  it, instead of a fixed window of three lines: one waiver no longer silences
  the next statement, and a `float-boundary` waiver above a function covers
  the whole function (the waiver-scope part of flyingrobots/bunny#286). A
  refused waiver no longer hides a valid one, a rule ID must match exactly
  (`std-fs-extra` does not waive `std-fs`), and a manifest waiver must be a
  whole-line TOML comment outside any multi-line string. A block comment over
  several lines is read whole, so two clauses in it waive neither rule. Part
  of flyingrobots/bunny#321.

* Code Dojo's nondeterminism rules resolve `extern crate` renames like imports
  (`extern crate std as host; host::env::var(..)` is a `std-env` finding, and
  `extern crate rand;` a `random` one) and compare identifiers without their
  `r#` prefix, so `r#std::fs::read`, `use std::collections::r#HashMap`,
  `r#f64`, `x.r#unwrap()` and `r#panic!` no longer get past the gate. A test
  now fails if `self` in a `use` group is treated as a path segment. Part of
  flyingrobots/bunny#321.

* `bunny_optics::SurfaceHit::new` no longer overflows `i128` for a hit whose
  point is far outside the trace domain (for example a `hit.distance` of
  `-2^30` units set by the caller): 0.7.1 panicked there in debug builds and
  returned `None` in release builds; it now returns `None` in both. Hits the
  trace kernel reports are not affected (flyingrobots/bunny#280).

* `bunny_broadphase::intersect_aabb`, `intersect_ray`, `closest_hit` and
  `any_hit` no longer loop forever on a node buffer with a reference cycle
  (a child index naming an ancestor). Each allows at most
  `nodes.len() / 2` interior visits, which no tree can exceed, and returns
  `TraversalError::InvalidNodeIndex` at the next one, after a bounded number
  of callbacks. On a tree, including one whose only faults are out-of-range
  indices or a depth past 64, every result, error and callback is unchanged,
  which a differential test against the previous functions checks. Buffers
  that are not trees can now get a different answer: a cycle that used to
  overflow the stack returns `InvalidNodeIndex` instead of `StackOverflow`,
  and a shared subtree whose unfolding needs more than `nodes.len() / 2`
  interior visits returns `InvalidNodeIndex` instead of a result that
  reported its primitives more than once. No variant was added:
  `TraversalError` is not `#[non_exhaustive]`, so a new variant would break
  exhaustive matches, and `InvalidNodeIndex` is what the compact searches
  already return for a cycle; it does not tell a cycle from an out-of-range
  index (flyingrobots/bunny#269).

### Changed

* Code Dojo's `ambient-state` rule is split into the Echo rule IDs above,
  and `nondeterministic-map` is renamed `unordered-container`; a waiver now
  names one ban. No waiver in the repository used the old names.
* `float-boundary` also rejects float paths such as `f32::NAN` or
  `f64::from_bits` and floats inside macro bodies in core crates. Three
  `f32::from_bits` calls in `bunny_num::fixed_q32_32::to_f32`, the
  documented float egress, carry waivers; no code changed.

* `bunny-optics` no longer denies the whole `clippy::nursery` group, which
  `CODE_STANDARDS.md` Rule 10 bans; it denies three nursery lints by name
  (`missing_const_for_fn`, `redundant_pub_crate`, `use_self`), each with its
  reason, and every lint allowance in the crate now states its reason. Rule 9
  of `CODE_STANDARDS.md` lists `bunny-optics` as a core crate, as `xtask`
  already enforced (flyingrobots/bunny#280).

## [0.7.1] - 2026-11-14

This is the first 0.7 release on crates.io. `0.7.0` was tagged and has a GitHub release,
but nothing was published to crates.io (the upload of the first crate was refused with an
authentication error), so every Bunny crate on crates.io was still at `0.6.0` and
`bunny-optics` had never been published. `0.7.1` is built from `main` and includes
everything listed under `0.7.0` below plus the changes listed here. For a reader coming
from `0.6.0` both lists apply, and the first entry below is the breaking change.

### Changed (behaviour)

* `bunny_query::ray_intersects_aabb`, and so
  `bunny_broadphase::intersect_ray`, no longer report a miss when a slab
  distance or a coordinate difference overflows. The inputs that change are
  exactly those for which the old function stopped on an overflowing
  `bound - origin` subtraction or `(bound - origin) / direction` division:
  a direction component of a few raw units (for a slab of half-width `k`
  centred on the origin, any component of at most `2k` raw units), or a bound
  2^31 units or more from the origin. For them the function now returns
  `Some((t_enter, t_exit))` when the ray reaches the box ahead of its origin
  and `None` when it truly misses, decided exactly with `i128` rationals; a
  slab distance that does not fit Q32.32 saturates to the minimum or maximum
  by sign, and coordinate differences are widened to `i128` instead of
  saturated. Every hit the function reported before is reported with the same
  bits, and every miss not caused by overflow is still a miss; a differential
  test against the retained old implementation and an exact rational oracle
  check both. Per the Fidelity Rule this contract change needs a version that signals it,
  which is why the version moved from `0.6.0` to the `0.7` line and this is not a patch
  release (flyingrobots/bunny#211, PR #236).

* `FixedMat4::try_look_at` is corrected from its 0.7.0 form (flyingrobots/bunny#273).
  It is new relative to 0.6.0, so a reader upgrading from 0.6.0 sees only the
  corrected behaviour described here; the two input classes below are the ones on which
  it differs from the tagged 0.7.0 code, and every other input that returned `Ok` keeps
  every output bit, checked against the 0.7.0 implementation on 60 000 seeded
  inputs. First, an `up` vector that is exactly parallel or antiparallel to
  `target - eye` (their exact integer cross product is zero), or zero, now
  returns `LookAtError::ParallelUp`; before, rounding of the normalized view
  direction made some such inputs return `Ok` with a roll made of rounding
  error (for example `eye = (0, 0, 0)` and `target = up = (1, 2, 3)`). Nearly
  parallel inputs are still accepted. Second, a translation entry whose finished
  value `-(row . eye)` is representable no longer returns `Overflow` because an
  intermediate term or sum was out of range (for example `eye.x = i64::MIN` raw,
  `target = (0, 0, 0)`, `up = (0, 1, 0)`, where the entry is `-2^31` units);
  each entry is now summed in a wider integer and only the finished entry is
  checked. The seeded orthonormality test now draws the 2^38 range it states;
  the documented bounds hold over it.

### Added

* Added a compact BVH node layout to `bunny-broadphase` (flyingrobots/bunny#215):
  `compact_bvh` converts a tree from `build_bvh` into nodes that hold both
  children's boxes and references, with leaf ranges in the parent (`CompactNode`,
  `CompactChild`, `CompactRoot`, `CompactError`), and `compact_closest_hit` and
  `compact_any_hit` search it over a `CompactView`. They make the same primitive
  calls and return the same results as `closest_hit` and `any_hit` on the source
  tree; malformed input is a typed error, including reference cycles. On one
  benchmark scene both searches are about 10 % faster than `closest_hit` and
  `any_hit` (9.6 to 10.2 % in two runs of the final code, best p50, Apple M5 Pro in
  the rust-dev:1.96.0 container; ledger entry 8). Existing functions are unchanged.
* Added `bunny-perf` cases that estimate the memory share of a box test
  (`trace/kernel_box_load`, `trace/kernel_box_load_chain`,
  `trace/kernel_box_entry_addr_chain`), a two-box replica of the box test
  (`trace/kernel_box_single`, `trace/kernel_box_pair`), `closest_hit` on a tree
  with shuffled sibling pairs (`trace/closest_hit_shuffled`), and a
  `trace_compact` group that times the compact layout, its conversion and three
  node orders.

* Added `build_bvh_sah` to `bunny-broadphase`: a binned surface-area-heuristic
  BVH builder that writes the same buffers and node format as `build_bvh`, so
  every traversal accepts its trees. 16 centroid bins per axis, integer `u128`
  costs with a per-node shift that rules out overflow, stated tie rules (lower
  axis, then lower plane; an equal split and leaf cost makes a leaf), leaves of
  at most four primitives below a depth cap of 60, a stable partition (leaves
  list primitives in ascending index order), no recursion and no allocation.
  Its parameters are public constants in `bunny_broadphase::bvh`. `build_bvh`'s
  output is unchanged, and both builders' bytes are now locked by golden
  fingerprints. The new BVH construction chapter (`docs/topics/bvh-construction/`)
  states both builders' contracts.
* Added the `build` and `sah` feature groups to `bunny-perf`: build-time cases
  for both builders (`build/bvh`, `build/bvh_sah`) and the benchmark rays traced
  through the SAH tree (`trace/closest_hit_sah`, `trace/any_hit_sah`), with a
  check that both trees give the same `closest_hit` and `any_hit` answers on
  every ray. Ledger entry 9 in `docs/topics/performance/` records the
  measurement.
* Added diffuse shading for a one-bounce path tracer to `bunny-optics`, as
  `bunny-diffuse-shading/1` (`SHADING_ID`), integer-only, with golden vectors
  and stated bounds (flyingrobots/bunny#160, the diffuse slice).
  `TriangleSurface` holds a triangle's exact plane, a unit normal within one
  raw unit, and the Duff et al. orthonormal frame (`ShadingFrame`); zero-area
  triangles return `None`. `SurfaceHit` applies the facing rule (the frame
  faces the incoming ray, from `TriangleHit::front_face`) and starts every
  secondary ray at the hit point moved at most two raw units along one axis to
  lie strictly on the arrival side of the exact plane, so bounce and shadow
  rays never hit their own triangle, a coplanar neighbour or a coincident
  duplicate, with no distance epsilon. `ShadingFrame::cosine_direction` maps a
  sampler point to a cosine-weighted direction (polar disk lifted to the
  hemisphere) within 4 raw units of the ideal map, with every component within
  1.0 and a dot product with the normal of at least `2^15` raw units.
  `DirectionalLight` takes irradiance on a perpendicular surface (a white
  surface reflects `E * cos / pi`, with `FRAC_1_PI` raw 1 367 130 551; `PI` is
  raw 13 493 037 705), gives the shadow ray along `toward_light` and the
  any-hit limit `SHADOW_T_MAX` (`2^41`, which covers the trace domain).
  `SkyLight` and `Albedo::reflect` (`albedo * (direct + indirect)`; the
  cosine-weighted bounce has no `pi`) complete the step, and the optics chapter
  states the order of operations for one path. Adds the `shade` group to
  `bunny-perf`. No existing function changes.

* Added two `bunny-perf` cases in the `trace` group, `trace/triangle_hit` and
  `trace/triangle_beyond_limit`, which time `TraceRay::hit_triangle` alone on the
  benchmark scene's nearest hits with no limit and with the limit one raw unit
  short. Added a frozen reference copy of the triangle test's arithmetic
  (`crates/bunny-query/tests/support/trace_reference.rs`) with equivalence
  tests over seeded, constructed and domain-corner corpora at limits around the
  true distance, and scene tests that compare every triangle test of
  `trace/closest_hit` with it and count how many reach the division. No library
  function changes. A pre-check that rejects hits beyond the limit before the
  division (flyingrobots/bunny#214) was measured and not shipped: only 24 of 714
  crossings on the scene are beyond the limit, and the result is within noise;
  see "Tried And Rejected" in the performance chapter.
* Added deterministic sampling to `bunny-optics`. `PixelStream`
  (`bunny-sample-hash/1`) is a counter-based hash: 64 mixed bits per (seed,
  pixel x, pixel y, sample index, dimension) from three chained SplitMix64
  absorptions, with no state, so values do not depend on evaluation order or
  thread count; keys that differ only in the pixel, or only in (sample,
  dimension), never collide. `fraction_from_bits` and `PixelStream::fraction`
  give the top 32 bits as a Q32.32 fraction in `[0, 1)`, never 1.0.
  `PixelSampler` (`bunny-sobol-owen/1`) gives points in `[0, 1)^2` per (seed,
  pixel, sample, dimension pair): the first two Sobol dimensions with a
  hash-based Owen scramble (Burley 2020), where every aligned block of `2^k`
  samples is a (0, k, 2)-net, and `camera_sample` returns pair 0 as a
  `PixelSample` for `PinholeCamera::ray`. `Xoroshiro128Plus` carries Echo's
  `warp-math` `Prng` bit for bit (an empty `next_int` range returns `None`
  instead of panicking; `next_unit` is `next_f32` as exact Q32.32). Golden
  vectors, an exact stratification property, order-independence and
  avalanche guards run natively and under WebAssembly. The `bunny-perf`
  harness has a new `sample` group, and `cargo xtask perf` now leaves out of
  the base manifest any harness crate the base revision lacks.
* Recorded the ray-packet spike (flyingrobots/bunny#217) as entry 7 under "Tried
  And Rejected" in the performance chapter: a packet traversal that returned exactly
  `closest_hit`'s hit for every ray, with an optional whole-packet interval test whose
  exactness is proved against `box_entry`'s rounding, measured on the benchmark's 1 024
  camera rays in 2 x 2, 4 x 4 and 8 x 8 tiles and in shuffled packets. On the Apple M5 Pro
  no variant won outside noise (shared descent -4 % at best, culling 14 to 43 % slower;
  shuffled packets 30 to 86 % slower), so no packet API ships; the x86-64 CI readings,
  which favour the shared descent, are recorded for a later target-specific measurement.
* Added pixel-value math to `bunny-optics`, integer-only and over
  caller-provided values and slices (no image type, no allocation).
  `PixelAccumulator` sums linear radiance samples exactly in `i64` (each
  channel `0..=2^52` raw, at most 1 024 samples, so no sum exceeds `2^62`), so
  the result does not depend on sample order or on how partial accumulators are
  merged; out-of-range samples and over-full pixels return a typed `PixelError`
  and leave it unchanged. `resolve` returns the mean rounded to nearest with
  ties to even. `ToneCurve::SrgbV1` (`bunny-tone-srgb/1`) is the sRGB transfer
  function from a 1 153-knot table with floored linear interpolation, within
  `1.49 * 10^-6` of the exact curve and monotone; `ToneCurve::LinearClampV1`
  (`bunny-tone-linear-clamp/1`) clamps to `[0, 1]`. `quantize_8` and
  `quantize_16` (`bunny-unorm8/1`, `bunny-unorm16/1`) round to nearest with ties
  to even; 8-bit and 16-bit sRGB codes are within one code of the correctly
  rounded codes (exceptions within 9 600 inputs of a code boundary, stated in
  the optics chapter). `write_rgba8` (`bunny-rgba8-opaque/1`) writes one pixel
  with alpha 255 into a four-byte slice and refuses any other length. Golden
  vectors, an `f64` reference oracle in the tests and eight recorded mutations;
  `bunny-perf` gains a `pixel` group with `pixel/resolve_srgb_rgba8`.

### Changed

* `TraceRay::box_entry` is cheaper, with the same result for every input
  (flyingrobots/bunny#258): slab differences in `i64` (bitwise not turns a
  negative direction into a forward one) instead of `i128`, parallel axes in
  the same path, and no data-dependent branch of its own. `TraceRay` is
  unchanged (72 bytes, same fields). On one benchmark scene (Apple M5 Pro in the rust-dev:1.96.0
  container, one full-table run, best p50) `trace/closest_hit` is 16.9 % faster
  (221.72 to 184.33 ns per ray), `trace/kernel_box_entry` 21.1 % and the compact-layout
  search `trace/closest_hit_compact` 17.4 %. With the compact layout of ledger entry 8
  as well, `trace/closest_hit_compact` takes 164 ns per ray against 222 ns for
  `trace/closest_hit` before either change. On x86-64 (GitHub's shared runner, coarse)
  `trace/closest_hit` is 8.0 % faster. See ledger entry 10 in the performance chapter. The pre-#258 box test
  is kept as a reference oracle (`crates/bunny-query/tests/support/box_entry_reference.rs`)
  with equivalence tests over seeded, extreme-coordinate and benchmark-scene
  corpora (`TRACE-TP-308` to `TRACE-TP-312`).

### Fixed

* The pixel path in `bunny-optics` no longer slows down when unrelated code is added to the
  crate (flyingrobots/bunny#271): the small per-channel helpers and the public entry points
  are marked `#[inline]`, so their inlining no longer depends on how the release profile
  splits the crate into codegen units. No output bit changes.

## [0.7.0] - 2026-11-13

This release was tagged but not published to crates.io; it is superseded by 0.7.1.

This is an early cut of the 0.7 line. It exists so downstream repositories can
use the view, projection, ray-tracing and clipping APIs now; the rest of the
`v0.7.0 Geometry Law and Primitive Coverage` milestone (quaternions,
interpolation and curves, degeneracy policy, robust predicates, shapes,
topology, mass properties) is not in this release and continues as additive
`0.7.x` releases. `bunny-optics` is a new published crate. `bunny-perf` is a
workspace tool and is not published.

### Changed (behaviour)

* `bunny_query::ray_intersects_aabb`, and so
  `bunny_broadphase::intersect_ray`, no longer report a miss when a slab
  distance or a coordinate difference overflows. The inputs that change are
  exactly those for which the old function stopped on an overflowing
  `bound - origin` subtraction or `(bound - origin) / direction` division:
  a direction component of a few raw units (for a slab of half-width `k`
  centred on the origin, any component of at most `2k` raw units), or a bound
  2^31 units or more from the origin. For them the function now returns
  `Some((t_enter, t_exit))` when the ray reaches the box ahead of its origin
  and `None` when it truly misses, decided exactly with `i128` rationals; a
  slab distance that does not fit Q32.32 saturates to the minimum or maximum
  by sign, and coordinate differences are widened to `i128` instead of
  saturated. Every hit the function reported before is reported with the same
  bits, and every miss not caused by overflow is still a miss; a differential
  test against the retained old implementation and an exact rational oracle
  check both. Per the Fidelity Rule this contract change needs a version that signals it,
  which is why this release is `0.7.0` and not a patch release (flyingrobots/bunny#211,
  PR #236).

### Added

* Added the `bunny-optics` crate with a deterministic pinhole camera.
  `PinholeCamera::new` takes a position, a look direction, an up hint, the
  tangent of half the vertical field of view (no trigonometry) and an integer
  image size, derives a right-handed basis (`right = forward x up`) and refuses
  degenerate input with a typed `CameraError`. `PinholeCamera::ray` returns a
  `bunny_query::TraceRay` for a `PixelSample` (pixel plus sub-pixel offset in
  `[0, 1)`; pixel `(0, 0)` is top-left and rows grow downward, as in the
  viewport conversion) with no square
  root or division per ray: directions are not normalized but scaled by
  `2^-scale_shift`, chosen at construction from the image corners so every
  component is at most 1.0. Each component is within one raw unit plus
  `(width + height) / 2^33` of the exact image-plane point. `point_at` gives the
  point at a hit distance. Images up to 32768 pixels per side and tangents up
  to 256.0 are accepted. See the new `docs/topics/optics/` chapter and test plan.
* Added `bunny-perf --stats` and the `trace/kernel_*` cases: per-ray counters
  for `closest_hit` and `any_hit` (nodes, box tests, triangle-test stages,
  divisions, tree shape, shared nodes between neighbouring rays) from a harness
  replica of the search loop that a test checks against the shipped functions on
  every benchmark ray, and timed replays of the box and triangle tests the
  search makes. The performance chapter's new profile section says where the
  time of `trace/closest_hit` goes and ranks the stage 2 options. No library
  function changed and the core crates carry no counters.
* Added `FixedDivisor`, a Q32.32 divisor prepared for repeated exact division
  (Möller–Granlund division by an invariant integer): `divisor.checked_div(a)`
  returns exactly `a.checked_div(divisor)`, `None` included. Best p50 on an
  Apple M5 Pro: 3.5 to 4.0 ns against 6.4 to 6.5 ns for
  `FixedQ32_32::checked_div` (two runs, ledger entry 5).
* Added `PreparedRay3` and `ray_intersects_aabb_prepared`: the same
  `(enter, exit)` bits as `ray_intersects_aabb` on every input, including the
  overflow inputs that `ray_intersects_aabb` now decides exactly
  (flyingrobots/bunny#211), with no division per box. Best p50: 21.5 to 21.7 ns
  against 51.5 to 52.3 ns in the same runs, after a 26 ns preparation. For ray
  traversal that does not need exact distances, `TraceRay::box_entry` (6.0 ns
  after a 1.8 ns preparation) is faster, and on an x86-64 CI runner the
  prepared box test is only 1.11 times faster; see the ledger entry.
* Added `Viewport` and `ViewportError` to `bunny-linalg`: checked Q32.32
  conversion between NDC and viewport coordinates (`try_ndc_to_viewport`,
  `try_viewport_to_ndc`). The origin is the top-left corner, pixel `y` runs
  down, coordinates are continuous with pixel corners on integers, each
  coordinate is the floor of the exact raw value, and depth passes through. The
  round trip is within one raw unit per axis. The coordinate law's new
  Viewport Conversion section records the choices; golden vectors run natively
  and under WebAssembly. Existing functions are unchanged.
* Added `FixedMat4::try_look_at` and `LookAtError` to `bunny-linalg`: a checked
  Q32.32 right-handed look-at `view_from_world` matrix (camera looks down `-Z`).
  The basis is orthonormal within 2 raw units in length and pairwise dot
  product; eye equal to target, a zero or parallel `up`, and overflow return
  typed errors. Golden vectors run natively and under WebAssembly.
* Added the `scene` and `trace` feature groups to `bunny-perf`: a whole-scene
  ray benchmark (27 650 triangles, 1 024 camera rays) timing closest hit through
  the visitor API and through `closest_hit`, with a check that both choose the
  same primitive on every ray, and added `bunny-broadphase` to the `xtask perf`
  base crates. Ledger entry 4 in `docs/topics/performance/` records the
  measurement.
* Added `FixedPlane3::clip_polygon`, `PolygonClip` and `PolygonClipError` to
  `bunny-geom`: Sutherland-Hodgman clipping of a convex polygon to the closed
  front half-space, written into a caller-provided buffer (`n + 1` slots always
  suffice; a smaller one returns `OutputTooSmall`). Winding is preserved and
  output starts at the first kept input vertex; a vertex on the plane is kept
  without a duplicate cut; a result with fewer than three vertices is
  `Outside`. Cut points are computed in a canonical edge direction (ascending
  raw `(x, y, z)`) so polygons sharing an edge get identical points, because
  `clip_segment` can differ by direction at a rounding tie. Existing functions
  are unchanged. See `docs/topics/plane-clipping/`.
* Added `FixedMat4::try_orthographic` and `FixedMat4::try_perspective` to
  `bunny-linalg`: checked Q32.32 `clip_from_view` projection matrices that take
  a tangent (no trigonometry) and return the new `ProjectionError`. The
  coordinate law now defines the canonical NDC depth range `[0, 1]` (near to
  `0`, far to `1`) and a `-Z` camera, with golden vectors that run natively and
  under WebAssembly.
* Added closest-hit and any-hit BVH ray traversal to `bunny-broadphase`:
  `closest_hit`, `any_hit`, `ClosestHit` and `BvhView` (the borrowed node and
  primitive-index buffers). The search is front to back over existing
  `BvhNode` trees, uses `TraceRay::box_entry` for nodes and a caller closure
  for primitives, skips subtrees whose entry bound is beyond the best hit, and
  gives ties to the lowest primitive index. Its answer equals a test of every
  primitive whatever the tree's shape, under the caller conditions stated in
  the `docs/topics/ray-tracing/` chapter, which now documents the traversal
  and its correctness argument. `intersect_ray` and the other existing
  functions are unchanged.
* Added ray-tracing kernels to `bunny-query`: `TraceRay`, `TraceTriangle` and
  `TriangleHit`. `TraceRay::box_entry` is a division-free conservative ray-box
  test that never rejects a box the ray reaches and returns an entry bound
  within `2^11 + 2` raw units plus `distance / 2^30`; `TraceRay::hit_triangle`
  is an exact integer ray-triangle test (two-sided, inclusive edges, floored
  distance, barycentrics on demand). Inputs are limited to a trace domain of
  coordinates below 256.0 and direction components at most 1.0. Existing
  `bunny-query` functions are unchanged. See the new
  `docs/topics/ray-tracing/` chapter and test plan.
* Added `FixedPlane3`, `PlaneSide`, `FixedSegment3` and `SegmentClip` to
  `bunny-geom`: checked signed distance, three-way point classification, and
  segment clipping to the closed front half-space (a point exactly on the plane
  is kept). The clipped endpoint uses one checked division and rounds
  ties-to-even. See `docs/topics/plane-clipping/`.
* Added `crates/bunny-perf`, a timing harness for Bunny's math and query
  kernels (p50/p95/p99 nanoseconds per call on seeded inputs), and
  `cargo run --locked -p xtask -- perf --base <rev>`, which builds the same
  harness against a base revision and the working tree, runs them interleaved
  and prints a before/after table (median and best p50 across rounds;
  `--align-code` removes code-layout luck).
* `cargo xtask perf --target <triple> --runner <command>` measures other
  targets, such as WebAssembly under wasmtime, and every report names the
  target it measured.
* The `Perf` workflow has a hand-started, report-only platform matrix (x86-64
  and ARM Linux, Windows, Apple Silicon macOS, WebAssembly), and the
  performance chapter states the rules for target-specific implementations.
* Added the `Perf` GitHub workflow: pull requests get a before/after table in
  the job summary and fail when a case's best p50 slows by more than 20 %.
* Added the `docs/topics/performance/` chapter: the fidelity rule every
  optimization must satisfy, how measurements are made and read, and the
  optimization ledger.
* Added `FixedAngle`, Bunny's canonical angle (#110): a binary angle with
  `2^64` units per turn, wrapping arithmetic, and exact or symmetric-rounding
  conversions from turns, degrees and radians.
* Added deterministic `sin`, `cos` and `sin_cos` on `FixedAngle`: a
  quarter-wave table built at compile time by an integer Taylor series, cubic
  Hermite interpolation, and quadrant symmetry. Results are within one raw
  Q32.32 unit of the exact value, exact at quarter turns and
  bit-exact under negation, with golden vectors and the
  `docs/topics/angle-trigonometry/` chapter.

### Changed

* Added `isqrt_u128_two_divides` (crate-private), an exact integer square root that
  finishes with two hardware `u64` divisions, with unit tests against core's
  `u128::isqrt`. Re-measured on the corrected harness it makes `sqrt` 1.33 times and
  `length` 1.28 times faster but `normalize` about 4 % slower on aarch64, so every
  target keeps core's implementation; `sqrt_u128` output and speed are unchanged. An early
  version that marked `sqrt_u128` `#[inline]` read 71 % slower on `num/sqrt` on x86-64 CI
  and was fixed (see the performance ledger, entry 3).
* `FixedQ32_32::sqrt_u128` (and so `sqrt`, `FixedVec3::length`, `normalize`
  and the ray queries) now uses the table-seeded integer square root from the
  core library: the same exact bits as before, 4.9 times faster for `sqrt`,
  2.1 times for `normalize` and 1.6 times for a sphere hit (best p50, Apple
  M5 Pro in the rust-dev container). Equivalence tests keep the old bit-by-bit loop as the reference;
  the performance chapter's ledger records the method, trade-offs and full
  measurements.
* The lockfile takes `ninelives` 0.2.1 and `tokio` 1.54.1 (transitive
  dependencies of the host-side `wesley-core` tooling) to clear RUSTSEC-2026-0386.
  No published crate's dependency requirements changed.
* Bumped every publishable Bunny crate to `0.7.0`, including the inter-crate
  dependency requirements; regenerated contract witnesses now identify the
  generator as `bunny-wesley/0.7.0`. `bunny-optics` is added to the publish
  order after `bunny-query`.

### Fixed

* Fixed `bunny-perf` so every feature group builds on its own: the `case` helper
  compiled only with the `scene` or `trace` group, which made `cargo xtask perf`
  report the `num`, `linalg`, `query` and `angle` cases as new instead of
  comparing them against a base revision.
* Two `bunny-codec` test helpers use `as_chunks`, so clippy from newer
  toolchains no longer fails the gate.

## [0.6.0] - 2026-06-26

### Added

* Added the `docs/topics/coordinate-law/` living topic chapter and test plan for
  Bunny's right-handed coordinate frame, unit policy, transform naming
  convention, NDC reservations, and documentation source-of-truth rules.
* Added `docs/README.md` as the documentation spine for living topic chapters,
  test plans, historical design records, and PR documentation gates.
* Added `CONTRIBUTING.md` to explain Bunny's current-truth documentation
  technique and contract-graph workflow for new contributors.
* Added `cargo run --locked -p xtask -- topic-docs` and wired it into Code
  Dojo so topic test plans validate stable requirement IDs, case IDs, explicit
  oracles, evidence status, and implemented Rust test names.
* Added universal repo-respect receipt enforcement to Code Dojo and local Git
  hooks, plus `cargo run --locked -p xtask -- repo-respect receipt
  <short-topic>` for creating receipt templates before commit or PR handoff.
* Added the `docs/topics/deterministic-contract-profile/` living topic chapter
  and test plan for Bunny-owned deterministic scalar profiles, generated
  witnesses, and future codec boundaries.
* Extended `bunny-wesley` scalar profiles with deterministic wire metadata for
  integer, fixed-byte, bounded-byte, UTF-8, fixed-point, and boundary-float
  profiles, plus generated Rust, TypeScript, and manifest witnesses.
* Added checked Q32.32 addition, subtraction, negation, and multiplication APIs
  so geometry code can reject overflow instead of consuming saturated
  intermediates.
* Added deterministic `FixedMat2`, `FixedMat3`, and `FixedMat4` matrix
  primitives with row-major layout, checked multiplication, `determinant()`, and
  `try_inverse()` APIs.
* Added deterministic `FixedAffine2` and `FixedAffine3` affine transform
  primitives with `checked_transform_point()`, `checked_transform_vector()`,
  `checked_mul_affine()`, and `try_inverse()` APIs.
* Added deterministic seeded property-test corpora for Q32.32 raw/order
  invariants, vector algebra identities, query symmetry and bounds, and mesh
  quantization round trips.

### Changed

* Bumped the publishable Bunny workspace crates to `0.6.0`; regenerated contract
  witnesses now identify the released generator as `bunny-wesley/0.6.0`.
* Reworked `docs/MATH_GEOMETRY_CAPABILITY_MAP.md` into a prose-led planning
  reference with compact tables for navigation and issue anchors.
* Added explicit release cut policy and cut gates to `ROADMAP.md`, including
  must-ship, may-slip, and not-included boundaries for the planned release
  train, and refreshed `docs/BEARING.md` through the `v0.6.0` release cut and
  next `v0.7.0` sequence.
* Ray intersection queries now return `None` when checked intermediate
  arithmetic overflows, rather than accepting saturated Q32.32 values as valid
  geometric hits.
* `scripts/publish-crates.sh publish` now refuses dirty worktrees
  unconditionally; `ALLOW_DIRTY=1` is limited to local `verify` and `dry-run`
  diagnostics.
* Removed global `clippy::module_name_repetitions` and
  `clippy::must_use_candidate` allowances after auditing that the workspace
  passes without them.

### Fixed

* `bunny-wesley` now rejects schema type names reserved for generated helper
  types instead of emitting Rust duplicate type items or TypeScript interface
  merges.
* `bunny-wesley` now rejects field-level `@bunnyScalarProfile` directives until
  field override semantics are implemented, instead of silently omitting them
  from generated witnesses.
* Repo-respect fixture repositories now disable commit signing during tests so
  the gate does not depend on the contributor's local GPG configuration.
* Repo-respect receipt coverage now includes deleted and typechanged paths,
  validates staged receipt contents from the Git index, rejects placeholder-only
  receipt sections, and enforces receipt trailers across non-merge branch
  commits in the full gate; the repo-respect topic records the evidence as
  `RR-TP-003` through `RR-TP-009`.
* Repo-respect branch commit validation now checks only commits on the PR side
  of the merge base, uses shared sanitized Git subprocess helpers, and rejects
  receipt sections whose only apparent content is prose field names or HTML
  comments; the repo-respect topic records the evidence as `RR-TP-004`,
  `RR-TP-005`, `RR-TP-010`, and `RR-TP-011`.
* `FixedMat2::try_inverse` now divides off-diagonal entries before negating
  them, so minimum raw values can still invert when the divided inverse entry is
  representable.
* `FixedMat3::try_inverse` and `FixedMat4::try_inverse` now divide negative
  cofactors before negating them, so minimum raw cofactors can still invert when
  the divided inverse entry is representable.
* Affine inverse computation now applies the inverse linear transform before
  negating translation, so minimum raw translations can still invert when the
  scaled inverse translation is representable.
* Historical goalpost evidence now distinguishes retired `ci.yml` anchors from
  the current Code Dojo workflow.

## [0.5.0] - 2026-06-19

### Added

* Rust Code Standards Editor's Edition docs, Numeric Constitution, Sensei's
  Wisdom, Code Dojo docs, repo-local Git hooks, and repo-respect receipt
  scaffolding.
* Code Dojo local and CI enforcement scripts for source-shape policy,
  deterministic test receipts, formatting, Clippy, tests, and WASM checks.
* Deterministic receipt integration tests and crate README/package metadata
  needed by the new standards gate.
* Validating Q32.32 float ingress through `FixedQ32_32::try_from_f32`,
  `TryFrom<f32>`, and the raw `fixed_q32_32::try_from_f32` helper.
* Math and geometry capability map covering Bunny's owned surface, non-goals,
  missing deterministic math layers, SIMD policy, and recommended build order.
* Planned post-v0.4.0 roadmap release train with GitHub milestones, goalpost
  trackers, and slice issue references.

### Changed

* `FixedQ32_32` now keeps its raw field private, derives `Hash`, exposes
  `raw()` as the canonical raw accessor, and keeps `to_raw()` as a compatibility
  alias.
* Float-to-fixed geometry ingress now rejects finite values outside the Q32.32
  range instead of allowing them to saturate silently.
* Replaced the old quality CI workflow with `.github/workflows/code-dojo.yml`.
* Root and crate manifests now inherit the workspace lint baseline from the new
  standards pack.
* Rust policy checks now run through the `xtask` AST-backed Code Dojo checker
  plus strict package-scoped Clippy enforcement instead of regex source scans.
* Code Dojo now scans tracked and untracked nonignored Rust files in full-gate
  mode and no longer exposes rollout skip knobs for Cargo, deterministic
  receipts, or WASM checks.
* `ROADMAP.md` now reserves `v0.5.0` for this standards and numeric-law release,
  and shifts the planned math and geometry feature train to `v0.6.0` onward.
* `docs/BEARING.md` now avoids branch and pull-request tracking, leaving live
  work state to GitHub while keeping durable release posture in the repo.
* Front-door signposts now describe the current workspace crate surface,
  generator command, release posture, and future math train without claiming
  shipped crates or volatile PR state as planned work.
* Dependency policy is now part of Code Dojo through `cargo deny check`.
  Duplicate transitive-version findings from the current `wesley-core` graph
  remain visible cargo-deny warnings rather than hidden skip exemptions.
* Refactored broadphase, codec, numeric, query, mesh, and generated contract
  code until the full Code Dojo and headless WASM gates pass.

### Fixed

* crates.io publication recovery now tolerates registry propagation delays and
  rate-limit responses while publishing workspace crates in dependency order.
* Generated contract witnesses now report the `bunny-wesley/0.5.0` generator
  identifier used by this release.

### Removed

* Removed the local issue generator in favor of GitHub as the backlog source of
  truth.

## [0.4.0] - 2026-06-16

### Added

* 16-bit integer coordinate quantization mapping for 3D vertices relative to an AABB boundary (`bunny-mesh`).
* Memory-stable, zero-allocation index buffer layouts with validation rules for 16-bit and 32-bit triangle indices (`bunny-mesh`).
* Cryptographic SHA-256 content-addressable hashing for mesh vertex and index buffers (`bunny-mesh`).
* Zero-copy binary PLY and OBJ text parser contracts in `bunny-codec`, with
  borrowed mesh views and Stanford Bunny fixture regressions.
* Zero-allocation OBJ vertex and triangle iterators in `bunny-codec` for
  forward full-mesh traversal without quadratic indexed-access scans.
* Captured GP2 witness table with repo-truth anchors for each completed file
  format adapter claim.
* GP3 Bunny-native compressed mesh decoder in `bunny-codec`, including
  `decode_compressed_mesh`, a zero-allocation borrowed `CompressedMesh` view,
  `CompressedIndexWidth`, typed compressed triangle variants, and explicit
  malformed-input errors.
* Canonical compressed triangle fixture bytes plus width-16, width-32,
  malformed-input, native allocation, and WASM-compatible decoder regressions.
* crates.io release automation that verifies publishable package archives and
  publishes all public Bunny crates in dependency order when a GitHub Release is
  published.

### Changed

* Raised the workspace Rust toolchain contract and CI pin to Rust 1.96.0.
* `Aabb3` to `FixedAabb3` conversion now rejects non-finite coordinates and
  inverted float bounds before fixed-point quantization.
* Mesh hashes now include quantization bounds so identical quantized buffers under different AABBs produce distinct verification IDs.
* `Ray3` to `FixedRay3` conversion now rejects non-finite origin and direction
  coordinates before fixed-point canonicalization.
* `Sphere3` to `FixedSphere3` conversion now rejects non-finite centers plus
  non-finite and negative radii before fixed-point quantization.
* BVH traversal now returns explicit errors for malformed node and primitive
  index buffers instead of panicking.
* `bunny-codec` now rejects non-finite OBJ/PLY vertex coordinates and
  out-of-bounds binary PLY face indices before returning borrowed mesh views.
* `bunny-codec` now rejects duplicate or late PLY `format` directives and
  classifies non-triangle PLY polygon payloads before generic trailing-data
  checks.
* `bunny-codec` now handles extreme OBJ float exponents without panicking and
  preserves finite OBJ coordinates with very large decimal mantissas.
* The GP3 compressed profile records its allocation contract explicitly: accepted
  decoding borrows raw payload byte sections and exposes typed checked accessors,
  rather than unsafely reinterpreting arbitrary bytes as typed slices.
* The GP3 compressed decoder now classifies oversized declared payload lengths
  against the canonical profile length before host pointer-width-dependent slice
  checks.
* The workspace crate version now matches the `v0.4.0` release tag, and
  internal crate dependencies carry crates.io version requirements for publish.

## [0.3.0] - 2026-06-13

### Added

* Memory-stable, zero-allocation flat array-backed bounding volume hierarchy (BVH) tree builder.
* SAH (Surface Area Heuristic) split selection solver for optimal tree building.
* Stack-based, deterministic tree traversal solvers for AABB overlap and ray intersection queries.
* Multi-axis Sweep-and-Prune broadphase collision solver with dynamic optimal axis selection.
* Zero-allocation Sweep-and-Prune active overlap pair generator with stable lexicographical index sorting.

## [0.2.0] - 2026-06-12

### Added

* `FixedRay3`, `FixedAabb3`, and `FixedSphere3` bounding volumes defined using fixed-point coordinate structures inside `bunny-geom`.
* Compile-time normalized vector wrappers `FixedUnitVec2` and `FixedUnitVec3` to enforce normalization invariants.
* Ray-Sphere, Ray-AABB, and Ray-Triangle (Möller-Trumbore) deterministic query intersection solvers in `bunny-query`.
* Point-to-Triangle, Segment-to-Segment, and AABB-to-Sphere closest point and minimum distance query solvers in `bunny-query`.

## [0.1.1] - 2026-06-12

### Added

* AST parser mappings to dynamically resolve custom `@bunnyScalarProfile` schema directives in `bunny-wesley` instead of hardcoded strings.
* Saturation-checked mathematical division `FixedQ32_32::checked_div` returning `Option<FixedQ32_32>` for mathematical division guards.
* Q32.32 vector boundary-condition and coordinate saturation verification suites.
* Headless WebAssembly unit testing suite executing inside Node.js using `wasm-pack test`.

## [0.1.0] - 2026-06-12

### Added

* Type-safe `FixedQ32_32` newtype wrapper for deterministic fixed-point math profiles.
* Addition, subtraction, multiplication, division, negation, and assignment operators for `FixedQ32_32` with Ties-to-Even rounding and saturation.
* Deterministic integer square root `FixedQ32_32::sqrt` via a software-defined digit-by-digit binary algorithm.
* Type-safe deterministic fixed-point vectors `FixedVec2` and `FixedVec3` inside `bunny-linalg` with arithmetic operators and dot/cross product utilities.
* Double-width boundary mapping `From`/`Into` conversions between DTO float vectors (`Vec2`, `Vec3`) and fixed-point vectors.
* Strict Rust development rules via `CODE_STANDARDS.md` and crate linter denials.
* Cross-platform GitHub Actions CI suite verifying Ubuntu, macOS, and Windows determinism, plus WebAssembly checks.
* Independent `README.md` layouts for all 5 workspace crates.
* Long-term developmental `ROADMAP.md` mapping versions, goalposts, and slices.
* Repository signposts `VISION.md`, `BEARING.md`, `PROCESS.md`, and `TESTING.md` defining standard workflows and testing rules.
