use volun_core::CellId;

use crate::Doors;

/// Walls that a person moves together, from a cell that touches one of them.
///
/// With a handle, the person pushes that wall and reaches no other.
///
/// Each pull opens the walls that are closed and closes the open ones. To link
/// two walls, so that one opens when the other closes, start with one of them
/// open and the other closed.
///
/// ```
/// # use volun_core::CellId;
/// use volun_dynamic::{Doors, Lever};
///
/// let (a, b, c) = (CellId::new(0), CellId::new(1), CellId::new(2));
/// let lever = Lever::new(Doors::new([(a, b), (b, c)]));
/// assert!(!lever.is_once());
/// assert!(lever.once().is_once());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lever {
    doors: Doors,
    once: bool,
    handle: Option<(CellId, CellId)>,
}

impl Lever {
    /// Creates a lever that can be pulled any number of times.
    #[must_use]
    pub const fn new(doors: Doors) -> Self {
        Self {
            doors,
            once: false,
            handle: None,
        }
    }

    /// Makes the lever stay as the first pull leaves it.
    #[must_use]
    pub fn once(self) -> Self {
        Self { once: true, ..self }
    }

    /// Makes the wall between two cells the only one that a person pushes.
    ///
    /// They do it from one of its two sides, and only while it is closed. When
    /// the handle opens with the pull, another lever has to close it before
    /// this one is pulled again. The handle moves only if it is also one of the
    /// walls of the lever.
    ///
    /// ```
    /// use volun_core::CellId;
    /// use volun_dynamic::{Doors, Lever};
    ///
    /// let (a, b) = (CellId::new(0), CellId::new(1));
    /// let lever = Lever::new(Doors::new([(a, b)])).with_handle(a, b);
    /// assert_eq!(lever.handle(), Some((a, b)));
    /// ```
    #[must_use]
    pub fn with_handle(self, a: CellId, b: CellId) -> Self {
        Self {
            handle: Some((a, b)),
            ..self
        }
    }

    /// Returns the walls, as the mutation that a pull runs.
    #[must_use]
    pub const fn doors(&self) -> &Doors {
        &self.doors
    }

    /// Returns whether the lever can be pulled only one time.
    #[must_use]
    pub const fn is_once(&self) -> bool {
        self.once
    }

    /// Returns the wall that a person pushes, if there is only one.
    #[must_use]
    pub const fn handle(&self) -> Option<(CellId, CellId)> {
        self.handle
    }
}
