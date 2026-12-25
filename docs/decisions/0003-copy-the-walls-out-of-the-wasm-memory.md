# 0003: Copy the walls out of the WASM memory

## Problem

The decision 0002 gives the page one byte for each cell, read with a view over the WASM memory. It left the layout of the bytes open. A view also needs `unsafe` in Rust, which the workspace forbids, and it stops working when the memory grows.

## Decision

`Maze.walls()` gives a new `Uint8Array`, which is a copy. The page asks for it when the maze changes and keeps it.

There is one byte for each cell, row by row, so the cell at column `x` and row `y` is at `y * width + x`. A bit that is set is a wall.

| Bit | Value | Wall |
| --- | --- | --- |
| 0 | 1 | Up |
| 1 | 2 | Right |
| 2 | 4 | Down |
| 3 | 8 | Left |

The border counts as a wall. A wall between two cells is in the bytes of both. The other four bits are zero.

This replaces the view over the memory of the decision 0002. The rest of that decision stays: one buffer, no call for each cell, and a fill only when the maze changes.

## Why

- The copy is one byte for each cell, which is 40000 bytes for a maze of 200 by 200, and it happens only when the maze changes.
- The array belongs to the page, so nothing in WebAssembly can make it stop working.
- No code needs `unsafe`.

## Consequences

- The layout is part of the interface. A change of it is a breaking change.
- The layout is only for the square grid. The other grids have other sides, so each one needs its own layout before it gets bindings.
- The cost of the copy was not measured apart from the fill.
