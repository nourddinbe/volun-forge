use crate::export::drawing::{Bounds, Color, ENTRY, EXIT, MARK_RADIUS, PATH, STROKE, WALL};
use crate::{CellId, Maze, Point, Segment, Shape, Solution};

impl<G: Shape> Maze<G> {
    /// Draws the maze as SVG, with its border and its walls.
    ///
    /// The drawing has no size of its own, so it fits any space it is put in.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::{Maze, SquareGrid};
    ///
    /// let maze = Maze::builder(SquareGrid::new(4, 3)?)
    ///     .generator(DepthFirst)
    ///     .seed(7)
    ///     .build()?;
    /// assert!(maze.to_svg().starts_with("<svg"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn to_svg(&self) -> String {
        self.write_svg(None)
    }

    /// Draws the maze as SVG, with the entry, the exit and the path.
    ///
    /// The entry is green, the exit is red and the path of the solution is a
    /// line.
    ///
    /// The entry and the exit are marked even when the solution has no path.
    #[must_use]
    pub fn to_svg_with(&self, solution: &Solution) -> String {
        self.write_svg(Some(solution))
    }

    fn write_svg(&self, solution: Option<&Solution>) -> String {
        let border: Vec<Segment> = self.grid().border().collect();
        let walls: String = self
            .closed_border()
            .chain(self.walls())
            .map(command)
            .collect();
        let marks = solution
            .map(|solution| self.marks(solution))
            .unwrap_or_default();
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{}"><path d="{walls}" {}/>{marks}</svg>"#,
            view_box(&border),
            line(&WALL),
        ) + "\n"
    }

    fn marks(&self, solution: &Solution) -> String {
        let path = solution
            .path()
            .map(|cells| self.path_lines(cells))
            .unwrap_or_default();
        let path: String = path.iter().map(|line| polyline(line)).collect();
        let entry = self.circle(self.entry(), &ENTRY);
        let exit = self.circle(self.exit(), &EXIT);
        format!("{path}{entry}{exit}")
    }

    fn circle(&self, cell: CellId, color: &Color) -> String {
        self.grid().center(cell).map_or_else(String::new, |point| {
            format!(
                r#"<circle cx="{}" cy="{}" r="{MARK_RADIUS}" fill="{}"/>"#,
                point.x(),
                point.y(),
                color.name,
            )
        })
    }
}

fn polyline(points: &[Point]) -> String {
    let points: Vec<String> = points
        .iter()
        .map(|point| format!("{},{}", point.x(), point.y()))
        .collect();
    format!(
        r#"<polyline points="{}" {} stroke-linejoin="round"/>"#,
        points.join(" "),
        line(&PATH),
    )
}

fn line(color: &Color) -> String {
    format!(
        r#"fill="none" stroke="{}" stroke-width="{STROKE}" stroke-linecap="round""#,
        color.name
    )
}

fn command(segment: Segment) -> String {
    let (start, end) = (segment.start(), segment.end());
    format!("M{} {}L{} {}", start.x(), start.y(), end.x(), end.y())
}

fn view_box(border: &[Segment]) -> String {
    let bounds = Bounds::of(border);
    format!(
        "{} {} {} {}",
        bounds.left - STROKE,
        bounds.top - STROKE,
        bounds.right - bounds.left + 2.0 * STROKE,
        bounds.bottom - bounds.top + 2.0 * STROKE,
    )
}

#[cfg(test)]
mod tests {
    use crate::solvers::BreadthFirst;
    use crate::testing::{Ell, id, reference_maze};
    use crate::{Maze, ToroidalGrid};

    const HEAD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox=""#;
    const LINE: &str = r#"fill="none" stroke="black" stroke-width="0.1" stroke-linecap="round""#;

    #[test]
    fn draws_the_walls_of_the_reference_maze() -> Result<(), Box<dyn std::error::Error>> {
        let walls = "M0 0L4 0M4 0L4 3M4 3L0 3M0 3L0 0\
                     M1 1L2 1M3 0L3 1M2 1L3 1M1 1L1 2M3 1L3 2M2 2L2 3";
        assert_eq!(
            reference_maze()?.to_svg(),
            format!("{HEAD}-0.1 -0.1 4.2 3.2\"><path d=\"{walls}\" {LINE}/></svg>\n")
        );
        Ok(())
    }

    #[test]
    fn draws_the_entry_the_exit_and_the_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
        let svg = maze.to_svg_with(&solution);
        let points = "0.5,0.5 0.5,1.5 0.5,2.5 1.5,2.5 1.5,1.5 2.5,1.5 2.5,2.5 3.5,2.5";
        assert!(svg.contains(&format!(r#"<polyline points="{points}""#)));
        assert!(svg.contains(r#"<circle cx="0.5" cy="0.5" r="0.2" fill="green"/>"#));
        assert!(svg.contains(r#"<circle cx="3.5" cy="2.5" r="0.2" fill="red"/>"#));
        assert!(svg.ends_with("</svg>\n"));
        Ok(())
    }

    #[test]
    fn marks_the_entry_and_the_exit_when_there_is_no_path() {
        let maze = Maze::new(Ell);
        let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
        let svg = maze.to_svg_with(&solution);
        assert!(!svg.contains("<polyline"));
        assert_eq!(svg.matches("<circle").count(), 2);
    }

    #[test]
    fn draws_a_grid_that_is_not_square() {
        let walls = "M0 0L2 0M2 0L2 2M2 2L1 2M1 2L1 1M1 1L0 1M0 1L0 0M1 0L1 1M1 1L2 1";
        assert_eq!(
            Maze::new(Ell).to_svg(),
            format!("{HEAD}-0.1 -0.1 2.2 2.2\"><path d=\"{walls}\" {LINE}/></svg>\n")
        );
    }

    #[test]
    fn a_passage_that_wraps_is_a_gap_in_both_edges() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::new(ToroidalGrid::new(3, 1)?);
        maze.open(id(0), id(2))?;
        let walls = "M0 0L1 0M1 0L2 0M2 0L3 0M0 1L1 1M1 1L2 1M2 1L3 1M1 0L1 1M2 0L2 1";
        assert_eq!(
            maze.to_svg(),
            format!("{HEAD}-0.1 -0.1 3.2 1.2\"><path d=\"{walls}\" {LINE}/></svg>\n")
        );
        Ok(())
    }

    #[test]
    fn a_path_that_wraps_leaves_by_one_edge_and_comes_back_by_the_other()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::new(ToroidalGrid::new(3, 1)?);
        maze.open(id(0), id(2))?;
        let svg = maze.to_svg_with(&maze.solve(&BreadthFirst, maze.entry(), maze.exit()));
        assert!(svg.contains(r#"<polyline points="0.5,0.5 0,0.5""#));
        assert!(svg.contains(r#"<polyline points="3,0.5 2.5,0.5""#));
        assert_eq!(svg.matches("<polyline").count(), 2);
        Ok(())
    }

    #[test]
    fn a_passage_has_no_wall() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::new(Ell);
        maze.open(id(0), id(1))?;
        let walls = "M0 0L2 0M2 0L2 2M2 2L1 2M1 2L1 1M1 1L0 1M0 1L0 0M1 1L2 1";
        assert_eq!(
            maze.to_svg(),
            format!("{HEAD}-0.1 -0.1 2.2 2.2\"><path d=\"{walls}\" {LINE}/></svg>\n")
        );
        Ok(())
    }
}
