use super::{text::{Name, Description}, paws::Notation};
use std::fmt::{self, Formatter, Display};
use unicode_width::UnicodeWidthStr;

/// A type that can be shown to the user as a detailed, multi-line view.
pub(crate) trait View {
    /// Builds the [`Layout`] for `self`.
    ///
    /// `notation` controls how [`Paws`](super::paws::Paws) amounts are formatted.
    fn view(&self, notation: Notation) -> Layout;
}

/// A detailed, multi-line view of a named game thing.
/// 
/// Parts are always printed in a fixed order:
/// 
/// 1. the name
/// 2. the rows, in the order they were added
/// 3. the description, if any
/// 4. the sections, in the order they were added
/// 
/// Rows are printed on consecutive lines, and the other parts are separated
/// by blank lines. Rows and sections with no values are omitted. Nothing is
/// written before the first line or after the last.
#[derive(Debug, Clone)]
pub(crate) struct Layout {
    name: String,
    rows: Vec<Row>,
    description: Option<String>,
    sections: Vec<Section>,
}

impl Layout {
    /// Creates an empty [`Layout`] with the specified `name`.
    #[must_use]
    pub fn new(name: &Name) -> Self {
        Self {
            name: name.to_string(),
            rows: Vec::new(),
            description: None,
            sections: Vec::new(),
        }
    }

    /// Adds a `key: value` row. Each of `values` goes on its own line, with
    /// the later ones indented to line up under the first.
    /// 
    /// The row is omitted if `values` is empty.
    #[must_use]
    pub fn row<K, V, D>(mut self, key: K, values: V) -> Self
    where
        K: Into<String>,
        V: IntoIterator<Item = D>,
        D: Display,
    {
        let row = Row::new(key, values);

        if !row.is_empty() {
            self.rows.push(row);
        }

        self
    }

    /// Sets the description, which is printed as bare text after the rows.
    #[must_use]
    pub fn description(mut self, description: Option<&Description>) -> Self {
        self.description = description.map(ToString::to_string);
        self
    }

    /// Adds a section: a centered heading such as `==== 2 helpers =====`,
    /// followed by each of `items` as its own block.
    /// 
    /// The heading uses `singular` when there is exactly one item, and `plural`
    /// otherwise. The section is omitted if `items` is empty.
    #[must_use]
    pub fn section<I, D>(mut self, singular: &str, plural: &str, items: I) -> Self
    where
        I: IntoIterator<Item = D>,
        D: Display,
    {
        let section = Section::new(singular, plural, items);

        if !section.is_empty() {
            self.sections.push(section);
        }

        self
    }
}

impl Display for Layout {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;

        for row in &self.rows {
            write!(f, "\n{row}")?;
        }

        if let Some(description) = &self.description {
            write!(f, "\n\n{description}")?;
        }

        for section in &self.sections {
            write!(f, "\n\n{section}")?;
        }

        Ok(())
    }
}

/// See [`Layout::row`].
#[derive(Debug, Clone)]
struct Row {
    key: String,
    values: Vec<String>,
}

impl Row {
    fn new<K, V, D>(key: K, values: V) -> Self
    where
        K: Into<String>,
        V: IntoIterator<Item = D>,
        D: Display,
    {
        let key = key.into();
        let values = values
            .into_iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>();

        Self { key, values }
    }

    fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

impl Display for Row {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Some((first, rest)) = self.values.split_first() else {
            return Ok(());
        };

        let indent = " ".repeat(self.key.width() + ": ".width());
        write!(f, "{}: {first}", self.key)?;

        for value in rest {
            write!(f, "\n{indent}{value}")?;
        }

        Ok(())
    }
}

/// See [`Layout::section`].
#[derive(Debug, Clone)]
struct Section {
    heading: String,
    items: Vec<String>,
}

impl Section {
    /// The heading line is padded with `=` to at least this many columns.
    const MIN_HEADING_WIDTH: usize = 20;

    fn new<I, D>(singular: &str, plural: &str, items: I) -> Self
    where
        I: IntoIterator<Item = D>,
        D: Display,
    {
        let items = items
            .into_iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>();

        let title = if items.len() == 1 { singular } else { plural };
        let heading = format!("{} {title}", items.len());

        Self { heading, items }
    }

    fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl Display for Section {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let heading = format!(" {} ", self.heading);
        let width = heading.width();

        let total = Self::MIN_HEADING_WIDTH.max(width + 4); // At least two `=` on each side.
        let fill = total - width;
        
        let left = fill / 2;
        let right = fill - left;

        write!(f, "{}{heading}{}", "=".repeat(left), "=".repeat(right))?;

        for item in &self.items {
            write!(f, "\n\n{item}")?;
        }

        Ok(())
    }
}
