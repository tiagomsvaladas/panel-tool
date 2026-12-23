use crate::backend::simulation::panel::Panel;
use crate::backend::structs::vector2::Vector2;

/// Normalized data object, holds the collocation/node points of its boundary.
/// Promised invariants:
/// Leading edge at (0, 0), Trailing edge at (1, 0)
/// The first and last nodes should be equal. (Closed trailing edge);
/// Winding order should be counter-clockwise:
/// Trailing edge -> upper surface -> leading edge -> lower surface -> trailing edge;
/// Number of points > MIN_POINTS
#[derive(Debug, Default)]
pub struct NormalizedAirfoil {
    // Collocation points
    pts: Box<[Vector2]>,

    panels: Box<[Panel]>,
}

impl NormalizedAirfoil {
    pub const MIN_POINTS: usize = 4;

    /// Doesn't check invariants or normalized, for internal safe program generators only.
    pub fn new(pts: impl Into<Box<[Vector2]>>) -> Self {
        let pts = pts.into();

        let panels = Self::generate_panels(pts.as_ref());

        Self { pts, panels, }
    }

    /// Auxiliary function to create the panel array with cached values for storing and reuse.
    #[must_use]
    fn generate_panels(pts: &[Vector2]) -> Box<[Panel]> {
        let num_panels = pts.len() - 1;
        let mut panels: Vec<Panel> = Vec::with_capacity(num_panels);

        let ptr = panels.as_mut_ptr();

        // Create panels
        (0..num_panels).for_each(|i| unsafe { *ptr.add(i) = Panel::new(pts[i], pts[i + 1]) });

        unsafe {
            panels.set_len(num_panels);
        }

        panels.into_boxed_slice()
    }

    /// Return the number of boundary points.
    pub fn num_points(&self) -> usize {
        self.pts.len()
    }

    /// Return immutable slice to the points.
    pub fn points(&self) -> &[Vector2] {
        &self.pts
    }

    pub fn panels(&self) -> &[Panel] {
        &self.panels
    }
}
