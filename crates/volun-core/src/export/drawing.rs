use std::collections::BTreeSet;

use crate::{CellId, Maze, Point, Segment, Shape};

pub(crate) const STROKE: f64 = 0.1;
pub(crate) const MARK_RADIUS: f64 = 0.2;

#[cfg_attr(
    not(all(feature = "svg", feature = "png")),
    expect(
        dead_code,
        reason = "each field is read by only one of the two features"
    )
)]
pub(crate) struct Color {
    pub(crate) name: &'static str,
    pub(crate) rgb: [u8; 3],
}

pub(crate) const WALL: Color = Color {
    name: "black",
    rgb: [0, 0, 0],
};
pub(crate) const PATH: Color = Color {
    name: "royalblue",
    rgb: [65, 105, 225],
};
pub(crate) const ENTRY: Color = Color {
    name: "green",
    rgb: [0, 128, 0],
};
pub(crate) const EXIT: Color = Color {
    name: "red",
    rgb: [255, 0, 0],
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bounds {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) right: f64,
    pub(crate) bottom: f64,
}

impl Bounds {
    pub(crate) fn of(border: &[Segment]) -> Self {
        let points = || border.iter().flat_map(|side| [side.start(), side.end()]);
        let (left, right) = extent(points().map(|point| point.x()));
        let (top, bottom) = extent(points().map(|point| point.y()));
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
}

fn extent(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values
        .fold(None, |range, value| match range {
            None => Some((value, value)),
            Some((low, high)) => Some((f64::min(low, value), f64::max(high, value))),
        })
        .unwrap_or((0.0, 0.0))
}

impl<G: Shape> Maze<G> {
    pub(crate) fn closed_border(&self) -> impl Iterator<Item = Segment> {
        let grid = self.grid();
        let gaps: BTreeSet<_> = grid
            .edges()
            .filter(|(first, second)| self.is_open(*first, *second))
            .filter_map(|(first, second)| grid.seam(first, second))
            .flatten()
            .map(exactly)
            .collect();
        grid.border()
            .filter(move |side| !gaps.contains(&exactly(*side)))
    }

    pub(crate) fn path_lines(&self, cells: &[CellId]) -> Vec<Vec<Point>> {
        let mut lines = Vec::new();
        let mut line = Vec::new();
        for (place, &cell) in cells.iter().enumerate() {
            let before = place.checked_sub(1).map(|before| cells[before]);
            if let Some([leaves, comes_back]) = before.and_then(|b| self.grid().seam(b, cell)) {
                line.push(middle(leaves));
                lines.push(std::mem::replace(&mut line, vec![middle(comes_back)]));
            }
            line.extend(self.grid().center(cell));
        }
        lines.push(line);
        lines
    }

    pub(crate) fn walls(&self) -> impl Iterator<Item = Segment> {
        self.grid()
            .edges()
            .filter(|(first, second)| !self.is_open(*first, *second))
            .filter_map(|(first, second)| self.grid().wall(first, second))
    }
}

fn exactly(segment: Segment) -> [u64; 4] {
    let (start, end) = (segment.start(), segment.end());
    [start.x(), start.y(), end.x(), end.y()].map(f64::to_bits)
}

fn middle(segment: Segment) -> Point {
    let (start, end) = (segment.start(), segment.end());
    Point::new(
        f64::midpoint(start.x(), end.x()),
        f64::midpoint(start.y(), end.y()),
    )
}
