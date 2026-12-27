use volun_core::{Algorithm, Seed, ShareCode, SquareGrid};
use wasm_bindgen::prelude::*;

use crate::{Maze, options, walls};

/// A grid that waits for an algorithm or for its walls. It can make many mazes.
#[wasm_bindgen]
#[derive(Debug)]
pub struct MazeBuilder {
    pub(crate) grid: SquareGrid,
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

    /// Makes a maze from its walls, in the layout that `Maze.walls` gives.
    ///
    /// A wall between two cells must be in the bytes of both, and the border
    /// must be closed. The maze does not need a way to the exit.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when there is not one byte for each cell, when the walls
    /// do not fit, and when the entry or the exit is not in the grid.
    #[wasm_bindgen(js_name = fromWalls)]
    pub fn from_walls(
        &self,
        walls: &[u8],
        #[wasm_bindgen(unchecked_optional_param_type = "WallsOptions")] options: &JsValue,
    ) -> Result<Maze, JsError> {
        let mut maze = walls::maze(self.grid, walls)?;
        if let Some(entry) = options::cell(options, "entry")? {
            maze.set_entry(entry)?;
        }
        if let Some(exit) = options::cell(options, "exit")? {
            maze.set_exit(exit)?;
        }
        Ok(Maze { maze })
    }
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
