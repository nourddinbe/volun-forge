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

mod number;
mod walls;

use volun_core::{Algorithm, Percent, Seed, ShareCode, SquareGrid};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const GENERATE_OPTIONS: &str = r"
/** What decides the maze, besides its size and its algorithm. */
export interface GenerateOptions {
  /** A whole number from 0. Above `Number.MAX_SAFE_INTEGER` it must be a bigint. */
  seed: number | bigint;
}
";

#[wasm_bindgen]
extern "C" {
    /// The options of [`MazeBuilder::generate`], an object with a `seed`.
    #[wasm_bindgen(typescript_type = "GenerateOptions")]
    #[derive(Debug)]
    pub type GenerateOptions;

    #[wasm_bindgen(method, getter, structural, catch)]
    fn seed(this: &GenerateOptions) -> Result<JsValue, JsValue>;
}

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
    /// Throws an `Error` when the algorithm is not known, and when the seed is
    /// not a whole number of 64 bits.
    pub fn generate(&self, algorithm: &str, options: &GenerateOptions) -> Result<Maze, JsError> {
        let algorithm = Algorithm::from_name(algorithm)
            .ok_or_else(|| JsError::new(&unknown_algorithm(algorithm)))?;
        let seed = options
            .seed()
            .ok()
            .and_then(|seed| number::whole(&seed))
            .ok_or_else(|| JsError::new("the seed must be a whole number of 64 bits"))?;
        let (width, height) = (self.grid.width(), self.grid.height());
        let code = ShareCode::new(algorithm, width, height, Seed::new(seed), Percent::NONE);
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
