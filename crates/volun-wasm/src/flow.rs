use volun_core::solvers::FlowField;
use volun_core::{CellId, Grid, Maze, SquareGrid};
use wasm_bindgen::prelude::*;

use crate::number;

pub(crate) fn flow_field(maze: &Maze<SquareGrid>, target: &JsValue) -> Result<Vec<u32>, JsError> {
    let target = number::whole(target)
        .and_then(|target| u32::try_from(target).ok())
        .map(CellId::new)
        .filter(|target| maze.grid().contains(*target))
        .ok_or_else(|| JsError::new("the target must be a cell of the grid"))?;
    Ok(next_cells(maze, target))
}

fn next_cells(maze: &Maze<SquareGrid>, target: CellId) -> Vec<u32> {
    let field = FlowField::new(maze, target);
    maze.grid()
        .cells()
        .map(|cell| field.direction(cell).unwrap_or(cell).value())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::TestResult;

    #[test]
    fn a_cell_gives_the_next_one_and_itself_when_there_is_none() -> TestResult {
        let mut maze = Maze::new(SquareGrid::new(4, 1)?);
        maze.open(CellId::new(0), CellId::new(1))?;
        maze.open(CellId::new(1), CellId::new(2))?;
        assert_eq!(next_cells(&maze, CellId::new(2)), [1, 2, 2, 3]);
        Ok(())
    }
}
