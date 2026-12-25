import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, test } from "node:test";

import init, { Maze } from "../../../target/npm/volun_forge.js";

const UP = 1;
const RIGHT = 2;
const DOWN = 4;
const LEFT = 8;
const SIZE = { width: 9, height: 6 };
const SEED = 42;

const read = (path) => readFile(new URL(path, import.meta.url));
const make = (algorithm, seed) =>
  Maze.square(SIZE.width, SIZE.height).generate(algorithm, { seed });
const hex = (walls) => Array.from(walls, (wall) => wall.toString(16)).join("");
const looped = () =>
  Maze.square(SIZE.width, SIZE.height).generate("wilson", { seed: SEED, braid: 50 });
const ROTATION = { every: 2, x: 2, y: 1, size: 3, turn: "clockwise" };
const SHIFT = { every: 3, line: "row", index: 2, way: "forward" };
const DOOR = Uint32Array.of(50, 51);

function solvable(maze, walls) {
  const steps = [[1, -maze.width], [2, 1], [4, maze.width], [8, -1]];
  const seen = new Set([maze.entry]);
  for (const cell of seen) {
    for (const [wall, step] of steps) {
      if (!(walls[cell] & wall)) seen.add(cell + step);
    }
  }
  return seen.has(maze.exit);
}

before(async () => {
  await init({ module_or_path: await read("../../../target/npm/volun_forge_bg.wasm") });
});

test("every algorithm gives the same walls as the native library", async () => {
  const lines = (await read("walls.txt")).toString().trim().split("\n");
  assert.ok(lines.length > 0);
  for (const line of lines) {
    const [algorithm, expected] = line.split(" ");
    const walls = make(algorithm, SEED).walls();
    assert.equal(hex(walls), expected, algorithm);
  }
});

test("the walls are one byte for each cell, closed on the border", () => {
  const { width, height } = SIZE;
  const walls = make("wilson", SEED).walls();
  assert.ok(walls instanceof Uint8Array);
  assert.equal(walls.length, width * height);
  for (let y = 0; y < height; y += 1) {
    assert.ok(walls[y * width] & LEFT);
    assert.ok(walls[y * width + width - 1] & RIGHT);
  }
  for (let x = 0; x < width; x += 1) {
    assert.ok(walls[x] & UP);
    assert.ok(walls[(height - 1) * width + x] & DOWN);
  }
});

test("a maze tells its size, its entry and its exit", () => {
  const maze = make("wilson", SEED);
  assert.deepEqual(
    [maze.width, maze.height, maze.entry, maze.exit],
    [SIZE.width, SIZE.height, 0, SIZE.width * SIZE.height - 1],
  );
});

test("a seed is a number or a bigint", () => {
  assert.deepEqual(make("wilson", 42n).walls(), make("wilson", 42).walls());
  assert.notDeepEqual(make("wilson", 43).walls(), make("wilson", 42).walls());
  assert.doesNotThrow(() => make("wilson", 2n ** 64n - 1n));
});

test("a seed that is not a whole number of 64 bits is an error", () => {
  for (const seed of [-1, 1.5, NaN, Infinity, 2 ** 53, -1n, 2n ** 64n, "42", true, null, undefined]) {
    assert.throws(() => make("wilson", seed), { name: "Error", message: /seed/ }, String(seed));
  }
});

test("options that are missing are an error", () => {
  for (const options of [undefined, null]) {
    assert.throws(() => Maze.square(3, 3).generate("wilson", options), {
      name: "Error",
      message: /seed/,
    });
  }
});

test("an algorithm that is not known is an error that lists the known ones", () => {
  assert.throws(() => make("maze", SEED), { name: "Error", message: /"maze".*wilson/ });
});

test("a size that is not allowed is an error", () => {
  for (const [width, height] of [[0, 3], [3, 0], [100_000, 100_000], [2 ** 32 - 1, 2]]) {
    assert.throws(() => Maze.square(width, height), { name: "Error", message: /cell/ });
  }
});

test("a side that JavaScript would cut to 32 bits is an error", () => {
  for (const side of [2 ** 32 + 5, -1, 1.5, NaN, "3", undefined]) {
    const expected = { name: "Error", message: /side/ };
    assert.throws(() => Maze.square(side, 3), expected, String(side));
    assert.throws(() => Maze.square(3, side), expected, String(side));
  }
});

test("a grid can be used again, also after an error", () => {
  const grid = Maze.square(SIZE.width, SIZE.height);
  assert.throws(() => grid.generate("wilson", { seed: -1 }));
  const first = grid.generate("wilson", { seed: SEED });
  const second = grid.generate("prim", { seed: SEED });
  assert.deepEqual(first.walls(), make("wilson", SEED).walls());
  assert.deepEqual(second.walls(), make("prim", SEED).walls());
  grid.free();
});

test("the braid opens loops and is a whole number from 0 to 100", () => {
  const grid = Maze.square(SIZE.width, SIZE.height);
  const braided = (braid) => grid.generate("wilson", { seed: SEED, braid });
  assert.deepEqual(braided(0).walls(), braided(undefined).walls());
  assert.notDeepEqual(braided(100).walls(), braided(0).walls());
  for (const braid of [-1, 101, 1.5, "50", null]) {
    assert.throws(() => braided(braid), { name: "Error", message: /braid/ }, String(braid));
  }
});

test("a dynamic maze changes as the native library does", async () => {
  const maze = looped().dynamic();
  maze.rotate(ROTATION);
  maze.shift(SHIFT);
  maze.doors(DOOR, { every: 5 });
  const lines = (await read("dynamic.txt")).toString().trim().split("\n");
  assert.ok(lines.length > 0);
  for (const [tick, line] of lines.entries()) {
    const changed = Array.from(maze.tick()).join(",") || "-";
    assert.equal(`${changed} ${hex(maze.walls())}`, line, `tick ${tick + 1}`);
  }
  assert.equal(maze.now, lines.length);
});

test("a tick gives the cells whose walls changed, in order", () => {
  const maze = looped().dynamic();
  maze.rotate({ ...ROTATION, every: 1 });
  let before = maze.walls();
  for (let tick = 0; tick < 8; tick += 1) {
    const changed = maze.tick();
    const after = maze.walls();
    assert.ok(changed instanceof Uint32Array);
    assert.deepEqual(
      Array.from(changed),
      Array.from(after.keys()).filter((cell) => before[cell] !== after[cell]),
    );
    before = after;
  }
});

test("a change is announced before it happens and does not happen before", () => {
  const maze = looped().dynamic();
  maze.rotate({ ...ROTATION, every: 10 });
  const walls = maze.walls();
  assert.equal(maze.announce(9).length, 0);
  const announced = maze.announce(10);
  assert.ok(announced.length > 0);
  assert.deepEqual(maze.walls(), walls);
  assert.equal(maze.now, 0);
  for (let tick = 1; tick < 10; tick += 1) assert.equal(maze.tick().length, 0);
  assert.deepEqual(maze.tick(), announced);
});

test("the exit can always be reached", () => {
  for (let seed = 0; seed < 20; seed += 1) {
    const start = make("wilson", seed);
    const maze = start.dynamic();
    maze.rotate({ ...ROTATION, every: 1, size: 5, y: 0 });
    maze.shift({ ...SHIFT, every: 1 });
    maze.shift({ every: 2, line: "column", index: 4, way: "backward" });
    maze.doors(Uint32Array.of(0, 1, 0, 9), { every: 1 });
    for (let tick = 0; tick < 50; tick += 1) {
      maze.tick();
      assert.ok(solvable(start, maze.walls()), `seed ${seed}, tick ${tick}`);
    }
  }
});

test("a dynamic maze does not change the maze it comes from", () => {
  const start = looped();
  const walls = start.walls();
  const maze = start.dynamic();
  maze.rotate({ ...ROTATION, every: 1 });
  maze.tick();
  assert.deepEqual(start.walls(), walls);
});

test("a rule that is not allowed is an error and is not added", () => {
  const maze = looped().dynamic();
  const walls = maze.walls();
  const refused = [
    [() => maze.rotate(undefined), /option/],
    [() => maze.rotate({ ...ROTATION, every: 0 }), /every/],
    [() => maze.rotate({ ...ROTATION, x: -1 }), /"x"/],
    [() => maze.rotate({ ...ROTATION, x: 7 }), /grid/],
    [() => maze.rotate({ ...ROTATION, size: 2 ** 32 - 1 }), /grid/],
    [() => maze.rotate({ ...ROTATION, size: 2 ** 32 + 3 }), /size/],
    [() => maze.rotate({ ...ROTATION, turn: "left" }), /turn.*counterclockwise/],
    [() => maze.shift({ ...SHIFT, index: 6 }), /grid/],
    [() => maze.shift({ ...SHIFT, line: "diagonal" }), /line.*column/],
    [() => maze.shift({ ...SHIFT, way: "up" }), /way.*backward/],
    [() => maze.doors(Uint32Array.of(0, 1, 2), { every: 1 }), /pairs/],
    [() => maze.doors(Uint32Array.of(0, 2), { every: 1 }), /cells/],
    [() => maze.doors(Uint32Array.of(0, 4_000_000_000), { every: 1 }), /cells/],
    [() => maze.announce(-1), /ticks/],
    [() => maze.announce(2 ** 52), /ticks/],
  ];
  for (const [rule, message] of refused) {
    assert.throws(rule, { name: "Error", message }, String(rule));
  }
  for (let tick = 0; tick < 10; tick += 1) assert.equal(maze.tick().length, 0);
  assert.deepEqual(maze.walls(), walls);
});
