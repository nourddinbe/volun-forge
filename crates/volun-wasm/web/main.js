import init, { Maze } from "@volun/forge";

const CELL = 16;
const MARGIN = 2;
const SIDES = [
  { wall: 1, from: [0, 0], to: [1, 0] },
  { wall: 2, from: [1, 0], to: [1, 1] },
  { wall: 4, from: [0, 1], to: [1, 1] },
  { wall: 8, from: [0, 0], to: [0, 1] },
];

const canvas = document.querySelector("#maze");
const seed = document.querySelector("#seed");
const error = document.querySelector("#error");

function draw(maze) {
  const { width } = maze;
  canvas.width = width * CELL + 2 * MARGIN;
  canvas.height = maze.height * CELL + 2 * MARGIN;
  const context = canvas.getContext("2d");
  const place = (cell, offset) => cell * CELL + offset * CELL + MARGIN;
  context.beginPath();
  maze.walls().forEach((walls, cell) => {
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
  error.value = "";
  try {
    draw(Maze.square(40, 30).generate("wilson", { seed: seed.valueAsNumber }));
  } catch (reason) {
    error.value = reason.message;
  }
}

await init();
seed.addEventListener("input", show);
show();
