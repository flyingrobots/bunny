//! The surface hit of an analytic shape: `bunny-shape-surface-hit/1`.
//!
//! A shape kernel (a sphere, a disc, a cylinder) gives a hit distance and a unit outward
//! normal, but no exact plane to test a start point against as a triangle's has. So the start
//! point moves a fixed number of raw units, along the triangle rule's step, far enough to cover
//! the rounding of the hit point. See `docs/topics/optics/README.md#shape-surface-hits`.

use bunny_linalg::{FixedUnitVec3, FixedVec3};
use bunny_query::{TraceRay, TRACE_COORD_LIMIT_RAW};

use super::frame::ShadingFrame;
use super::hit::{dominant_step, within, SurfaceHit};
use super::refusal::SecondaryRayError;
use super::wide::{dot, narrow, pick, wide};

/// The versioned name of [`SurfaceHit::from_shape`]'s rule. Any change to an output bit of the
/// functions it names is a new version.
pub const SHAPE_SURFACE_HIT_ID: &str = "bunny-shape-surface-hit/1";

/// How many raw units a shape hit's start point moves from the hit point, along one axis: 8.
///
/// The floored distance and `point_at`'s rounding leave the hit point within
/// `|d_i| + 1/2` raw units of the exact hit on each axis; 8 steps along the facing normal's
/// largest component carry it more than `8 / sqrt(3) - sqrt(3) / 2` (above 3.75) raw units
/// past the tangent plane, enough that no ray from it meets a sphere it starts outside at a
/// distance below 2 raw units (`docs/topics/optics/README.md#shape-surface-hits`).
pub const SHAPE_START_STEPS: i64 = 8;

impl SurfaceHit {
    /// The hit of `ray` on an analytic shape at `point`, where the shape's unit outward normal
    /// is `normal`: for a sphere, `point_at(ray, hit.distance)` and `hit.normal()` of the
    /// `SphereHit` that `ray.hit_sphere` returned. Contract `bunny-shape-surface-hit/1`
    /// ([`SHAPE_SURFACE_HIT_ID`]).
    ///
    /// **Facing.** The hit faces the outside exactly when `d . n <= 0`, exact in raw units,
    /// with `d` the ray's direction and `n` the normal; its frame is `ShadingFrame::new(n)`,
    /// and [`ShadingFrame::flipped`] of it when the hit faces the inside. Within the rounding
    /// of `n` of a tangent ray this can differ from the kernel's face; the start point is on
    /// the side this rule chose either way.
    ///
    /// **Start point.** With `e` one raw unit along the axis of the facing normal's largest
    /// component magnitude (the lowest axis on a tie), with that component's sign, the start
    /// point of every secondary ray is `point + 8 e` ([`SHAPE_START_STEPS`]), and a refracted
    /// ray starts at `point - 8 e`. Query them with a minimum distance of zero.
    ///
    /// Returns `None` when the start point is outside the trace domain, exactly when
    /// [`Self::try_from_shape`] returns an error.
    #[must_use]
    pub fn from_shape(point: FixedVec3, normal: FixedUnitVec3, ray: &TraceRay) -> Option<Self> {
        Self::try_from_shape(point, normal, ray).ok()
    }

    /// The diagnostic path of [`Self::from_shape`]: the same hit, with the reason for a
    /// refusal.
    ///
    /// # Errors
    ///
    /// [`SecondaryRayError::StartOutsideTraceDomain`] when a coordinate of the start point has
    /// a magnitude of at least `TRACE_COORD_LIMIT_RAW` (clamped to `i64` in the error).
    pub fn try_from_shape(
        point: FixedVec3,
        normal: FixedUnitVec3,
        ray: &TraceRay,
    ) -> Result<Self, SecondaryRayError> {
        let outward = wide(normal.into_inner());
        // Direction components are at most 2^32 + 1 raw and the normal's about 2^32: exact.
        let front_face = dot(wide(ray.direction()), outward) <= 0;
        let facing = if front_face { outward } else { outward.map(|c| -c) };
        let (hit, step) = (wide(point), dominant_step(facing));
        let steps = i128::from(SHAPE_START_STEPS);
        let start = [0, 1, 2].map(|i| pick(hit, i) + steps * pick(step, i));
        if !within(start, u128::from(TRACE_COORD_LIMIT_RAW.unsigned_abs())) {
            return Err(SecondaryRayError::StartOutsideTraceDomain { start: narrow(start) });
        }
        let frame = ShadingFrame::new(normal);
        let frame = if front_face { frame } else { frame.flipped() };
        Ok(Self::shape(narrow(start), frame, facing, front_face))
    }
}
