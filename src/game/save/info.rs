use super::{Save, super::{paws::Notation, info}};
use std::fmt::{self, Formatter, Display};
use jiff::tz::TimeZone;

impl Save {
    /// Returns an adapter that formats `self` as a detailed view.
    /// 
    /// `notation` controls how the [`Paws`] amounts are formatted.
    #[must_use]
    pub fn info(&self, notation: Notation) -> Info<'_> {
        Info { save: self, notation }
    }
}

/// See [`Save::info`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Info<'a> {
    save: &'a Save,
    notation: Notation,
}

impl Info<'_> {
    const TIME_FORMAT: &'static str = "%B %-d %Y at %H:%M:%S";
}

impl Display for Info<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let save = self.save;
        let meta = &save.metadata;

        let tz = TimeZone::system();
        let created_at = meta
            .created_at
            .to_zoned_datetime(tz.clone())
            .strftime(Self::TIME_FORMAT);
        let last_played_at = meta
            .last_played_at
            .to_zoned_datetime(tz)
            .strftime(Self::TIME_FORMAT);

        writeln!(f, "{}", meta.name)?;
        writeln!(f, "created:     {created_at}")?;
        writeln!(f, "last played: {last_played_at}")?;

        writeln!(f)?;

        write!(f, "paws:        {}", save.paws.display(self.notation))?;

        let helpers = save
            .helpers
            .iter()
            .map(|(helper, owned)| format!("{owned} × {helper}"));
        info::write_section("helpers", helpers, f)?;

        info::write_section("upgrades", &save.upgrades, f)
    }
}
