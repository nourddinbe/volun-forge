use std::collections::VecDeque;

use crate::cell_set::CellSet;
use crate::generators::pick;
use crate::solvers::BreadthFirst;
use crate::{CellId, Grid, Maze, MazeError, Rng, Seed};

/// A door in a passage, and the cell where its key is.
///
/// A person who has been in the cell of the key can go through the door, in both
/// directions and any number of times.
///
/// ```
/// use volun_core::{CellId, Lock};
///
/// let lock = Lock::new((CellId::new(4), CellId::new(5)), CellId::new(2));
/// assert_eq!(lock.key(), CellId::new(2));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Lock {
    door: (CellId, CellId),
    key: CellId,
}

impl Lock {
    /// Creates a lock from the two cells of its door and the cell of its key.
    #[must_use]
    pub const fn new(door: (CellId, CellId), key: CellId) -> Self {
        Self { door, key }
    }

    /// Returns the two cells that the door is between.
    #[must_use]
    pub const fn door(&self) -> (CellId, CellId) {
        self.door
    }

    /// Returns the cell where the key is.
    #[must_use]
    pub const fn key(&self) -> CellId {
        self.key
    }

    fn is_between(&self, a: CellId, b: CellId) -> bool {
        self.door == (a, b) || self.door == (b, a)
    }
}

impl<G: Grid> Maze<G> {
    /// Chooses doors and keys that give the maze an order.
    ///
    /// Each door is in a passage that every way to the exit goes through, so all
    /// the keys are needed. The doors come in the order a person finds them.
    /// Each key is after the door before it, in a dead end if there is one. So
    /// the maze can always be solved. It does not change, and the caller keeps
    /// the locks.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::{Maze, Seed, SquareGrid};
    ///
    /// let maze = Maze::generate(SquareGrid::new(9, 9)?, &DepthFirst, Seed::new(1))?;
    /// let locks = maze.place_locks(3, Seed::new(2))?;
    /// assert_eq!(locks.len(), 3);
    /// assert!(maze.can_be_solved_with(&locks));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::TooFewDoors`] when the maze has fewer passages that
    /// can have a door. A maze with many loops has few of them, and one with no
    /// way to the exit has none.
    pub fn place_locks(&self, count: usize, seed: Seed) -> Result<Vec<Lock>, MazeError> {
        let (mut doors, cells) = self.doors();
        if doors.len() < count {
            return Err(MazeError::TooFewDoors);
        }
        let mut rng = Rng::new(seed);
        rng.shuffle(&mut doors);
        doors.truncate(count);
        doors.sort_unstable_by_key(|door| door.cells_before);
        let mut start = 0;
        let mut locks = Vec::with_capacity(count);
        for door in doors {
            let room = &cells[start..door.cells_before];
            start = door.cells_before;
            let key = self.place_key(room, &mut rng);
            locks.extend(key.map(|key| Lock::new(door.passage, key)));
        }
        Ok(locks)
    }

    /// Returns whether a person can reach the exit with these doors and keys.
    ///
    /// The person starts at the entry and keeps every key they find. A door in a
    /// wall that is closed opens nothing. A passage with several doors needs all
    /// their keys. It takes time in proportion to the passages times the locks.
    ///
    /// ```
    /// use volun_core::{CellId, Lock, Maze, SquareGrid};
    ///
    /// let mut maze = Maze::new(SquareGrid::new(3, 1)?);
    /// let (a, b, c) = (CellId::new(0), CellId::new(1), CellId::new(2));
    /// maze.open(a, b)?;
    /// maze.open(b, c)?;
    /// assert!(maze.can_be_solved_with(&[Lock::new((b, c), b)]));
    /// assert!(!maze.can_be_solved_with(&[Lock::new((b, c), c)]));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn can_be_solved_with(&self, locks: &[Lock]) -> bool {
        let mut seen = CellSet::new(self.grid().cell_count());
        let mut closed = locks.to_vec();
        let mut queue = VecDeque::new();
        if seen.insert(self.entry()) {
            queue.push_back(self.entry());
        }
        while let Some(cell) = queue.pop_front() {
            closed.retain(|lock| {
                if lock.key != cell {
                    return true;
                }
                // The door can be behind the person, so its cells are looked at again.
                let sides = [lock.door.0, lock.door.1];
                queue.extend(sides.into_iter().filter(|side| seen.contains(*side)));
                false
            });
            for next in self.passages(cell) {
                let is_locked = closed.iter().any(|lock| lock.is_between(cell, next));
                if !is_locked && seen.insert(next) {
                    queue.push_back(next);
                }
            }
        }
        seen.contains(self.exit())
    }

    fn place_key(&self, room: &[CellId], rng: &mut Rng) -> Option<CellId> {
        let is_hidden = |cell: &CellId| *cell != self.entry() && self.passages(*cell).count() == 1;
        let hidden = || room.iter().copied().filter(is_hidden);
        pick(hidden, rng).or_else(|| pick(|| room.iter().copied(), rng))
    }

    fn doors(&self) -> (Vec<Door>, Vec<CellId>) {
        let solution = self.solve(&BreadthFirst, self.entry(), self.exit());
        let path = solution.path().unwrap_or_default();
        let mut place_of = vec![None; self.grid().cell_count()];
        for (place, cell) in path.iter().enumerate() {
            place_of[cell.index()] = Some(place);
        }
        let mut cells = Vec::new();
        let mut seen = CellSet::new(self.grid().cell_count());
        let mut doors = Vec::new();
        let mut furthest = 0;
        for (place, step) in path.windows(2).enumerate() {
            let passage = (step[0], step[1]);
            furthest =
                furthest.max(self.furthest_around(passage, &place_of, &mut seen, &mut cells));
            if furthest <= place {
                doors.push(Door {
                    passage,
                    cells_before: cells.len(),
                });
            }
        }
        (doors, cells)
    }

    fn furthest_around(
        &self,
        (start, after): (CellId, CellId),
        place_of: &[Option<usize>],
        seen: &mut CellSet,
        cells: &mut Vec<CellId>,
    ) -> usize {
        let mut furthest = 0;
        let mut stack = vec![start];
        while let Some(cell) = stack.pop() {
            if !seen.insert(cell) {
                continue;
            }
            cells.push(cell);
            for next in self.passages(cell) {
                match place_of[next.index()] {
                    Some(_) if (cell, next) == (start, after) => {}
                    Some(place) => furthest = furthest.max(place),
                    None => stack.push(next),
                }
            }
        }
        furthest
    }
}

struct Door {
    passage: (CellId, CellId),
    cells_before: usize,
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::SquareGrid;
    use crate::testing::{id, open_maze};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const OUT_OF_REACH: u32 = 1000;

    fn lock(door: (u32, u32), key: u32) -> Lock {
        Lock::new((id(door.0), id(door.1)), id(key))
    }

    fn brute_force(maze: &Maze<SquareGrid>, locks: &[Lock]) -> bool {
        let with_key = |cell: CellId, held: &[bool]| -> Vec<bool> {
            let keys = locks.iter().zip(held);
            keys.map(|(lock, held)| *held || lock.key() == cell)
                .collect()
        };
        let start = (
            maze.entry(),
            with_key(maze.entry(), &vec![false; locks.len()]),
        );
        let mut seen = BTreeSet::from([start.clone()]);
        let mut stack = vec![start];
        while let Some((cell, held)) = stack.pop() {
            for next in maze.passages(cell) {
                let mut doors = locks.iter().zip(&held);
                if doors.any(|(lock, held)| !held && lock.is_between(cell, next)) {
                    continue;
                }
                let state = (next, with_key(next, &held));
                if seen.insert(state.clone()) {
                    stack.push(state);
                }
            }
        }
        seen.iter().any(|(cell, _)| *cell == maze.exit())
    }

    #[test]
    fn a_door_is_only_where_there_is_no_way_around() -> TestResult {
        let loops = open_maze(3, 2, &[(0, 1), (1, 4), (4, 3), (3, 0), (4, 5)])?;
        for seed in 0..20 {
            let locks = loops.place_locks(1, Seed::new(seed))?;
            assert_eq!(locks[0].door(), (id(4), id(5)));
            assert!(locks[0].key().value() <= 4);
        }
        assert_eq!(
            loops.place_locks(2, Seed::new(1)),
            Err(MazeError::TooFewDoors)
        );
        Ok(())
    }

    #[test]
    fn a_key_is_in_a_dead_end_when_there_is_one() -> TestResult {
        let maze = open_maze(3, 2, &[(0, 1), (1, 4), (1, 2)])?;
        let mut maze = maze;
        maze.set_exit(id(4))?;
        for seed in 0..20 {
            for lock in maze.place_locks(1, Seed::new(seed))? {
                let key = if lock.door() == (id(1), id(4)) { 2 } else { 0 };
                assert_eq!(lock.key(), id(key));
            }
        }
        Ok(())
    }

    #[test]
    fn a_maze_with_no_way_to_the_exit_has_no_doors() -> TestResult {
        let maze = open_maze(3, 1, &[(0, 1)])?;
        assert_eq!(maze.place_locks(0, Seed::new(1)), Ok(Vec::new()));
        assert_eq!(
            maze.place_locks(1, Seed::new(1)),
            Err(MazeError::TooFewDoors)
        );
        assert!(!maze.can_be_solved_with(&[]));
        Ok(())
    }

    #[test]
    fn a_key_can_open_a_door_that_was_left_behind() -> TestResult {
        let maze = open_maze(3, 2, &[(0, 1), (1, 2), (0, 3), (3, 4), (4, 5)])?;
        assert!(maze.can_be_solved_with(&[lock((3, 0), 2)]));
        assert!(maze.can_be_solved_with(&[lock((3, 0), 1), lock((0, 1), 0)]));
        assert!(!maze.can_be_solved_with(&[lock((3, 0), 2), lock((0, 1), 4)]));
        assert!(!maze.can_be_solved_with(&[lock((3, 0), 2), lock((0, 3), 5)]));
        Ok(())
    }

    #[cfg(not(target_family = "wasm"))]
    mod properties {
        use proptest::prelude::any;
        use proptest::test_runner::TestCaseError;
        use proptest::{prop_assert, prop_assert_eq, proptest};

        use super::*;
        use crate::Percent;
        use crate::generators::Wilson;

        proptest! {
            #[test]
            fn a_locked_maze_can_be_solved_and_needs_every_key(
                seed in any::<u64>(),
                braid in 0u8..=40,
                count in 0usize..5,
            ) {
                let fail = |error: MazeError| TestCaseError::fail(error.to_string());
                let grid = SquareGrid::new(7, 6).map_err(|error| TestCaseError::fail(error.to_string()))?;
                let mut maze = Maze::generate(grid, &Wilson, Seed::new(seed)).map_err(fail)?;
                maze.braid(Percent::new(braid), Seed::new(seed)).map_err(fail)?;
                let placed = maze.place_locks(count, Seed::new(seed));
                prop_assert_eq!(&placed, &maze.place_locks(count, Seed::new(seed)));
                let Ok(locks) = placed else {
                    return Ok(());
                };
                prop_assert_eq!(locks.len(), count);
                prop_assert!(maze.can_be_solved_with(&locks));
                for place in 0..count {
                    let mut without = locks.clone();
                    without[place] = Lock::new(locks[place].door(), id(OUT_OF_REACH));
                    prop_assert!(!maze.can_be_solved_with(&without));
                }
            }

            #[test]
            fn the_check_agrees_with_a_search_by_brute_force(
                open in proptest::collection::vec(any::<bool>(), 12),
                picks in proptest::collection::vec((0usize..12, 0u32..9), 0..5),
            ) {
                let mut maze = open_maze(3, 3, &[]).map_err(|error| TestCaseError::fail(error.to_string()))?;
                let walls: Vec<_> = maze.grid().edges().collect();
                for (&(a, b), _) in walls.iter().zip(&open).filter(|(_, open)| **open) {
                    maze.open(a, b).map_err(|error| TestCaseError::fail(error.to_string()))?;
                }
                let locks: Vec<_> = picks.iter().map(|&(wall, key)| Lock::new(walls[wall], id(key))).collect();
                prop_assert_eq!(maze.can_be_solved_with(&locks), brute_force(&maze, &locks));
            }
        }
    }
}
