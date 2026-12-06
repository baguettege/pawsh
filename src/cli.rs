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
    /// Show where pawsh stores its files.
    Paths,

    #[command(subcommand)]
    Save(save::Command),

    #[command(subcommand)]
    Mod(mods::Command),
}

pub(crate) mod save {
    use crate::game::text::Name;
    use std::path::PathBuf;
    use clap::{ValueHint, Subcommand, Args};

    /// Manage saves.
    #[derive(Debug, Clone, Subcommand)]
    pub(crate) enum Command {
        Play(Play),
        New(New),
        Delete(Delete),
        Rename(Rename),
        Import(Import),
        Export(Export),
        Info(Info),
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

    /// Import a save.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Import {
        /// Path to the save.
        #[arg(value_hint = ValueHint::FilePath)]
        pub path: PathBuf,
    }

    /// Export a save.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Export {
        /// Name of the save.
        pub save: Name,

        /// Directory to write the save to.
        #[arg(value_hint = ValueHint::DirPath)]
        pub out_dir: PathBuf,
    }

    /// Show information about saves.
    ///
    /// Shows all saves if none are specified.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Info {
        /// Name of the saves.
        pub saves: Vec<Name>,

        /// Show detailed information.
        #[arg(short, long)]
        pub verbose: bool,
    }
}

pub(crate) mod mods {
    use crate::game::text::Name;
    use std::path::PathBuf;
    use clap::{Subcommand, Args};

    /// Manage mods.
    #[derive(Debug, Clone, Subcommand)]
    pub(crate) enum Command {
        Install(Install),
        Uninstall(Uninstall),
        Restore(Restore),
        Info(Info),
    }

    /// Install one or more mods.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Install {
        /// Paths to the mods.
        #[arg(required = true)]
        pub paths: Vec<PathBuf>,

        /// Overwrite mods that are already installed.
        #[arg(short, long)]
        pub force: bool,
    }

    /// Uninstall one or more mods.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Uninstall {
        /// Names of the mods.
        #[arg(required = true)]
        pub mods: Vec<Name>,

        /// Skip the confirmation prompt.
        #[arg(short, long)]
        pub yes: bool,
    }

    /// Restore the built-in pawsh mod.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Restore {
        /// Overwrite the mod if it is already installed.
        #[arg(short, long)]
        pub force: bool,
    }

    /// Show information about mods.
    ///
    /// Shows all mods if none are specified.
    #[derive(Debug, Clone, Args)]
    pub(crate) struct Info {
        /// Names of the mods.
        pub mods: Vec<Name>,

        /// Show detailed information.
        #[arg(short, long)]
        pub verbose: bool,
    }
}
