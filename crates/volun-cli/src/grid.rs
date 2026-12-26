use volun_core::export::JsonGrid;
use volun_core::{
    CodeGrid, HexagonalGrid, Maze, PolarGrid, Shape, SquareGrid, ToroidalGrid, TriangularGrid,
};

pub(crate) trait CliGrid: CodeGrid + JsonGrid + Shape {
    fn as_square(_maze: &Maze<Self>) -> Option<&Maze<SquareGrid>> {
        None
    }
}

impl CliGrid for SquareGrid {
    fn as_square(maze: &Maze<Self>) -> Option<&Maze<SquareGrid>> {
        Some(maze)
    }
}

impl CliGrid for ToroidalGrid {}
impl CliGrid for HexagonalGrid {}
impl CliGrid for TriangularGrid {}
impl CliGrid for PolarGrid {}
