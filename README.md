# Volun Forge

A fast, modular maze library in Rust. Generate, solve and change mazes over time.

![CI](https://github.com/nourddinbe/volun-forge/actions/workflows/ci.yml/badge.svg)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

## Example

```rust
use volun::generators::DepthFirst;
use volun::solvers::BreadthFirst;
use volun::{Maze, SquareGrid};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let maze = Maze::builder(SquareGrid::new(20, 10)?)
        .generator(DepthFirst)
        .seed(42)
        .build()?;
    let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
    println!("{}", maze.to_ascii_with(&solution));
    Ok(())
}
```

## Command line

```bash
cargo run -p volun-cli -- gen --algo wilson --seed 42
cargo run -p volun-cli -- gen --grid polar --rings 12 --output maze.svg
cargo run -p volun-cli -- gen --code VF1-wilson-20x10-42 --format svg --output maze.svg
cargo run -p volun-cli -- gen --format json | cargo run -p volun-cli -- solve --solver a-star
```

The formats are `ascii`, `svg`, `png` and `json`. The `png` format needs `--output`. The grids are `square`, `toroidal`, `hexagonal`, `triangular` and `polar`. The `ascii` format is for the square grid, and a toroidal grid is only written as `json`. Run `volun --help` to see every option.

## JavaScript

```js
import init, { Maze } from "@volun/forge";

await init();
const maze = Maze.square(40, 30).generate("wilson", { seed: 42 });
const walls = maze.walls(); // one byte for each cell
```

A bit that is set is a wall: 1 is up, 2 is right, 4 is down and 8 is left.

A maze can change over time. The page decides how long a tick lasts, and the exit can always be reached.

```js
const moving = Maze.square(40, 30).generate("wilson", { seed: 42, braid: 30 }).dynamic();
moving.rotate({ every: 60, x: 5, y: 5, size: 5, turn: "clockwise" });
const warned = moving.announce(20); // the cells that change in the next 20 ticks
const changed = moving.tick(); // the cells that have just changed
```

The rules are `rotate`, `shift`, `doors` and `shiftOrigin`, which moves the walls one by one in a maze with no loops. `maze.flowField(target)` gives the next cell to the target from every cell, and `maze.difficulty` goes from 0 to 100. The package is not on npm yet. `make npm` builds it in `target/npm`, and `make web` opens an example.

## Try it

```bash
git clone https://github.com/nourddinbe/volun-forge
cd volun-forge
make demo   # draws a maze as SVG and PNG in target/demo
make doc    # opens the documentation of the API
```

## More

- [Contributing](CONTRIBUTING.md)
- [Conventions](docs/conventions.md)
- [Benchmarks](docs/benchmarks.md)

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
