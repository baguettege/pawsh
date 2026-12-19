use std::fmt::{self, Formatter, Display};

/// Writes `label: first`, then each remaining line indented to line up under
/// `first`. Writes nothing if `lines` is empty.
/// 
/// Writes no leading or trailing newline.
pub(super) fn write_section<I, D>(label: &str, lines: I, f: &mut Formatter<'_>) -> fmt::Result
where
    I: IntoIterator<Item = D>,
    D: Display,
{
    let mut lines = lines.into_iter();

    let Some(first) = lines.next() else {
        return Ok(());
    };

    let indent = " ".repeat(label.len() + ": ".len());
    
    write!(f, "{label}: {first}")?;

    for line in lines {
        write!(f, "\n{indent}{line}")?;
    }

    Ok(())
}
