use crate::GridKind;

/// A generator that a share code can name.
///
/// ```
/// use volun_core::Algorithm;
///
/// assert_eq!(Algorithm::Wilson.name(), "wilson");
/// assert!(Algorithm::ALL.contains(&Algorithm::DepthFirst));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Algorithm {
    /// [`AldousBroder`](crate::generators::AldousBroder).
    AldousBroder,
    /// [`BinaryTree`](crate::generators::BinaryTree).
    BinaryTree,
    /// [`DepthFirst`](crate::generators::DepthFirst).
    DepthFirst,
    /// [`Eller`](crate::generators::Eller).
    Eller,
    /// [`GrowingTree`](crate::generators::GrowingTree), with its default selection.
    GrowingTree,
    /// [`HuntAndKill`](crate::generators::HuntAndKill).
    HuntAndKill,
    /// [`Kruskal`](crate::generators::Kruskal).
    Kruskal,
    /// [`OriginShift`](crate::generators::OriginShift), with its default steps.
    OriginShift,
    /// [`Prim`](crate::generators::Prim).
    Prim,
    /// [`RecursiveDivision`](crate::generators::RecursiveDivision).
    RecursiveDivision,
    /// [`Sidewinder`](crate::generators::Sidewinder).
    Sidewinder,
    /// [`Wilson`](crate::generators::Wilson).
    Wilson,
}

impl Algorithm {
    /// Every algorithm a share code can name.
    pub const ALL: &[Self] = &[
        Self::AldousBroder,
        Self::BinaryTree,
        Self::DepthFirst,
        Self::Eller,
        Self::GrowingTree,
        Self::HuntAndKill,
        Self::Kruskal,
        Self::OriginShift,
        Self::Prim,
        Self::RecursiveDivision,
        Self::Sidewinder,
        Self::Wilson,
    ];

    /// Returns whether the algorithm can make a maze on a grid of this shape.
    ///
    /// The four that go row by row work on the square grid only.
    ///
    /// ```
    /// use volun_core::{Algorithm, GridKind};
    ///
    /// assert!(Algorithm::Wilson.works_on(GridKind::Polar));
    /// assert!(!Algorithm::Sidewinder.works_on(GridKind::Polar));
    /// assert!(Algorithm::Sidewinder.works_on(GridKind::Square));
    /// ```
    #[must_use]
    pub const fn works_on(self, grid: GridKind) -> bool {
        match self {
            Self::BinaryTree | Self::Eller | Self::RecursiveDivision | Self::Sidewinder => {
                matches!(grid, GridKind::Square)
            }
            _ => true,
        }
    }

    /// Returns the name used in a share code, in lower case.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::AldousBroder => "aldous-broder",
            Self::BinaryTree => "binary-tree",
            Self::DepthFirst => "depth-first",
            Self::Eller => "eller",
            Self::GrowingTree => "growing-tree",
            Self::HuntAndKill => "hunt-and-kill",
            Self::Kruskal => "kruskal",
            Self::OriginShift => "origin-shift",
            Self::Prim => "prim",
            Self::RecursiveDivision => "recursive-division",
            Self::Sidewinder => "sidewinder",
            Self::Wilson => "wilson",
        }
    }

    /// Returns the algorithm that has this name, or `None` if there is none.
    ///
    /// ```
    /// use volun_core::Algorithm;
    ///
    /// assert_eq!(Algorithm::from_name("wilson"), Some(Algorithm::Wilson));
    /// assert_eq!(Algorithm::from_name("maze"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|algorithm| algorithm.name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_of_algorithms_is_a_slice_that_can_grow() {
        let all: &[Algorithm] = Algorithm::ALL;
        assert_eq!(all.len(), 12);
    }

    #[test]
    fn every_algorithm_has_its_name_and_comes_back_from_it() {
        let names: Vec<_> = Algorithm::ALL
            .iter()
            .map(|algorithm| algorithm.name())
            .collect();
        assert_eq!(
            names,
            [
                "aldous-broder",
                "binary-tree",
                "depth-first",
                "eller",
                "growing-tree",
                "hunt-and-kill",
                "kruskal",
                "origin-shift",
                "prim",
                "recursive-division",
                "sidewinder",
                "wilson"
            ]
        );
        for &algorithm in Algorithm::ALL {
            assert_eq!(Algorithm::from_name(algorithm.name()), Some(algorithm));
        }
        assert_eq!(Algorithm::from_name("maze"), None);
    }
}
