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

pub fn create<P>(package_config: P, output_location: P) -> Result<(), Error>
where
    P: AsRef<Path>,
{
    let package_config = package_config.as_ref();
    if package_config.is_empty() {
        println!("Package configuration not provided!");

        return Err(Error::from(InvalidInput));
    } else if !package_config.exists() {
        println!(
            "Package configuration '{}' not found!",
            package_config.display()
        );

        return Err(Error::from(NotFound));
    }

    let output_location = output_location.as_ref();
    let output_loc_display = output_location.display();

    println!(
        "Building package '{output_loc_display}'{}",
        if output_location.is_empty() {
            "...".to_string()
        } else {
            format!(" to '{output_loc_display}'...")
        }
    );

    println!("    Collecting metadata...");

    let package_metadata = Meta::from(package_config)?;

    if *IN_DEBUG_MODE {
        println!(
            "DEBUG: Collected metadata: {:?}",
            package_metadata.categories
        );
    }

    let mut package = Package::new(&package_metadata.categories.name);

    package.set_metadata(&package_metadata);

    if !output_location.is_empty() {
        package.set_output_location(output_location)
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
        Ok(()) => println!("Done! Built to '{}'", output_location.display()),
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
