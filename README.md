# Volun Forge

[![CI](https://github.com/nourddinbe/volun-forge/actions/workflows/ci.yml/badge.svg?branch=dev)](https://github.com/nourddinbe/volun-forge/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)](#license)
[![Rust 1.88+](https://img.shields.io/badge/rust-1.88%2B-orange)](Cargo.toml)

A fast, modular maze library in Rust. Generate, solve and change mazes over time, from Rust, JavaScript or the command line.

## Features

| | |
| --- | --- |
| **Generators** | 12, such as Wilson, Kruskal, Prim, Eller and Origin Shift |
| **Solvers** | 8, such as A\*, Dijkstra, breadth-first and flow field |
| **Grids** | Square, hexagonal, triangular, polar, toroidal, or your own |
| **Dynamic mazes** | Walls that move over time, with an exit that can always be reached |
| **Formats** | Text, SVG, PNG, JSON and share codes |
| **Reproducible** | The same seed gives the same maze on every platform |

## Installation

```toml
[dependencies]
volun = { git = "https://github.com/nourddinbe/volun-forge", branch = "dev" }
```

The features `serde`, `svg` and `png` add those formats.

## Usage

```rust
use volun::generators::Wilson;
use volun::solvers::BreadthFirst;
use volun::{Maze, SquareGrid};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let maze = Maze::builder(SquareGrid::new(20, 10)?)
        .generator(Wilson)
        .seed(42)
        .build()?;
    let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
    println!("{}", maze.to_ascii_with(&solution));
    Ok(())
}
```

### Command line

```bash
cargo install --git https://github.com/nourddinbe/volun-forge --branch dev volun-cli
volun gen --grid polar --rings 12 --output maze.svg
```

### JavaScript

Build the package with `make npm`, which writes it in `target/npm`. It has the square grid.

```js
import init, { Maze } from "@volun/forge";

await init();
const maze = Maze.square(40, 30).generate("wilson", { seed: 42, braid: 30 });
const walls = maze.walls(); // one byte for each cell: 1 up, 2 right, 4 down, 8 left

const moving = maze.dynamic();
moving.rotate({ every: 60, x: 5, y: 5, size: 5, turn: "clockwise" });
const changed = moving.tick(); // the cells that have just changed
```

## Documentation

- [Reference](https://nourddinbe.github.io/volun-forge/) has every generator, solver and grid. `make doc` builds it.
- `make web` opens an example in the browser.
- [Benchmarks](docs/benchmarks.md) has the speed of each algorithm.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) first. Report a security problem as [SECURITY.md](SECURITY.md) says.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
