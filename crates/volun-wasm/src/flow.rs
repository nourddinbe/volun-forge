use volun_core::solvers::FlowField;
use volun_core::{CellId, Grid, Maze, SquareGrid};
use wasm_bindgen::prelude::*;

use crate::number;

pub(crate) fn flow_field(maze: &Maze<SquareGrid>, target: &JsValue) -> Result<Vec<u32>, JsError> {
    let target = number::cell(target)
        .filter(|target| maze.grid().contains(*target))
        .ok_or_else(|| JsError::new("the target must be a cell of the grid"))?;
    Ok(next_cells(maze, &FlowField::new(maze, target)))
}

pub(crate) fn flow_field_to_nearest(
    maze: &Maze<SquareGrid>,
    targets: &[u32],
) -> Result<Vec<u32>, JsError> {
    let targets = || targets.iter().copied().map(CellId::new);
    if !targets().all(|target| maze.grid().contains(target)) {
        return Err(JsError::new("each target must be a cell of the grid"));
    }
    Ok(next_cells(maze, &FlowField::to_nearest(maze, targets())))
}

fn next_cells(maze: &Maze<SquareGrid>, field: &FlowField) -> Vec<u32> {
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
        let field = FlowField::new(&maze, CellId::new(2));
        assert_eq!(next_cells(&maze, &field), [1, 2, 2, 3]);
        Ok(())
    }
}
