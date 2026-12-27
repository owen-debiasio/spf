//! Functionality to list installed spf packages.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use crate::{cli::args::IN_DEBUG_MODE, libs::package::Package};

use anyhow::{Result, bail};

pub fn list_packages(optional_string: &str) -> Result<()> {
    let packages = match Package::get_installed_names() {
        Ok(packages) => packages,
        Err(err) => bail!("Failed to get installed package names: {err}"),
    };

    if *IN_DEBUG_MODE {
        println!("DEBUG: Retrieved packages: {packages:?}")
    }

    let mut packages_found = 0;

    for installed in packages {
        if !installed.contains(optional_string) {
            continue;
        }

        let metadata = Package::from_installed(&installed)?.metadata;

        if *IN_DEBUG_MODE {
            println!("DEBUG: metadata of '{installed}': {metadata:#?}")
        }

        println!(
            "> {installed} {}\n    > {}\n",
            metadata.categories.version, metadata.categories.description
        );

        packages_found += 1
    }

    if !optional_string.is_empty() && packages_found == 0 {
        println!("No packages found containing '{optional_string}'")
    }

    Ok(())
}
