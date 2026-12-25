use anyhow::{Context, Result};
use clap::ValueEnum;
use volun_core::solvers::{
    AStar, BidirectionalBreadthFirst, BreadthFirst, DepthFirst, Dijkstra, GreedyBestFirst,
};
use volun_core::{Maze, Solution, SquareGrid};

use crate::grid::CliGrid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum SolverName {
    Bfs,
    BidirectionalBfs,
    AStar,
    Dijkstra,
    Dfs,
    Greedy,
}

pub(crate) fn solve<G: CliGrid>(name: SolverName, maze: &Maze<G>) -> Result<Solution> {
    let (from, to) = (maze.entry(), maze.exit());
    Ok(match name {
        SolverName::Bfs => maze.solve(&BreadthFirst, from, to),
        SolverName::BidirectionalBfs => maze.solve(&BidirectionalBreadthFirst, from, to),
        SolverName::AStar => square(maze)?.solve(&AStar::manhattan(), from, to),
        SolverName::Dijkstra => maze.solve(&Dijkstra::unit(), from, to),
        SolverName::Dfs => maze.solve(&DepthFirst, from, to),
        SolverName::Greedy => square(maze)?.solve(&GreedyBestFirst::manhattan(), from, to),
    })
}

fn square<G: CliGrid>(maze: &Maze<G>) -> Result<&Maze<SquareGrid>> {
    G::as_square(maze).context("the solvers a-star and greedy only work on a square grid")
}
