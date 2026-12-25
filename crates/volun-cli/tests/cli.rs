//! The `volun` binary, run as a user would run it, against the library.

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use volun_core::solvers::{
    AStar, BidirectionalBreadthFirst, BreadthFirst, DepthFirst, Dijkstra, GreedyBestFirst,
};
use volun_core::{Algorithm, GridKind, Maze, Percent, PolarGrid, Seed, ShareCode, SquareGrid};

fn volun(args: &[&str], stdin: &str) -> Result<Output, Box<dyn std::error::Error>> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_volun"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("no stdin")?
        .write_all(stdin.as_bytes())?;
    Ok(child.wait_with_output()?)
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn library(
    algorithm: Algorithm,
    width: u32,
    height: u32,
    seed: u64,
    braid: u8,
) -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
    let code = ShareCode::new(
        algorithm,
        width,
        height,
        Seed::new(seed),
        Percent::new(braid),
    );
    Ok(code.build()?)
}

fn scratch(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("{}-{name}", std::process::id()))
}

fn solved(maze: &Maze<SquareGrid>) -> String {
    maze.to_ascii_with(&maze.solve(&BreadthFirst, maze.entry(), maze.exit()))
}

const SIZE: [&str; 4] = ["--width", "12", "--height", "7"];

fn gen_args<'a>(extra: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["gen", "--algo", "wilson", "--seed", "42"];
    args.extend(SIZE);
    args.extend(extra);
    args
}

#[test]
fn gen_prints_the_maze_of_the_options() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&gen_args(&[]), "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        library(Algorithm::Wilson, 12, 7, 42, 0)?.to_ascii()
    );
    Ok(())
}

#[test]
fn gen_has_a_size_when_it_is_not_given() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["gen", "--algo", "wilson", "--seed", "42"], "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        library(Algorithm::Wilson, 20, 10, 42, 0)?.to_ascii()
    );
    Ok(())
}

#[test]
fn gen_gives_the_same_maze_for_the_same_seed_and_another_for_another_seed()
-> Result<(), Box<dyn std::error::Error>> {
    let first = volun(&gen_args(&[]), "")?.stdout;
    assert_eq!(first, volun(&gen_args(&[]), "")?.stdout);
    let other = volun(
        &[
            "gen", "--algo", "wilson", "--seed", "43", "--width", "12", "--height", "7",
        ],
        "",
    )?;
    assert_ne!(first, other.stdout);
    Ok(())
}

#[test]
fn gen_knows_every_algorithm_of_the_library() -> Result<(), Box<dyn std::error::Error>> {
    for &algorithm in Algorithm::ALL {
        let output = volun(
            &[
                "gen",
                "--algo",
                algorithm.name(),
                "--seed",
                "3",
                "--width",
                "9",
                "--height",
                "6",
            ],
            "",
        )?;
        assert!(
            output.status.success(),
            "{}: {}",
            algorithm.name(),
            text(&output.stderr)
        );
        assert_eq!(
            text(&output.stdout),
            library(algorithm, 9, 6, 3, 0)?.to_ascii()
        );
    }
    Ok(())
}

#[test]
fn gen_adds_loops_with_the_braid() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&gen_args(&["--braid", "100"]), "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        library(Algorithm::Wilson, 12, 7, 42, 100)?.to_ascii()
    );
    Ok(())
}

#[test]
fn gen_reads_a_share_code() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["gen", "--code", "VF1-wilson-12x7-42"], "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(output.stdout, volun(&gen_args(&[]), "")?.stdout);
    Ok(())
}

#[test]
fn gen_does_not_mix_a_share_code_with_the_options() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["gen", "--code", "VF1-wilson-12x7-42", "--seed", "1"], "")?;
    assert_eq!(output.status.code(), Some(2));
    Ok(())
}

#[test]
fn gen_says_which_algorithms_there_are_when_it_does_not_know_one()
-> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["gen", "--algo", "maze"], "")?;
    assert_eq!(output.status.code(), Some(2));
    assert!(text(&output.stderr).contains("wilson"));
    Ok(())
}

#[test]
fn gen_gives_json_that_the_library_reads_back() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&gen_args(&["--format", "json"]), "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        Maze::from_json(&text(&output.stdout))?,
        library(Algorithm::Wilson, 12, 7, 42, 0)?
    );
    Ok(())
}

#[test]
fn gen_gives_svg() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&gen_args(&["--format", "svg"]), "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        library(Algorithm::Wilson, 12, 7, 42, 0)?.to_svg()
    );
    Ok(())
}

#[test]
fn gen_writes_png_in_a_file() -> Result<(), Box<dyn std::error::Error>> {
    let file = scratch("maze.png");
    let path = file.to_string_lossy().into_owned();
    let output = volun(&gen_args(&["--format", "png", "--output", &path]), "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "");
    assert!(std::fs::read(&file)?.starts_with(b"\x89PNG\r\n\x1a\n"));
    std::fs::remove_file(file)?;
    Ok(())
}

#[test]
fn gen_needs_a_file_for_png() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&gen_args(&["--format", "png"]), "")?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stdout), "");
    assert!(text(&output.stderr).contains("--output"));
    Ok(())
}

#[test]
fn gen_writes_a_file_instead_of_printing() -> Result<(), Box<dyn std::error::Error>> {
    let file = scratch("maze.txt");
    let path = file.to_string_lossy().into_owned();
    let output = volun(&gen_args(&["--output", &path]), "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "");
    assert_eq!(
        std::fs::read_to_string(&file)?,
        library(Algorithm::Wilson, 12, 7, 42, 0)?.to_ascii()
    );
    std::fs::remove_file(file)?;
    Ok(())
}

#[test]
fn gen_shows_the_error_of_a_size_that_is_not_allowed() -> Result<(), Box<dyn std::error::Error>> {
    let sizes: [&[&str]; 3] = [
        &["--width", "0"],
        &["--height", "0"],
        &["--width", "100000", "--height", "100000"],
    ];
    for size in sizes {
        let mut args = vec!["gen"];
        args.extend(size);
        let output = volun(&args, "")?;
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert_eq!(text(&output.stdout), "");
        assert!(
            text(&output.stderr).starts_with("error: "),
            "{}",
            text(&output.stderr)
        );
    }
    Ok(())
}

#[test]
fn solve_draws_the_path_of_a_maze_that_comes_in_json() -> Result<(), Box<dyn std::error::Error>> {
    let json = text(&volun(&gen_args(&["--format", "json"]), "")?.stdout);
    let output = volun(&["solve"], &json)?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        solved(&library(Algorithm::Wilson, 12, 7, 42, 0)?)
    );
    Ok(())
}

#[test]
fn solve_reads_a_share_code() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["solve", "--code", "VF1-wilson-12x7-42"], "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        solved(&library(Algorithm::Wilson, 12, 7, 42, 0)?)
    );
    Ok(())
}

#[test]
fn solve_reads_a_file() -> Result<(), Box<dyn std::error::Error>> {
    let file = scratch("maze.json");
    std::fs::write(&file, library(Algorithm::Wilson, 12, 7, 42, 0)?.to_json()?)?;
    let path = file.to_string_lossy().into_owned();
    let output = volun(&["solve", "--input", &path], "")?;
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(
        text(&output.stdout),
        solved(&library(Algorithm::Wilson, 12, 7, 42, 0)?)
    );
    std::fs::remove_file(file)?;
    Ok(())
}

#[test]
fn solve_uses_the_solver_that_it_is_told_to_in_a_maze_with_loops()
-> Result<(), Box<dyn std::error::Error>> {
    let maze = library(Algorithm::Wilson, 12, 7, 2, 100)?;
    let (from, to) = (maze.entry(), maze.exit());
    let expected = [
        ("bfs", maze.solve(&BreadthFirst, from, to)),
        (
            "bidirectional-bfs",
            maze.solve(&BidirectionalBreadthFirst, from, to),
        ),
        ("a-star", maze.solve(&AStar::manhattan(), from, to)),
        ("dijkstra", maze.solve(&Dijkstra::unit(), from, to)),
        ("dfs", maze.solve(&DepthFirst, from, to)),
        (
            "greedy",
            maze.solve(&GreedyBestFirst::manhattan(), from, to),
        ),
    ];
    for (solver, solution) in &expected {
        let args = [
            "solve",
            "--code",
            "VF1-wilson-12x7-2-b100",
            "--solver",
            solver,
        ];
        let output = volun(&args, "")?;
        assert!(
            output.status.success(),
            "{solver}: {}",
            text(&output.stderr)
        );
        assert_eq!(
            text(&output.stdout),
            maze.to_ascii_with(solution),
            "{solver}"
        );
    }
    let paths: Vec<_> = expected
        .iter()
        .filter_map(|(_, solution)| solution.path())
        .collect();
    assert!(
        paths.windows(2).any(|pair| pair[0] != pair[1]),
        "the solvers must differ here"
    );
    Ok(())
}

#[test]
fn solve_gives_svg_and_png_with_the_path() -> Result<(), Box<dyn std::error::Error>> {
    let maze = library(Algorithm::Wilson, 12, 7, 42, 0)?;
    let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
    let svg = volun(
        &["solve", "--code", "VF1-wilson-12x7-42", "--format", "svg"],
        "",
    )?;
    assert_eq!(text(&svg.stdout), maze.to_svg_with(&solution));
    let file = scratch("path.png");
    let path = file.to_string_lossy().into_owned();
    let png = volun(
        &[
            "solve",
            "--code",
            "VF1-wilson-12x7-42",
            "--format",
            "png",
            "--output",
            &path,
        ],
        "",
    )?;
    assert!(png.status.success(), "{}", text(&png.stderr));
    assert!(std::fs::read(&file)?.starts_with(b"\x89PNG"));
    std::fs::remove_file(file)?;
    Ok(())
}

#[test]
fn solve_does_not_draw_a_path_in_json() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(
        &["solve", "--code", "VF1-wilson-12x7-42", "--format", "json"],
        "",
    )?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stdout), "");
    Ok(())
}

#[test]
fn solve_shows_the_error_of_a_maze_that_cannot_be_read() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["solve"], "this is not a maze")?;
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(text(&output.stdout), "");
    assert!(text(&output.stderr).starts_with("error: "));
    let missing = volun(&["solve", "--input", "/no/such/maze.json"], "")?;
    assert_eq!(missing.status.code(), Some(1));
    assert!(text(&missing.stderr).contains("/no/such/maze.json"));
    Ok(())
}

#[test]
fn the_help_lists_the_commands() -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["--help"], "")?;
    assert!(output.status.success());
    let help = text(&output.stdout);
    assert!(help.contains("gen") && help.contains("solve"));
    assert_eq!(volun(&[], "")?.status.code(), Some(2));
    Ok(())
}

const GRID_CODES: [(&str, &[&str], &str); 5] = [
    (
        "square",
        &["--width", "7", "--height", "6"],
        "VF1-wilson-7x6-42",
    ),
    (
        "toroidal",
        &["--width", "7", "--height", "6"],
        "VF1-wilson-toroidal-7x6-42",
    ),
    (
        "hexagonal",
        &["--width", "7", "--height", "6"],
        "VF1-wilson-hexagonal-7x6-42",
    ),
    (
        "triangular",
        &["--width", "7", "--height", "6"],
        "VF1-wilson-triangular-7x6-42",
    ),
    ("polar", &["--rings", "5"], "VF1-wilson-polar-5-42"),
];

fn drawn_codes() -> impl Iterator<Item = (&'static str, &'static str)> {
    GRID_CODES
        .into_iter()
        .filter(|(grid, _, _)| *grid != "toroidal")
        .map(|(grid, _, code)| (grid, code))
}

fn stdout_of(args: &[&str], stdin: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = volun(args, stdin)?;
    assert!(
        output.status.success(),
        "{args:?}: {}",
        text(&output.stderr)
    );
    Ok(text(&output.stdout))
}

fn assert_refused(args: &[&str], reason: &str) -> Result<(), Box<dyn std::error::Error>> {
    let output = volun(args, "")?;
    let message = text(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{args:?}: {message}");
    assert_eq!(text(&output.stdout), "", "{args:?}");
    assert!(message.contains(reason), "{args:?}: {message}");
    Ok(())
}

#[test]
fn the_grid_tests_cover_every_grid_of_the_library() {
    let names: Vec<_> = GridKind::ALL.iter().map(|kind| kind.name()).collect();
    assert_eq!(GRID_CODES.map(|(name, _, _)| name).as_slice(), names);
}

#[test]
fn gen_makes_the_maze_of_the_share_code_on_every_grid() -> Result<(), Box<dyn std::error::Error>> {
    for (grid, size, code) in GRID_CODES {
        let mut args = vec!["gen", "--grid", grid, "--seed", "42", "--format", "json"];
        args.extend(size);
        assert_eq!(
            stdout_of(&args, "")?,
            stdout_of(&["gen", "--code", code, "--format", "json"], "")?,
            "{grid}"
        );
    }
    Ok(())
}

#[test]
fn gen_gives_the_json_and_the_svg_of_the_library_on_a_polar_grid()
-> Result<(), Box<dyn std::error::Error>> {
    let maze: Maze<PolarGrid> = "VF1-wilson-polar-5-42".parse::<ShareCode>()?.build()?;
    let args = ["gen", "--grid", "polar", "--rings", "5", "--seed", "42"];
    let json = stdout_of(&[&args[..], &["--format", "json"]].concat(), "")?;
    assert_eq!(Maze::<PolarGrid>::from_json(&json)?, maze);
    let svg = stdout_of(&[&args[..], &["--format", "svg"]].concat(), "")?;
    assert_eq!(svg, maze.to_svg());
    Ok(())
}

#[test]
fn gen_writes_png_on_every_grid_that_can_be_drawn() -> Result<(), Box<dyn std::error::Error>> {
    for (grid, code) in drawn_codes() {
        let file = scratch(&format!("{grid}.png"));
        let path = file.to_string_lossy().into_owned();
        stdout_of(
            &["gen", "--code", code, "--format", "png", "--output", &path],
            "",
        )?;
        assert!(std::fs::read(&file)?.starts_with(b"\x89PNG"), "{grid}");
        std::fs::remove_file(file)?;
    }
    Ok(())
}

#[test]
fn every_grid_has_a_size_and_a_format_when_they_are_not_given()
-> Result<(), Box<dyn std::error::Error>> {
    for (grid, _, _) in GRID_CODES {
        let start = match grid {
            "square" => "+---",
            "toroidal" => "{",
            _ => "<svg",
        };
        assert!(
            stdout_of(&["gen", "--grid", grid], "")?.starts_with(start),
            "{grid}"
        );
    }
    Ok(())
}

#[test]
fn ascii_is_refused_where_it_cannot_draw_the_grid() -> Result<(), Box<dyn std::error::Error>> {
    for (_, _, code) in &GRID_CODES[1..] {
        for command in ["gen", "solve"] {
            assert_refused(
                &[command, "--code", code, "--format", "ascii"],
                "the format ascii only draws a square grid",
            )?;
        }
    }
    Ok(())
}

#[test]
fn solve_draws_the_same_path_from_a_share_code_and_from_json_on_every_grid_that_can_be_drawn()
-> Result<(), Box<dyn std::error::Error>> {
    for (grid, code) in drawn_codes() {
        let json = stdout_of(&["gen", "--code", code, "--format", "json"], "")?;
        let plain = stdout_of(&["gen", "--code", code, "--format", "svg"], "")?;
        for solver in ["bfs", "bidirectional-bfs", "dijkstra", "dfs"] {
            let args = ["solve", "--solver", solver, "--format", "svg"];
            let from_json = stdout_of(&args, &json)?;
            let from_code = stdout_of(&[&args[..], &["--code", code]].concat(), "")?;
            assert_eq!(from_json, from_code, "{grid} {solver}");
            assert_ne!(from_json, plain, "{grid} {solver}");
        }
    }
    Ok(())
}

#[test]
fn a_solver_that_needs_a_square_grid_is_refused_on_another()
-> Result<(), Box<dyn std::error::Error>> {
    for (_, _, code) in &GRID_CODES[1..] {
        for solver in ["a-star", "greedy"] {
            assert_refused(
                &["solve", "--code", code, "--solver", solver],
                "only work on a square grid",
            )?;
        }
    }
    Ok(())
}

#[test]
fn a_toroidal_grid_is_read_but_not_drawn() -> Result<(), Box<dyn std::error::Error>> {
    let reason = "a toroidal grid cannot be drawn";
    let code = "VF1-wilson-toroidal-7x6-42";
    let file = scratch("toroidal.png");
    let path = file.to_string_lossy().into_owned();
    for command in ["gen", "solve"] {
        assert_refused(&[command, "--code", code, "--format", "svg"], reason)?;
        assert_refused(
            &[
                command, "--code", code, "--format", "png", "--output", &path,
            ],
            reason,
        )?;
    }
    assert!(!file.exists());
    assert_refused(&["solve", "--code", code], reason)
}

#[test]
fn an_algorithm_that_the_grid_cannot_use_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    assert_refused(
        &["gen", "--grid", "polar", "--algo", "eller"],
        "the algorithm eller does not work on a polar grid",
    )
}

#[test]
fn a_size_that_the_grid_does_not_take_is_refused() -> Result<(), Box<dyn std::error::Error>> {
    assert_refused(&["gen", "--grid", "polar", "--width", "9"], "takes --rings")?;
    assert_refused(
        &["gen", "--grid", "hexagonal", "--rings", "9"],
        "takes --width and --height",
    )?;
    assert_refused(&["gen", "--grid", "polar", "--rings", "0"], "error: ")?;
    assert_refused(
        &["gen", "--grid", "polar", "--rings", "4294967295"],
        "error: ",
    )
}

#[test]
fn gen_says_which_grids_there_are_when_it_does_not_know_one()
-> Result<(), Box<dyn std::error::Error>> {
    let output = volun(&["gen", "--grid", "round"], "")?;
    assert_eq!(output.status.code(), Some(2));
    for kind in GridKind::ALL {
        assert!(text(&output.stderr).contains(kind.name()), "{kind}");
    }
    Ok(())
}
