use super::*;
use crate::generators::{DepthFirst, Wilson};
use crate::{HexagonalGrid, PolarGrid, SquareGrid, ToroidalGrid, TriangularGrid};

fn code(text: &str) -> Result<ShareCode, ShareCodeError> {
    text.parse()
}

#[test]
fn writes_the_code_with_and_without_a_braid() {
    let plain = ShareCode::new(Algorithm::DepthFirst, 4, 3, Seed::new(7), Percent::NONE);
    assert_eq!(plain.to_string(), "VF1-depth-first-4x3-7");
    let braided = ShareCode::new(Algorithm::Wilson, 40, 30, Seed::new(42), Percent::new(20));
    assert_eq!(braided.to_string(), "VF1-wilson-40x30-42-b20");
}

#[test]
fn reading_what_was_written_gives_the_same_code() -> Result<(), ShareCodeError> {
    for &algorithm in Algorithm::ALL {
        for braid in [Percent::NONE, Percent::new(35), Percent::ALL] {
            let original = ShareCode::new(algorithm, 40, 30, Seed::new(u64::MAX), braid);
            assert_eq!(code(&original.to_string())?, original);
        }
    }
    Ok(())
}

#[test]
fn reads_the_parts_of_a_code() -> Result<(), ShareCodeError> {
    let parsed = code("VF1-recursive-division-12x7-99-b5")?;
    assert_eq!(parsed.algorithm(), Algorithm::RecursiveDivision);
    assert_eq!(parsed.size(), rectangle(12, 7));
    assert_eq!(parsed.seed(), Seed::new(99));
    assert_eq!(parsed.braid(), Percent::new(5));
    assert_eq!(code("VF1-sidewinder-3x3-0")?.braid(), Percent::NONE);
    Ok(())
}

#[test]
fn does_not_mind_the_case() -> Result<(), ShareCodeError> {
    assert_eq!(
        code("vf1-WILSON-40X30-42-B20")?,
        code("VF1-wilson-40x30-42-b20")?
    );
    Ok(())
}

#[test]
fn says_when_the_text_is_not_a_code() {
    assert_eq!(code(""), Err(ShareCodeError::NotACode));
    assert_eq!(code("hello"), Err(ShareCodeError::NotACode));
    assert_eq!(code("wilson-4x3-7"), Err(ShareCodeError::NotACode));
    assert_eq!(code("VF-wilson-4x3-7"), Err(ShareCodeError::NotACode));
}

#[test]
fn says_when_the_generation_is_not_known() {
    assert_eq!(
        code("VF2-wilson-4x3-7"),
        Err(ShareCodeError::UnsupportedGeneration("2".to_owned()))
    );
}

#[test]
fn says_what_part_is_wrong() {
    assert_eq!(
        code("VF1-maze-4x3-7"),
        Err(ShareCodeError::UnknownAlgorithm("maze".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-4-7"),
        Err(ShareCodeError::BadSize("4".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-4x-7"),
        Err(ShareCodeError::BadSize("4x".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-4x3"),
        Err(ShareCodeError::BadSeed("4x3".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-4x3-x"),
        Err(ShareCodeError::BadSeed("x".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-4x3--7"),
        Err(ShareCodeError::BadSize(String::new()))
    );
    assert_eq!(
        code("VF1-wilson-4x3-18446744073709551616"),
        Err(ShareCodeError::BadSeed("18446744073709551616".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-4x3-7-b101"),
        Err(ShareCodeError::BadBraid("b101".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-4x3-7-b"),
        Err(ShareCodeError::BadBraid("b".to_owned()))
    );
}

#[test]
fn a_code_of_a_huge_size_is_refused_and_builds_nothing() -> Result<(), ShareCodeError> {
    let hostile = code("VF1-depth-first-65535x65535-1")?;
    assert_eq!(
        hostile.build::<SquareGrid>(),
        Err(ShareCodeError::Grid(GridError::TooLarge))
    );
    let over = code("VF1-wilson-4097x4096-1")?;
    assert_eq!(
        over.build::<SquareGrid>(),
        Err(ShareCodeError::Grid(GridError::TooLarge))
    );
    Ok(())
}

#[test]
fn the_limits_of_a_code_can_be_changed_on_purpose() -> Result<(), Box<dyn std::error::Error>> {
    let ten_by_eleven = code("VF1-wilson-11x10-1")?;
    let less = Limits::new().with_max_cells(109);
    assert_eq!(
        ten_by_eleven.build_with_limits::<SquareGrid>(less),
        Err(ShareCodeError::Grid(GridError::TooLarge))
    );
    let exact = Limits::new().with_max_cells(110);
    assert!(
        ten_by_eleven
            .build_with_limits::<SquareGrid>(exact)?
            .is_perfect()
    );
    Ok(())
}

#[test]
fn a_size_of_zero_is_read_but_does_not_build() -> Result<(), ShareCodeError> {
    assert_eq!(
        code("VF1-wilson-0x3-7")?.build::<SquareGrid>(),
        Err(ShareCodeError::Grid(GridError::Empty))
    );
    Ok(())
}

#[test]
fn builds_the_maze_that_the_builder_makes() -> Result<(), Box<dyn std::error::Error>> {
    let built = code("VF1-depth-first-4x3-7")?.build()?;
    let made = Maze::generate(SquareGrid::new(4, 3)?, &DepthFirst, Seed::new(7))?;
    assert_eq!(built, made);
    let braided = code("VF1-wilson-12x9-5-b40")?.build()?;
    let by_builder = Maze::builder(SquareGrid::new(12, 9)?)
        .generator(Wilson)
        .seed(5)
        .braid(Percent::new(40))
        .build()?;
    assert_eq!(braided, by_builder);
    Ok(())
}

#[test]
fn every_algorithm_builds_a_perfect_maze() -> Result<(), Box<dyn std::error::Error>> {
    for &algorithm in Algorithm::ALL {
        let maze =
            ShareCode::new(algorithm, 10, 8, Seed::new(3), Percent::NONE).build::<SquareGrid>()?;
        assert!(maze.is_perfect(), "{}", algorithm.name());
    }
    Ok(())
}

#[test]
fn an_error_shows_the_text_with_its_control_characters_escaped() {
    let message = code("VF1-wi\u{1b}[2Jn-4x3-7").map_err(|error| error.to_string());
    assert_eq!(
        message,
        Err("unknown algorithm \"wi\\u{1b}[2jn\"".to_owned())
    );
}

#[test]
fn an_error_keeps_only_the_start_of_a_long_text() {
    for text in [
        format!("VF1-{}-4x3-7", "a".repeat(100_000)),
        format!("VF1-wilson-{}-7", "4".repeat(100_000)),
        format!("VF1-wilson-4x3-{}", "7".repeat(100_000)),
        format!("VF1-wilson-4x3-7-b{}", "1".repeat(100_000)),
        format!("VF{}-wilson-4x3-7", "2".repeat(100_000)),
    ] {
        let message = code(&text).map_err(|error| error.to_string());
        assert!(
            matches!(&message, Err(shown) if shown.len() < 200),
            "{message:?}"
        );
    }
}

fn rectangle(width: u32, height: u32) -> GridSize {
    GridSize::Rectangle { width, height }
}

fn on(grid: GridKind, size: GridSize, algorithm: Algorithm) -> ShareCode {
    let made = ShareCode::on(grid, size, algorithm, Seed::new(42), Percent::NONE);
    made.unwrap_or_else(|error| panic!("{grid} {algorithm:?}: {error}"))
}

#[test]
fn writes_the_grid_in_the_code_unless_it_is_square() {
    let plain = |grid, size| on(grid, size, Algorithm::Wilson).to_string();
    assert_eq!(
        plain(GridKind::Square, rectangle(40, 30)),
        "VF1-wilson-40x30-42"
    );
    assert_eq!(
        plain(GridKind::Hexagonal, rectangle(40, 30)),
        "VF1-wilson-hexagonal-40x30-42"
    );
    assert_eq!(
        plain(GridKind::Toroidal, rectangle(8, 6)),
        "VF1-wilson-toroidal-8x6-42"
    );
    assert_eq!(
        plain(GridKind::Triangular, rectangle(9, 5)),
        "VF1-wilson-triangular-9x5-42"
    );
    assert_eq!(
        plain(GridKind::Polar, GridSize::Rings(12)),
        "VF1-wilson-polar-12-42"
    );
    let braided = ShareCode::on(
        GridKind::Polar,
        GridSize::Rings(12),
        Algorithm::DepthFirst,
        Seed::new(7),
        Percent::new(20),
    );
    assert_eq!(
        braided.map(|code| code.to_string()),
        Ok("VF1-depth-first-polar-12-7-b20".to_owned())
    );
}

#[test]
fn a_code_of_a_square_grid_made_with_new_has_no_grid_in_it() {
    let made = ShareCode::new(Algorithm::Wilson, 4, 3, Seed::new(7), Percent::NONE);
    assert_eq!(made.grid(), GridKind::Square);
    assert_eq!(made.size(), rectangle(4, 3));
    assert_eq!(made.to_string(), "VF1-wilson-4x3-7");
}

#[test]
fn reading_what_was_written_gives_the_same_code_on_every_grid() -> Result<(), ShareCodeError> {
    for &grid in GridKind::ALL {
        let size = if grid == GridKind::Polar {
            GridSize::Rings(9)
        } else {
            rectangle(7, 5)
        };
        for &algorithm in Algorithm::ALL.iter().filter(|a| a.works_on(grid)) {
            for braid in [Percent::NONE, Percent::new(35), Percent::ALL] {
                let original = ShareCode::on(grid, size, algorithm, Seed::new(u64::MAX), braid)?;
                assert_eq!(code(&original.to_string())?, original, "{original}");
            }
        }
    }
    Ok(())
}

#[test]
fn reads_the_parts_of_a_code_with_a_grid() -> Result<(), ShareCodeError> {
    let hexagonal = code("VF1-hunt-and-kill-hexagonal-12x7-99-b5")?;
    assert_eq!(hexagonal.algorithm(), Algorithm::HuntAndKill);
    assert_eq!(hexagonal.grid(), GridKind::Hexagonal);
    assert_eq!(hexagonal.size(), rectangle(12, 7));
    assert_eq!(hexagonal.seed(), Seed::new(99));
    assert_eq!(hexagonal.braid(), Percent::new(5));
    let polar = code("VF1-prim-polar-12-0")?;
    assert_eq!(
        (polar.grid(), polar.size()),
        (GridKind::Polar, GridSize::Rings(12))
    );
    Ok(())
}

#[test]
fn a_code_may_say_square_and_it_reads_the_same() -> Result<(), ShareCodeError> {
    assert_eq!(code("VF1-wilson-square-4x3-7")?, code("VF1-wilson-4x3-7")?);
    assert_eq!(
        code("vf1-WILSON-POLAR-12-42")?,
        code("VF1-wilson-polar-12-42")?
    );
    Ok(())
}

#[test]
fn says_when_the_algorithm_cannot_work_on_the_grid() {
    for name in ["binary-tree", "eller", "recursive-division", "sidewinder"] {
        for grid in ["toroidal", "hexagonal", "triangular"] {
            let text = format!("VF1-{name}-{grid}-4x3-7");
            assert!(
                matches!(code(&text), Err(ShareCodeError::NotForGrid { .. })),
                "{text}"
            );
        }
        assert!(matches!(
            code(&format!("VF1-{name}-polar-4-7")),
            Err(ShareCodeError::NotForGrid { .. })
        ));
        assert!(code(&format!("VF1-{name}-4x3-7")).is_ok());
    }
    assert_eq!(
        code("VF1-sidewinder-hexagonal-4x3-7"),
        Err(ShareCodeError::NotForGrid {
            algorithm: Algorithm::Sidewinder,
            grid: GridKind::Hexagonal
        })
    );
    assert_eq!(
        ShareCode::on(
            GridKind::Polar,
            GridSize::Rings(4),
            Algorithm::Eller,
            Seed::new(1),
            Percent::NONE
        ),
        Err(ShareCodeError::NotForGrid {
            algorithm: Algorithm::Eller,
            grid: GridKind::Polar
        })
    );
}

#[test]
fn says_when_the_size_is_not_the_one_of_the_grid() {
    assert_eq!(
        code("VF1-wilson-polar-4x3-7"),
        Err(ShareCodeError::BadSize("4x3".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-hexagonal-12-7"),
        Err(ShareCodeError::BadSize("12".to_owned()))
    );
    assert_eq!(
        code("VF1-wilson-polar--7"),
        Err(ShareCodeError::BadSize(String::new()))
    );
    for (grid, size) in [
        (GridKind::Polar, rectangle(4, 3)),
        (GridKind::Hexagonal, GridSize::Rings(4)),
        (GridKind::Square, GridSize::Rings(4)),
    ] {
        assert_eq!(
            ShareCode::on(grid, size, Algorithm::Wilson, Seed::new(1), Percent::NONE),
            Err(ShareCodeError::SizeNotForGrid { grid })
        );
    }
}

#[test]
fn builds_a_perfect_maze_on_each_grid_and_the_same_one_each_time()
-> Result<(), Box<dyn std::error::Error>> {
    fn check<G: CodeGrid + PartialEq + std::fmt::Debug>(
        text: &str,
        cells: usize,
    ) -> Result<(), ShareCodeError> {
        let first = code(text)?.build::<G>()?;
        assert!(first.is_perfect(), "{text}");
        assert_eq!(first.grid().cell_count(), cells, "{text}");
        assert_eq!(first, code(text)?.build::<G>()?, "{text}");
        Ok(())
    }
    check::<SquareGrid>("VF1-wilson-8x6-42", 48)?;
    check::<ToroidalGrid>("VF1-wilson-toroidal-8x6-42", 48)?;
    check::<HexagonalGrid>("VF1-kruskal-hexagonal-8x6-42", 48)?;
    check::<TriangularGrid>("VF1-prim-triangular-8x6-42", 48)?;
    check::<PolarGrid>("VF1-depth-first-polar-5-42", 1 + 6 + 12 + 12 + 24)?;
    Ok(())
}

#[test]
fn a_code_builds_only_on_its_own_grid() {
    let text = "VF1-wilson-hexagonal-8x6-42";
    assert_eq!(
        code(text).map(|parsed| parsed.build::<SquareGrid>().map(|_| ())),
        Ok(Err(ShareCodeError::WrongGrid {
            found: GridKind::Hexagonal,
            wanted: GridKind::Square
        }))
    );
    assert_eq!(
        code("VF1-wilson-8x6-42").map(|parsed| parsed.build::<PolarGrid>().map(|_| ())),
        Ok(Err(ShareCodeError::WrongGrid {
            found: GridKind::Square,
            wanted: GridKind::Polar
        }))
    );
}

#[test]
fn a_code_of_a_huge_grid_is_refused_on_each_grid_and_builds_nothing() {
    let refused = |text: &str, grid: GridKind| {
        let parsed = code(text).map_err(|error| error.to_string());
        let outcome = match grid {
            GridKind::Toroidal => parsed.map(|c| c.build::<ToroidalGrid>().map(|_| ())),
            GridKind::Hexagonal => parsed.map(|c| c.build::<HexagonalGrid>().map(|_| ())),
            GridKind::Triangular => parsed.map(|c| c.build::<TriangularGrid>().map(|_| ())),
            _ => parsed.map(|c| c.build::<PolarGrid>().map(|_| ())),
        };
        matches!(outcome, Ok(Err(ShareCodeError::Grid(GridError::TooLarge))))
    };
    assert!(refused(
        "VF1-wilson-toroidal-100000x100000-1",
        GridKind::Toroidal
    ));
    assert!(refused(
        "VF1-wilson-hexagonal-100000x100000-1",
        GridKind::Hexagonal
    ));
    assert!(refused(
        "VF1-wilson-triangular-100000x100000-1",
        GridKind::Triangular
    ));
    assert!(refused("VF1-wilson-polar-4294967295-1", GridKind::Polar));
}

#[test]
fn a_code_rebuilds_the_drawing_of_the_reference_maze() -> Result<(), Box<dyn std::error::Error>> {
    let maze = code("VF1-depth-first-4x3-7")?.build()?;
    assert_eq!(
        maze.to_ascii(),
        "+---+---+---+---+\n|           |   |\n+   +---+---+   +\n|   |       |   |\n+   +   +   +   +\n|       |       |\n+---+---+---+---+\n"
    );
    Ok(())
}
