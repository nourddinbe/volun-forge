use volun_dynamic::{Doors, Lever};
use wasm_bindgen::prelude::*;

use crate::arguments::pairs;
use crate::{Maze, options};

#[wasm_bindgen(typescript_custom_section)]
const LEVER_OPTIONS: &str = r"
/** How the walls of a puzzle move. */
export interface LeverOptions {
  /** Whether they stay as the first pull leaves them. Without it, false. */
  once?: boolean;
  /**
   * The two cells of the wall that a person pushes, from one of its sides and
   * only while it is closed. Without it, they pull from any wall of the lever.
   */
  handle?: Uint32Array | [number, number];
}
";

/// Walls that a person moves, to check that nobody is locked in.
///
/// Each lever has the walls that move together. A person pulls it from a cell
/// that touches one of them, or only from its handle.
#[wasm_bindgen]
#[derive(Debug, Default)]
pub struct Puzzle {
    levers: Vec<Lever>,
}

/// A place where a person is locked in, and how to get there.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Trap {
    trap: volun_dynamic::Trap,
}

#[wasm_bindgen]
impl Puzzle {
    /// Creates a puzzle with no levers.
    #[wasm_bindgen(constructor)]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a lever, whose number is the next one from 0.
    ///
    /// The walls are pairs of cells that touch, one after the other, as in the
    /// rule `doors`. Each pull opens the ones that are closed and closes the
    /// open ones.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when a cell has no pair and when an option is not
    /// allowed. The lever is not added.
    #[wasm_bindgen(js_name = addLever)]
    pub fn add_lever(
        &mut self,
        walls: &[u32],
        #[wasm_bindgen(unchecked_optional_param_type = "LeverOptions")] options: &JsValue,
    ) -> Result<(), JsError> {
        let lever = Lever::new(Doors::new(pairs(walls)?));
        let lever = match options::wall(options, "handle")? {
            Some((a, b)) => lever.with_handle(a, b),
            None => lever,
        };
        let is_once = options::flag(options, "once")?;
        self.levers.push(if is_once { lever.once() } else { lever });
        Ok(())
    }

    /// Looks for a place with no way to the exit, the nearest one first.
    ///
    /// The person starts at the entry, walks and pulls the levers in any order.
    /// Returns nothing when nobody can be locked in. Each lever doubles the
    /// work, so check a level when it is made and not while it is played.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the cells of a wall do not touch, and when the
    /// maze and its levers have more than four million states.
    #[wasm_bindgen(js_name = findTrap)]
    pub fn find_trap(&self, maze: &Maze) -> Result<Option<Trap>, JsError> {
        let puzzle = volun_dynamic::Puzzle::new(self.levers.iter().cloned());
        Ok(puzzle.find_trap(&maze.maze)?.map(|trap| Trap { trap }))
    }
}

#[wasm_bindgen]
impl Trap {
    /// Returns the cell where the person is when the exit is lost.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn cell(&self) -> u32 {
        self.trap.cell().value()
    }

    /// Returns the pulls that lead there, in order.
    ///
    /// Each one is two numbers: the cell where the person stands and the number
    /// of the lever.
    #[wasm_bindgen(getter)]
    #[must_use]
    pub fn pulls(&self) -> Vec<u32> {
        self.trap
            .pulls()
            .iter()
            .flat_map(|pull| {
                [
                    pull.cell().value(),
                    u32::try_from(pull.lever()).unwrap_or(u32::MAX),
                ]
            })
            .collect()
    }
}
