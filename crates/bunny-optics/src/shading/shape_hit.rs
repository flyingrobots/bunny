//! The surface hit of an analytic shape: `bunny-shape-surface-hit/1`.

use bunny_linalg::{FixedUnitVec3, FixedVec3};
use bunny_query::TraceRay;

use super::hit::SurfaceHit;
use super::refusal::SecondaryRayError;

/// The versioned name of [`SurfaceHit::from_shape`]'s rule. Any change to an output bit of the
/// functions it names is a new version.
pub const SHAPE_SURFACE_HIT_ID: &str = "bunny-shape-surface-hit/1";

/// How many raw units a shape hit's start point moves from the hit point.
pub const SHAPE_START_STEPS: i64 = 8;

impl SurfaceHit {
    /// The hit of `ray` on an analytic shape at `point`, with the shape's unit outward normal
    /// `normal` there. Not implemented yet: always `None`.
    #[must_use]
    #[expect(clippy::missing_const_for_fn, reason = "a stub until the rule is implemented")]
    pub fn from_shape(point: FixedVec3, normal: FixedUnitVec3, ray: &TraceRay) -> Option<Self> {
        let _ = (point, normal, ray);
        None
    }

    /// The diagnostic path of [`Self::from_shape`]. Not implemented yet: always refuses.
    ///
    /// # Errors
    ///
    /// [`SecondaryRayError::StartOutsideTraceDomain`], always, until implemented.
    #[expect(clippy::missing_const_for_fn, reason = "a stub until the rule is implemented")]
    pub fn try_from_shape(
        point: FixedVec3,
        normal: FixedUnitVec3,
        ray: &TraceRay,
    ) -> Result<Self, SecondaryRayError> {
        let _ = (normal, ray);
        Err(SecondaryRayError::StartOutsideTraceDomain { start: point })
    }
}
