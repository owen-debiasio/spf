//! Utilities with managing configurations for the toml based spf
//! configuration
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;
use std::{fs::read_to_string, sync::LazyLock};
use toml::from_str;

/// This contains all of the configuations and settings used
/// within the spf cli.
///
/// For example, when configs are loaded, they are storeed in
/// this struct.
///
/// The configs are saved in `/etc/spf.toml`, but can obviously
/// be changed when modifying the path in [`Config::CONFIG_PATH`].
///
/// When a config hasn't been defined, you have the option to either
/// fail or use a fallback when using [`Config::load`].
///
/// Let's say the shell is `zsh`:
///
/// ```toml
/// shell = "zsh"
/// ```
///
/// This is what loading it will look like:
///
/// ```
/// // You can load the config here
/// let shell = &CONFIG.shell.as_deref();
///
/// // They should match...
/// assert_eq!(shell, "zsh".to_string());
/// ```
///
/// If you want a fallback, you can do so.
///
/// Let's say that the configuration file doesn't have the key `shell`:
///
/// ```toml
/// some_other_key = "value"
/// ```
///
/// Here is a fallback example:
///
/// ```
/// // Loading it will obviously fail. To use a fallback, you can call
/// // `unwrap_or()` on it like so:
/// let shell = CONFIG.shell.as_deref().unwrap_or("bash");
///
/// assert_eq!("bash", shell)
/// ```
#[derive(Debug, Deserialize, Default)]
pub struct Config {
    /// The shell to be used when running package pre/post install/uninstall
    /// scripts.
    pub shell: Option<String>,
}

impl Config {
    /// Where the configurations are stored
    const CONFIG_PATH: &str = "/etc/spf.toml";

    /// Loads the contents of [`Config::CONFIG_PATH`] into struct [`Config`].
    ///
    /// Let's say the configuration file looks like this:
    ///
    /// ```toml
    /// shell = "zsh"
    /// ```
    ///
    /// Loading it would look like this:
    ///
    /// ```
    /// let config = Config {
    ///     shell: Some("zsh".to_string())
    /// }
    ///
    /// assert_eq!(config, Config::load());
    ///
    /// // You can obviously load individual configs as well.
    /// let loaded_shell = Config::load().shell.as_deref().unwrap().to_string();
    /// assert_eq!(config.shell.unwrap(), loaded_shell);
    /// ```
    ///
    /// NOTE: See [`CONFIG`] as my reccomended way to get configs.
    fn load() -> Self {
        read_to_string(Self::CONFIG_PATH)
            .ok()
            .and_then(|contents| from_str(&contents).ok())
            .unwrap_or_default()
    }
}

/// Loads the contents of [`Config::CONFIG_PATH`] ONCE into struct
/// [`Config`].
///
/// Let's say the configuration file looks like this:
///
/// ```toml
/// shell = "zsh"
/// ```
///
/// Loading it would look like this:
///
/// ```
/// let config = Config {
///     shell: Some("zsh".to_string())
/// }
///
/// assert_eq!(config, CONFIG);
///
/// // You can obviously load individual configs as well.
/// let loaded_shell = CONFIG.shell.as_deref().unwrap().to_string();
/// assert_eq!(config.shell.unwrap(), loaded_shell);
/// ```
///
/// You can't change the configurations stored inside here, so spf
/// would need to be ran again to reload configs.
pub static CONFIG: LazyLock<Config> = LazyLock::new(Config::load);
