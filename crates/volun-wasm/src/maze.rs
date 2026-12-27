use volun_core::{CellId, Grid, Lock, Seed, SquareGrid};
use wasm_bindgen::prelude::*;

use crate::arguments::{cell, pairs, side};
use crate::{DynamicMaze, MazeBuilder, flow, number, options, walls};

/// A maze that is made, ready to be drawn.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Maze {
    pub(crate) maze: volun_core::Maze<SquareGrid>,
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

    /// Opens the wall between two cells that touch.
    ///
    /// The cells are places in the buffer of the walls. A buffer that was asked
    /// for before does not change, so ask for a new one.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the cells do not touch. The maze does not change.
    pub fn open(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    ) -> Result<(), JsError> {
        Ok(self.maze.open(cell(a)?, cell(b)?)?)
    }

    /// Closes the wall between two cells that touch.
    ///
    /// It can cut the way to the exit. A cell that has no way to the target has
    /// its own place in `flowField`.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the cells do not touch. The maze does not change.
    pub fn close(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    ) -> Result<(), JsError> {
        Ok(self.maze.close(cell(a)?, cell(b)?)?)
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

    /// Returns the way from every cell to the nearest of `targets`.
    ///
    /// It is as `flowField`, for a maze with several exits. A cell at the same
    /// distance of two targets goes to the one that comes first.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when a target is not a cell of the grid.
    #[wasm_bindgen(js_name = flowFieldToNearest)]
    pub fn flow_field_to_nearest(&self, targets: &[u32]) -> Result<Vec<u32>, JsError> {
        flow::flow_field_to_nearest(&self.maze, targets)
    }

    /// Opens passages at random until every cell can be reached.
    ///
    /// The passages that are open stay, and the new ones make no loop. The walls
    /// of `fixed` are never opened. They are pairs of cells that touch, one after
    /// the other: `[0, 1, 5, 6]` is the wall between 0 and 1 and the one between
    /// 5 and 6.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when a cell has no pair, when two cells do not touch,
    /// when the seed is not a whole number of 64 bits, and when the fixed walls
    /// cut a cell off. The maze does not change.
    pub fn fill(
        &mut self,
        fixed: &[u32],
        #[wasm_bindgen(unchecked_param_type = "SeedOptions")] options: &JsValue,
    ) -> Result<(), JsError> {
        let fixed: Vec<_> = pairs(fixed)?.collect();
        let seed = Seed::new(options::whole(options, "seed")?);
        self.maze.fill(&fixed, seed)?;
        Ok(())
    }

    /// Returns as many routes between two cells as there can be that do not meet.
    ///
    /// The routes come one after the other in one buffer. Each one starts with
    /// the cell `from` and ends with the cell `to`, and they share no other cell.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when a cell is not in the grid.
    pub fn routes(
        &self,
        #[wasm_bindgen(unchecked_param_type = "number")] from: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "number")] to: &JsValue,
    ) -> Result<Vec<u32>, JsError> {
        let (from, to) = (self.inside(from)?, self.inside(to)?);
        let routes = self.maze.routes(from, to);
        Ok(routes.iter().flatten().map(|cell| cell.value()).collect())
    }

    /// Chooses `count` doors on the way to the exit, each with its key.
    ///
    /// Each one is three numbers: the two cells of the door and the cell of its
    /// key. They come in the order a person finds them, every key is needed, and
    /// the maze can always be solved. The maze does not change.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the count or the seed is not a whole number, and
    /// when the maze has fewer passages that can have a door.
    #[wasm_bindgen(js_name = placeLocks)]
    pub fn place_locks(
        &self,
        #[wasm_bindgen(unchecked_param_type = "number")] count: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "SeedOptions")] options: &JsValue,
    ) -> Result<Vec<u32>, JsError> {
        let count = number::whole_32(count)
            .ok_or_else(|| JsError::new("the count of doors must be a whole number from 0"))?;
        let seed = Seed::new(options::whole(options, "seed")?);
        let locks = self.maze.place_locks(count as usize, seed)?;
        Ok(locks
            .iter()
            .flat_map(|lock| [lock.door().0, lock.door().1, lock.key()])
            .map(CellId::value)
            .collect())
    }

    /// Returns whether a person can reach the exit with these doors and keys.
    ///
    /// The locks are as the ones of `placeLocks`, and they can be placed by hand.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when a lock does not have its three numbers.
    #[wasm_bindgen(js_name = canBeSolvedWith)]
    pub fn can_be_solved_with(&self, locks: &[u32]) -> Result<bool, JsError> {
        let (locks, rest) = locks.as_chunks::<3>();
        if !rest.is_empty() {
            return Err(JsError::new(
                "each lock must be the two cells of its door and the one of its key",
            ));
        }
        let locks: Vec<_> = locks
            .iter()
            .map(|lock| lock.map(CellId::new))
            .map(|[a, b, key]| Lock::new((a, b), key))
            .collect();
        Ok(self.maze.can_be_solved_with(&locks))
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

impl Maze {
    fn inside(&self, value: &JsValue) -> Result<CellId, JsError> {
        let cell = cell(value)?;
        if !self.maze.grid().contains(cell) {
            return Err(JsError::new("the cell must be in the grid"));
        }
        Ok(cell)
    }
}
