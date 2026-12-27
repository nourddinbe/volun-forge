use std::collections::BTreeSet;

use volun_core::{CellId, Maze, Rng, Seed, SquareGrid};
use volun_dynamic::{
    Announcement, Doors, Event, Every, Guarded, Line, Mutation, Rotation, SetWall, Shift,
    ShiftOrigin, Solvable, Ticks, Turn, Way,
};
use wasm_bindgen::prelude::*;

use crate::arguments::{cell, pairs};
use crate::{flow, number, options, walls};

const MAX_ANNOUNCED_TICKS: u64 = 10_000;
const MAX_STEPS: u32 = 10_000;

type LineOf = fn(u32) -> Line;

const TURNS: [(&str, Turn); 2] = [
    ("clockwise", Turn::Clockwise),
    ("counterclockwise", Turn::CounterClockwise),
];
const LINES: [(&str, LineOf); 2] = [("row", Line::Row), ("column", Line::Column)];
const WAYS: [(&str, Way); 2] = [("forward", Way::Forward), ("backward", Way::Backward)];

#[wasm_bindgen(typescript_custom_section)]
const RULE_OPTIONS: &str = r#"
/** What decides how a maze changes, besides its rules. */
export interface DynamicOptions {
  /** A whole number from 0, as the one of `GenerateOptions`. Without it, 0. */
  seed?: number | bigint;
}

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

/** Walls that move one by one around a cell that wanders, the origin. */
export interface ShiftOriginOptions extends RuleOptions {
  /** The cell where the origin starts, as its place in the buffer of the walls. */
  origin: number;
  /** The walls that move in each run, from 1 to 10000. */
  steps: number;
}
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    Perfect,
    Looped,
}

/// A maze that changes as ticks go by.
///
/// Each rule runs once every so many ticks. A change that would cut the way
/// from the entry to the exit is left out, so the maze can always be solved.
///
/// A maze by hand can start with no way to the exit. Until a wall that opens
/// makes one, the rules change nothing and no wall can be closed.
#[wasm_bindgen]
#[derive(Debug)]
pub struct DynamicMaze {
    maze: volun_dynamic::DynamicMaze<SquareGrid>,
    family: Option<Family>,
}

impl DynamicMaze {
    pub(crate) fn new(maze: Maze<SquareGrid>, seed: Seed) -> Self {
        Self {
            maze: volun_dynamic::DynamicMaze::new(maze, seed),
            family: None,
        }
    }

    fn add<M>(&mut self, options: &JsValue, family: Family, mutation: M) -> Result<(), JsError>
    where
        M: Mutation<SquareGrid> + Clone + 'static,
    {
        let every = options::whole(options, "every")?;
        if every == 0 {
            return Err(JsError::new("the option \"every\" must be at least 1"));
        }
        if self.family.is_some_and(|other| other != family) {
            return Err(JsError::new(
                "the rule shiftOrigin cannot be mixed with the other rules",
            ));
        }
        let mut copy = self.maze.maze().clone();
        mutation
            .clone()
            .mutate(&mut copy, &mut Rng::new(Seed::new(0)))?;
        self.family = Some(family);
        self.maze.add_rule(
            Every::new(Ticks::new(every)),
            Guarded::new(mutation, Solvable),
        );
        Ok(())
    }

    fn move_wall(&mut self, wall: impl Mutation<SquareGrid>) -> Result<Vec<u32>, JsError> {
        if self.family == Some(Family::Perfect) {
            return Err(JsError::new(
                "a maze with the rule shiftOrigin has no walls to move by hand",
            ));
        }
        Ok(changed(self.maze.run(wall)?))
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
        self.add(options, Family::Looped, rotation)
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
        self.add(options, Family::Looped, shift)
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
        self.add(options, Family::Looped, Doors::new(pairs(walls)?))
    }

    /// Adds a rule that moves walls one by one around a cell that wanders.
    ///
    /// That cell is the origin. In each step it goes to a neighbor, where a
    /// wall opens and another one closes. Every cell can still be reached from
    /// every other, and there is one way between them.
    ///
    /// It needs a maze with no loops, so it does not go with a braid nor with
    /// the other rules.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when an option is not allowed, when the origin is not
    /// in the grid, when the maze has loops and when it has a rule of another
    /// kind. The rule is not added.
    #[wasm_bindgen(js_name = shiftOrigin)]
    pub fn shift_origin(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "ShiftOriginOptions")] options: &JsValue,
    ) -> Result<(), JsError> {
        let origin = CellId::new(options::whole_32(options, "origin")?);
        let steps = options::whole_32(options, "steps")?;
        if !(1..=MAX_STEPS).contains(&steps) {
            return Err(JsError::new(&format!(
                "the option \"steps\" must be from 1 to {MAX_STEPS}"
            )));
        }
        self.add(options, Family::Perfect, ShiftOrigin::new(origin, steps))
    }

    /// Opens the wall between two cells that touch, now and not in a tick.
    ///
    /// The cells are places in the buffer of the walls. Returns the two cells, or
    /// nothing when the wall was already open. The rules go on from there, so
    /// ask again for what was announced.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the cells do not touch, and when the maze has the
    /// rule `shiftOrigin`, which needs its walls as they are.
    pub fn open(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    ) -> Result<Vec<u32>, JsError> {
        self.move_wall(SetWall::open(cell(a)?, cell(b)?))
    }

    /// Closes the wall between two cells that touch, now and not in a tick.
    ///
    /// It is as `open`. It also returns nothing when the wall stays open because
    /// closing it would cut the way to the exit.
    ///
    /// # Errors
    ///
    /// Throws an `Error` in the same cases as `open`.
    pub fn close(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "number")] a: &JsValue,
        #[wasm_bindgen(unchecked_param_type = "number")] b: &JsValue,
    ) -> Result<Vec<u32>, JsError> {
        self.move_wall(Guarded::new(SetWall::close(cell(a)?, cell(b)?), Solvable))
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

    /// Returns the way to `target` from every cell, as `Maze.flowField` does.
    ///
    /// It is the way through the walls as they are now, so ask for it again
    /// when they change.
    ///
    /// # Errors
    ///
    /// Throws an `Error` when the target is not a cell of the grid.
    #[wasm_bindgen(js_name = flowField)]
    pub fn flow_field(
        &self,
        #[wasm_bindgen(unchecked_param_type = "number")] target: &JsValue,
    ) -> Result<Vec<u32>, JsError> {
        flow::flow_field(self.maze.maze(), target)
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
        flow::flow_field_to_nearest(self.maze.maze(), targets)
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
    use volun_core::{Algorithm, Percent, ShareCode, ShareCodeError};

    const RULES: &str = include_str!("../tests/dynamic.txt");
    const ORIGIN: &str = include_str!("../tests/shift_origin.txt");
    const REFERENCE_TICKS: usize = 30;

    fn every(ticks: u64) -> Every {
        Every::new(Ticks::new(ticks))
    }

    fn start(
        braid: u8,
        seed: u64,
    ) -> Result<volun_dynamic::DynamicMaze<SquareGrid>, ShareCodeError> {
        let ((width, height), braid) = (REFERENCE_SIZE, Percent::new(braid));
        let code = ShareCode::new(Algorithm::Wilson, width, height, REFERENCE_SEED, braid);
        Ok(volun_dynamic::DynamicMaze::new(
            code.build()?,
            Seed::new(seed),
        ))
    }

    fn history(
        mut maze: volun_dynamic::DynamicMaze<SquareGrid>,
    ) -> Result<String, Box<dyn std::error::Error>> {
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
        Ok(lines)
    }

    #[test]
    fn the_rules_give_the_changes_that_the_package_must_give() -> TestResult {
        let rotation = Rotation::new(2, 1, 3, Turn::Clockwise);
        let shift = Shift::new(Line::Row(2), Way::Forward);
        let doors = Doors::new([(CellId::new(50), CellId::new(51))]);
        let maze = start(50, 0)?
            .with_rule(every(2), Guarded::new(rotation, Solvable))
            .with_rule(every(3), Guarded::new(shift, Solvable))
            .with_rule(every(5), Guarded::new(doors, Solvable));
        assert_eq!(history(maze)?, RULES);
        Ok(())
    }

    #[test]
    fn the_origin_gives_the_changes_that_the_package_must_give() -> TestResult {
        let shift = ShiftOrigin::new(CellId::new(31), 4);
        let maze = start(0, 7)?.with_rule(every(1), Guarded::new(shift, Solvable));
        assert_eq!(history(maze)?, ORIGIN);
        Ok(())
    }

    #[test]
    fn a_cell_that_changes_twice_is_given_once_and_in_order() {
        let (a, b, c) = (CellId::new(1), CellId::new(2), CellId::new(3));
        let events = [Event::WallOpened(b, c), Event::WallClosed(a, b)];
        assert_eq!(changed(events), [1, 2, 3]);
    }
}
