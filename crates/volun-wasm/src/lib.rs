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
//! [`Maze::dynamic`] gives a maze that changes over time. It counts ticks, and
//! the page decides how long a tick lasts.
//!
//! ```js
//! const moving = maze.dynamic();
//! moving.rotate({ every: 60, x: 5, y: 5, size: 5, turn: "clockwise" });
//! const warned = moving.announce(20);
//! const changed = moving.tick();
//! ```

mod dynamic;
mod flow;
mod number;
mod options;
#[cfg(test)]
mod testing;
mod walls;

pub use dynamic::DynamicMaze;

use volun_core::{Algorithm, Seed, ShareCode, SquareGrid};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const GENERATE_OPTIONS: &str = r"
/** What decides the maze, besides its size and its algorithm. */
export interface GenerateOptions {
  /** A whole number from 0. Above `Number.MAX_SAFE_INTEGER` it must be a bigint. */
  seed: number | bigint;
  /** The percent of dead ends that become loops, from 0 to 100. Without it, 0. */
  braid?: number;
}
";

/// A maze that is made, ready to be drawn.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Maze {
    maze: volun_core::Maze<SquareGrid>,
}

/// A grid that waits for an algorithm. It can make many mazes.
#[wasm_bindgen]
#[derive(Debug)]
pub struct MazeBuilder {
    grid: SquareGrid,
}

#[wasm_bindgen]
impl Maze {
    /// Starts a maze on a grid of square cells.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when a side is not a whole number or is zero, and when
    /// the grid has too many cells.
    pub fn square(
        #[wasm_bindgen(unchecked_param_type = "number")] width: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "number")] height: &JsValue,
    ) -> Result<MazeBuilder, JsError> {
        let grid = SquareGrid::new(side(width)?, side(height)?)?;
        Ok(MazeBuilder { grid })
    }

    /// Returns the number of columns.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn width(&self) -> u32 {
        self.maze.grid().width()
    }

    /// Returns the number of rows.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn height(&self) -> u32 {
        self.maze.grid().height()
    }

    /// Returns the place of the entry in the buffer of the walls.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn entry(&self) -> u32 {
        self.maze.entry().value()
    }

    /// Returns the place of the exit in the buffer of the walls.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn exit(&self) -> u32 {
        self.maze.exit().value()
    }

    /// Returns the walls of every cell, in one buffer.
    ///
    /// There is one byte for each cell, row by row. The cell at column `x` and
    /// row `y` is at `y * width + x`. A bit that is set is a wall: 1 is up, 2 is
    /// right, 4 is down and 8 is left. The border counts as a wall, and a wall
    /// between two cells is in the bytes of both.
    ///
    /// Each call makes a new buffer, so keep it instead of asking for it in each
    /// frame.
    #[must_use]
    pub fn walls(&self) -> Vec<u8> {
        walls::walls(&self.maze)
    }

    /// Returns how hard the maze is, from 0 to 100.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn difficulty(&self) -> Option<u8> {
        self.maze.metrics().difficulty()
    }

    /// Returns the way to `target` from every cell, in one buffer.
    ///
    /// The value of each cell is the next cell on the shortest way. The target,
    /// and a cell that has no way to it, have their own place. Many walkers can
    /// use the same buffer.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the target is not a cell of the grid.
    #[wasm_bindgen(js_name = flowField)]
    pub fn flow_field(
        &self,
        #[wasm_bindgen(unchecked_param_type = "number")] target: &JsValue,
    ) -> Result<Vec<u32>, JsError> {
        flow::flow_field(&self.maze, target)
    }

    /// Returns a maze that starts as this one and changes over time.
    ///
    /// This maze does not change with it. The seed decides the random choices of
    /// the rules, and it is 0 when it is not given.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the seed is not a whole number of 64 bits.
    pub fn dynamic(
        &self,
        #[wasm_bindgen(unchecked_optional_param_type = "DynamicOptions")] options: &JsValue,
    ) -> Result<DynamicMaze, JsError> {
        let seed = options::seed(options, "seed")?;
        Ok(DynamicMaze::new(self.maze.clone(), seed))
    }
}

#[wasm_bindgen]
impl MazeBuilder {
    /// Makes a maze. The same algorithm and seed always give the same one.
    ///
    /// The names of the algorithms are the ones of the share codes, such as
    /// `wilson` or `depth-first`.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the algorithm is not known, when the seed is not a
    /// whole number of 64 bits, and when the braid is not from 0 to 100.
    pub fn generate(
        &self,
        algorithm: &str,
        #[wasm_bindgen(unchecked_param_type = "GenerateOptions")] options: &JsValue,
    ) -> Result<Maze, JsError> {
        let algorithm = Algorithm::from_name(algorithm)
            .ok_or_else(|| JsError::new(&unknown_algorithm(algorithm)))?;
        let seed = Seed::new(options::whole(options, "seed")?);
        let braid = options::percent(options, "braid")?;
        let (width, height) = (self.grid.width(), self.grid.height());
        let code = ShareCode::new(algorithm, width, height, seed, braid);
        Ok(Maze {
            maze: code.build()?,
        })
    }
}

fn side(value: &JsValue) -> Result<u32, JsError> {
    number::whole(value)
        .and_then(|side| u32::try_from(side).ok())
        .ok_or_else(|| JsError::new("a side of the grid must be a whole number of 32 bits"))
}

fn unknown_algorithm(name: &str) -> String {
    let names: Vec<_> = Algorithm::ALL
        .iter()
        .map(|algorithm| algorithm.name())
        .collect();
    format!(
        "unknown algorithm {name:?}, use one of: {}",
        names.join(", ")
    )
}
