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

before(async () => {
  await init({ module_or_path: await read("../../../target/npm/volun_forge_bg.wasm") });
});

test("every algorithm gives the same walls as the native library", async () => {
  const lines = (await read("walls.txt")).toString().trim().split("\n");
  assert.ok(lines.length > 0);
  for (const line of lines) {
    const [algorithm, expected] = line.split(" ");
    const walls = make(algorithm, SEED).walls();
    assert.equal(Array.from(walls, (wall) => wall.toString(16)).join(""), expected, algorithm);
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
