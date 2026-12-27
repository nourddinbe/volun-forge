//! The shapes of grid that a maze can be on.

mod hexagonal;
mod kind;
mod known;
mod polar;
mod shape;
mod size;
mod square;
mod toroidal;
mod triangular;

pub use hexagonal::HexagonalGrid;
pub use kind::GridKind;
pub(crate) use known::KnownGrid;
pub use polar::PolarGrid;
pub(crate) use shape::outline;
pub use shape::{Point, Segment, Shape};
pub use size::GridSize;
pub use square::{GridError, SquareGrid};
pub use toroidal::ToroidalGrid;
pub use triangular::TriangularGrid;
