//! The command line app of Volun Forge: it makes mazes and solves them.
//!
//! `volun gen` makes a maze from a grid, an algorithm, a size and a seed, or
//! from a share code, and prints it as text, SVG, PNG or JSON. `volun solve`
//! reads a maze and draws the path from its entry to its exit, as text, SVG or
//! PNG.
//!
//! Text is for the square grid only. A toroidal grid cannot be drawn, so it is
//! only written as JSON.
//!
//! ```text
//! volun gen --algo wilson --seed 42
//! volun gen --grid polar --rings 12 --output maze.svg
//! volun gen --code VF1-wilson-20x10-42 --format svg --output maze.svg
//! volun gen --format json | volun solve --solver a-star
//! ```

mod cli;
mod grid;
mod render;
mod run;
mod solver;

use std::process::ExitCode;

use clap::Parser;

fn main() -> ExitCode {
    match run::run(cli::Cli::parse().command) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
