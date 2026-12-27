use volun_core::{CellId, Grid, Maze, MazeError, Rng, Step};

use crate::{Event, Mutation};

/// A mutation that leaves one chosen wall open or closed.
///
/// It is for a wall that a person moves, with
/// [`DynamicMaze::run`](crate::DynamicMaze::run). A wall that is already as it
/// must be does not change and gives no event. It takes no random number. It
/// works with any grid.
///
/// ```
/// # use volun_core::{CellId, Maze, Rng, Seed, SquareGrid};
/// use volun_dynamic::{Event, Mutation, SetWall};
///
/// # let mut maze = Maze::new(SquareGrid::new(2, 1)?);
/// let (a, b) = (CellId::new(0), CellId::new(1));
/// let mut open = SetWall::open(a, b);
/// let mut rng = Rng::new(Seed::new(1));
/// assert_eq!(open.mutate(&mut maze, &mut rng)?, [Event::WallOpened(a, b)]);
/// assert_eq!(open.mutate(&mut maze, &mut rng)?, []);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetWall {
    step: Step,
}

impl SetWall {
    /// Creates the mutation that opens the wall between two cells.
    #[must_use]
    pub const fn open(a: CellId, b: CellId) -> Self {
        Self {
            step: Step::Open(a, b),
        }
    }

    /// Creates the mutation that closes the wall between two cells.
    #[must_use]
    pub const fn close(a: CellId, b: CellId) -> Self {
        Self {
            step: Step::Close(a, b),
        }
    }
}

impl<G: Grid> Mutation<G> for SetWall {
    fn mutate(&mut self, maze: &mut Maze<G>, _: &mut Rng) -> Result<Vec<Event>, MazeError> {
        let Some(event) = Event::from_step(self.step) else {
            return Ok(Vec::new());
        };
        let is_open = |maze: &Maze<G>| event.cells().is_some_and(|(a, b)| maze.is_open(a, b));
        let before = is_open(maze);
        maze.apply(self.step)?;
        let changed = before != is_open(maze);
        Ok(changed.then_some(event).into_iter().collect())
    }
}

#[cfg(test)]
mod tests {
    use volun_core::{Seed, SquareGrid};

    use super::*;
    use crate::testing::{id, open_maze, passages};

    fn run(maze: &mut Maze<SquareGrid>, mut wall: SetWall) -> Result<Vec<Event>, MazeError> {
        wall.mutate(maze, &mut Rng::new(Seed::new(1)))
    }

    #[test]
    fn a_wall_opens_once_and_closes_once() {
        let mut maze = open_maze(3, 1, &[(1, 2)]);
        let open = SetWall::open(id(0), id(1));
        let opened = Ok(vec![Event::WallOpened(id(0), id(1))]);
        assert_eq!(run(&mut maze, open), opened);
        assert_eq!(run(&mut maze, open), Ok(Vec::new()));
        assert_eq!(passages(&maze), [(0, 1), (1, 2)]);
        let close = SetWall::close(id(1), id(0));
        let closed = Ok(vec![Event::WallClosed(id(1), id(0))]);
        assert_eq!(run(&mut maze, close), closed);
        assert_eq!(run(&mut maze, close), Ok(Vec::new()));
        assert_eq!(passages(&maze), [(1, 2)]);
    }

    #[test]
    fn a_wall_between_cells_that_do_not_touch_is_an_error() {
        let mut maze = open_maze(3, 1, &[]);
        for wall in [SetWall::open(id(0), id(2)), SetWall::close(id(0), id(2))] {
            assert_eq!(run(&mut maze, wall), Err(MazeError::NotNeighbors));
        }
        assert_eq!(maze, open_maze(3, 1, &[]));
    }
}
