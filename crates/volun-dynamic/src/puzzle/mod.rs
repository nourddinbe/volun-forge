//! Walls that a person moves, and the check that they never lock them in.

mod board;
mod lever;

pub use lever::Lever;

use volun_core::{CellId, Grid, Limits, Maze, MazeError};

use board::{Board, State};

const NOT_SEEN: u32 = u32::MAX;

/// The error of checking a puzzle.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum PuzzleError {
    /// A wall of a lever is between two cells that do not touch.
    #[error(transparent)]
    Maze(#[from] MazeError),
    /// The cells and the levers have more states than the limit allows.
    #[error("the puzzle has more states than the {max} allowed")]
    TooManyStates {
        /// The most states that were allowed.
        max: u32,
    },
}

/// A pull of a lever by a person who stands in a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pull {
    cell: CellId,
    lever: usize,
}

impl Pull {
    /// Returns the cell where the person stands.
    #[must_use]
    pub const fn cell(&self) -> CellId {
        self.cell
    }

    /// Returns the place of the lever in the list of the puzzle.
    #[must_use]
    pub const fn lever(&self) -> usize {
        self.lever
    }
}

/// A place where a person is locked in, and how to get there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trap {
    cell: CellId,
    pulls: Vec<Pull>,
}

impl Trap {
    /// Returns the cell where the person is when the exit is lost.
    #[must_use]
    pub const fn cell(&self) -> CellId {
        self.cell
    }

    /// Returns the pulls that lead there, in order.
    ///
    /// There are none when the exit cannot be reached from the beginning.
    #[must_use]
    pub fn pulls(&self) -> &[Pull] {
        &self.pulls
    }
}

/// The levers of a maze, and the check that nobody is locked in.
///
/// A person starts at the entry, walks through the open passages and pulls the
/// levers they can touch, in any order. The puzzle ends at the exit. When every
/// lever can be pulled again a pull can always be undone, so only the ones
/// that work once or have a handle can lock a person in.
///
/// ```
/// use volun_core::{CellId, Maze, SquareGrid};
/// use volun_dynamic::{Doors, Lever, Puzzle};
///
/// let mut maze = Maze::new(SquareGrid::new(3, 1)?);
/// let (a, b, c) = (CellId::new(0), CellId::new(1), CellId::new(2));
/// maze.open(b, c)?;
/// let lever = Lever::new(Doors::new([(a, b), (b, c)]));
/// assert_eq!(Puzzle::new([lever.clone()]).find_trap(&maze)?, None);
/// assert!(Puzzle::new([lever.once()]).find_trap(&maze)?.is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Puzzle {
    levers: Vec<Lever>,
    limits: Limits,
}

impl Puzzle {
    /// Creates a puzzle with the default limits.
    #[must_use]
    pub fn new(levers: impl IntoIterator<Item = Lever>) -> Self {
        Self {
            levers: levers.into_iter().collect(),
            limits: Limits::new(),
        }
    }

    /// Changes the limits, for a puzzle that has more states.
    #[must_use]
    pub fn with_limits(self, limits: Limits) -> Self {
        Self { limits, ..self }
    }

    /// Returns the levers, in the order they were given.
    #[must_use]
    pub fn levers(&self) -> &[Lever] {
        &self.levers
    }

    /// Looks for a state with no way to the exit, the nearest one first.
    ///
    /// It looks at every state that can be reached, which is a cell and the
    /// levers that are pulled. Each lever doubles the states, and
    /// [`Limits::max_states`] says how many there can be. The time and the
    /// memory are in proportion to them.
    ///
    /// # Errors
    ///
    /// Returns [`PuzzleError::Maze`] when a wall of a lever is between cells that
    /// do not touch, and [`PuzzleError::TooManyStates`] when there are more
    /// states than the limit.
    pub fn find_trap<G: Grid>(&self, maze: &Maze<G>) -> Result<Option<Trap>, PuzzleError> {
        let max = self.limits.max_states();
        let count = count_states(maze.grid().cell_count(), self.levers.len(), max)
            .ok_or(PuzzleError::TooManyStates { max })?;
        let board = Board::new(maze, &self.levers)?;
        if !board.has(maze.entry()) {
            return Ok(None);
        }
        let reached = Reached::from_entry(&board, maze.entry(), count);
        let safe = reached.safe(&board, count);
        Ok(reached
            .order
            .iter()
            .find(|state| !safe[board.index(**state)])
            .map(|state| reached.trap(&board, *state)))
    }
}

fn count_states(cells: usize, levers: usize, max: u32) -> Option<usize> {
    let pulled = 1_u32.checked_shl(u32::try_from(levers).ok()?)?;
    let count = u32::try_from(cells).ok()?.checked_mul(pulled)?;
    (count <= max).then_some(count as usize)
}

struct Reached {
    order: Vec<State>,
    came_from: Vec<u32>,
}

impl Reached {
    fn from_entry(board: &Board, entry: CellId, count: usize) -> Self {
        let start = State {
            cell: entry,
            pulled: 0,
        };
        let mut came_from = vec![NOT_SEEN; count];
        came_from[board.index(start)] = 0;
        let mut order = vec![start];
        let mut place = 0;
        while let Some(&state) = order.get(place) {
            for next in board.after(state) {
                let seen = &mut came_from[board.index(next)];
                if *seen == NOT_SEEN {
                    *seen = u32::try_from(place).unwrap_or(NOT_SEEN);
                    order.push(next);
                }
            }
            place += 1;
        }
        Self { order, came_from }
    }

    fn safe(&self, board: &Board, count: usize) -> Vec<bool> {
        let mut safe = vec![false; count];
        let mut queue: Vec<_> = self
            .order
            .iter()
            .copied()
            .filter(|state| board.is_exit(*state))
            .collect();
        for state in &queue {
            safe[board.index(*state)] = true;
        }
        while let Some(state) = queue.pop() {
            for before in board.before(state) {
                let index = board.index(before);
                if self.came_from[index] != NOT_SEEN && !safe[index] {
                    safe[index] = true;
                    queue.push(before);
                }
            }
        }
        safe
    }

    fn trap(&self, board: &Board, trapped: State) -> Trap {
        let start = self.order.first().copied();
        let mut pulls = Vec::new();
        let mut state = trapped;
        while Some(state) != start {
            let before = self.order[self.came_from[board.index(state)] as usize];
            let changed = before.pulled ^ state.pulled;
            if changed != 0 {
                pulls.push(Pull {
                    cell: state.cell,
                    lever: changed.trailing_zeros() as usize,
                });
            }
            state = before;
        }
        pulls.reverse();
        Trap {
            cell: trapped.cell,
            pulls,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use proptest::prelude::any;
    use proptest::test_runner::TestCaseError;
    use proptest::{prop_assert, prop_assert_eq, proptest};
    use volun_core::{Rng, Seed, SquareGrid};

    use super::*;
    use crate::testing::{id, open_maze};
    use crate::{Doors, Mutation};

    type Played = (Maze<SquareGrid>, CellId, Vec<bool>);

    fn lever(walls: &[(u32, u32)]) -> Lever {
        Lever::new(Doors::new(walls.iter().map(|&(a, b)| (id(a), id(b)))))
    }

    fn trap(maze: &Maze<SquareGrid>, levers: &[Lever]) -> Option<(u32, Vec<(u32, usize)>)> {
        let trap = Puzzle::new(levers.iter().cloned())
            .find_trap(maze)
            .expect("the walls touch and the states are few")?;
        let pulls = trap.pulls().iter();
        let pulls = pulls.map(|pull| (pull.cell().value(), pull.lever()));
        Some((trap.cell().value(), pulls.collect()))
    }

    fn is_in_reach(lever: &Lever, maze: &Maze<SquareGrid>, cell: CellId) -> bool {
        let touches = |(a, b)| a == cell || b == cell;
        match lever.handle() {
            Some((a, b)) => touches((a, b)) && !maze.is_open(a, b),
            None => lever.doors().walls().iter().copied().any(touches),
        }
    }

    fn pull(played: &Played, levers: &[Lever], lever: usize) -> Option<Played> {
        let (mut maze, cell, mut pulled) = played.clone();
        if !is_in_reach(&levers[lever], &maze, cell) || (levers[lever].is_once() && pulled[lever]) {
            return None;
        }
        let mut doors = levers[lever].doors().clone();
        doors
            .mutate(&mut maze, &mut Rng::new(Seed::new(0)))
            .expect("the walls touch");
        pulled[lever] = !pulled[lever];
        Some((maze, cell, pulled))
    }

    fn all_reached(start: Played, levers: &[Lever]) -> Vec<Played> {
        let mut seen = BTreeSet::from([(start.1, start.2.clone())]);
        let mut found = vec![start];
        let mut place = 0;
        while let Some(played) = found.get(place).cloned() {
            place += 1;
            if played.1 == played.0.exit() {
                continue;
            }
            let walks = played.0.passages(played.1);
            let walks = walks.map(|next| (played.0.clone(), next, played.2.clone()));
            let pulls = (0..levers.len()).filter_map(|lever| pull(&played, levers, lever));
            for next in walks.chain(pulls) {
                if seen.insert((next.1, next.2.clone())) {
                    found.push(next);
                }
            }
        }
        found
    }

    fn is_trapped(played: &Played, levers: &[Lever]) -> bool {
        let reached = all_reached(played.clone(), levers);
        reached.iter().all(|(maze, cell, _)| *cell != maze.exit())
    }

    #[test]
    fn a_pair_that_can_be_moved_again_never_locks_a_person_in() {
        let maze = open_maze(2, 2, &[(0, 1), (2, 3)]);
        let levers = [lever(&[(0, 1), (1, 3)]), lever(&[(0, 2), (2, 3)])];
        assert_eq!(trap(&maze, &levers), None);
    }

    #[test]
    fn a_pair_that_moves_once_can_lock_a_person_in() {
        let maze = open_maze(3, 1, &[(0, 1), (1, 2)]);
        let levers = [lever(&[(0, 1)]), lever(&[(1, 2)]).once()];
        assert_eq!(trap(&maze, &levers), Some((1, vec![(1, 1)])));
    }

    #[test]
    fn a_maze_with_no_way_to_the_exit_is_a_trap_with_no_pulls() {
        assert_eq!(trap(&open_maze(3, 1, &[]), &[]), Some((0, Vec::new())));
        assert_eq!(trap(&open_maze(2, 1, &[(0, 1)]), &[]), None);
    }

    #[test]
    fn a_person_only_pulls_the_levers_in_reach() {
        let maze = open_maze(3, 2, &[(0, 1), (3, 4), (4, 5)]);
        assert_eq!(trap(&maze, &[lever(&[(0, 3)])]), None);
        assert_eq!(trap(&maze, &[lever(&[(2, 5)])]), Some((0, Vec::new())));
    }

    #[test]
    fn a_handle_that_sinks_can_lock_a_person_in() {
        let maze = open_maze(3, 2, &[(0, 3), (3, 4), (4, 5)]);
        let pair = lever(&[(0, 1), (4, 5)]);
        assert_eq!(trap(&maze, std::slice::from_ref(&pair)), None);
        let pushed = pair.with_handle(id(0), id(1));
        assert_eq!(trap(&maze, &[pushed]), Some((0, vec![(0, 0)])));
    }

    #[test]
    fn a_pair_that_is_pushed_from_both_walls_never_locks_a_person_in() {
        let maze = open_maze(3, 1, &[(1, 2)]);
        let pair = lever(&[(0, 1), (1, 2)]);
        let levers = [
            pair.clone().with_handle(id(0), id(1)),
            pair.with_handle(id(1), id(2)),
        ];
        assert_eq!(trap(&maze, &levers), None);
    }

    #[test]
    fn a_wall_can_open_alone_or_close_several() {
        let maze = open_maze(3, 2, &[(0, 3), (3, 4), (4, 5), (1, 2)]);
        let pushed = |walls| lever(walls).with_handle(id(0), id(1));
        assert_eq!(trap(&maze, &[pushed(&[(0, 1)])]), None);
        let closes_three = pushed(&[(0, 1), (3, 4), (4, 5), (1, 2)]);
        assert_eq!(trap(&maze, &[closes_three]), Some((0, vec![(0, 0)])));
    }

    #[test]
    fn a_handle_can_be_a_wall_that_does_not_move() {
        let maze = open_maze(3, 1, &[(0, 1)]);
        let far = lever(&[(1, 2)]).with_handle(id(1), id(2));
        assert_eq!(trap(&maze, &[far]), None);
        let near = lever(&[(1, 2)]).with_handle(id(0), id(1));
        assert_eq!(trap(&maze, &[near]), Some((0, Vec::new())));
    }

    #[test]
    fn the_puzzle_ends_at_the_exit() {
        let maze = open_maze(2, 1, &[(0, 1)]);
        let mut ended = maze.clone();
        ended.set_exit(id(0)).expect("the cell is in the grid");
        let levers = [lever(&[(0, 1)]).once()];
        assert_eq!(trap(&maze, &levers), Some((0, vec![(0, 0)])));
        assert_eq!(trap(&ended, &levers), None);
    }

    #[test]
    fn walls_that_do_not_touch_are_an_error() {
        let maze = open_maze(3, 1, &[]);
        for walls in [(0, 2), (0, 9), (8, 9)] {
            let found = Puzzle::new([lever(&[walls])]).find_trap(&maze);
            assert_eq!(found, Err(PuzzleError::Maze(MazeError::NotNeighbors)));
            let handle = lever(&[(0, 1)]).with_handle(id(walls.0), id(walls.1));
            let found = Puzzle::new([handle]).find_trap(&maze);
            assert_eq!(found, Err(PuzzleError::Maze(MazeError::NotNeighbors)));
        }
    }

    #[test]
    fn more_states_than_the_limit_are_an_error() {
        let maze = open_maze(3, 1, &[(0, 1), (1, 2)]);
        let puzzle = |levers| Puzzle::new(vec![lever(&[(0, 1)]); levers]);
        let limits = |max| Limits::new().with_max_states(max);
        let too_many = |max| Err(PuzzleError::TooManyStates { max });
        assert_eq!(puzzle(2).with_limits(limits(12)).find_trap(&maze), Ok(None));
        let found = puzzle(2).with_limits(limits(11)).find_trap(&maze);
        assert_eq!(found, too_many(11));
        for levers in [31, 32, 64, 200] {
            let found = puzzle(levers)
                .with_limits(limits(u32::MAX))
                .find_trap(&maze);
            assert_eq!(found, too_many(u32::MAX));
        }
    }

    #[test]
    fn many_levers_on_a_grid_with_no_cells_are_an_error() {
        struct Empty;

        impl Grid for Empty {
            fn cell_count(&self) -> usize {
                0
            }

            fn neighbors(&self, _: CellId) -> impl Iterator<Item = CellId> {
                std::iter::empty()
            }
        }

        let max = Limits::DEFAULT_MAX_STATES;
        for levers in [32, 63, 64] {
            let found = Puzzle::new(vec![lever(&[]); levers]).find_trap(&Maze::new(Empty));
            assert_eq!(found, Err(PuzzleError::TooManyStates { max }));
        }
    }

    proptest! {
        #[test]
        fn the_check_agrees_with_a_search_by_brute_force(
            open in proptest::collection::vec(any::<bool>(), 12),
            picks in proptest::collection::vec(
                (0usize..12, 0usize..12, any::<bool>(), proptest::option::of(0usize..12)),
                0..4,
            ),
        ) {
            let mut maze = open_maze(3, 3, &[]);
            let edges: Vec<_> = maze.grid().edges().collect();
            for (&(a, b), _) in edges.iter().zip(&open).filter(|(_, open)| **open) {
                maze.open(a, b).map_err(|error| TestCaseError::fail(error.to_string()))?;
            }
            let levers: Vec<_> = picks
                .iter()
                .map(|&(a, b, once, handle)| {
                    let lever = Lever::new(Doors::new([edges[a], edges[b]]));
                    let lever = if once { lever.once() } else { lever };
                    match handle.map(|handle| edges[handle]) {
                        Some((a, b)) => lever.with_handle(a, b),
                        None => lever,
                    }
                })
                .collect();
            let start = (maze.clone(), maze.entry(), vec![false; levers.len()]);
            let reached = all_reached(start.clone(), &levers);
            let found = Puzzle::new(levers.clone())
                .find_trap(&maze)
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            let expected = reached.iter().any(|played| is_trapped(played, &levers));
            prop_assert_eq!(found.is_some(), expected);
            if let Some(trap) = found {
                let mut played = start;
                for pulled in trap.pulls() {
                    prop_assert!(played.0.walk(played.1).any(|cell| cell == pulled.cell()));
                    played.1 = pulled.cell();
                    let next = pull(&played, &levers, pulled.lever());
                    played = next.ok_or_else(|| TestCaseError::fail("out of reach"))?;
                }
                prop_assert!(played.0.walk(played.1).any(|cell| cell == trap.cell()));
                played.1 = trap.cell();
                prop_assert!(is_trapped(&played, &levers));
            }
        }
    }
}
