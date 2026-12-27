//! The bindings of Volun Forge for JavaScript.
//!
//! They are for web pages and games, which import them as the package
//! `@volun/forge`. A maze crosses from WebAssembly to JavaScript as one buffer,
//! so there is no call for each cell.
//!
//! ```js
//! import init, { Maze } from "@volun/forge";
//!
//! await init();
//! const maze = Maze.square(40, 30).generate("wilson", { seed: 42 });
//! const walls = maze.walls();
//! ```
//!
//! [`MazeBuilder::from_walls`] makes a maze that is drawn by hand, and
//! [`Maze::open`] and [`Maze::close`] move its walls.
//!
//! [`MazeBuilder::from_walls`] can also have a part of a maze, which
//! [`Maze::fill`] ends. [`Maze::place_locks`] adds doors with keys, and
//! [`Puzzle`] checks that a person who moves the walls is never locked in.
//!
//! [`Maze::dynamic`] gives a maze that changes over time. It counts ticks, and
//! the page decides how long a tick lasts.
//!
//! ```js
//! const moving = maze.dynamic();
//! moving.rotate({ every: 60, x: 5, y: 5, size: 5, turn: "clockwise" });
//! const warned = moving.announce(20);
//! const changed = moving.tick();
//! ```

mod arguments;
mod dynamic;
mod flow;
mod maze;
mod maze_builder;
mod number;
mod options;
mod puzzle;
#[cfg(test)]
mod testing;
mod walls;

pub use dynamic::DynamicMaze;
pub use maze::Maze;
pub use maze_builder::MazeBuilder;
pub use puzzle::{Puzzle, Trap};
