import init, { Maze } from "@volun/forge";

const CELL = 16;
const MARGIN = 2;
const TICK = 100;
const WARNING = 10;
const RULES = [
  { every: 30, x: 4, y: 4, size: 9, turn: "clockwise" },
  { every: 50, x: 24, y: 14, size: 11, turn: "counterclockwise" },
];
const SIDES = [
  { wall: 1, from: [0, 0], to: [1, 0] },
  { wall: 2, from: [1, 0], to: [1, 1] },
  { wall: 4, from: [0, 1], to: [1, 1] },
  { wall: 8, from: [0, 0], to: [0, 1] },
];

const canvas = document.querySelector("#maze");
const seed = document.querySelector("#seed");
const error = document.querySelector("#error");

let timer;

function draw({ width, height }, walls, warned) {
  canvas.width = width * CELL + 2 * MARGIN;
  canvas.height = height * CELL + 2 * MARGIN;
  const context = canvas.getContext("2d");
  const place = (cell, offset) => cell * CELL + offset * CELL + MARGIN;
  context.fillStyle = "orange";
  for (const cell of warned) {
    context.fillRect(place(cell % width, 0), place(Math.floor(cell / width), 0), CELL, CELL);
  }
  context.beginPath();
  walls.forEach((walls, cell) => {
    const x = cell % width;
    const y = Math.floor(cell / width);
    for (const { wall, from, to } of SIDES) {
      if (walls & wall) {
        context.moveTo(place(x, from[0]), place(y, from[1]));
        context.lineTo(place(x, to[0]), place(y, to[1]));
      }
    }
  });
  context.stroke();
}

function show() {
  clearInterval(timer);
  error.value = "";
  try {
    const options = { seed: seed.valueAsNumber, braid: 30 };
    const start = Maze.square(40, 30).generate("wilson", options);
    const maze = start.dynamic();
    for (const rule of RULES) maze.rotate(rule);
    let walls = start.walls();
    draw(start, walls, []);
    timer = setInterval(() => {
      if (maze.tick().length > 0) walls = maze.walls();
      draw(start, walls, maze.announce(WARNING));
    }, TICK);
  } catch (reason) {
    error.value = reason.message;
  }
}

await init();
seed.addEventListener("input", show);
show();
