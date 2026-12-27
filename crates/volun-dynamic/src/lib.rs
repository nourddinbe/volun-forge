//! Mazes that change over time, with rules that say when.
//!
//! A [`DynamicMaze`] wraps a [`Maze`](volun_core::Maze) and a list of rules.
//! Each rule pairs a time, such as [`Every`], with a [`Mutation`] that changes
//! the maze. Each call to [`DynamicMaze::tick`] moves the clock and returns the
//! [`Event`]s of what changed.
//!
//! Time is counted in [`Ticks`], which have no length. The same maze, the same
//! seed and the same rules give the same changes at the same tick, so
//! [`DynamicMaze::announce`] can tell what will change in the next ticks.
//!
//! A [`Puzzle`] checks that a person who moves the walls is never locked in.
//!
//! ```
//! use volun_core::generators::DepthFirst;
//! use volun_core::{Maze, Seed, SquareGrid};
//! use volun_dynamic::DynamicMaze;
//!
//! let maze = Maze::generate(SquareGrid::new(6, 6)?, &DepthFirst, Seed::new(1))?;
//! let mut dynamic = DynamicMaze::new(maze, Seed::new(2));
//! assert!(dynamic.tick()?.is_empty());
//! assert_eq!(dynamic.now().value(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod announcement;
mod dynamic_maze;
mod event;
mod every;
mod guarantee;
mod guarantees;
mod mutation;
mod mutations;
mod puzzle;
mod ticks;

#[cfg(test)]
mod testing;

pub use announcement::Announcement;
pub use dynamic_maze::DynamicMaze;
pub use event::Event;
pub use every::Every;
pub use guarantee::Guarantee;
pub use guarantees::{Connected, Guarded, Protected, Solvable};
pub use mutation::Mutation;
pub use mutations::{Doors, Line, Rotation, SetWall, Shift, ShiftOrigin, Turn, Way};
pub use puzzle::{Lever, Pull, Puzzle, PuzzleError, Trap};
pub use ticks::Ticks;
