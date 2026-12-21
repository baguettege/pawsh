use crate::game::{paws::Notation, view::View};
use std::io::{self, Write};

/// Writes the view of each item to `out`, separated by a rule.
/// 
/// Each view is followed by a newline. Nothing is written if `items`
/// is empty.
pub(super) fn write_views<W, I, T>(
    out: &mut W,
    items: I,
    notation: Notation,
) -> io::Result<()>
where
    W: Write,
    I: IntoIterator<Item = T>,
    T: View,
{
    let separator = "=".repeat(50);

    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            writeln!(out)?;
            writeln!(out, "{separator}")?;
            writeln!(out)?;
        }

        writeln!(out, "{}", item.view(notation))?;
    }

    Ok(())
}
