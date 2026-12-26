use std::collections::VecDeque;

use crate::{CellId, Grid, Maze};

const UNREACHED: u32 = u32::MAX;

/// A map that tells, from every cell, which way to go to reach a target.
///
/// There can be several targets, and each cell leads to the nearest one. One
/// search from the targets gives the answer for every cell, so many walkers
/// can go to the same place for the price of one search. It gives the next cell
/// and the number of steps, and it works with any grid.
///
/// A field is a picture of the maze when it was built. After a passage is
/// opened or closed, call [`rebuild`](Self::rebuild).
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::generators::DepthFirst;
/// use volun_core::solvers::FlowField;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(DepthFirst)
///     .seed(1)
///     .build()?;
/// let field = FlowField::new(&maze, maze.exit());
/// assert!(field.direction(maze.entry()).is_some());
/// assert_eq!(field.distance(maze.exit()), Some(0));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowField {
    targets: Vec<CellId>,
    distances: Vec<u32>,
    directions: Vec<Option<CellId>>,
}

impl FlowField {
    /// Builds the field of a maze for a target.
    #[must_use]
    pub fn new<G: Grid>(maze: &Maze<G>, target: CellId) -> Self {
        Self::to_nearest(maze, [target])
    }

    /// Builds the field that leads each cell to its nearest target.
    ///
    /// It is for a maze with several exits. A cell that has two targets
    /// at the same distance goes to the one that was given first.
    ///
    /// ```
    /// # use volun_core::generators::DepthFirst;
    /// # use volun_core::{Maze, Seed, SquareGrid};
    /// use volun_core::solvers::FlowField;
    ///
    /// # let maze = Maze::generate(SquareGrid::new(5, 5)?, &DepthFirst, Seed::new(1))?;
    /// let field = FlowField::to_nearest(&maze, [maze.entry(), maze.exit()]);
    /// assert_eq!(field.distance(maze.entry()), Some(0));
    /// assert_eq!(field.distance(maze.exit()), Some(0));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn to_nearest<G: Grid>(maze: &Maze<G>, targets: impl IntoIterator<Item = CellId>) -> Self {
        let mut field = Self {
            targets: targets.into_iter().collect(),
            distances: Vec::new(),
            directions: Vec::new(),
        };
        field.rebuild(maze);
        field
    }

    /// Builds the field again for the same targets, after the maze changed.
    pub fn rebuild<G: Grid>(&mut self, maze: &Maze<G>) {
        let count = maze.grid().cell_count();
        self.distances.clear();
        self.distances.resize(count, UNREACHED);
        self.directions.clear();
        self.directions.resize(count, None);
        let mut queue = VecDeque::new();
        for &target in &self.targets {
            if let Some(steps) = self.distances.get_mut(target.index()) {
                *steps = 0;
                queue.push_back(target);
            }
        }
        while let Some(cell) = queue.pop_front() {
            let steps = self.distances[cell.index()].saturating_add(1);
            for next in maze.passages(cell) {
                if self.distances[next.index()] == UNREACHED {
                    self.distances[next.index()] = steps;
                    self.directions[next.index()] = Some(cell);
                    queue.push_back(next);
                }
            }
        }
    }

    /// Returns the cells the field leads to, in the order they were given.
    #[must_use]
    pub fn targets(&self) -> &[CellId] {
        &self.targets
    }

    /// Returns the next cell on the way to the nearest target.
    ///
    /// It is `None` at a target, outside of the grid, and from a cell that
    /// has no way to any target.
    #[must_use]
    pub fn direction(&self, cell: CellId) -> Option<CellId> {
        self.directions.get(cell.index()).copied().flatten()
    }

    /// Returns the steps from `cell` to its target, or `None` if it has no way.
    #[must_use]
    pub fn distance(&self, cell: CellId) -> Option<u32> {
        self.distances
            .get(cell.index())
            .copied()
            .filter(|steps| *steps != UNREACHED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Ring, id, loopy, open_maze, reference_distances, reference_maze};
    use crate::{GridError, Seed, SquareGrid};

    fn assert_matches_the_distances<G: Grid>(field: &FlowField, maze: &Maze<G>) {
        let expected: Vec<_> = field
            .targets()
            .iter()
            .map(|target| reference_distances(maze, *target))
            .collect();
        for cell in maze.grid().cells() {
            let nearest = expected.iter().map(|steps| steps[cell.index()]).min();
            let steps = nearest.filter(|steps| *steps != u32::MAX);
            assert_eq!(field.distance(cell), steps, "cell {}", cell.index());
        }
    }

    fn assert_directions_lead_to_a_target<G: Grid>(field: &FlowField, maze: &Maze<G>) {
        for start in maze.grid().cells() {
            let Some(steps) = field.distance(start) else {
                continue;
            };
            let mut cell = start;
            for _ in 0..steps {
                let next = field.direction(cell);
                assert!(next.is_some_and(|next| maze.is_open(cell, next)));
                cell = next.unwrap_or(cell);
            }
            assert!(field.targets().contains(&cell), "from {}", start.index());
        }
    }

    #[test]
    fn gives_the_reference_directions() -> Result<(), Box<dyn std::error::Error>> {
        let field = FlowField::new(&reference_maze()?, id(11));
        let directions: Vec<_> = (0..12)
            .map(|cell| field.direction(id(cell)).map(CellId::index))
            .collect();
        assert_eq!(
            directions,
            [
                Some(4),
                Some(0),
                Some(1),
                Some(7),
                Some(8),
                Some(6),
                Some(10),
                Some(11),
                Some(9),
                Some(5),
                Some(11),
                None
            ]
        );
        Ok(())
    }

    #[test]
    fn gives_the_distance_in_steps() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let field = FlowField::new(&maze, id(11));
        assert_eq!(field.distance(id(11)), Some(0));
        assert_eq!(field.distance(id(0)), Some(7));
        assert_eq!(field.distance(id(2)), Some(9));
        assert_matches_the_distances(&field, &maze);
        Ok(())
    }

    #[test]
    fn the_directions_lead_to_the_target_in_as_many_steps_as_the_distance()
    -> Result<(), Box<dyn std::error::Error>> {
        let perfect = reference_maze()?;
        assert_directions_lead_to_a_target(&FlowField::new(&perfect, id(5)), &perfect);
        let with_loops = loopy(12, 9, 3)?;
        let field = FlowField::new(&with_loops, id(40));
        assert_matches_the_distances(&field, &with_loops);
        assert_directions_lead_to_a_target(&field, &with_loops);
        Ok(())
    }

    #[test]
    fn the_target_has_no_direction() -> Result<(), Box<dyn std::error::Error>> {
        let field = FlowField::new(&reference_maze()?, id(5));
        assert_eq!(field.targets(), [id(5)]);
        assert_eq!(field.direction(id(5)), None);
        assert_eq!(field.distance(id(5)), Some(0));
        Ok(())
    }

    #[test]
    fn each_cell_goes_to_the_nearest_of_several_targets() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = loopy(12, 9, 3)?;
        for targets in [vec![0, 107], vec![40, 5, 90], vec![7, 7]] {
            let field = FlowField::to_nearest(&maze, targets.into_iter().map(id));
            assert_matches_the_distances(&field, &maze);
            assert_directions_lead_to_a_target(&field, &maze);
        }
        Ok(())
    }

    #[test]
    fn a_cell_between_two_targets_goes_to_the_first_one() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = open_maze(3, 1, &[(0, 1), (1, 2)])?;
        for (first, second) in [(0, 2), (2, 0)] {
            let field = FlowField::to_nearest(&maze, [id(first), id(second)]);
            assert_eq!(field.direction(id(1)), Some(id(first)));
        }
        Ok(())
    }

    #[test]
    fn the_targets_outside_of_the_grid_are_left_out() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let field = FlowField::to_nearest(&maze, [id(99), id(5)]);
        assert_eq!(
            field.direction(id(0)),
            FlowField::new(&maze, id(5)).direction(id(0))
        );
        let nowhere = FlowField::to_nearest(&maze, []);
        assert_eq!(nowhere.distance(id(0)), None);
        Ok(())
    }

    #[test]
    fn a_cell_outside_of_the_grid_has_nothing() -> Result<(), Box<dyn std::error::Error>> {
        let field = FlowField::new(&reference_maze()?, id(5));
        assert_eq!(field.direction(id(99)), None);
        assert_eq!(field.distance(id(99)), None);
        Ok(())
    }

    #[test]
    fn a_target_outside_of_the_grid_leads_nowhere() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let field = FlowField::new(&maze, id(99));
        assert!(
            maze.grid()
                .cells()
                .all(|cell| field.distance(cell).is_none())
        );
        assert!(
            maze.grid()
                .cells()
                .all(|cell| field.direction(cell).is_none())
        );
        Ok(())
    }

    #[test]
    fn a_cell_with_no_way_to_the_target_has_no_direction() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(2, 2)?);
        let field = FlowField::new(&maze, id(0));
        assert_eq!(field.distance(id(0)), Some(0));
        assert_eq!(field.distance(id(3)), None);
        assert_eq!(field.direction(id(3)), None);
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(9), &crate::generators::DepthFirst, Seed::new(2))?;
        let field = FlowField::new(&maze, id(3));
        assert_matches_the_distances(&field, &maze);
        assert_directions_lead_to_a_target(&field, &maze);
        Ok(())
    }

    #[test]
    fn a_new_passage_is_seen_after_the_rebuild() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = reference_maze()?;
        let mut field = FlowField::new(&maze, id(11));
        assert_eq!(field.distance(id(0)), Some(7));
        maze.open(id(1), id(5))?;
        assert_eq!(field.distance(id(0)), Some(7));
        field.rebuild(&maze);
        assert_eq!(field.distance(id(0)), Some(5));
        assert_eq!(field, FlowField::new(&maze, id(11)));
        assert_matches_the_distances(&field, &maze);
        Ok(())
    }

    #[test]
    fn a_closed_passage_is_seen_after_the_rebuild() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = reference_maze()?;
        let mut field = FlowField::new(&maze, id(11));
        maze.close(id(0), id(4))?;
        field.rebuild(&maze);
        assert_eq!(field.distance(id(0)), None);
        assert_eq!(field.direction(id(2)), None);
        assert_eq!(field.distance(id(4)), Some(6));
        assert_matches_the_distances(&field, &maze);
        Ok(())
    }
}
