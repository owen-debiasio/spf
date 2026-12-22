//! Functionality to create an spf package a user desires.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    fs::remove_file,
    io::{
        Error,
        ErrorKind::{InvalidInput, NotFound},
    },
    path::Path,
};

use crate::{
    cli::args::IN_DEBUG_MODE,
    libs::{metadata::Meta, package::Package},
};

pub fn create(package_config: String, mut output_location: String) -> Result<(), Error> {
    if package_config.is_empty() {
        println!("Package configuration not provided!");

        return Err(Error::from(InvalidInput));
    } else if !Path::new(&package_config).exists() {
        println!("Package configuration '{package_config}' not found!");

        return Err(Error::from(NotFound));
    }

    println!(
        "Building package '{package_config}'{}",
        if output_location.is_empty() {
            "...".to_string()
        } else {
            format!(" to '{output_location}'...")
        }
    );

    println!("    Collecting metadata...");

    let package_metadata = Meta::from(&package_config)?;

    if *IN_DEBUG_MODE {
        println!(
            "DEBUG: Collected metadata: {:?}",
            package_metadata.categories
        );
    }

    if output_location.is_empty() {
        output_location = format!("{}.spf", package_metadata.categories.name);
    }

    let mut package = Package::new(&package_metadata.categories.name);

    package.set_metadata(&package_metadata);

    if !output_location.is_empty() {
        package.set_output_location(&output_location)
    }

    println!("    Collecting paths...");

    for path in package_metadata.get_paths() {
        println!(
            "        Adding path: '{}' to '{}'",
            path.source.display(),
            path.dest.display()
        );

        for path in [&path.source, &path.dest] {
            if path.to_string_lossy().contains(':') {
                println!(
                    "Path '{}' must not contain a colon (\":\")!",
                    path.display()
                );
                return Err(Error::from(InvalidInput));
            }
        }

        package.add_path(&path.source, &path.dest)
    }

    if *IN_DEBUG_MODE {
        println!("DEBUG: Final package Information: {package:?}");
    }

    println!("    Building...");

    match package.build() {
        Ok(()) => println!("Done! Built to '{output_location}'"),
        Err(err) => {
            let output_location = Path::new(&output_location);

            if output_location.exists() {
                remove_file(output_location)?;
            }

            let extracted = output_location.file_stem().unwrap_or_default();
            if Path::new(extracted).exists() {
                remove_file(extracted)?;
            }

            println!(
                "Failed to build package '{}': {err}",
                output_location.display()
            );

            return Err(err);
        }
    }

    Ok(())
}
