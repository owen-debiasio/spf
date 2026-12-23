//! Utilities with managing configurations for the toml based spf
//! configuration
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;
use std::{fs::read_to_string, sync::LazyLock};
use toml::from_str;

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    pub shell: Option<String>,
}

impl Config {
    const CONFIG_PATH: &str = "/etc/spf.toml";

    fn load() -> Self {
        read_to_string(Self::CONFIG_PATH)
            .ok()
            .and_then(|contents| from_str(&contents).ok())
            .unwrap_or_default()
    }
}

pub static CONFIG: LazyLock<Config> = LazyLock::new(Config::load);
