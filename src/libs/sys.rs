//! Shared functions and variables that assist with returning system properties.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::{env::current_exe, path::PathBuf};

/// Does what you think it does. Retrieves the current path of the running
/// `spf` binary. Returns as [`String`].
///
/// Default is `/usr/bin/spf`
///
/// ```
/// let binary_path = get_binary_path();
///
/// println!("{binary_path}")
///
/// // From a proper installation of spf, the output should be:
/// // `/usr/bin/spf`
/// ```
pub fn get_binary_path() -> String {
    current_exe()
        .unwrap_or(PathBuf::from("/usr/bin/spf"))
        .to_string_lossy()
        .to_string()
}

/// A list of supported architectures.
///
/// Entry `universal` means to work on any system.
///
/// Stored as [[`str`]; 5]
pub static SUPPORTED_ARCHS: [&str; 5] = ["universal", "x86", "x86_64", "arm", "aarch64"];
