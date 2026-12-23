use std::path::PathBuf;
use clap::{ValueHint, Parser, Subcommand};

/// A cat-themed incremental game for your terminal.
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

    /// Override where saves and mods are stored.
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
    /// View where pawsh stores its files.
    Paths,

    #[command(subcommand)]
    Save(save::Command),

    #[command(subcommand)]
    Mod(mods::Command),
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
        pub names: Vec<Name>,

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
        /// Names of the saves.
        pub name: Vec<Name>,
    }
}

pub(crate) mod mods {
    use crate::game::id::Namespace;
    use clap::{Subcommand, Args};

    /// Manage mods
    #[derive(Debug, Clone, Subcommand)]
    pub(crate) enum Command {
        View(View),
    }

    /// View mods.
    ///
    /// Views all mods if none are specified.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct View {
        /// Namespaces of the mods.
        pub namespaces: Vec<Namespace>,
    }
}
