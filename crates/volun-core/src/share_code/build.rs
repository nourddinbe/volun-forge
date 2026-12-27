use super::{Algorithm, ShareCode, ShareCodeError};
use crate::generators::{
    AldousBroder, BinaryTree, DepthFirst, Eller, GrowingTree, HuntAndKill, Kruskal, OriginShift,
    Prim, RecursiveDivision, Sidewinder, Wilson,
};
use crate::{Grid, HexagonalGrid, Maze, PolarGrid, SquareGrid, ToroidalGrid, TriangularGrid};

/// A grid that a share code can build a maze on.
///
/// It is implemented by the grids of the library only.
pub trait CodeGrid: sealed::CodeGridParts {}

impl<G: sealed::CodeGridParts> CodeGrid for G {}

mod sealed {
    use super::{Maze, ShareCode, ShareCodeError, carve_generic};
    use crate::grids::KnownGrid;

    pub trait CodeGridParts: KnownGrid {
        fn carve(code: &ShareCode, grid: Self) -> Result<Maze<Self>, ShareCodeError> {
            carve_generic(code, grid)
        }
    }
}

fn carve_generic<G: Grid>(code: &ShareCode, grid: G) -> Result<Maze<G>, ShareCodeError> {
    let builder = Maze::builder(grid).seed(code.seed).braid(code.braid);
    Ok(match code.algorithm {
        Algorithm::AldousBroder => builder.generator(AldousBroder).build()?,
        Algorithm::DepthFirst => builder.generator(DepthFirst).build()?,
        Algorithm::GrowingTree => builder.generator(GrowingTree::default()).build()?,
        Algorithm::HuntAndKill => builder.generator(HuntAndKill).build()?,
        Algorithm::Kruskal => builder.generator(Kruskal).build()?,
        Algorithm::OriginShift => builder.generator(OriginShift::default()).build()?,
        Algorithm::Prim => builder.generator(Prim).build()?,
        Algorithm::Wilson => builder.generator(Wilson).build()?,
        Algorithm::BinaryTree
        | Algorithm::Eller
        | Algorithm::RecursiveDivision
        | Algorithm::Sidewinder => {
            return Err(ShareCodeError::NotForGrid {
                algorithm: code.algorithm,
                grid: code.grid,
            });
        }
    })
}

impl sealed::CodeGridParts for SquareGrid {
    fn carve(code: &ShareCode, grid: Self) -> Result<Maze<Self>, ShareCodeError> {
        let builder = Maze::builder(grid).seed(code.seed).braid(code.braid);
        Ok(match code.algorithm {
            Algorithm::BinaryTree => builder.generator(BinaryTree).build()?,
            Algorithm::Eller => builder.generator(Eller).build()?,
            Algorithm::RecursiveDivision => builder.generator(RecursiveDivision).build()?,
            Algorithm::Sidewinder => builder.generator(Sidewinder).build()?,
            _ => carve_generic(code, grid)?,
        })
    }
}

impl sealed::CodeGridParts for ToroidalGrid {}
impl sealed::CodeGridParts for HexagonalGrid {}
impl sealed::CodeGridParts for TriangularGrid {}
impl sealed::CodeGridParts for PolarGrid {}
