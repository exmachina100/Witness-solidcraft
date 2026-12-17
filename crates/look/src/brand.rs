//! The product this build is: the name and the mark the application shows for itself.
//!
//! Change them here. File types, folders and agent ids have their own names too, and the
//! ones of SolidCraft are still read (docs/compatibility.md).

/// The name in the title bar, the window's title and the starting page.
pub const NAME: &str = "Witness CAD";

/// The mark: a W on a grid of five by five cells (the same drawing as the Witness 3D app's icon).
pub const MARK: [[bool; 5]; 5] = {
    const X: bool = true;
    const O: bool = false;
    [[X, O, X, O, X], [X, O, X, O, X], [X, O, X, O, X], [O, X, O, X, O], [O, X, O, X, O]]
};
