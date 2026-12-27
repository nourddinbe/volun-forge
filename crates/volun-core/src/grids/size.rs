use std::fmt;

use crate::GridKind;

/// The size of the grid of a share code.
///
/// ```
/// use volun_core::GridSize;
///
/// let size = GridSize::Rectangle { width: 40, height: 30 };
/// assert_ne!(size, GridSize::Rings(12));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GridSize {
    /// The columns and the rows of every grid but the polar one.
    Rectangle {
        /// The number of columns.
        width: u32,
        /// The number of rows.
        height: u32,
    },
    /// The rings of a polar grid.
    Rings(u32),
}

impl GridSize {
    pub(crate) const fn fits(self, grid: GridKind) -> bool {
        matches!(grid, GridKind::Polar) == matches!(self, Self::Rings(_))
    }
}

impl fmt::Display for GridSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rectangle { width, height } => write!(formatter, "{width}x{height}"),
            Self::Rings(rings) => write!(formatter, "{rings}"),
        }
    }
}
