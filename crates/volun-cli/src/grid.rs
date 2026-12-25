use volun_core::export::JsonGrid;
use volun_core::{
    CodeGrid, HexagonalGrid, Maze, PolarGrid, Shape, SquareGrid, ToroidalGrid, TriangularGrid,
};

pub(crate) trait CliGrid: CodeGrid + JsonGrid {
    type Drawn: Shape;

    fn as_drawn(maze: &Maze<Self>) -> Option<&Maze<Self::Drawn>>;

    fn as_square(_maze: &Maze<Self>) -> Option<&Maze<SquareGrid>> {
        None
    }
}

impl CliGrid for SquareGrid {
    type Drawn = Self;

    fn as_drawn(maze: &Maze<Self>) -> Option<&Maze<Self>> {
        Some(maze)
    }

    fn as_square(maze: &Maze<Self>) -> Option<&Maze<SquareGrid>> {
        Some(maze)
    }
}

impl CliGrid for ToroidalGrid {
    type Drawn = SquareGrid;

    fn as_drawn(_maze: &Maze<Self>) -> Option<&Maze<SquareGrid>> {
        None
    }
}

macro_rules! drawn_grid {
    ($grid:ty) => {
        impl CliGrid for $grid {
            type Drawn = Self;

            fn as_drawn(maze: &Maze<Self>) -> Option<&Maze<Self>> {
                Some(maze)
            }
        }
    };
}

drawn_grid!(HexagonalGrid);
drawn_grid!(TriangularGrid);
drawn_grid!(PolarGrid);
