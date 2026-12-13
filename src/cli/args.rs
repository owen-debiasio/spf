//! Manager the parsed args for the spf cli.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::{env::args, sync::LazyLock};

/// Defines the collected args passed through the CLI.
///
/// All are stored as [`String`].
///
/// ```
/// let args = vec![String::from("arg1"), String::from("--flag"), String::from("arg1"), String::from("arg1")];
///
/// let collected_args = Args {
///    commands: vec![args.first(), args.get(2), args.get(3)],
///    flags: vec![args.get(1)]
///    root: args.first(),
///    second: args.get(2),
///    third: args.get(3),
/// };
///
/// // Verify groups (commands and flags)
/// assert_eq!(vec![args.first(), args.get(2), args.get(3)], collected_args.commands);
/// assert_eq!(vec![args.get(1)], collected_args.flags);
///
/// // Verify individual commands
/// assert_eq!(args.first(), collected_args.root);
/// assert_eq!(args.get(2), collected_args.second);
/// assert_eq!(args.get(3), collected_args.third);
/// ```
#[derive(Debug, Clone)]
pub struct Args {
    /// Everything passed
    #[allow(unused)]
    pub all: Vec<String>,

    /// Commands, subcommands, etc
    pub commands: Vec<String>,

    /// Flags such as `--version`
    pub flags: Vec<String>,

    /// The root action (Passed arg #1)
    pub root: String,

    /// Passed arg #2
    pub second: String,

    /// Passed arg #3
    pub third: String,
}

impl Args {
    /// Returns collected args that have been supplied.
    ///
    /// Returns the following types of args:
    ///     - "-a"
    ///     - "--arg"
    ///     - "arg"
    ///
    /// Allows you to combine args like this:
    ///     `$ spf -a --ard arg -bcd`
    ///
    /// Returns as this:
    ///     `[spf, -a, -ard, arg, -b, -c, -d]`
    ///
    /// Returns as [`Vec<String>`].
    ///
    /// ```
    /// let collected_args = Args::return_args();
    /// ```
    pub fn return_args() -> Vec<String> {
        let mut collected_args = Vec::new();

        for given_arg in args().skip(1) {
            // If the arg is a normal arg (`--arg`)
            if given_arg.starts_with("--") {
                collected_args.push(given_arg);

            // If the arg is a small arg (`-a`)
            } else if given_arg.starts_with('-') && given_arg != "-" {
                for character in given_arg.chars().skip(1) {
                    collected_args.push(format!("-{character}"));
                }
            // If the arg is a normal arg (`arg`)
            } else {
                collected_args.push(given_arg);
            }
        }

        collected_args
    }

    /// Retrieves all of the passed args and places them into their correct positions in [`Args`].
    ///
    /// ```
    /// // Passed args: `create`, `--debug`, `./test/example_config`, `test.spf`
    ///
    /// let passed_args = Args::from_passed();
    ///
    /// let manual: Args {
    ///     all: Args::return_args(),
    ///     commands: vec![
    ///         "create".to_string(),
    ///         "./test/example_config".to_string(),
    ///         "test.spf".to_string()
    ///     ],
    ///     flags: vec!["--debug".to_string()],
    ///     root: "create".to_string(),
    ///     second: "./test/example_config".to_string(),
    ///     third: "test.spf".to_string(),
    /// };
    ///
    /// assert_eq!(passed_args, manual);
    /// ```
    pub fn from_passed() -> Self {
        fn starts_with_dash(thing: &str) -> bool {
            thing.starts_with("-")
        }

        fn make_string(thing: Option<&String>) -> String {
            thing.unwrap_or(&String::new()).to_string()
        }

        let args = Self::return_args();

        let mut commands = args.clone();
        commands.retain(|arg| !starts_with_dash(arg));

        let mut flags = args.clone();
        flags.retain(|arg| starts_with_dash(arg));

        Self {
            all: args,
            commands: commands.clone(),
            flags,
            root: make_string(commands.first()),
            second: make_string(commands.get(1)),
            third: make_string(commands.get(2)),
        }
    }
}

/// Represents passed flags.
///
/// All of the flags in this enum are flags that you can pass in
/// the spf cli.
///
/// ---
///
/// You can use `Flags::is_passed()`, which checks if a particular flag is passed
/// using the available provided in enum [`Flags`]
///
/// ```
/// // Passed flags: `--yes`, `--debug`
///
/// assert!(Flags::Debug.is_passed());
/// assert!(!Flags::Version.is_passed());
/// assert!(Flags::Yes.is_passed());
/// ```
pub enum Flags {
    /// Used to autoconfirm prompts
    Yes,

    /// Brings up the version menu
    Version,

    /// Displays debug info as a command is ran
    Debug,

    /// Bypasses incompatible architecture warnings
    IgnoreArch,
}

impl Flags {
    /// Checks if a particular flag is passed, using the available provided in
    /// enum [`cli::args::Flags`]
    ///
    /// ```
    /// // Passed flags: `--yes`, `--debug`
    ///
    /// assert!(Flags::Debug.is_passed());
    /// assert!(!Flags::Version.is_passed());
    /// assert!(Flags::Yes.is_passed());
    /// ```
    pub fn is_passed(&self) -> bool {
        let flag = match self {
            Self::Yes => "--yes",
            Self::Version => "--version",
            Self::Debug => "--debug",
            Self::IgnoreArch => "--ignore-arch",
        };

        Args::from_passed().flags.contains(&flag.to_string())
    }
}

/// Detects if user is in debug mode.
///
/// User enters debug mode if `--debug` is passed.
///
/// ```bash
/// $ spf remove --debug spf
/// ```
///
/// You use it like this:
///
/// ```
/// // Previous code
///
/// if *IN_DEBUG_MODE {
///     println!("Showing debug info")
/// }
///
/// // Anything else
/// ```
pub static IN_DEBUG_MODE: LazyLock<bool> = LazyLock::new(|| Flags::Debug.is_passed());

/// Detects if user is autoconfirming prompts.
///
/// User enters debug mode if `--yes` is passed.
///
/// ```bash
/// $ spf remove --yes spf
/// ```
///
/// You use it like this:
///
/// ```
/// // Previous code
///
/// if *USING_AUTO_CONFIRM {
///     println!("Showing debug info")
/// }
///
/// // Anything else
/// ```
pub static USING_AUTO_CONFIRM: LazyLock<bool> = LazyLock::new(|| Flags::Yes.is_passed());
