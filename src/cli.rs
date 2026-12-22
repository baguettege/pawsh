use std::path::PathBuf;
use clap::{ValueHint, Parser, Subcommand};

/// A cat-themed idle clicker for your shell.
#[derive(Debug, Clone, Parser)]
#[command(version)]
pub(crate) struct Cli {
    /// Override where configuration is stored.
    /// 
    /// Defaults to the platform's standard config directory.
    #[arg(
        long,
        global = true,
        value_name = "PATH",
        value_hint = ValueHint::DirPath,
        env = "PAWSH_CONFIG_DIR",
    )]
    pub config_dir: Option<PathBuf>,

    /// Override where saves and bundles are stored.
    /// 
    /// Defaults to the platform's standard data directory.
    #[arg(
        long,
        global = true,
        value_name = "PATH",
        value_hint = ValueHint::DirPath,
        env = "PAWSH_DATA_DIR",
    )]
    pub data_dir: Option<PathBuf>,

    /// Override where logs and other state are stored.
    /// 
    /// Defaults to the platform's state directory (the local data directory on
    /// Windows and macOS).
    #[arg(
        long,
        global = true,
        value_name = "PATH",
        value_hint = ValueHint::DirPath,
        env = "PAWSH_STATE_DIR",
    )]
    pub state_dir: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Subcommand)]
pub(crate) enum Command {
    /// Show where pawsh stores its files.
    Paths,

    #[command(subcommand)]
    Save(save::Command),

    #[command(subcommand)]
    Bundle(bundle::Command),
}

pub(crate) mod save {
    use crate::game::text::Name;
    use clap::{Subcommand, Args};

    /// Manage saves.
    #[derive(Debug, Clone, Subcommand)]
    pub(crate) enum Command {
        Play(Play),
        New(New),
        Delete(Delete),
        Rename(Rename),
        View(View),
    }

    /// Play a save.
    /// 
    /// Defaults to the most recently played save if none is specified.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Play {
        /// Name of the save.
        pub save: Option<Name>,
    }

    /// Create a new save.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct New {
        /// Name of the save.
        pub name: Name,
    }

    /// Delete one or more saves.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Delete {
        /// Names of the saves.
        #[arg(required = true)]
        pub saves: Vec<Name>,

        /// Skip the confirmation prompt.
        #[arg(short, long)]
        pub yes: bool,
    }

    /// Rename a save.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Rename {
        /// Current name of the save.
        pub old: Name,

        /// New name for the save.
        pub new: Name,
    }

    /// View saves.
    ///
    /// Views all saves if none are specified.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct View {
        /// Name of the saves.
        pub saves: Vec<Name>,
    }
}

pub(crate) mod bundle {
    use crate::game::id::Namespace;
    use clap::{Subcommand, Args};

    /// Manage bundles.
    #[derive(Debug, Clone, Subcommand)]
    pub(crate) enum Command {
        View(View),
    }

    /// View bundles.
    ///
    /// Views all bundles if none are specified.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct View {
        /// Namespaces of the bundles.
        pub bundles: Vec<Namespace>,
    }
}
