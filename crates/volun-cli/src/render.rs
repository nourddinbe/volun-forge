use std::io::Write;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use volun_core::{Limits, Maze, Solution};

use crate::cli::{Format, OutputArgs};
use crate::grid::CliGrid;

pub(crate) fn emit<G: CliGrid>(
    maze: &Maze<G>,
    solution: Option<&Solution>,
    output: &OutputArgs,
) -> Result<()> {
    let bytes = render(maze, solution, output)?;
    write(&bytes, output.output.as_deref())
}

fn render<G: CliGrid>(
    maze: &Maze<G>,
    solution: Option<&Solution>,
    output: &OutputArgs,
) -> Result<Vec<u8>> {
    let format = output
        .format
        .unwrap_or_else(|| default_format(maze, solution));
    Ok(match format {
        Format::Ascii => {
            let maze = G::as_square(maze).context("the format ascii only draws a square grid")?;
            solution
                .map_or_else(|| maze.to_ascii(), |solution| maze.to_ascii_with(solution))
                .into_bytes()
        }
        Format::Svg => {
            let maze = drawn(maze)?;
            solution
                .map_or_else(|| maze.to_svg(), |solution| maze.to_svg_with(solution))
                .into_bytes()
        }
        Format::Json => {
            ensure!(solution.is_none(), "the format json cannot show a path");
            maze.to_json()?.into_bytes()
        }
        Format::Png => {
            ensure!(output.output.is_some(), "the format png needs --output");
            drawn(maze)?.to_png_with_limits(solution, output.cell_size, Limits::new())?
        }
    })
}

fn default_format<G: CliGrid>(maze: &Maze<G>, solution: Option<&Solution>) -> Format {
    if G::as_square(maze).is_some() {
        Format::Ascii
    } else if G::as_drawn(maze).is_some() || solution.is_some() {
        Format::Svg
    } else {
        Format::Json
    }
}

fn drawn<G: CliGrid>(maze: &Maze<G>) -> Result<&Maze<G::Drawn>> {
    G::as_drawn(maze).context("a toroidal grid cannot be drawn, only written as json")
}

fn write(bytes: &[u8], path: Option<&Path>) -> Result<()> {
    match path {
        Some(path) => {
            std::fs::write(path, bytes).with_context(|| format!("cannot write {}", path.display()))
        }
        None => std::io::stdout()
            .lock()
            .write_all(bytes)
            .context("cannot write to the standard output"),
    }
}
