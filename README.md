# Bunny

![Bunny project mascot](./bunny.jpg)

**Deterministic math, geometry, spatial query, broadphase, and mesh tools for
Rust graphics projects.**

Bunny is a lightweight, open-source Rust workspace for graphics-adjacent
primitives that need repeatable, bit-for-bit behavior across supported native
and WebAssembly targets.

It provides fixed-point scalar math, validated geometry types, deterministic ray
and closest-point queries, broadphase acceleration structures, quantized mesh
layouts, zero-copy mesh decoders, and schema-generated contract types. It does
not try to be a renderer, game engine, physics engine, editor framework,
database, or application runtime.

Named after the Stanford Bunny 3D test model, Bunny exists so downstream tools
can share the same geometry and mesh logic without inheriting each other's app
behavior.

## Why Bunny?

Graphics, simulation, and editor code often needs answers that stay identical
across machines. Tiny floating-point differences can change a ray hit, reorder a
collision candidate, perturb a mesh hash, or make a deterministic replay drift
from one target to another.

Bunny's answer is deliberately conservative:

- canonical math uses `FixedQ32_32`, a signed Q32.32 fixed-point type;
- float ingress and egress happen at explicit, validated boundaries;
- geometry constructors reject malformed shapes instead of normalizing surprises;
- golden-vector tests lock down exact raw outputs;
- native and WebAssembly quality gates run the same deterministic contract.

The goal is not to make every operation fast at any cost. The goal is to make
the result auditable, portable, and boring in the best way: the same input should
produce the same observable output on every supported target.

## Latest Release

`v0.8.0` is the latest release on crates.io, building on `v0.7.1`. In
`bunny-num`, it introduces the finite IEEE 754 binary64 profile
`bunny.binary64.finite/v1` (bounded lossless decimal literal parsing, exact
classification, canonical formatting, and a language-neutral conformance
corpus) while lowering `bunny-num`'s MSRV to Rust `1.88`, alongside
`FixedAngle::tan()`, `bunny-lerp/1` (`inverse_lerp`, `remap`, `checked_clamp`),
and `bunny-ease/1` (back, circ, and bounce eases). Across the geometry,
linear-algebra, spatial, mesh, codec, and optics crates, it adds
`bunny-planar/1` 2D primitives, ray queries, and point-in-polygon
classification; exact geometric predicates (`bunny-predicates/1`),
separating-axis tests (`bunny-sat/1`), 3D shapes, frustum and plane
classification, and transform-aware bounds; unit quaternions
(`bunny-quaternion/1`), TRS transforms, unprojection, and Catmull-Rom splines
with conservative bounds; `#![no_std]` support for `bunny-linalg`,
`bunny-geom`, and `bunny-query`; uniform-grid broadphase and BVH refit; mesh
topology validation (`bunny-mesh-topology/1`); binary STL import and the Bunny
compressed mesh encoder; and an orthographic camera and directional-light
helpers. It also includes runnable examples, Code Dojo gate hardening, and
release-packaging fixes (`packaged-tests` archive exclusions and lockfile
lookup for `bunny-codec` and `bunny-wesley`).

See [CHANGELOG.md](CHANGELOG.md) for release notes and the [GitHub issues and milestones](https://github.com/flyingrobots/bunny/issues) for upcoming work. Bunny plans its work with Taskalisk, as [the process page](docs/PROCESS.md#planning-with-taskalisk) explains.

## What Bunny Provides

| Crate | What it does |
| --- | --- |
| `bunny-num` | Versioned deterministic numeric profiles: `FixedQ32_32` fixed-point math and `bunny.binary64.finite/v1` bounded decimal literal conversion and canonical formatting (`rust-version = "1.88"`). |
| `bunny-linalg` | Fixed-point 2D/3D vectors, unit-vector invariants, checked matrices, affine transforms, projection and look-at matrices, and viewport mapping. |
| `bunny-geom` | Validated rays, AABBs, spheres, and fixed/float conversion boundaries. |
| `bunny-query` | Deterministic ray intersections, closest-point solvers, and ray-tracing kernels. |
| `bunny-broadphase` | BVH construction (quartile and binned SAH builders), ray traversal (including closest-hit and any-hit, and a compact node layout), and sweep-and-prune broadphase pairs. |
| `bunny-mesh` | Quantized vertex layouts, triangle buffers, and stable mesh hashes. |
| `bunny-optics` | Deterministic pinhole camera that generates trace rays per pixel sample, a counter-based sample hash and stratified pixel sampler, diffuse shading for a one-bounce path tracer (normals, facing, secondary-ray starts, cosine-weighted bounces, a directional light and sky), and pixel-value math: exact sample accumulation, sRGB and linear tone curves, 8-bit and 16-bit codes. |
| `bunny-codec` | Zero-copy OBJ/PLY parsers and Bunny compressed mesh decoding. |
| `bunny-contract` | Generated Rust DTOs and schema/version witnesses. |
| `bunny-wesley` | Wesley-backed GraphQL schema lowering and Rust/TypeScript DTO generation. |

The workspace also includes `xtask`, the host-side automation package for
schema generation and Code Dojo quality gates.

## Quick Start

Install the crates you need. For a basic deterministic ray/AABB query:

```bash
cargo add bunny-num bunny-linalg bunny-geom bunny-query
```

```rust
use bunny_geom::{FixedAabb3, FixedRay3};
use bunny_linalg::FixedVec3;
use bunny_num::{fixed_q32_32::ONE_RAW, FixedQ32_32};
use bunny_query::ray_intersects_aabb;

fn fixed(units: i64) -> FixedQ32_32 {
    FixedQ32_32::from_raw(units * ONE_RAW)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let origin = FixedVec3::new(fixed(0), fixed(0), fixed(0));
    let direction = FixedVec3::new(fixed(1), fixed(0), fixed(0));

    let min = FixedVec3::new(fixed(2), fixed(-1), fixed(-1));
    let max = FixedVec3::new(fixed(4), fixed(1), fixed(1));

    let ray = FixedRay3::try_new(origin, direction)?;
    let aabb = FixedAabb3::try_new(min, max)?;

    if let Some((enter, exit)) = ray_intersects_aabb(&ray, &aabb) {
        println!("hit from raw t={} to {}", enter.raw(), exit.raw());
    }

    Ok(())
}
```

For broadphase traversal, mesh parsing, compressed mesh decoding, and contract
generation, start with the crate READMEs and the technical teardown.

## Project Shape

Bunny is intentionally a library workspace, not a framework.

It answers:

```text
What is the deterministic graphics, math, geometry, mesh, or contract operation?
```

It does not answer:

```text
What causal database events occurred?
What hardware renderer drew a frame?
What editor workflow is active?
What physics solver integrates this scene?
```

Those jobs belong to downstream systems. Bunny stays focused on the shared
primitives those systems can agree on.

## Ecosystem Context

Bunny is designed to sit underneath several related projects:

| Project | Role | Relationship |
| --- | --- | --- |
| [Echo](https://github.com/flyingrobots/echo) | Causal database and provenance engine. | Can wrap Bunny's deterministic geometry results as causal facts. |
| [Geordi](https://github.com/flyingrobots/geordi) | Deterministic rendering backend. | Can consume Bunny math, mesh, codec, and future optics primitives. |
| [jedit](https://github.com/flyingrobots/jedit) | Interactive editor and workspace interface. | Can build editor behavior on top of Bunny and Echo primitives. |
| [Wesley](https://github.com/flyingrobots/wesley) | GraphQL SDL to DTO compiler. | Provides the schema-lowering core extended by `bunny-wesley`. |

You do not need those projects to use Bunny. They are context for why the
library is strict about determinism and runtime neutrality.

## Contract Generation

Bunny owns its shared graphics schemas under `schemas/bunny`.

Regenerate checked-in DTO witnesses with:

```bash
cargo run --locked -p xtask -- generate
```

The generator emits:

- Rust DTOs at `crates/bunny-contract/src/generated/graphics.rs`;
- TypeScript DTOs at `generated/typescript/bunny-graphics.ts`;
- a manifest at `generated/bunny-graphics.manifest.json`;
- generated version witnesses that record Bunny and `wesley-core` versions;
- deterministic scalar-profile witnesses for generated Rust, TypeScript, and
  manifest consumers.

## Development Standards

Bunny's core crates deny unsafe code and are held to strict local gates. Code
Dojo combines formatting, Clippy, dependency policy, deterministic test receipts,
AST policy checks, workspace tests, and WebAssembly checks.

Useful starting points:

- [Code standards](CODE_STANDARDS.md)
- [Documentation guide](docs/README.md)
- [Code Dojo](docs/CODE_DOJO.md)
- [Testing guide](docs/TESTING.md)
- [Coordinate law](docs/topics/coordinate-law/)
- [ASCII PLY reader and decimal conversion](docs/topics/ascii-ply/)
- [Math and geometry capability map](docs/MATH_GEOMETRY_CAPABILITY_MAP.md)
- [Technical teardown](docs/TECHNICAL_TEARDOWN.md)
- [Process and planning](docs/PROCESS.md)
- [Agent instructions](AGENTS.md)

Current roadmap work includes matrices, transforms, quaternions, richer shape
coverage, collision/contact layers, visibility and ray-tracing primitives,
optics math, deterministic SIMD experiments, and stronger public examples.

## License

Apache-2.0.
