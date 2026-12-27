//! The changes that a maze can have.

mod doors;
mod permutation;
mod rotation;
mod set_wall;
mod shift;
mod shift_origin;

pub use doors::Doors;
pub use rotation::{Rotation, Turn};
pub use set_wall::SetWall;
pub use shift::{Line, Shift, Way};
pub use shift_origin::ShiftOrigin;
