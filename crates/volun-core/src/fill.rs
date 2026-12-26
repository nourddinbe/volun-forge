use std::collections::BTreeSet;

use crate::union_find::UnionFind;
use crate::{CellId, Grid, Maze, MazeError, Rng, Seed, Step};

impl<G: Grid> Maze<G> {
    /// Joins every cell with random passages and returns the ones it opened.
    ///
    /// It is for a maze that is drawn in part, such as one with rooms made by
    /// hand. The passages that are open stay open. The walls of `fixed` are
    /// never opened, and each one is the pair of its cells, in any order. A
    /// passage is only opened between cells that are not joined yet, so it makes
    /// no loop.
    ///
    /// ```
    /// use volun_core::{CellId, Maze, Seed, SquareGrid};
    ///
    /// let mut maze = Maze::new(SquareGrid::new(5, 5)?);
    /// maze.open(CellId::new(0), CellId::new(1))?;
    /// let fixed = [(CellId::new(1), CellId::new(2))];
    /// maze.fill(&fixed, Seed::new(1))?;
    /// assert!(maze.is_perfect());
    /// assert!(maze.is_open(CellId::new(0), CellId::new(1)));
    /// assert!(!maze.is_open(CellId::new(1), CellId::new(2)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::NotNeighbors`] when a fixed wall is between cells
    /// that do not touch, and [`MazeError::CutOff`] when the fixed walls leave a
    /// cell with no way to the others. The maze does not change.
    pub fn fill(&mut self, fixed: &[(CellId, CellId)], seed: Seed) -> Result<Vec<Step>, MazeError> {
        let fixed = self.fixed_walls(fixed)?;
        let (open, mut closed): (Vec<_>, Vec<_>) =
            self.grid().edges().partition(|&(a, b)| self.is_open(a, b));
        closed.retain(|&(a, b)| !fixed.contains(&in_order(a, b)));
        Rng::new(seed).shuffle(&mut closed);
        let mut groups = UnionFind::new(self.grid().cell_count());
        let joined = open.iter().filter(|&&(a, b)| groups.union(a, b)).count();
        closed.retain(|&(a, b)| groups.union(a, b));
        if joined + closed.len() + 1 < self.grid().cell_count() {
            return Err(MazeError::CutOff);
        }
        let steps: Vec<_> = closed.iter().map(|&(a, b)| Step::Open(a, b)).collect();
        for step in &steps {
            self.apply(*step)?;
        }
        Ok(steps)
    }

    fn fixed_walls(
        &self,
        pairs: &[(CellId, CellId)],
    ) -> Result<BTreeSet<(CellId, CellId)>, MazeError> {
        let grid = self.grid();
        let touch = |a, b| grid.contains(a) && grid.neighbors(a).any(|next| next == b);
        pairs
            .iter()
            .map(|&(a, b)| touch(a, b).then_some(in_order(a, b)))
            .collect::<Option<_>>()
            .ok_or(MazeError::NotNeighbors)
    }
}

fn in_order(a: CellId, b: CellId) -> (CellId, CellId) {
    if b < a { (b, a) } else { (a, b) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SquareGrid;
    use crate::generators::Kruskal;
    use crate::testing::{id, open_maze};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn an_empty_maze_is_filled_as_one_that_is_made() -> TestResult {
        let grid = SquareGrid::new(9, 6)?;
        let mut maze = Maze::new(grid);
        maze.fill(&[], Seed::new(42))?;
        assert_eq!(maze, Maze::generate(grid, &Kruskal, Seed::new(42))?);
        Ok(())
    }

    #[test]
    fn a_room_that_is_drawn_stays_with_its_loops() -> TestResult {
        let room = [(0, 1), (1, 5), (4, 5), (0, 4)];
        let mut maze = open_maze(4, 4, &room)?;
        let opened = maze.fill(&[], Seed::new(3))?;
        assert_eq!(opened.len(), 12);
        assert_eq!(maze.passage_count(), 16);
        assert!(room.iter().all(|&(a, b)| maze.is_open(id(a), id(b))));
        assert_eq!(maze.walk(id(0)).count(), 16);
        Ok(())
    }

    #[test]
    fn a_fixed_wall_stays_closed_with_any_seed() -> TestResult {
        for seed in 0..50 {
            let mut maze = open_maze(2, 2, &[])?;
            maze.fill(&[(id(3), id(1))], Seed::new(seed))?;
            assert!(!maze.is_open(id(1), id(3)));
            assert_eq!(maze.passage_count(), 3);
        }
        Ok(())
    }

    #[test]
    fn fixed_walls_that_cut_a_cell_off_are_an_error_and_nothing_changes() -> TestResult {
        let mut maze = open_maze(3, 1, &[(0, 1)])?;
        let found = maze.fill(&[(id(1), id(2))], Seed::new(1));
        assert_eq!(found, Err(MazeError::CutOff));
        assert_eq!(maze, open_maze(3, 1, &[(0, 1)])?);
        Ok(())
    }

    #[test]
    fn fixed_walls_that_do_not_touch_are_an_error() -> TestResult {
        let mut maze = open_maze(3, 1, &[])?;
        for (a, b) in [(0, 2), (0, 9), (9, 0)] {
            let found = maze.fill(&[(id(a), id(b))], Seed::new(1));
            assert_eq!(found, Err(MazeError::NotNeighbors));
        }
        Ok(())
    }

    #[cfg(not(target_family = "wasm"))]
    mod properties {
        use proptest::prelude::any;
        use proptest::test_runner::TestCaseError;
        use proptest::{prop_assert, prop_assert_eq, proptest};

        use super::*;

        proptest! {
            #[test]
            fn a_filled_maze_joins_every_cell_and_keeps_what_was_drawn(
                drawn in proptest::collection::vec(0u8..3, 24),
                seed in any::<u64>(),
            ) {
                let fail = |error: MazeError| TestCaseError::fail(error.to_string());
                let mut before = open_maze(4, 4, &[]).map_err(|error| TestCaseError::fail(error.to_string()))?;
                let walls: Vec<_> = before.grid().edges().zip(drawn).collect();
                let pick = |kind| walls.iter().filter(move |wall| wall.1 == kind).map(|wall| wall.0);
                for (a, b) in pick(1) {
                    before.open(a, b).map_err(fail)?;
                }
                let fixed: Vec<_> = pick(2).collect();
                let mut all_open = before.clone();
                for (a, b) in pick(0) {
                    all_open.open(a, b).map_err(fail)?;
                }
                let mut maze = before.clone();
                let filled = maze.fill(&fixed, Seed::new(seed));
                prop_assert_eq!(filled.is_ok(), all_open.walk(id(0)).count() == 16);
                let Ok(steps) = filled else {
                    prop_assert_eq!(maze, before);
                    return Ok(());
                };
                prop_assert_eq!(maze.walk(id(0)).count(), 16);
                prop_assert!(pick(1).all(|(a, b)| maze.is_open(a, b)));
                prop_assert!(fixed.iter().all(|&(a, b)| !maze.is_open(a, b)));
                for step in steps {
                    let mut without = maze.clone();
                    if let Step::Open(a, b) = step {
                        without.close(a, b).map_err(fail)?;
                    }
                    prop_assert!(without.walk(id(0)).count() < 16);
                }
            }
        }
    }
}
