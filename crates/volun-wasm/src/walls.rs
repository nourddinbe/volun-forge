use volun_core::{Grid, Maze, MazeError, SquareGrid};

const UP: u8 = 1;
const RIGHT: u8 = 1 << 1;
const DOWN: u8 = 1 << 2;
const LEFT: u8 = 1 << 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum WallsError {
    #[error("the walls must have one byte for each cell")]
    WrongLength,
    #[error("the walls of the cell {0} do not fit the cells around it or the border")]
    DoNotFit(usize),
    #[error(transparent)]
    Maze(#[from] MazeError),
}

pub(crate) fn walls(maze: &Maze<SquareGrid>) -> Vec<u8> {
    let width = maze.grid().width();
    maze.grid()
        .cells()
        .map(|cell| {
            maze.passages(cell)
                .fold(UP | RIGHT | DOWN | LEFT, |walls, next| {
                    walls & !side(cell.value(), next.value(), width)
                })
        })
        .collect()
}

pub(crate) fn maze(grid: SquareGrid, bytes: &[u8]) -> Result<Maze<SquareGrid>, WallsError> {
    if bytes.len() != grid.cell_count() {
        return Err(WallsError::WrongLength);
    }
    let mut maze = Maze::new(grid);
    for (a, b) in grid.edges() {
        if bytes[a.index()] & side(a.value(), b.value(), grid.width()) == 0 {
            maze.open(a, b)?;
        }
    }
    let kept = walls(&maze);
    match kept.iter().zip(bytes).position(|(kept, byte)| kept != byte) {
        Some(cell) => Err(WallsError::DoNotFit(cell)),
        None => Ok(maze),
    }
}

const fn side(cell: u32, next: u32, width: u32) -> u8 {
    // With one column the cell below is also the next one, so the rows go first.
    if next == cell + width {
        DOWN
    } else if next + width == cell {
        UP
    } else if next > cell {
        RIGHT
    } else {
        LEFT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{REFERENCE_SEED, REFERENCE_SIZE, TestResult, hex};
    use volun_core::{Algorithm, CellId, Percent, ShareCode};

    const REFERENCE: &str = include_str!("../tests/walls.txt");

    #[test]
    fn a_maze_with_no_passages_has_every_wall() -> TestResult {
        assert_eq!(walls(&Maze::new(SquareGrid::new(3, 2)?)), [0b1111; 6]);
        Ok(())
    }

    #[test]
    fn a_passage_takes_a_wall_from_each_of_its_cells() -> TestResult {
        let mut maze = Maze::new(SquareGrid::new(2, 2)?);
        maze.open(CellId::new(0), CellId::new(1))?;
        maze.open(CellId::new(1), CellId::new(3))?;
        assert_eq!(walls(&maze), [0b1101, 0b0011, 0b1111, 0b1110]);
        Ok(())
    }

    #[test]
    fn a_grid_of_one_column_opens_up_and_down() -> TestResult {
        let mut maze = Maze::new(SquareGrid::new(1, 2)?);
        maze.open(CellId::new(0), CellId::new(1))?;
        assert_eq!(walls(&maze), [0b1011, 0b1110]);
        Ok(())
    }

    #[test]
    fn the_walls_make_the_same_maze_on_every_shape_of_grid() -> TestResult {
        for (width, height) in [(1, 1), (1, 7), (7, 1), REFERENCE_SIZE] {
            let braid = Percent::new(50);
            let code = ShareCode::new(Algorithm::Wilson, width, height, REFERENCE_SEED, braid);
            let made = code.build()?;
            assert_eq!(maze(*made.grid(), &walls(&made))?, made);
        }
        Ok(())
    }

    #[test]
    fn walls_of_another_size_are_an_error() -> TestResult {
        let grid = SquareGrid::new(2, 1)?;
        for bytes in [&[][..], &[0b1111], &[0b1111; 3]] {
            assert_eq!(maze(grid, bytes), Err(WallsError::WrongLength));
        }
        Ok(())
    }

    #[test]
    fn walls_that_do_not_fit_say_the_first_cell_that_is_wrong() -> TestResult {
        let grid = SquareGrid::new(2, 1)?;
        let open_border = [0b0111, 0b1111];
        let only_one_side = [0b1111, 0b0111];
        let unknown_bit = [0b1101, 0b1_0111];
        for (bytes, cell) in [(open_border, 0), (only_one_side, 1), (unknown_bit, 1)] {
            assert_eq!(maze(grid, &bytes), Err(WallsError::DoNotFit(cell)));
        }
        Ok(())
    }

    #[test]
    fn every_algorithm_gives_the_walls_that_the_package_must_give() -> TestResult {
        let (width, height) = REFERENCE_SIZE;
        let made = Algorithm::ALL
            .iter()
            .map(|&algorithm| {
                let code = ShareCode::new(algorithm, width, height, REFERENCE_SEED, Percent::NONE);
                Ok(format!(
                    "{} {}\n",
                    algorithm.name(),
                    hex(&walls(&code.build()?))
                ))
            })
            .collect::<Result<String, volun_core::ShareCodeError>>()?;
        assert_eq!(made, REFERENCE);
        Ok(())
    }
}
