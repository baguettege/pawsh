use std::{fmt::{self, Formatter, Display}, str::FromStr};
use thiserror::Error;
use miette::Diagnostic;
use serde_with::{SerializeDisplay, DeserializeFromStr};

/// A single-line, non-blank name with no surrounding whitespace or control characters.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
pub(crate) struct Name {
    line: Line,
}

impl Display for Name {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.line.fmt(f)
    }
}

impl FromStr for Name {
    type Err = ParseNameError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let line = s.parse::<Line>()?;
        let trimmed = s.trim();

        if trimmed.is_empty() {
            return Err(ParseNameError::Blank);
        }

        if trimmed != s {
            return Err(ParseNameError::SurroundingWhitespace);
        }

        Ok(Self { line })
    }
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum ParseNameError {
    #[error("name must not be blank")]
    #[diagnostic(code(name::blank))]
    Blank,

    #[error("name must not have surrounding whitespace")]
    #[diagnostic(code(name::surrounding_whitespace))]
    SurroundingWhitespace,

    #[error(transparent)]
    #[diagnostic(transparent)]
    Line(#[from] ParseLineError),
}

/// One or more lines of text, with no control characters.
/// 
/// The first line must not be blank. The remaining lines may be empty or
/// whitespace-only.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
pub(crate) struct Description {
    first: Line,
    rest: Box<[Line]>,
}

impl Description {
    #[must_use]
    pub fn first_line(&self) -> FirstLine<'_> {
        FirstLine { line: &self.first }
    }
}

impl Display for Description {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.first)?;

        for line in &self.rest {
            writeln!(f)?;
            write!(f, "{line}")?;
        }
        
        Ok(())
    }
}

impl FromStr for Description {
    type Err = ParseDescriptionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lines = s.lines().map(Line::from_str);

        let first = lines
            .next()
            .ok_or(ParseDescriptionError::BlankFirstLine)??;

        if first.as_str().trim().is_empty() {
            return Err(ParseDescriptionError::BlankFirstLine);
        }

        let rest = lines.collect::<Result<_, _>>()?;

        Ok(Self { first, rest })
    }
}

/// See [`Description::first_line`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct FirstLine<'a> {
    line: &'a Line,
}

impl Display for FirstLine<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.line.fmt(f)
    }
}

#[derive(Debug, PartialEq, Eq, Error, Diagnostic)]
pub(crate) enum ParseDescriptionError {
    #[error("first line of description must not be blank")]
    #[diagnostic(code(description::blank_first_line))]
    BlankFirstLine,

    #[error(transparent)]
    #[diagnostic(transparent)]
    Line(#[from] ParseLineError),
}

/// A single line with no control characters.
#[derive(Debug, Clone, PartialEq, Eq, SerializeDisplay, DeserializeFromStr)]
struct Line(Box<str>);

impl Line {
    #[must_use]
    fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for Line {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.as_str().fmt(f)
    }
}

impl FromStr for Line {
    type Err = ParseLineError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(c) = s.chars().find(|c| c.is_control()) {
            return Err(ParseLineError { character: c });
        }

        Ok(Self(s.into()))
    }
}

#[derive(Debug, Error, PartialEq, Eq, Diagnostic)]
#[error("control character {character:?} is not allowed")]
#[diagnostic(code(line::control))]
pub(crate) struct ParseLineError {
    pub character: char,
}

#[cfg(test)]
mod tests {
    use super::{Name, ParseNameError, Description, ParseDescriptionError, Line, ParseLineError};

    #[test]
    fn name_rejects_blank() {
        for s in ["", " "] {
            assert_eq!(s.parse::<Name>(), Err(ParseNameError::Blank));
        }
    }

    #[test]
    fn name_rejects_surrounding_whitespace() {
        for s in [" kitten", "kitten ", " kitten "] {
            assert_eq!(s.parse::<Name>(), Err(ParseNameError::SurroundingWhitespace));
        }
    }

    #[test]
    fn description_rejects_blank_first_line() {
        for s in ["", " ", "\nrest"] {
            assert_eq!(s.parse::<Description>(), Err(ParseDescriptionError::BlankFirstLine));
        }
    }

    #[test]
    fn line_rejects_control_characters() {
        for c in ['\n', '\t'] {
            assert_eq!(c.to_string().parse::<Line>(), Err(ParseLineError { character: c }));
        }
    }
}
