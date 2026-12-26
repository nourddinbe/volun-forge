use std::collections::VecDeque;

use crate::{CellId, Grid, Maze};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    In(CellId),
    Out(CellId),
}

impl Side {
    const fn index(self) -> usize {
        match self {
            Self::In(cell) => 2 * cell.index(),
            Self::Out(cell) => 2 * cell.index() + 1,
        }
    }
}

impl<G: Grid> Maze<G> {
    /// Finds as many routes as there can be that do not meet on the way.
    ///
    /// The routes go from `from` to `to`, and they share no other cell. Each one
    /// is the list of its cells, with both ends. They are not the shortest ones.
    ///
    /// A maze with no loops has one route. With two, a person can go around
    /// any cell that is blocked. There are none between a cell and itself.
    ///
    /// ```
    /// use volun_core::{CellId, Maze, SquareGrid};
    ///
    /// let mut maze = Maze::new(SquareGrid::new(2, 2)?);
    /// for (a, b) in [(0, 1), (1, 3), (0, 2), (2, 3)] {
    ///     maze.open(CellId::new(a), CellId::new(b))?;
    /// }
    /// assert_eq!(maze.routes(maze.entry(), maze.exit()).len(), 2);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn routes(&self, from: CellId, to: CellId) -> Vec<Vec<CellId>> {
        let mut routes = Routes::new(self, from, to);
        if from != to && self.grid().contains(from) && self.grid().contains(to) {
            while routes.add() {}
        }
        routes
            .firsts
            .iter()
            .map(|first| routes.follow(*first))
            .collect()
    }
}

// This is a maximum flow from one end to the other, where each cell has room for one route.
struct Routes<'a, G: Grid> {
    maze: &'a Maze<G>,
    from: CellId,
    to: CellId,
    firsts: Vec<CellId>,
    next: Vec<Option<CellId>>,
    before: Vec<Option<CellId>>,
}

impl<'a, G: Grid> Routes<'a, G> {
    fn new(maze: &'a Maze<G>, from: CellId, to: CellId) -> Self {
        let count = maze.grid().cell_count();
        Self {
            maze,
            from,
            to,
            firsts: Vec::new(),
            next: vec![None; count],
            before: vec![None; count],
        }
    }

    fn add(&mut self) -> bool {
        let start = Side::Out(self.from);
        let mut came_from = vec![None; 2 * self.next.len()];
        came_from[start.index()] = Some(start);
        let mut queue = VecDeque::from([start]);
        while let Some(side) = queue.pop_front() {
            if side == Side::In(self.to) {
                self.change(&came_from, side);
                return true;
            }
            for next in self.after(side) {
                let seen = &mut came_from[next.index()];
                if seen.is_none() {
                    *seen = Some(side);
                    queue.push_back(next);
                }
            }
        }
        false
    }

    fn after(&self, side: Side) -> impl Iterator<Item = Side> {
        let (Side::In(cell) | Side::Out(cell)) = side;
        let before = self.before[cell.index()];
        let is_out = side == Side::Out(cell);
        let on = self
            .maze
            .passages(cell)
            .filter(move |next| is_out && *next != self.from && !self.uses(cell, *next))
            .map(Side::In);
        let back = if is_out {
            before.map(|_| Side::In(cell))
        } else {
            Some(Side::Out(before.unwrap_or(cell)))
        };
        on.chain(back)
    }

    fn uses(&self, a: CellId, b: CellId) -> bool {
        if a == self.from {
            return self.firsts.contains(&b);
        }
        self.next[a.index()] == Some(b)
    }

    fn change(&mut self, came_from: &[Option<Side>], end: Side) {
        let mut added = Vec::new();
        let mut side = end;
        while let Some(before) = came_from[side.index()].filter(|before| *before != side) {
            match (before, side) {
                (Side::Out(a), Side::In(b)) if a != b => added.push((a, b)),
                (Side::In(b), Side::Out(a)) if a != b => self.remove(a, b),
                _ => {}
            }
            side = before;
        }
        for (a, b) in added {
            self.insert(a, b);
        }
    }

    fn remove(&mut self, a: CellId, b: CellId) {
        self.firsts.retain(|first| a != self.from || *first != b);
        self.next[a.index()] = None;
        self.before[b.index()] = None;
    }

    fn insert(&mut self, a: CellId, b: CellId) {
        if a == self.from {
            self.firsts.push(b);
        } else {
            self.next[a.index()] = Some(b);
        }
        if b != self.to {
            self.before[b.index()] = Some(a);
        }
    }

    fn follow(&self, first: CellId) -> Vec<CellId> {
        std::iter::once(self.from)
            .chain(std::iter::successors(Some(first), |cell| {
                self.next[cell.index()]
            }))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::SquareGrid;
    use crate::testing::{Ring, id, loopy, open_maze, reference_maze};

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn assert_apart<G: Grid>(maze: &Maze<G>, routes: &[Vec<CellId>], from: CellId, to: CellId) {
        let mut inside = BTreeSet::new();
        for route in routes {
            assert_eq!((route.first(), route.last()), (Some(&from), Some(&to)));
            assert!(route.windows(2).all(|step| maze.is_open(step[0], step[1])));
            assert!(
                route[1..route.len() - 1]
                    .iter()
                    .all(|cell| inside.insert(*cell))
            );
        }
        assert!(!inside.contains(&from) && !inside.contains(&to));
    }

    fn all_routes(maze: &Maze<SquareGrid>, route: &[CellId], to: CellId) -> Vec<Vec<CellId>> {
        let Some(&cell) = route.last() else {
            return Vec::new();
        };
        if cell == to {
            return vec![route.to_vec()];
        }
        maze.passages(cell)
            .filter(|next| !route.contains(next))
            .flat_map(|next| all_routes(maze, &[route, &[next]].concat(), to))
            .collect()
    }

    fn most_apart(routes: &[Vec<CellId>]) -> usize {
        let Some((route, rest)) = routes.split_first() else {
            return 0;
        };
        let inside = &route[1..route.len() - 1];
        let is_apart = |other: &&Vec<CellId>| !other.iter().any(|cell| inside.contains(cell));
        let apart: Vec<_> = rest.iter().filter(is_apart).cloned().collect();
        (1 + most_apart(&apart)).max(most_apart(rest))
    }

    #[test]
    fn a_maze_with_no_loops_has_the_only_route() -> TestResult {
        let maze = reference_maze()?;
        let routes = maze.routes(maze.entry(), maze.exit());
        let shortest = maze.solve(&crate::solvers::BreadthFirst, maze.entry(), maze.exit());
        assert_eq!(
            routes.iter().map(Vec::as_slice).collect::<Vec<_>>(),
            [shortest.path().ok_or("a path")?]
        );
        Ok(())
    }

    #[test]
    fn a_route_gives_way_when_that_makes_room_for_another() -> TestResult {
        let open = [
            (0, 1),
            (1, 2),
            (0, 3),
            (3, 4),
            (1, 4),
            (4, 5),
            (4, 7),
            (7, 8),
            (5, 8),
            (2, 5),
        ];
        let maze = open_maze(3, 3, &open)?;
        let routes = maze.routes(id(0), id(8));
        assert_eq!(routes.len(), 2);
        assert_apart(&maze, &routes, id(0), id(8));
        Ok(())
    }

    #[test]
    fn cells_that_touch_have_the_route_of_one_step() -> TestResult {
        let maze = open_maze(2, 2, &[(0, 1), (1, 3), (0, 2), (2, 3)])?;
        let routes = maze.routes(id(0), id(1));
        assert_eq!(
            routes,
            [vec![id(0), id(1)], vec![id(0), id(2), id(3), id(1)]]
        );
        Ok(())
    }

    #[test]
    fn there_are_no_routes_when_there_is_no_way() -> TestResult {
        let maze = open_maze(3, 1, &[(0, 1)])?;
        for (from, to) in [(0, 2), (0, 0), (0, 9), (9, 0)] {
            assert_eq!(maze.routes(id(from), id(to)).len(), 0);
        }
        Ok(())
    }

    #[test]
    fn it_works_with_big_mazes_and_with_other_grids() -> TestResult {
        let maze = loopy(40, 30, 5)?;
        let routes = maze.routes(id(615), id(48));
        assert_apart(&maze, &routes, id(615), id(48));
        let mut ring = Maze::new(Ring(9));
        let walls: Vec<_> = ring.grid().edges().collect();
        for (a, b) in walls {
            ring.open(a, b)?;
        }
        assert_eq!(ring.routes(id(0), id(4)).len(), 2);
        Ok(())
    }

    #[cfg(not(target_family = "wasm"))]
    mod properties {
        use proptest::prelude::any;
        use proptest::test_runner::TestCaseError;
        use proptest::{prop_assert, prop_assert_eq, proptest};

        use super::*;
        use crate::MazeError;

        proptest! {
            #[test]
            fn there_are_as_many_routes_as_brute_force_finds(
                open in proptest::collection::vec(any::<bool>(), 12),
                from in 0u32..9,
                to in 0u32..9,
            ) {
                let mut maze = open_maze(3, 3, &[]).map_err(|error| TestCaseError::fail(error.to_string()))?;
                let walls: Vec<_> = maze.grid().edges().zip(open).collect();
                for ((a, b), _) in walls.into_iter().filter(|wall| wall.1) {
                    maze.open(a, b).map_err(|error: MazeError| TestCaseError::fail(error.to_string()))?;
                }
                let routes = maze.routes(id(from), id(to));
                assert_apart(&maze, &routes, id(from), id(to));
                let every = if from == to { Vec::new() } else { all_routes(&maze, &[id(from)], id(to)) };
                prop_assert_eq!(routes.len(), most_apart(&every));
                prop_assert!(routes.len() <= 4);
            }
        }
    }
}
