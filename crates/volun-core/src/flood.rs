use std::collections::VecDeque;

use crate::CellId;
use crate::cell_set::CellSet;

pub(crate) struct Reached {
    pub(crate) cell: CellId,
    pub(crate) from: Option<CellId>,
}

// The nearest cells come first, and the ones that are not in the grid are left out.
pub(crate) fn flood<I: Iterator<Item = CellId>>(
    cell_count: usize,
    start: CellId,
    next: impl Fn(CellId) -> I,
) -> impl Iterator<Item = Reached> {
    let mut seen = CellSet::new(cell_count);
    let mut queue = VecDeque::new();
    if seen.insert(start) {
        queue.push_back(Reached {
            cell: start,
            from: None,
        });
    }
    std::iter::from_fn(move || {
        let reached = queue.pop_front()?;
        for cell in next(reached.cell) {
            if seen.insert(cell) {
                queue.push_back(Reached {
                    cell,
                    from: Some(reached.cell),
                });
            }
        }
        Some(reached)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Islands, Outside, Ring, id};
    use crate::{Grid, testing::cells};

    fn reached<G: Grid>(grid: &G, start: u32) -> Vec<(CellId, Option<CellId>)> {
        flood(grid.cell_count(), id(start), |cell| grid.neighbors(cell))
            .map(|reached| (reached.cell, reached.from))
            .collect()
    }

    #[test]
    fn gives_each_cell_once_with_the_one_it_came_from() {
        let found = reached(&Ring(5), 0);
        let order: Vec<_> = found.iter().map(|(cell, _)| *cell).collect();
        assert_eq!(order, cells(&[0, 1, 4, 2, 3]));
        let from: Vec<_> = found.iter().filter_map(|(_, from)| *from).collect();
        assert_eq!(from, cells(&[0, 0, 1, 4]));
        assert_eq!(found[0].1, None);
    }

    #[test]
    fn stays_where_it_can_go() {
        assert_eq!(reached(&Islands, 2).len(), 2);
    }

    #[test]
    fn leaves_out_the_cells_that_are_not_in_the_grid() {
        assert_eq!(reached(&Outside, 0).len(), 4);
        assert_eq!(reached(&Ring(3), 9), []);
        assert_eq!(reached(&Ring(0), 0), []);
    }
}
