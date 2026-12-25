use std::io::{IsTerminal, Read, Stdin};

use anyhow::{Context, Result, bail, ensure};
use volun_core::{
    GridKind, HexagonalGrid, Maze, PolarGrid, ShareCode, SquareGrid, ToroidalGrid, TriangularGrid,
};

use crate::cli::{Command, GenArgs, SolveArgs};
use crate::grid::CliGrid;
use crate::{render, solver};

const NOT_A_MAZE: &str = "the input is not a maze";

macro_rules! on_grid {
    ($kind:expr, $run:ident($($argument:expr),*)) => {
        match $kind {
            GridKind::Square => $run::<SquareGrid>($($argument),*),
            GridKind::Toroidal => $run::<ToroidalGrid>($($argument),*),
            GridKind::Hexagonal => $run::<HexagonalGrid>($($argument),*),
            GridKind::Triangular => $run::<TriangularGrid>($($argument),*),
            GridKind::Polar => $run::<PolarGrid>($($argument),*),
            other => bail!("the app does not know the {other} grid"),
        }
    };
}

enum Source {
    Code(ShareCode),
    Json(String),
}

impl Source {
    fn grid(&self) -> Result<GridKind> {
        match self {
            Self::Code(code) => Ok(code.grid()),
            Self::Json(text) => GridKind::of_json(text).context(NOT_A_MAZE),
        }
    }

    fn maze<G: CliGrid>(&self) -> Result<Maze<G>> {
        match self {
            Self::Code(code) => Ok(code.build()?),
            Self::Json(text) => Maze::from_json(text).context(NOT_A_MAZE),
        }
    }
}

pub(crate) fn run(command: Command) -> Result<()> {
    match command {
        Command::Gen(args) => generate(&args),
        Command::Solve(args) => solve(&args),
    }
}

fn generate(args: &GenArgs) -> Result<()> {
    let code = args.maze.share_code()?;
    on_grid!(code.grid(), generate_on(&code, args))
}

fn generate_on<G: CliGrid>(code: &ShareCode, args: &GenArgs) -> Result<()> {
    render::emit(&code.build::<G>()?, None, &args.output)
}

fn solve(args: &SolveArgs) -> Result<()> {
    let source = load(args)?;
    on_grid!(source.grid()?, solve_on(&source, args))
}

fn solve_on<G: CliGrid>(source: &Source, args: &SolveArgs) -> Result<()> {
    let maze = source.maze::<G>()?;
    let solution = solver::solve(args.solver, &maze)?;
    ensure!(
        solution.path().is_some(),
        "the exit cannot be reached from the entry"
    );
    render::emit(&maze, Some(&solution), &args.output)
}

fn load(args: &SolveArgs) -> Result<Source> {
    if let Some(code) = args.code {
        return Ok(Source::Code(code));
    }
    let text = if let Some(path) = &args.input {
        std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?
    } else {
        read_all(&mut std::io::stdin())?
    };
    Ok(Source::Json(text))
}

trait Input: Read {
    fn is_terminal(&self) -> bool;
}

impl Input for Stdin {
    fn is_terminal(&self) -> bool {
        IsTerminal::is_terminal(self)
    }
}

fn read_all(source: &mut impl Input) -> Result<String> {
    ensure!(
        !source.is_terminal(),
        "no maze to solve: give --code or --input, or pipe a maze in JSON"
    );
    let mut text = String::new();
    source
        .read_to_string(&mut text)
        .context("cannot read the standard input")?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        text: &'static str,
        terminal: bool,
    }

    impl Read for Fake {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let bytes = self.text.as_bytes();
            let count = bytes.len().min(buffer.len());
            buffer[..count].copy_from_slice(&bytes[..count]);
            self.text = &self.text[count..];
            Ok(count)
        }
    }

    impl Input for Fake {
        fn is_terminal(&self) -> bool {
            self.terminal
        }
    }

    #[test]
    fn reads_what_comes_through_a_pipe() -> Result<()> {
        let mut pipe = Fake {
            text: "{}",
            terminal: false,
        };
        assert_eq!(read_all(&mut pipe)?, "{}");
        Ok(())
    }

    #[test]
    fn does_not_wait_for_a_terminal_and_says_what_to_give() {
        let mut terminal = Fake {
            text: "{}",
            terminal: true,
        };
        let error = read_all(&mut terminal).expect_err("a terminal must be refused");
        let message = format!("{error}");
        assert!(
            message.contains("--code") && message.contains("--input"),
            "{message}"
        );
    }
}
