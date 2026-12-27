import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { before, test } from "node:test";

import init, { Maze, Puzzle } from "../../../target/npm/volun_forge.js";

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
const ORIGIN = { every: 1, origin: 31, steps: 4 };

async function changesAsNative(maze, file) {
  const lines = (await read(file)).toString().trim().split("\n");
  assert.ok(lines.length > 0);
  for (const [tick, line] of lines.entries()) {
    const changed = Array.from(maze.tick()).join(",") || "-";
    assert.equal(`${changed} ${hex(maze.walls())}`, line, `tick ${tick + 1}`);
  }
  assert.equal(maze.now, lines.length);
}

function reached(maze, walls) {
  const steps = [[1, -maze.width], [2, 1], [4, maze.width], [8, -1]];
  const seen = new Set([maze.entry]);
  for (const cell of seen) {
    for (const [wall, step] of steps) {
      if (!(walls[cell] & wall)) seen.add(cell + step);
    }
  }
  return seen;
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
  await changesAsNative(maze, "dynamic.txt");
});

test("the origin moves the walls as the native library does", async () => {
  const maze = make("wilson", SEED).dynamic({ seed: 7 });
  maze.shiftOrigin(ORIGIN);
  await changesAsNative(maze, "shift_origin.txt");
});

test("the origin leaves every cell in reach and makes no loop", () => {
  const start = make("wilson", SEED);
  const maze = start.dynamic({ seed: 1 });
  maze.shiftOrigin({ ...ORIGIN, steps: 50 });
  const cells = SIZE.width * SIZE.height;
  for (let tick = 0; tick < 100; tick += 1) {
    assert.ok(maze.tick().length > 0);
    const walls = maze.walls();
    const open = Array.from(walls, (wall) => 4 - wall.toString(2).replaceAll("0", "").length);
    assert.equal(reached(start, walls).size, cells);
    assert.equal(open.reduce((sum, ways) => sum + ways), 2 * (cells - 1));
  }
});

test("the seed of a dynamic maze decides its changes, and is 0 without one", () => {
  const changed = (options) => {
    const maze = make("wilson", SEED).dynamic(options);
    maze.shiftOrigin({ ...ORIGIN, steps: 50 });
    maze.tick();
    return hex(maze.walls());
  };
  assert.equal(changed(undefined), changed({ seed: 0 }));
  assert.equal(changed({}), changed({ seed: 0n }));
  assert.notEqual(changed({ seed: 1 }), changed({ seed: 2 }));
  for (const seed of [-1, 1.5, "1", null]) {
    assert.throws(() => changed({ seed }), { name: "Error", message: /seed/ }, String(seed));
  }
});

test("the origin is not mixed with the rules that can make loops", () => {
  const origin = make("wilson", SEED).dynamic();
  origin.shiftOrigin(ORIGIN);
  origin.shiftOrigin({ ...ORIGIN, origin: 0 });
  assert.throws(() => origin.shift(SHIFT), { name: "Error", message: /shiftOrigin/ });
  const others = make("wilson", SEED).dynamic();
  assert.throws(() => others.shiftOrigin({ ...ORIGIN, steps: -1 }), { name: "Error" });
  others.shift(SHIFT);
  assert.throws(() => others.shiftOrigin(ORIGIN), { name: "Error", message: /shiftOrigin/ });
  for (let tick = 0; tick < 50; tick += 1) {
    origin.tick();
    others.tick();
  }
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
      assert.ok(reached(start, maze.walls()).has(start.exit), `seed ${seed}, tick ${tick}`);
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
    [() => maze.shiftOrigin(ORIGIN), /perfect/],
    [() => maze.shiftOrigin({ ...ORIGIN, steps: 0 }), /steps/],
    [() => maze.shiftOrigin({ ...ORIGIN, steps: 10_001 }), /steps/],
    [() => maze.shiftOrigin({ ...ORIGIN, origin: 54 }), /grid/],
    [() => maze.announce(-1), /ticks/],
    [() => maze.announce(2 ** 52), /ticks/],
  ];
  for (const [rule, message] of refused) {
    assert.throws(rule, { name: "Error", message }, String(rule));
  }
  for (let tick = 0; tick < 10; tick += 1) assert.equal(maze.tick().length, 0);
  assert.deepEqual(maze.walls(), walls);
});

function follow(field, from) {
  const path = [from];
  while (field[path.at(-1)] !== path.at(-1)) {
    path.push(field[path.at(-1)]);
    assert.ok(path.length <= field.length, "the field goes in circles");
  }
  return path;
}

function assertLeads(maze, start, target) {
  const field = maze.flowField(target);
  const walls = maze.walls();
  const sides = new Map([[-start.width, 1], [1, 2], [start.width, 4], [-1, 8]]);
  assert.ok(field instanceof Uint32Array);
  assert.equal(field.length, walls.length);
  for (const cell of field.keys()) {
    const path = follow(field, cell);
    assert.equal(path.at(-1), target);
    for (const [at, next] of path.slice(1).entries()) {
      assert.ok(!(walls[path[at]] & sides.get(next - path[at])), `${path[at]} to ${next}`);
    }
  }
}

test("a flow field leads from every cell to the target", () => {
  const maze = looped();
  for (const target of [maze.entry, 31, maze.exit]) assertLeads(maze, maze, target);
});

test("the flow field of a dynamic maze follows its changes", () => {
  const start = make("wilson", SEED);
  const maze = start.dynamic();
  maze.shiftOrigin({ ...ORIGIN, steps: 50 });
  for (let tick = 0; tick < 10; tick += 1) {
    maze.tick();
    assertLeads(maze, start, start.exit);
  }
});

test("a target that is not in the grid is an error", () => {
  const maze = make("wilson", SEED);
  for (const target of [54, -1, 1.5, 2 ** 32, "3", undefined]) {
    const expected = { name: "Error", message: /target/ };
    assert.throws(() => maze.flowField(target), expected, String(target));
    assert.throws(() => maze.dynamic().flowField(target), expected, String(target));
  }
});

test("the difficulty goes from 0 to 100 and is the one of the library", () => {
  const maze = Maze.square(4, 3).generate("depth-first", { seed: 7 });
  assert.equal(maze.difficulty, 53);
  assert.equal(Maze.square(1, 1).generate("wilson", { seed: 0 }).difficulty, 0);
});

const ROOMS = Uint8Array.of(13, 5, 3, 13, 5, 6);
const byHand = (options) => Maze.square(3, 2).fromWalls(ROOMS, options);

test("the walls of a maze make the same maze again", () => {
  for (const maze of [make("wilson", SEED), looped()]) {
    const again = Maze.square(SIZE.width, SIZE.height).fromWalls(maze.walls());
    assert.deepEqual(again.walls(), maze.walls());
    assert.deepEqual([again.entry, again.exit], [maze.entry, maze.exit]);
    assert.equal(again.difficulty, maze.difficulty);
  }
});

test("a maze by hand has the entry and the exit that it is given", () => {
  const ends = (maze) => [maze.entry, maze.exit];
  assert.deepEqual(ends(byHand()), [0, 5]);
  assert.deepEqual(ends(byHand({ entry: 3 })), [3, 5]);
  assert.deepEqual(ends(byHand({ entry: 3, exit: 0 })), [3, 0]);
});

test("walls that do not fit the grid are an error", () => {
  const refused = [
    [() => Maze.square(3, 3).fromWalls(ROOMS), /one byte for each cell/],
    [() => Maze.square(3, 2).fromWalls(Uint8Array.of(9, 5, 3, 13, 5, 6)), /cell 3/],
    [() => Maze.square(3, 2).fromWalls(Uint8Array.of(13, 5, 1, 13, 5, 6)), /cell 2/],
    [() => Maze.square(3, 2).fromWalls(Uint8Array.of(13, 5, 3, 13, 5, 22)), /cell 5/],
    [() => byHand({ entry: 6 }), /grid/],
    [() => byHand({ exit: -1 }), /exit/],
  ];
  for (const [maze, message] of refused) {
    assert.throws(maze, { name: "Error", message }, String(maze));
  }
});

test("the way and the walls follow a wall that opens or closes", () => {
  const maze = byHand();
  assert.equal(maze.flowField(3)[0], 1);
  maze.open(3, 0);
  assert.deepEqual(maze.walls(), Uint8Array.of(9, 5, 3, 12, 5, 6));
  assert.equal(maze.flowField(3)[0], 3);
  maze.close(0, 3);
  assert.deepEqual(maze.walls(), ROOMS);
  maze.close(4, 5);
  assert.equal(maze.flowField(3)[0], 0);
});

test("a wall between cells that do not touch is an error and nothing changes", () => {
  const maze = byHand();
  for (const [a, b] of [[0, 2], [2, 3], [0, 6], [0, -1], [0, 1.5], ["0", 1], [0, undefined]]) {
    const expected = { name: "Error", message: /cell/ };
    assert.throws(() => maze.open(a, b), expected, `open ${a} ${b}`);
    assert.throws(() => maze.close(a, b), expected, `close ${a} ${b}`);
  }
  assert.deepEqual(maze.walls(), ROOMS);
});

test("a person moves the walls of a maze that changes", () => {
  const start = looped();
  const maze = start.dynamic();
  maze.rotate(ROTATION);
  const wall = start.walls().findIndex((walls, cell) => cell % 9 < 8 && walls & RIGHT);
  assert.deepEqual(maze.open(wall, wall + 1), Uint32Array.of(wall, wall + 1));
  assert.equal(maze.open(wall, wall + 1).length, 0);
  assert.ok(!(maze.walls()[wall] & RIGHT));
  assert.equal(maze.now, 0);
  for (let turn = 0; turn < 10; turn += 1) {
    const warned = maze.announce(2);
    assert.equal(maze.tick().length, 0);
    assert.deepEqual(maze.tick(), warned);
  }
});

test("a wall that a person closes never cuts the way to the exit", () => {
  const start = make("wilson", SEED);
  const maze = start.dynamic();
  const next = maze.flowField(start.exit)[start.entry];
  assert.equal(maze.close(start.entry, next).length, 0);
  assert.deepEqual(maze.walls(), start.walls());
});

test("a wall that cannot be moved by hand is an error and nothing changes", () => {
  const maze = make("wilson", SEED).dynamic();
  const walls = maze.walls();
  for (const [a, b] of [[0, 2], [8, 9], [0, 54], [0, -1], [0, undefined]]) {
    const expected = { name: "Error", message: /cell/ };
    assert.throws(() => maze.open(a, b), expected, `open ${a} ${b}`);
    assert.throws(() => maze.close(a, b), expected, `close ${a} ${b}`);
  }
  maze.shiftOrigin(ORIGIN);
  assert.throws(() => maze.open(0, 1), { name: "Error", message: /shiftOrigin/ });
  assert.throws(() => maze.close(0, 1), { name: "Error", message: /shiftOrigin/ });
  assert.deepEqual(maze.walls(), walls);
});

test("a maze that is drawn in part is filled and keeps what was drawn", () => {
  const closed = new Uint8Array(54).fill(15);
  const maze = Maze.square(SIZE.width, SIZE.height).fromWalls(closed);
  maze.open(0, 1);
  maze.fill(Uint32Array.of(2, 1), { seed: SEED });
  assert.equal(reached(maze, maze.walls()).size, 54);
  assert.ok(!(maze.walls()[0] & RIGHT));
  assert.ok(maze.walls()[1] & RIGHT);
});

test("a maze that cannot be filled is an error and nothing changes", () => {
  const maze = byHand();
  const refused = [
    [() => maze.fill(Uint32Array.of(0, 1, 2), { seed: 1 }), /pairs/],
    [() => maze.fill(Uint32Array.of(0, 5), { seed: 1 }), /touch/],
    [() => maze.fill(Uint32Array.of(0, 1), {}), /seed/],
  ];
  for (const [fill, message] of refused) {
    assert.throws(fill, { name: "Error", message }, String(fill));
  }
  const alone = Maze.square(2, 1).fromWalls(Uint8Array.of(15, 15));
  assert.throws(() => alone.fill(Uint32Array.of(0, 1), { seed: 1 }), { message: /cut off/ });
  assert.deepEqual([...alone.walls()], [15, 15]);
  assert.deepEqual(maze.walls(), ROOMS);
});

test("a flow field can lead to the nearest of several cells", () => {
  const start = looped();
  for (const maze of [start, start.dynamic()]) {
    const targets = Uint32Array.of(0, 31, 53);
    const field = maze.flowFieldToNearest(targets);
    for (const cell of field.keys()) {
      const steps = targets.map((target) => {
        const path = follow(maze.flowField(target), cell);
        return path.length;
      });
      assert.equal(follow(field, cell).length, Math.min(...steps));
    }
    const wrong = Uint32Array.of(0, 54);
    assert.throws(() => maze.flowFieldToNearest(wrong), { message: /target/ });
  }
});

test("the routes come one after the other and do not meet", () => {
  const ring = Maze.square(2, 2).fromWalls(Uint8Array.of(9, 3, 12, 6));
  assert.deepEqual([...ring.routes(0, 3)], [0, 1, 3, 0, 2, 3]);
  assert.deepEqual([...byHand().routes(0, 3)], [0, 1, 2, 5, 4, 3]);
  assert.equal(byHand().routes(0, 0).length, 0);
  assert.throws(() => ring.routes(0, 4), { name: "Error", message: /cell/ });
});

test("the doors and the keys can be placed and checked", () => {
  const maze = make("wilson", SEED);
  const locks = maze.placeLocks(3, { seed: 7 });
  assert.equal(locks.length, 9);
  assert.deepEqual(maze.placeLocks(3, { seed: 7 }), locks);
  assert.ok(maze.canBeSolvedWith(locks));
  const lost = locks.map((cell, place) => (place === 2 ? maze.exit : cell));
  assert.ok(!maze.canBeSolvedWith(lost));
  assert.throws(() => maze.placeLocks(54, { seed: 7 }), { message: /door/ });
  assert.throws(() => maze.placeLocks(-1, { seed: 7 }), { message: /count/ });
  assert.throws(() => maze.canBeSolvedWith(Uint32Array.of(0, 1)), { message: /door/ });
});

test("a puzzle says where a person can be locked in", () => {
  const maze = Maze.square(3, 1).fromWalls(Uint8Array.of(13, 5, 7));
  const free = new Puzzle();
  free.addLever(Uint32Array.of(1, 2));
  assert.equal(free.findTrap(maze), undefined);
  const puzzle = new Puzzle();
  puzzle.addLever(Uint32Array.of(0, 1));
  puzzle.addLever(Uint32Array.of(1, 2), { once: true });
  const trap = puzzle.findTrap(maze);
  assert.equal(trap.cell, 1);
  assert.deepEqual(trap.pulls, Uint32Array.of(1, 1));
});

test("a wall that is pushed can lock a person in when it sinks", () => {
  const maze = Maze.square(3, 1).fromWalls(Uint8Array.of(15, 13, 7));
  const pair = Uint32Array.of(0, 1, 1, 2);
  const free = new Puzzle();
  free.addLever(pair);
  assert.equal(free.findTrap(maze), undefined);
  const pushed = new Puzzle();
  pushed.addLever(pair, { handle: [0, 1] });
  assert.equal(pushed.findTrap(maze).cell, 0);
  pushed.addLever(pair, { handle: Uint32Array.of(1, 2) });
  assert.equal(pushed.findTrap(maze), undefined);
});

test("a puzzle that is wrong is an error", () => {
  const maze = Maze.square(3, 1).fromWalls(Uint8Array.of(13, 5, 7));
  const puzzle = new Puzzle();
  assert.throws(() => puzzle.addLever(Uint32Array.of(1)), { message: /pairs/ });
  assert.throws(() => puzzle.addLever(Uint32Array.of(0, 1), { once: 1 }), { message: /once/ });
  for (const handle of [[0], [0, 1, 2], [0, -1], 3, "01"])
    assert.throws(() => puzzle.addLever(Uint32Array.of(0, 1), { handle }), { message: /handle/ });
  assert.equal(puzzle.findTrap(maze), undefined);
  puzzle.addLever(Uint32Array.of(0, 2));
  assert.throws(() => puzzle.findTrap(maze), { name: "Error", message: /touch/ });
  const large = new Puzzle();
  for (let lever = 0; lever < 40; lever += 1) large.addLever(Uint32Array.of(0, 1));
  assert.throws(() => large.findTrap(maze), { name: "Error", message: /states/ });
});
