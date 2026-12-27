use volun_core::{CellId, Grid, Maze, MazeError};

use crate::Lever;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct State {
    pub(crate) cell: CellId,
    pub(crate) pulled: u32,
}

struct Side {
    next: CellId,
    is_open: bool,
    levers: u32,
}

impl Side {
    const fn is_open(&self, pulled: u32) -> bool {
        // Two levers on the same wall undo each other.
        self.is_open != ((self.levers & pulled).count_ones() % 2 == 1)
    }
}

struct Room {
    sides: Vec<Side>,
    levers: u32,
}

pub(crate) struct Board {
    rooms: Vec<Room>,
    exit: CellId,
    once: u32,
}

impl Board {
    pub(crate) fn new<G: Grid>(maze: &Maze<G>, levers: &[Lever]) -> Result<Self, MazeError> {
        let mut rooms = rooms(maze);
        let mut once = 0;
        for (place, lever) in levers.iter().enumerate() {
            let bit = 1 << place;
            if lever.is_once() {
                once |= bit;
            }
            for &(a, b) in lever.doors().walls() {
                link(&mut rooms, a, b, bit)?;
                link(&mut rooms, b, a, bit)?;
            }
        }
        Ok(Self {
            rooms,
            exit: maze.exit(),
            once,
        })
    }

    pub(crate) fn has(&self, cell: CellId) -> bool {
        cell.index() < self.rooms.len()
    }

    pub(crate) const fn index(&self, state: State) -> usize {
        state.pulled as usize * self.rooms.len() + state.cell.index()
    }

    pub(crate) fn is_exit(&self, state: State) -> bool {
        state.cell == self.exit
    }

    pub(crate) fn after(&self, state: State) -> impl Iterator<Item = State> {
        let pulls = self.pulls(state, self.once & !state.pulled);
        self.walks(state)
            .chain(pulls)
            .filter(move |_| !self.is_exit(state))
    }

    pub(crate) fn before(&self, state: State) -> impl Iterator<Item = State> {
        self.walks(state)
            .chain(self.pulls(state, self.once & state.pulled))
            .filter(|before| !self.is_exit(*before))
    }

    fn walks(&self, state: State) -> impl Iterator<Item = State> {
        self.rooms[state.cell.index()]
            .sides
            .iter()
            .filter(move |side| side.is_open(state.pulled))
            .map(move |side| State {
                cell: side.next,
                ..state
            })
    }

    fn pulls(&self, state: State, once: u32) -> impl Iterator<Item = State> {
        let allowed = self.rooms[state.cell.index()].levers & (!self.once | once);
        (0..u32::BITS)
            .map(|place| 1 << place)
            .filter(move |bit| allowed & bit != 0)
            .map(move |bit| State {
                pulled: state.pulled ^ bit,
                ..state
            })
    }
}

fn rooms<G: Grid>(maze: &Maze<G>) -> Vec<Room> {
    let grid = maze.grid();
    let count = grid.cell_count();
    let side = |cell, next| Side {
        next,
        is_open: maze.is_open(cell, next),
        levers: 0,
    };
    grid.cells()
        .map(|cell| Room {
            sides: grid
                .neighbors(cell)
                .filter(|next| next.index() < count)
                .map(|next| side(cell, next))
                .collect(),
            levers: 0,
        })
        .collect()
}

fn link(rooms: &mut [Room], from: CellId, to: CellId, lever: u32) -> Result<(), MazeError> {
    let room = rooms.get_mut(from.index()).ok_or(MazeError::NotNeighbors)?;
    let side = room
        .sides
        .iter_mut()
        .find(|side| side.next == to)
        .ok_or(MazeError::NotNeighbors)?;
    side.levers |= lever;
    room.levers |= lever;
    Ok(())
}
