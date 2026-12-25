use std::collections::BTreeSet;

use volun_core::{CellId, Maze, Rng, Seed, SquareGrid};
use volun_dynamic::{
    Announcement, Doors, Event, Every, Guarded, Line, Mutation, Rotation, Shift, Solvable, Ticks,
    Turn, Way,
};
use wasm_bindgen::prelude::*;

use crate::{number, options, walls};

// No rule of these bindings takes a random number, so the seed decides nothing.
const SEED: Seed = Seed::new(0);
const MAX_ANNOUNCED_TICKS: u64 = 10_000;

type LineOf = fn(u32) -> Line;

const TURNS: [(&str, Turn); 2] = [
    ("clockwise", Turn::Clockwise),
    ("counterclockwise", Turn::CounterClockwise),
];
const LINES: [(&str, LineOf); 2] = [("row", Line::Row), ("column", Line::Column)];
const WAYS: [(&str, Way); 2] = [("forward", Way::Forward), ("backward", Way::Backward)];

#[wasm_bindgen(typescript_custom_section)]
const RULE_OPTIONS: &str = r#"
/** When a rule runs. */
export interface RuleOptions {
  /** The ticks between two runs, from 1. It runs at the multiples of this number. */
  every: number;
}

/** A square sector that turns by a quarter. */
export interface RotateOptions extends RuleOptions {
  /** The column of the top left cell of the sector. */
  x: number;
  /** The row of the top left cell of the sector. */
  y: number;
  /** The cells on a side of the sector. */
  size: number;
  turn: "clockwise" | "counterclockwise";
}

/** A row or a column whose passages move by one place. */
export interface ShiftOptions extends RuleOptions {
  line: "row" | "column";
  /** The number of the row or the column, from 0. */
  index: number;
  /** Forward is to the right in a row and down in a column. */
  way: "forward" | "backward";
}
"#;

/// A maze that changes as ticks go by.
///
/// Each rule runs once every so many ticks. A change that would cut the way
/// from the entry to the exit is left out, so the maze can always be solved.
#[wasm_bindgen]
#[derive(Debug)]
pub struct DynamicMaze {
    maze: volun_dynamic::DynamicMaze<SquareGrid>,
}

impl DynamicMaze {
    pub(crate) fn new(maze: Maze<SquareGrid>) -> Self {
        Self {
            maze: volun_dynamic::DynamicMaze::new(maze, SEED),
        }
    }

    fn add<M>(&mut self, options: &JsValue, mutation: M) -> Result<(), JsError>
    where
        M: Mutation<SquareGrid> + Clone + 'static,
    {
        let every = options::whole(options, "every")?;
        if every == 0 {
            return Err(JsError::new("the option \"every\" must be at least 1"));
        }
        let mut copy = self.maze.maze().clone();
        mutation.clone().mutate(&mut copy, &mut Rng::new(SEED))?;
        self.maze.add_rule(
            Every::new(Ticks::new(every)),
            Guarded::new(mutation, Solvable),
        );
        Ok(())
    }
}

#[wasm_bindgen]
impl DynamicMaze {
    /// Adds a rule that turns a square sector by a quarter.
    ///
    /// The passages that cross the border of the sector stay where they are. In
    /// a maze with no loops many turns would cut the way to the exit, and those
    /// are left out, so give the maze a braid or use a small sector.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when an option is not allowed or the sector is not in
    /// the grid. The rule is not added.
    pub fn rotate(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "RotateOptions")] options: &JsValue,
    ) -> Result<(), JsError> {
        let rotation = Rotation::new(
            options::whole_32(options, "x")?,
            options::whole_32(options, "y")?,
            options::whole_32(options, "size")?,
            options::choice(options, "turn", &TURNS)?,
        );
        self.add(options, rotation)
    }

    /// Adds a rule that moves the passages of a row or a column by one place.
    ///
    /// The passage at the end goes to the other end.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when an option is not allowed or the line is not in the
    /// grid. The rule is not added.
    pub fn shift(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "ShiftOptions")] options: &JsValue,
    ) -> Result<(), JsError> {
        let line = options::choice(options, "line", &LINES)?;
        let shift = Shift::new(
            line(options::whole_32(options, "index")?),
            options::choice(options, "way", &WAYS)?,
        );
        self.add(options, shift)
    }

    /// Adds a rule that opens the chosen walls that are closed and closes the open ones.
    ///
    /// The walls are pairs of cells that touch, one after the other: `[0, 1, 5,
    /// 6]` is the wall between 0 and 1 and the one between 5 and 6. They move
    /// together, so if one would cut the way to the exit, none of them moves.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when an option is not allowed, when a cell has no pair
    /// or when two cells do not touch. The rule is not added.
    pub fn doors(
        &mut self,
        walls: &[u32],
        #[wasm_bindgen(unchecked_param_type = "RuleOptions")] options: &JsValue,
    ) -> Result<(), JsError> {
        let (pairs, rest) = walls.as_chunks::<2>();
        if !rest.is_empty() {
            return Err(JsError::new("the walls must be pairs of cells"));
        }
        let doors = Doors::new(pairs.iter().map(|&[a, b]| (CellId::new(a), CellId::new(b))));
        self.add(options, doors)
    }

    /// Moves the clock one tick and runs the rules that are due.
    ///
    /// Returns the cells that had a wall opened or closed, once each and in
    /// order. When it is not empty, ask for the walls again.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when a rule cannot run, which does not happen with the
    /// rules that were accepted.
    pub fn tick(&mut self) -> Result<Vec<u32>, JsError> {
        Ok(changed(self.maze.tick()?))
    }

    /// Returns the cells that will change in the next ticks, without changing the maze.
    ///
    /// They are the ones that `tick` will give, once each and in order. It costs
    /// as much as those ticks, so do not ask for it in each frame.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the ticks are not a whole number from 0 to 10000.
    pub fn announce(
        &self,
        #[wasm_bindgen(unchecked_param_type = "number")] ticks: &JsValue,
    ) -> Result<Vec<u32>, JsError> {
        let ticks = number::whole(ticks)
            .filter(|ticks| *ticks <= MAX_ANNOUNCED_TICKS)
            .ok_or_else(|| {
                JsError::new(&format!(
                    "the ticks must be a whole number from 0 to {MAX_ANNOUNCED_TICKS}"
                ))
            })?;
        let announced = self.maze.announce(Ticks::new(ticks))?;
        Ok(changed(announced.iter().map(Announcement::event)))
    }

    /// Returns the ticks that have gone by.
    #[wasm_bindgen(getter)]
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a page does not live long enough to count 2^53 ticks"
    )]
    pub fn now(&self) -> f64 {
        self.maze.now().value() as f64
    }

    /// Returns the walls as they are now, in the same layout as `Maze.walls`.
    #[must_use]
    pub fn walls(&self) -> Vec<u8> {
        walls::walls(self.maze.maze())
    }
}

fn changed(events: impl IntoIterator<Item = Event>) -> Vec<u32> {
    let cells: BTreeSet<_> = events
        .into_iter()
        .filter_map(|event| event.cells())
        .flat_map(|(a, b)| [a.value(), b.value()])
        .collect();
    cells.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{REFERENCE_SEED, REFERENCE_SIZE, TestResult, hex};
    use std::fmt::Write;
    use volun_core::{Algorithm, Percent, ShareCode};

    const REFERENCE: &str = include_str!("../tests/dynamic.txt");
    const REFERENCE_TICKS: usize = 30;

    fn every(ticks: u64) -> Every {
        Every::new(Ticks::new(ticks))
    }

    #[test]
    fn the_rules_give_the_changes_that_the_package_must_give() -> TestResult {
        let (width, height) = REFERENCE_SIZE;
        let braid = Percent::new(50);
        let start = ShareCode::new(Algorithm::Wilson, width, height, REFERENCE_SEED, braid);
        let rotation = Rotation::new(2, 1, 3, Turn::Clockwise);
        let shift = Shift::new(Line::Row(2), Way::Forward);
        let doors = Doors::new([(CellId::new(50), CellId::new(51))]);
        let mut maze = volun_dynamic::DynamicMaze::new(start.build()?, SEED)
            .with_rule(every(2), Guarded::new(rotation, Solvable))
            .with_rule(every(3), Guarded::new(shift, Solvable))
            .with_rule(every(5), Guarded::new(doors, Solvable));
        let mut lines = String::new();
        for _ in 0..REFERENCE_TICKS {
            let cells: Vec<_> = changed(maze.tick()?).iter().map(u32::to_string).collect();
            let cells = if cells.is_empty() {
                "-".to_owned()
            } else {
                cells.join(",")
            };
            writeln!(lines, "{cells} {}", hex(&walls::walls(maze.maze())))?;
        }
        assert_eq!(lines, REFERENCE);
        Ok(())
    }

    #[test]
    fn a_cell_that_changes_twice_is_given_once_and_in_order() {
        let (a, b, c) = (CellId::new(1), CellId::new(2), CellId::new(3));
        let events = [Event::WallOpened(b, c), Event::WallClosed(a, b)];
        assert_eq!(changed(events), [1, 2, 3]);
    }
}
