//! Short texts that rebuild a maze.

mod algorithm;
mod build;
mod read;
#[cfg(test)]
mod tests;

pub use algorithm::Algorithm;
pub use build::CodeGrid;

use std::fmt;

use crate::{GridError, GridKind, GridSize, Limits, Maze, MazeError, Percent, Seed};

const GENERATION: u32 = 1;

/// The error of reading or building a share code.
///
/// The text that is wrong is shown escaped and cut to 32 characters, so a long
/// or hostile code cannot fill a screen.
///
/// ```
/// use volun_core::{ShareCode, ShareCodeError};
///
/// assert_eq!("nonsense".parse::<ShareCode>(), Err(ShareCodeError::NotACode));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ShareCodeError {
    /// The text is not a share code.
    #[error("a share code looks like VF1-wilson-40x30-42")]
    NotACode,
    /// The code was made by a generation that this version does not know.
    #[error("the generation {0:?} of the share code is not known, this version reads generation 1")]
    UnsupportedGeneration(String),
    /// The name of the algorithm is not known.
    #[error("unknown algorithm {0:?}")]
    UnknownAlgorithm(String),
    /// The size is not two numbers joined by an x.
    #[error("{0:?} is not a size, a size looks like 40x30")]
    BadSize(String),
    /// The seed is not a whole number.
    #[error("{0:?} is not a seed, a seed is a whole number")]
    BadSeed(String),
    /// The braid is not a b followed by a number from 0 to 100.
    #[error("{0:?} is not a braid, a braid looks like b20")]
    BadBraid(String),
    /// The algorithm cannot make a maze on that shape of grid.
    #[error("the algorithm {} does not work on a {grid} grid", .algorithm.name())]
    NotForGrid {
        /// The algorithm of the code.
        algorithm: Algorithm,
        /// The shape of the grid of the code.
        grid: GridKind,
    },
    /// The size is not the kind of size that the shape of grid takes.
    #[error("a {grid} grid does not take a size like that")]
    SizeNotForGrid {
        /// The shape of the grid of the code.
        grid: GridKind,
    },
    /// The code is for another shape of grid than the one asked for.
    #[error("the code is for a {found} grid, not for a {wanted} grid")]
    WrongGrid {
        /// The shape of the grid in the code.
        found: GridKind,
        /// The shape of the grid that was asked for.
        wanted: GridKind,
    },
    /// The size does not make a grid.
    #[error(transparent)]
    Grid(#[from] GridError),
    /// The maze could not be made.
    #[error(transparent)]
    Maze(#[from] MazeError),
}

/// A short text that rebuilds a maze.
///
/// It holds the generation, the algorithm, the grid, the size, the seed and, if
/// there is one, the braid.
///
/// ```text
/// VF1-wilson-40x30-42-b20
/// VF1-wilson-hexagonal-40x30-42
/// VF1-wilson-polar-12-42
/// ```
///
/// The square grid is the one that is left out, so the codes of before still
/// work. The generation goes up only if the maze that some algorithm makes for
/// a seed changes, so a code of a generation always gives the same maze. The
/// code does not keep a custom entry or exit, only the default ones.
///
/// ```
/// use volun_core::{ShareCode, SquareGrid};
///
/// let code: ShareCode = "VF1-depth-first-4x3-7".parse()?;
/// let maze = code.build::<SquareGrid>()?;
/// assert!(maze.is_perfect());
/// assert_eq!(code.to_string(), "VF1-depth-first-4x3-7");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShareCode {
    algorithm: Algorithm,
    grid: GridKind,
    size: GridSize,
    seed: Seed,
    braid: Percent,
}

impl ShareCode {
    /// Creates a code for a maze of a square grid.
    #[must_use]
    pub const fn new(
        algorithm: Algorithm,
        width: u32,
        height: u32,
        seed: Seed,
        braid: Percent,
    ) -> Self {
        Self {
            algorithm,
            grid: GridKind::Square,
            size: GridSize::Rectangle { width, height },
            seed,
            braid,
        }
    }

    /// Creates a code for a maze of any shape of grid.
    ///
    /// ```
    /// use volun_core::{Algorithm, GridKind, GridSize, Percent, Seed, ShareCode};
    ///
    /// let (seed, braid) = (Seed::new(42), Percent::NONE);
    /// let code = ShareCode::on(GridKind::Polar, GridSize::Rings(12), Algorithm::Wilson, seed, braid)?;
    /// assert_eq!(code.to_string(), "VF1-wilson-polar-12-42");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::SizeNotForGrid`] when the size is rings and the
    /// grid is not polar, or the other way round, and
    /// [`ShareCodeError::NotForGrid`] when the algorithm cannot make a maze on
    /// that shape of grid.
    pub fn on(
        grid: GridKind,
        size: GridSize,
        algorithm: Algorithm,
        seed: Seed,
        braid: Percent,
    ) -> Result<Self, ShareCodeError> {
        if !size.fits(grid) {
            return Err(ShareCodeError::SizeNotForGrid { grid });
        }
        if !algorithm.works_on(grid) {
            return Err(ShareCodeError::NotForGrid { algorithm, grid });
        }
        Ok(Self {
            algorithm,
            grid,
            size,
            seed,
            braid,
        })
    }

    /// Returns the algorithm.
    #[must_use]
    pub const fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Returns the shape of the grid.
    #[must_use]
    pub const fn grid(&self) -> GridKind {
        self.grid
    }

    /// Returns the size of the grid.
    #[must_use]
    pub const fn size(&self) -> GridSize {
        self.size
    }

    /// Returns the seed.
    #[must_use]
    pub const fn seed(&self) -> Seed {
        self.seed
    }

    /// Returns the braid. It is none when the code has no braid.
    #[must_use]
    pub const fn braid(&self) -> Percent {
        self.braid
    }

    /// Makes the maze of the code, with the default [`Limits`].
    ///
    /// A code can come from anywhere, so a size over the default limit gives an
    /// error and asks for no memory. The type of the grid must be the shape that
    /// the code names, which [`grid`](Self::grid) tells.
    ///
    /// ```
    /// use volun_core::{ShareCode, SquareGrid};
    ///
    /// let code: ShareCode = "VF1-wilson-8x6-42".parse()?;
    /// assert!(code.build::<SquareGrid>()?.is_perfect());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::WrongGrid`] when the code is for another shape
    /// of grid than `G`, and [`ShareCodeError::Grid`] when the size does not
    /// make a grid or is over the limits.
    pub fn build<G: CodeGrid>(&self) -> Result<Maze<G>, ShareCodeError> {
        self.build_with_limits(Limits::new())
    }

    /// Makes the maze of the code, with the limits that are given.
    ///
    /// Use it only when the source of the code can be trusted.
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::WrongGrid`] when the code is for another shape
    /// of grid than `G`, and [`ShareCodeError::Grid`] when the size does not
    /// make a grid or is over the limits.
    pub fn build_with_limits<G: CodeGrid>(
        &self,
        limits: Limits,
    ) -> Result<Maze<G>, ShareCodeError> {
        if G::KIND != self.grid {
            return Err(ShareCodeError::WrongGrid {
                found: self.grid,
                wanted: G::KIND,
            });
        }
        let grid = G::from_size(self.size, limits)
            .ok_or(ShareCodeError::SizeNotForGrid { grid: self.grid })??;
        G::carve(self, grid)
    }
}

impl fmt::Display for ShareCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "VF{GENERATION}-{}", self.algorithm.name())?;
        if self.grid != GridKind::Square {
            write!(formatter, "-{}", self.grid)?;
        }
        write!(formatter, "-{}-{}", self.size, self.seed.value())?;
        if self.braid != Percent::NONE {
            write!(formatter, "-b{}", self.braid.value())?;
        }
        Ok(())
    }
}
