//! The surface hit of an analytic shape, `bunny-shape-surface-hit/1`
//! (`docs/topics/optics/README.md#shape-surface-hits`): where its secondary rays start, checked
//! on sphere hits of every admitted radius against the sphere kernel and against an exact
//! rational oracle, the start point's bound against the exact hit point, and its light sample
//! and bounce against a triangle hit with the same point and frame.
//!
//! Oracles. The hand-derived case is worked out in its comments. The sphere cases use the
//! sphere segment oracle of `docs/topics/optics/test-plan.md`: the sign of the exact quadratic
//! `g(m) = |2^32 (s - c) + D m|^2 - 2^64 r^2` in the shared big integers, which shares no
//! arithmetic with `hit_sphere`. The bounds they check (OPTICS-REQ-181 to -183) were stated in
//! the test plan before these tests existed. The triangle comparison builds its triangle hit
//! through the existing path (`TriangleSurface`, `hit_triangle`, `SurfaceHit::new`).

use std::cmp::Ordering;
use std::hash::{BuildHasher, Hasher};

use bunny_linalg::{FixedUnitVec3, FixedVec3};
use bunny_num::fixed_q32_32::ONE_RAW;
use bunny_num::FixedQ32_32;
use bunny_optics::{
    point_at, DielectricBoundary, DielectricScatter, DirectionalLight, SecondaryRayError,
    ShadingFrame, SurfaceHit, TriangleSurface, SHAPE_START_STEPS, SHAPE_SURFACE_HIT_ID,
};
use bunny_query::{TraceRay, TraceSphere, TraceTriangle};
use wasm_bindgen_test::wasm_bindgen_test;

// Only the signed big integers of the shared oracle module are used here.
#[allow(dead_code)]
mod exact;

use exact::Signed;

const ONE: i64 = ONE_RAW;
const LIMIT: i64 = 1 << 40;
const MAX: FixedQ32_32 = FixedQ32_32::from_raw(i64::MAX);
const SHAPE_HIT_TEST_SEED: u64 = 0x5EED_0421_5A9E_0001;
/// The smallest radius for which OPTICS-REQ-183 promises an inside start point.
const INSIDE_RADIUS: i64 = 256;

type Raw3 = [i64; 3];
type Wide3 = [i128; 3];

fn fixed(raw: i64) -> FixedQ32_32 {
    FixedQ32_32::from_raw(raw)
}

fn vec3(raw: Raw3) -> FixedVec3 {
    FixedVec3::new(fixed(raw[0]), fixed(raw[1]), fixed(raw[2]))
}

fn raw3(v: FixedVec3) -> Raw3 {
    [v.x.raw(), v.y.raw(), v.z.raw()]
}

fn wide(v: Raw3) -> Wide3 {
    v.map(i128::from)
}

fn dot(a: Wide3, b: Wide3) -> i128 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(raw: Raw3) -> FixedUnitVec3 {
    FixedUnitVec3::new(vec3(raw)).expect("a nonzero vector")
}

fn ray(origin: Raw3, direction: Raw3) -> TraceRay {
    TraceRay::new(vec3(origin), vec3(direction)).expect("a valid trace ray")
}

/// The refracted ray of an equal-index boundary, whose origin is the far-side start point.
fn far_ray(hit: &SurfaceHit, incoming: &TraceRay) -> Option<TraceRay> {
    let boundary = DielectricBoundary::new(fixed(ONE), fixed(ONE)).expect("valid indices");
    match hit.dielectric_scatter(incoming, &boundary, fixed(0))? {
        DielectricScatter::Refracted(sample) => Some(*sample.ray()),
        DielectricScatter::Reflected(_) => None,
    }
}

/// Hand-derived (OPTICS-TP-350). The step is `SHAPE_START_STEPS = 8` raw units along the facing
/// normal's dominant axis (the lowest on a tie), toward the facing side; the far-side start
/// point is 8 raw units the other way.
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_350_hand_derived_shape_hits_start_eight_raw_units_off_the_surface() {
    assert_eq!(SHAPE_SURFACE_HIT_ID, "bunny-shape-surface-hit/1");
    assert_eq!(SHAPE_START_STEPS, 8);
    let unit_sphere = TraceSphere::new(vec3([0; 3]), fixed(ONE)).expect("a sphere");

    // From (0, 0, 4) along -z the near root is exactly 3: point (0, 0, 1), normal +z,
    // d . n = -2^64 < 0, so the hit faces the outside and steps along +z.
    let down = ray([0, 0, 4 * ONE], [0, 0, -ONE]);
    let hit = down.hit_sphere(&unit_sphere, fixed(0), MAX).expect("a hit");
    let point = point_at(&down, hit.distance).expect("representable");
    assert_eq!((raw3(point), hit.normal()), ([0, 0, ONE], FixedUnitVec3::UNIT_Z));
    let shape = SurfaceHit::from_shape(point, hit.normal(), &down).expect("a start point");
    assert_eq!(raw3(shape.point()), [0, 0, ONE + 8]);
    assert_eq!(shape.frame(), ShadingFrame::new(FixedUnitVec3::UNIT_Z));
    assert!(shape.front_face());
    let refracted = far_ray(&shape, &down).expect("equal indices refract");
    assert_eq!(raw3(refracted.origin()), [0, 0, ONE - 8]);

    // From the centre along +x the far root is exactly 1: point (1, 0, 0), normal +x,
    // d . n = 2^64 > 0, so the hit faces the inside and steps along -x.
    let out = ray([0; 3], [ONE, 0, 0]);
    let hit = out.hit_sphere(&unit_sphere, fixed(0), MAX).expect("a hit");
    let point = point_at(&out, hit.distance).expect("representable");
    let shape = SurfaceHit::from_shape(point, hit.normal(), &out).expect("a start point");
    assert_eq!(raw3(shape.point()), [ONE - 8, 0, 0]);
    assert_eq!(shape.frame(), ShadingFrame::new(FixedUnitVec3::UNIT_X).flipped());
    assert!(!shape.front_face());

    // Three equal components tie: the lowest axis, x. y and z tie: y. A negative dominant
    // component steps toward minus.
    let toward_origin = ray([ONE; 3], [-ONE; 3]);
    let tied = SurfaceHit::from_shape(vec3([0; 3]), unit([ONE, ONE, ONE]), &toward_origin);
    assert_eq!(raw3(tied.expect("a start point").point()), [8, 0, 0]);
    let tied = SurfaceHit::from_shape(vec3([0; 3]), unit([0, ONE, ONE]), &toward_origin);
    assert_eq!(raw3(tied.expect("a start point").point()), [0, 8, 0]);
    let up = ray([0, 0, -ONE], [0, 0, ONE]);
    let below = SurfaceHit::from_shape(vec3([0; 3]), FixedUnitVec3::NEG_UNIT_Z, &up);
    assert_eq!(raw3(below.expect("a start point").point()), [0, 0, -8]);

    // d . n = 0 faces the outside.
    let along = ray([-ONE, 0, 0], [ONE, 0, 0]);
    let tangent = SurfaceHit::from_shape(vec3([0; 3]), FixedUnitVec3::UNIT_Z, &along);
    let tangent = tangent.expect("a start point");
    assert!(tangent.front_face());
    assert_eq!(raw3(tangent.point()), [0, 0, 8]);

    // The domain is |coordinate| < 2^40 raw: 2^40 - 8 + 8 is outside, 2^40 - 9 + 8 inside.
    let edge = ray([LIMIT - 1, 0, 0], [-ONE, 0, 0]);
    let refused = vec3([LIMIT - 8, 0, 0]);
    assert_eq!(SurfaceHit::from_shape(refused, FixedUnitVec3::UNIT_X, &edge), None);
    assert_eq!(
        SurfaceHit::try_from_shape(refused, FixedUnitVec3::UNIT_X, &edge),
        Err(SecondaryRayError::StartOutsideTraceDomain { start: vec3([LIMIT, 0, 0]) })
    );
    let inside = SurfaceHit::from_shape(vec3([LIMIT - 9, 0, 0]), FixedUnitVec3::UNIT_X, &edge);
    assert_eq!(raw3(inside.expect("a start point").point()), [LIMIT - 1, 0, 0]);
}

/// `SplitMix64`: a seeded source of full 64-bit draws, which keeps its seed for messages.
struct Seeds {
    seed: u64,
    state: u64,
}

impl Seeds {
    const fn new(seed: u64) -> Self {
        Self { seed, state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `low..=high`.
    fn range(&mut self, low: i64, high: i64) -> i64 {
        let span = i128::from(high) - i128::from(low) + 1;
        let offset = i128::from(self.next()) % span;
        i64::try_from(i128::from(low) + offset).expect("inside the range")
    }

    fn triple(&mut self, bound: i64) -> Raw3 {
        [self.range(-bound, bound), self.range(-bound, bound), self.range(-bound, bound)]
    }
}

/// Where a ray leaves a shape hit, and on which side of the sphere it must stay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// The start point of an outside-facing hit: outside, no hit up to 2 raw (OPTICS-REQ-182).
    OutsideStart,
    /// The far-side start point of an inside-facing hit: outside, none up to 1 raw.
    OutsideFar,
    /// An inside start point (radius at least 256 raw): inside, no exit up to 1 raw.
    Inside,
}

impl Side {
    /// The largest parameter, in raw units, up to which the ray stays on its side.
    const fn reach(self) -> i64 {
        match self {
            Self::OutsideStart => 2,
            Self::OutsideFar | Self::Inside => 1,
        }
    }
}

/// A point a secondary ray leaves from, the sphere, and the directions to check from it.
#[derive(Debug)]
struct Start {
    side: Side,
    point: Raw3,
    centre: Raw3,
    radius: i64,
    directions: Vec<Raw3>,
}

/// A sphere hit as the kernel reports it, and the shape hit built from it.
struct SphereCase {
    centre: Raw3,
    radius: i64,
    incoming: TraceRay,
    distance: i64,
    /// The kernel's face: the near root (`true`) or the far root.
    front: bool,
    shape: SurfaceHit,
}

/// The radius octave `0..=39` of a radius.
fn octave(radius: i64) -> usize {
    usize::try_from(radius.ilog2()).expect("a small octave")
}

impl Seeds {
    /// A sphere hit: the radius from `2^b` to `2^(b + 1) - 1` for a seeded `b` in
    /// `min_octave..=39` (so up to `2^40 - 1`, the largest admitted), and a ray from outside
    /// toward a point inside it, or from a point inside it along a seeded direction. `None`
    /// when the draw leaves the trace domain, misses, or lands within 16 raw units of the
    /// domain's bound.
    fn sphere_case(&mut self, from_inside: bool, min_octave: i64) -> Option<SphereCase> {
        let bits = self.range(min_octave, 39);
        let radius = (1_i64 << bits) + self.range(0, (1_i64 << bits) - 1);
        let centre = self.triple((LIMIT - 1 - radius) / 2);
        let inner = self.triple(radius / 2);
        let target = [0, 1, 2].map(|i| centre[i] + inner[i]);
        let (origin, toward) = if from_inside {
            (target, self.triple(ONE))
        } else {
            let reach = (radius << self.range(1, 8)).min(LIMIT - 1);
            let offset = self.triple(reach);
            let outside = dot(wide(offset), wide(offset)) > i128::from(radius).pow(2);
            let origin = [0, 1, 2].map(|i| centre[i] + offset[i]);
            if !outside {
                return None;
            }
            (origin, [0, 1, 2].map(|i| target[i] - origin[i]))
        };
        let largest = i128::from(toward.iter().map(|c| c.abs()).max().filter(|m| *m > 0)?);
        let length = i128::from(self.range(ONE / 2, ONE));
        let direction = toward.map(|c| i64::try_from(i128::from(c) * length / largest).ok());
        let incoming = TraceRay::new(vec3(origin), vec3(direction.map(|c| c.unwrap_or(0))))?;
        let sphere = TraceSphere::new(vec3(centre), fixed(radius)).ok()?;
        let hit = incoming.hit_sphere(&sphere, fixed(0), MAX)?;
        let point = point_at(&incoming, hit.distance)?;
        if raw3(point).iter().any(|c| c.abs() >= LIMIT - 16) {
            return None;
        }
        let shape = SurfaceHit::from_shape(point, hit.normal(), &incoming)
            .unwrap_or_else(|| panic!("seed {:#x}: from_shape refused {hit:?}", self.seed));
        let (distance, front) = (hit.distance.raw(), hit.front_face);
        Some(SphereCase { centre, radius, incoming, distance, front, shape })
    }

    /// Directions on the side of `frame`'s normal (`sign` 1) or opposite it (`sign` -1): one
    /// from the cosine map, two uniform over the hemisphere and one within `2^-20` to `2^-12`
    /// of grazing. Each has `sign (D . n) > 0`, exact, with `n` the frame's normal.
    fn directions(&mut self, frame: &ShadingFrame, sign: i128) -> Vec<Raw3> {
        let normal = wide(raw3(frame.normal()));
        let sample = [self.range(0, ONE - 1), self.range(0, ONE - 1)].map(fixed);
        let cosine = raw3(frame.cosine_direction(sample).expect("a unit-square sample"));
        let mut found = vec![cosine.map(|c| c * i64::try_from(sign).expect("a sign"))];
        for _ in 0..2 {
            let uniform = self.triple(ONE);
            let side = dot(wide(uniform), normal).signum() * sign;
            if side != 0 {
                found.push(uniform.map(|c| c * i64::try_from(side).expect("a sign")));
            }
        }
        let (a, b) = (i128::from(self.range(-ONE, ONE)), i128::from(self.range(-ONE, ONE)));
        let lift = sign * i128::from(1_i64 << self.range(12, 20));
        let [t, s] = [frame.tangent(), frame.bitangent()].map(|v| wide(raw3(v)));
        let graze = [0, 1, 2].map(|i| (a * t[i] + b * s[i] + lift * normal[i]) >> 33);
        if dot(graze, normal) * sign > 0 {
            found.push(graze.map(|c| i64::try_from(c).expect("below 2^32")));
        }
        found
    }

    /// The starts of seeded sphere hits: `cases` outside-facing and `cases` inside-facing hits.
    fn starts(&mut self, cases: usize) -> Vec<Start> {
        let mut starts = Vec::new();
        for from_inside in [false, true] {
            for _ in 0..cases {
                let Some(case) = self.sphere_case(from_inside, 0) else { continue };
                starts.extend(self.starts_of(&case));
            }
        }
        starts
    }

    /// The start points of one hit that OPTICS-REQ-182 and -183 cover, with directions.
    fn starts_of(&mut self, case: &SphereCase) -> Vec<Start> {
        let frame = case.shape.frame();
        let large = case.radius >= INSIDE_RADIUS;
        let near_side = if case.shape.front_face() { Side::OutsideStart } else { Side::Inside };
        let far_side = if case.shape.front_face() { Side::Inside } else { Side::OutsideFar };
        let far = far_ray(&case.shape, &case.incoming).map(|r| raw3(r.origin()));
        let mut found = Vec::new();
        for (side, point, sign) in
            [(near_side, Some(raw3(case.shape.point())), 1), (far_side, far, -1)]
        {
            let Some(point) = point.filter(|_| side != Side::Inside || large) else { continue };
            let mut directions = self.directions(&frame, sign);
            directions.extend(toward_centre(point, case.centre));
            found.push(Start { side, point, centre: case.centre, radius: case.radius, directions });
        }
        found
    }
}

/// The direction from `point` straight at `centre`, its largest component exactly 1.0: the
/// least clearance an outside start point has, at the longest direction for its normal. `None`
/// at the centre.
fn toward_centre(point: Raw3, centre: Raw3) -> Option<Raw3> {
    let toward = [0, 1, 2].map(|i| i128::from(centre[i]) - i128::from(point[i]));
    let largest = toward.iter().map(|c| c.abs()).max().filter(|m| *m > 0)?;
    Some(toward.map(|c| i64::try_from(c * i128::from(ONE) / largest).expect("at most 1.0")))
}

/// `g(m) = |2^32 (s - c) + D m|^2 - 2^64 r^2` for the sphere `(c, r)`, exact: negative inside
/// the sphere, zero on it.
fn g((centre, radius): (Raw3, i64), start: Raw3, direction: Raw3, m: i64) -> Signed {
    let component = |i: usize| {
        ((i128::from(start[i]) - i128::from(centre[i])) << 32)
            + i128::from(direction[i]) * i128::from(m)
    };
    let radius = i128::from(radius);
    (0..3).fold(Signed::product(-radius, radius, 64), |sum, i| {
        sum.add(&Signed::product(component(i), component(i), 0))
    })
}

/// The sphere segment oracle: whether every point at a parameter `0..=reach` raw units is
/// strictly on `side`'s side of the sphere.
fn stays_on_side(start: &Start, direction: Raw3) -> bool {
    let (ball, reach) = ((start.centre, start.radius), start.side.reach());
    let at = |m: i64| g(ball, start.point, direction, m);
    if start.side == Side::Inside {
        return at(0).sign() == Ordering::Less && at(reach).sign() == Ordering::Less;
    }
    let at_start = at(0);
    if at_start.sign() != Ordering::Greater {
        return false;
    }
    let offset = [0, 1, 2].map(|i| (i128::from(start.point[i]) - i128::from(ball.0[i])) << 32);
    let (a, b) = (dot(wide(direction), wide(direction)), dot(offset, wide(direction)));
    if b >= 0 {
        return true; // `g` grows from its start: its vertex is at m <= 0.
    }
    if -b >= a * i128::from(reach) {
        return at(reach).sign() == Ordering::Greater; // Falls all the way.
    }
    // The minimum `g(0) - b^2 / a`, times `a`.
    let minimum = Signed::new(a).mul(&at_start).add(&Signed::product(b, b, 0).negated());
    minimum.sign() == Ordering::Greater
}

/// The kernel's check: `hit_sphere` from the start point reports no hit with a distance below
/// the side's reach (`t_max = reach - 1` raw, since distances are floored).
fn kernel_finds_nothing(start: &Start, direction: Raw3) -> bool {
    let sphere = TraceSphere::new(vec3(start.centre), fixed(start.radius)).expect("a sphere");
    let leaving = ray(start.point, direction);
    leaving.hit_sphere(&sphere, fixed(0), fixed(start.side.reach() - 1)).is_none()
}

/// Checks every direction of `starts` with `check`, and that every side and (for outside
/// starts) every radius octave from 1 raw unit to `2^40 - 1` is reached.
fn check_starts(seed: u64, starts: &[Start], sides: &[Side], check: fn(&Start, Raw3) -> bool) {
    let mut octaves = [0_usize; 40];
    let mut directions = 0_usize;
    for start in starts.iter().filter(|s| sides.contains(&s.side)) {
        for direction in &start.directions {
            assert!(check(start, *direction), "seed {seed:#x}: {start:?}, direction {direction:?}");
            directions += 1;
        }
        octaves[octave(start.radius)] += 1;
    }
    let found = format!("seed {seed:#x}: {directions} directions, per octave {octaves:?}");
    assert!(directions >= 2_000, "too few directions: {found}");
    for side in sides {
        assert!(starts.iter().any(|s| s.side == *side), "no {side:?} start: {found}");
    }
    let first = if sides.contains(&Side::Inside) { octave(INSIDE_RADIUS) } else { 0 };
    assert!(octaves.iter().skip(first).all(|n| *n >= 4), "an octave is missing: {found}");
    println!("{sides:?}: {found}");
}

/// Builds `cases` hits of each face from `seed`.
fn seeded_starts(seed: u64, cases: usize) -> Vec<Start> {
    Seeds::new(seed).starts(cases)
}

/// OPTICS-REQ-182, by the sphere kernel itself.
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_351_the_sphere_kernel_finds_no_hit_near_an_outside_start() {
    let starts = seeded_starts(SHAPE_HIT_TEST_SEED, 1_200);
    check_starts(SHAPE_HIT_TEST_SEED, &starts, &[Side::OutsideStart], kernel_finds_nothing);
}

/// OPTICS-REQ-182, by the sphere segment oracle.
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_352_the_exact_oracle_finds_no_point_on_the_sphere_near_an_outside_start() {
    let starts = seeded_starts(SHAPE_HIT_TEST_SEED, 1_200);
    check_starts(SHAPE_HIT_TEST_SEED, &starts, &[Side::OutsideStart], stays_on_side);
}

/// OPTICS-REQ-183, by the sphere kernel itself.
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_353_the_sphere_kernel_finds_no_hit_at_distance_zero_from_either_far_or_inside_start() {
    let starts = seeded_starts(SHAPE_HIT_TEST_SEED, 1_200);
    let sides = [Side::OutsideFar, Side::Inside];
    check_starts(SHAPE_HIT_TEST_SEED, &starts, &sides, kernel_finds_nothing);
}

/// OPTICS-REQ-183, by the sphere segment oracle.
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_354_the_exact_oracle_keeps_far_and_inside_starts_on_their_side() {
    let starts = seeded_starts(SHAPE_HIT_TEST_SEED, 1_200);
    let sides = [Side::OutsideFar, Side::Inside];
    check_starts(SHAPE_HIT_TEST_SEED, &starts, &sides, stays_on_side);
}

/// OPTICS-TP-351 to -354 from a seed drawn per run, printed in every failure message; rerun a
/// failure with it as `SHAPE_HIT_TEST_SEED`. (On `wasm32-unknown-unknown` the standard
/// library's hash keys are fixed, so there the seed is the same every run.)
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_355_both_oracles_agree_from_a_fresh_seed() {
    // dojo: allow unordered-container -- RandomState only draws this per-run seed, printed on failure
    let seed = std::collections::hash_map::RandomState::new().build_hasher().finish();
    let starts = seeded_starts(seed, 1_200);
    let all = [Side::OutsideStart, Side::OutsideFar, Side::Inside];
    check_starts(seed, &starts, &all, kernel_finds_nothing);
    check_starts(seed, &starts, &all, stays_on_side);
}

/// Whether the exact root the kernel reported, near or far, is in `distance..distance + 1`
/// raw: with `g(m) = a m^2 + 2 b m + c` and `q = b^2 - a c`, the near root is
/// `(-b - sqrt q) / a` and the far root `(-b + sqrt q) / a`.
fn root_is_bracketed(case: &SphereCase) -> bool {
    let (origin, direction) = (raw3(case.incoming.origin()), raw3(case.incoming.direction()));
    let offset = [0, 1, 2].map(|i| (i128::from(origin[i]) - i128::from(case.centre[i])) << 32);
    let (a, b) = (dot(wide(direction), wide(direction)), dot(offset, wide(direction)));
    let at_origin = g((case.centre, case.radius), origin, direction, 0);
    let q = Signed::product(b, b, 0).add(&Signed::new(a).mul(&at_origin).negated());
    let at = |m: i64| Signed::product(a, i128::from(m), 0).add(&Signed::new(b));
    let (low, high) = (at(case.distance), at(case.distance + 1));
    // `low <= sqrt q` is `low <= 0 or low^2 <= q`; `high > sqrt q` is `high > 0 and high^2 > q`.
    let square_cmp = |v: &Signed| v.mul(v).add(&q.negated()).sign();
    if case.front {
        // -low >= sqrt q and -high < sqrt q.
        low.sign() != Ordering::Greater
            && square_cmp(&low) != Ordering::Less
            && (high.sign() == Ordering::Greater || square_cmp(&high) == Ordering::Less)
    } else {
        (low.sign() != Ordering::Greater || square_cmp(&low) != Ordering::Greater)
            && high.sign() == Ordering::Greater
            && square_cmp(&high) == Ordering::Greater
    }
}

/// How far `point` is beyond `|D_i| / 2^32 + 1/2` raw on each axis from the exact point at a
/// parameter of `m` raw units, in units of `2^-32` raw (zero when within).
fn excess(point: Raw3, incoming: &TraceRay, m: i64) -> Wide3 {
    let (o, d) = (raw3(incoming.origin()), raw3(incoming.direction()));
    [0, 1, 2].map(|i| {
        let off =
            ((i128::from(point[i]) - i128::from(o[i])) << 32) - i128::from(d[i]) * i128::from(m);
        (off.abs() - i128::from(d[i]).abs() - (1 << 31)).max(0)
    })
}

/// OPTICS-REQ-181: the bound is derived from the rounding of each case (the floored distance
/// and `point_at`), checked at both ends of the exact root's bracket, hence at the root.
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_356_the_start_points_lie_within_the_derived_bound_of_the_exact_hit() {
    let mut seeds = Seeds::new(SHAPE_HIT_TEST_SEED ^ 0x0181);
    let (mut checked, mut worst) = (0_usize, 0_i128);
    for case in 0..3_000 {
        let Some(hit) = seeds.sphere_case(case % 2 == 1, 0) else { continue };
        let context = format!("seed {:#x}, case {case}, radius {}", seeds.seed, hit.radius);
        assert!(root_is_bracketed(&hit), "{context}: the root is not bracketed");
        let far = far_ray(&hit.shape, &hit.incoming).map(|r| raw3(r.origin()));
        for point in [Some(raw3(hit.shape.point())), far].into_iter().flatten() {
            let ends = [hit.distance, hit.distance + 1].map(|m| excess(point, &hit.incoming, m));
            let axes = (0..3).filter(|&i| ends.iter().any(|e| e[i] > 0)).count();
            let largest = ends.iter().flatten().copied().max().unwrap_or(0);
            assert!(axes <= 1, "{context}: {point:?} beyond |d_i| + 1/2 on {axes} axes: {ends:?}");
            assert!(largest <= 8 << 32, "{context}: {point:?} beyond the bound by {largest}");
            worst = worst.max(largest);
            checked += 1;
        }
    }
    assert!(checked >= 4_000, "only {checked} points checked");
    println!(
        "{checked} points; largest excess over |d_i| + 1/2: {worst} / 2^32 raw (bound 8 * 2^32)"
    );
}

impl Seeds {
    /// A triangle at a scale from `2^8` to `2^36` raw, centre within `2^38` of the origin.
    fn triangle(&mut self) -> [Raw3; 3] {
        let bound = 1_i64 << self.range(8, 36);
        let centre = self.triple(1 << 38);
        let mut corner = || {
            let offset = self.triple(bound);
            [0, 1, 2].map(|i| centre[i] + offset[i])
        };
        [corner(), corner(), corner()]
    }

    /// A directional light whose largest component is exactly 1.0.
    fn light(&mut self) -> DirectionalLight {
        let mut toward = self.triple(ONE);
        let axis = usize::try_from(self.range(0, 2)).expect("an axis");
        toward[axis] = if self.range(0, 1) == 0 { ONE } else { -ONE };
        DirectionalLight::new(vec3(toward), [fixed(ONE); 3]).expect("a valid light")
    }
}

/// The exact facing plane normal of `vertices`: `(v1 - v0) x (v2 - v0)`, negated for a back face.
fn facing_plane(vertices: [Raw3; 3], front: bool) -> Wide3 {
    let edge =
        |k: usize| [0, 1, 2].map(|i| i128::from(vertices[k][i]) - i128::from(vertices[0][i]));
    let (a, b) = (edge(1), edge(2));
    let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    if front {
        n
    } else {
        n.map(|c| -c)
    }
}

/// OPTICS-REQ-184: a shape hit built from a triangle hit's point and unit normal, against the
/// triangle hit that starts where it starts (the triangle and ray translated by the difference).
#[wasm_bindgen_test(unsupported = test)]
fn optics_tp_357_light_samples_and_bounces_equal_a_triangle_hit_with_the_same_point_and_normal() {
    let mut seeds = Seeds::new(SHAPE_HIT_TEST_SEED ^ 0x0184);
    let (mut compared, mut lights_compared, mut disagreeing_sides) = (0_usize, 0_usize, 0_usize);
    for case in 0..2_000 {
        let context = format!("seed {:#x}, case {case}", seeds.seed);
        let vertices = seeds.triangle();
        let (origin, toward) = (seeds.triple(LIMIT / 2), seeds.triple(ONE));
        let Some(triangle) =
            TraceTriangle::new(vec3(vertices[0]), vec3(vertices[1]), vec3(vertices[2]))
        else {
            continue;
        };
        let Some(surface) = TriangleSurface::new(&triangle) else { continue };
        let centre = [0, 1, 2].map(|i| (vertices[0][i] + vertices[1][i] + vertices[2][i]) / 3);
        let aim = [0, 1, 2].map(|i| centre[i] - origin[i] + toward[i] / (1 << 12));
        let largest = aim.iter().map(|c| c.abs()).max().filter(|m| *m > 0).unwrap_or(1);
        let direction = aim.map(|c| {
            i64::try_from(i128::from(c) * i128::from(ONE) / i128::from(largest)).expect("small")
        });
        let Some(incoming) = TraceRay::new(vec3(origin), vec3(direction)) else { continue };
        let Some(hit) = incoming.hit_triangle(&triangle, fixed(0), MAX) else { continue };
        let Some(triangle_hit) = SurfaceHit::new(&surface, &incoming, &hit) else { continue };
        let normal = FixedUnitVec3::try_from_unit(surface.frame().normal()).expect("a unit normal");
        let point = point_at(&incoming, hit.distance).expect("representable");
        let shape = SurfaceHit::from_shape(point, normal, &incoming)
            .unwrap_or_else(|| panic!("{context}: from_shape refused"));
        if shape.front_face() != hit.front_face {
            disagreeing_sides += 1; // A grazing hit: the rounded normal sees the other face.
            continue;
        }
        let shift = [0, 1, 2].map(|i| raw3(shape.point())[i] - raw3(triangle_hit.point())[i]);
        let moved = vertices.map(|v| [0, 1, 2].map(|i| v[i] + shift[i]));
        let moved_origin = [0, 1, 2].map(|i| origin[i] + shift[i]);
        let moved_triangle = TraceTriangle::new(vec3(moved[0]), vec3(moved[1]), vec3(moved[2]))
            .expect("inside the domain");
        let moved_ray = ray(moved_origin, direction);
        let moved_surface = TriangleSurface::new(&moved_triangle).expect("not degenerate");
        let moved_hit = moved_ray.hit_triangle(&moved_triangle, fixed(0), MAX).expect("a hit");
        let twin = SurfaceHit::new(&moved_surface, &moved_ray, &moved_hit).expect("a start point");
        assert_eq!(
            (twin.point(), twin.frame(), twin.front_face()),
            (shape.point(), shape.frame(), shape.front_face()),
            "{context}: the twin is not at the same point"
        );
        let plane = facing_plane(moved, hit.front_face);
        let facing = wide(raw3(shape.frame().normal()));
        for _ in 0..4 {
            let light = seeds.light();
            let toward_light = wide(raw3(light.toward_light()));
            if (dot(plane, toward_light) > 0) != (dot(facing, toward_light) > 0) {
                continue; // The band within the rounding of n, outside OPTICS-REQ-184.
            }
            assert_eq!(
                shape.light_sample(&light),
                twin.light_sample(&light),
                "{context}: {light:?}"
            );
            let sample = [seeds.range(0, ONE - 1), seeds.range(0, ONE - 1)].map(fixed);
            assert_eq!(shape.bounce_ray(sample), twin.bounce_ray(sample), "{context}: {sample:?}");
            lights_compared += 1;
        }
        compared += 1;
    }
    let found = format!("{compared} hits, {lights_compared} lights, {disagreeing_sides} grazing");
    assert!(compared >= 500 && lights_compared >= 2_000, "too few comparisons: {found}");
    assert!(disagreeing_sides * 100 <= compared, "too many grazing hits: {found}");
    println!("{found}");
}
