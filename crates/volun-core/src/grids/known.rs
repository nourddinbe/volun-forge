use crate::{
    Grid, GridError, GridKind, GridSize, HexagonalGrid, Limits, PolarGrid, SquareGrid,
    ToroidalGrid, TriangularGrid,
};

// The formats and the codes know a grid only by its kind and its size.
pub trait KnownGrid: Grid + Copy {
    const KIND: GridKind;

    fn size(&self) -> GridSize;

    fn from_size(size: GridSize, limits: Limits) -> Option<Result<Self, GridError>>;
}

macro_rules! rectangular_grid {
    ($grid:ident, $kind:ident) => {
        impl KnownGrid for $grid {
            const KIND: GridKind = GridKind::$kind;

            fn size(&self) -> GridSize {
                GridSize::Rectangle {
                    width: self.width(),
                    height: self.height(),
                }
            }

            fn from_size(size: GridSize, limits: Limits) -> Option<Result<Self, GridError>> {
                match size {
                    GridSize::Rectangle { width, height } => {
                        Some(Self::with_limits(width, height, limits))
                    }
                    GridSize::Rings(_) => None,
                }
            }
        }
    };
}

rectangular_grid!(SquareGrid, Square);
rectangular_grid!(ToroidalGrid, Toroidal);
rectangular_grid!(HexagonalGrid, Hexagonal);
rectangular_grid!(TriangularGrid, Triangular);

impl KnownGrid for PolarGrid {
    const KIND: GridKind = GridKind::Polar;

    fn size(&self) -> GridSize {
        GridSize::Rings(self.rings())
    }

    fn from_size(size: GridSize, limits: Limits) -> Option<Result<Self, GridError>> {
        match size {
            GridSize::Rings(rings) => Some(Self::with_limits(rings, limits)),
            GridSize::Rectangle { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check<G: KnownGrid + PartialEq + std::fmt::Debug>(grid: G) {
        let limits = Limits::new();
        assert_eq!(G::from_size(grid.size(), limits), Some(Ok(grid)));
        assert_eq!(
            G::from_size(grid.size(), limits.with_max_cells(1)),
            Some(Err(GridError::TooLarge))
        );
        let other = match grid.size() {
            GridSize::Rings(_) => GridSize::Rectangle {
                width: 4,
                height: 3,
            },
            GridSize::Rectangle { .. } => GridSize::Rings(3),
        };
        assert_eq!(G::from_size(other, limits), None);
    }

    #[test]
    fn the_size_of_a_grid_gives_it_back() -> Result<(), GridError> {
        check(SquareGrid::new(4, 3)?);
        check(ToroidalGrid::new(4, 3)?);
        check(HexagonalGrid::new(4, 3)?);
        check(TriangularGrid::new(4, 3)?);
        check(PolarGrid::new(3)?);
        Ok(())
    }
}
