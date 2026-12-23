//! Functionality to list installed spf packages.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::error::Error as stdError;

use crate::{cli::args::IN_DEBUG_MODE, libs::package::Package};

pub fn list_packages(optional_string: &str) -> Result<(), Box<dyn stdError>> {
    let packages = Package::get_installed_names()?;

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
