/// How big the thing that is built from data may be.
///
/// A grid whose size comes from outside, such as a share code or a JSON file,
/// could ask for more memory than a machine has. The same goes for the size of
/// an image. Everything that is made from that kind of data takes these limits,
/// and the default is safe. Whoever trusts
/// the source can ask for a different limit on purpose.
///
/// ```
/// use volun_core::{Limits, SquareGrid};
///
/// assert!(SquareGrid::new(4096, 4096).is_ok());
/// assert!(SquareGrid::new(5000, 5000).is_err());
///
/// let more = Limits::new().with_max_cells(100_000_000);
/// assert!(SquareGrid::with_limits(5000, 5000, more).is_ok());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Limits {
    cells: u32,
    pixels: u32,
    states: u32,
}

impl Limits {
    /// The most cells that a grid may have by default, a grid of 4096 by 4096.
    pub const DEFAULT_MAX_CELLS: u32 = 1 << 24;

    /// The most pixels that an image may have by default, 8192 by 8192.
    pub const DEFAULT_MAX_PIXELS: u32 = 1 << 26;

    /// The most states that a search may look at by default, about four million.
    pub const DEFAULT_MAX_STATES: u32 = 1 << 22;

    /// Creates the default limits.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            cells: Self::DEFAULT_MAX_CELLS,
            pixels: Self::DEFAULT_MAX_PIXELS,
            states: Self::DEFAULT_MAX_STATES,
        }
    }

    /// Changes the most cells that a grid may have.
    ///
    /// A `CellId` cannot hold more than `u32::MAX` cells, so a bigger limit
    /// makes no difference.
    #[must_use]
    pub const fn with_max_cells(self, max_cells: u32) -> Self {
        Self {
            cells: max_cells,
            ..self
        }
    }

    /// Changes the most pixels that an image may have.
    #[must_use]
    pub const fn with_max_pixels(self, max_pixels: u32) -> Self {
        Self {
            pixels: max_pixels,
            ..self
        }
    }

    /// Changes the most states that a search may look at.
    ///
    /// A state is a place of the person and of everything that can be moved, as
    /// in a puzzle with levers.
    #[must_use]
    pub const fn with_max_states(self, max_states: u32) -> Self {
        Self {
            states: max_states,
            ..self
        }
    }

    /// Returns the most cells that a grid may have.
    #[must_use]
    pub const fn max_cells(self) -> u32 {
        self.cells
    }

    /// Returns the most pixels that an image may have.
    #[must_use]
    pub const fn max_pixels(self) -> u32 {
        self.pixels
    }

    /// Returns the most states that a search may look at.
    #[must_use]
    pub const fn max_states(self) -> u32 {
        self.states
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_a_grid_of_4096_by_4096() {
        assert_eq!(Limits::new().max_cells(), 16_777_216);
        assert_eq!(Limits::DEFAULT_MAX_CELLS, 4096 * 4096);
        assert_eq!(Limits::default(), Limits::new());
    }

    #[test]
    fn the_default_is_an_image_of_8192_by_8192() {
        assert_eq!(Limits::new().max_pixels(), 67_108_864);
        assert_eq!(Limits::DEFAULT_MAX_PIXELS, 8192 * 8192);
    }

    #[test]
    fn the_most_pixels_can_be_changed() {
        let limits = Limits::new().with_max_pixels(100);
        assert_eq!(limits.max_pixels(), 100);
        assert_eq!(limits.max_cells(), Limits::DEFAULT_MAX_CELLS);
        assert_eq!(Limits::new().max_pixels(), Limits::DEFAULT_MAX_PIXELS);
    }

    #[test]
    fn the_most_states_can_be_changed() {
        let limits = Limits::new().with_max_states(100);
        assert_eq!(limits.max_states(), 100);
        assert_eq!(limits.max_cells(), Limits::DEFAULT_MAX_CELLS);
        assert_eq!(Limits::new().max_states(), Limits::DEFAULT_MAX_STATES);
    }

    #[test]
    fn the_most_cells_can_be_changed() {
        let limits = Limits::new().with_max_cells(100);
        assert_eq!(limits.max_cells(), 100);
        assert_eq!(Limits::new().max_cells(), Limits::DEFAULT_MAX_CELLS);
    }
}
