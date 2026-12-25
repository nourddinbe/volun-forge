use volun_core::{Grid, Maze, SquareGrid};

const UP: u8 = 1;
const RIGHT: u8 = 1 << 1;
const DOWN: u8 = 1 << 2;
const LEFT: u8 = 1 << 3;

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
    use volun_core::{Algorithm, CellId, Percent, Seed, ShareCode};

    const REFERENCE: &str = include_str!("../tests/walls.txt");
    const REFERENCE_SIZE: (u32, u32) = (9, 6);
    const REFERENCE_SEED: Seed = Seed::new(42);

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn hex(bytes: &[u8]) -> String {
        bytes
            .iter()
            .filter_map(|byte| char::from_digit(u32::from(*byte), 16))
            .collect()
    }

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
