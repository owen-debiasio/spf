//! The functionality to inspect any form of an spf package. Whether it's a `.spf`
//! package, by the installed package name, or the straight up package metadata
//! file.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    env::temp_dir,
    fs::remove_dir_all,
    io::{Error, ErrorKind::InvalidInput},
};

use crate::{
    cli::args::IN_DEBUG_MODE,
    libs::spf::{
        metadata::{Categories, Meta, Scripts},
        package::Package,
    },
};

#[derive(Debug)]
enum InputType {
    /// A `.spf` file
    Spf,

    /// Identified using the installed package name
    Installed,

    /// Could be /usr/share/spf/package/<package>, a package build
    /// file, or a metadata file. This is the default.
    MetadataConfig,
}

#[derive(Debug)]
struct Inspector {
    type_: InputType,
    input: String,
    metadata: Categories,
}

impl Inspector {
    fn initialize(input: String) -> Self {
        Self {
            // Checks metadata if all else fails
            type_: InputType::MetadataConfig,
            input,
            metadata: Categories::new(),
        }
    }

    fn determine_type(&mut self) -> Result<(), Error> {
        self.type_ = if Package::from(self.input.clone()).is_spf_package() {
            InputType::Spf
        } else if Package::from_installed(self.input.clone())?.is_already_installed() {
            InputType::Installed
        } else {
            InputType::MetadataConfig
        };

        Ok(())
    }

    fn gather_info(&mut self) -> Result<(), Error> {
        // Heads up, code ahead is shit so proceed with caution
        // TODO: Fix shit
        match self.type_ {
            InputType::Spf => {
                let package = Package::from(self.input.clone());

                let extract_path = &format!(
                    "{}/{}",
                    temp_dir().to_string_lossy(),
                    package.as_extracted().package_path
                );

                package.extract(&temp_dir().to_string_lossy())?;

                self.metadata = Categories::from(Meta::from(&format!("{extract_path}/META"))?);

                remove_dir_all(extract_path)?;

                let scripts = Scripts::from_package(package.clone())?;

                self.metadata.scripts = scripts;
            }
            InputType::Installed => {
                let package = Package::from_installed(self.input.clone())?;
                self.metadata = package.metadata;

                self.metadata.scripts = Scripts::from_meta(Meta::from(&package.package_path)?)
            }
            InputType::MetadataConfig => {
                let meta = Meta::from(&self.input)?;

                self.metadata = Categories::from(meta.clone());

                self.metadata.scripts = Scripts::from_meta(meta)
            }
        }

        // If nothing was assigned at all, it's a near-guarenteed chance it's
        // an invalid input
        if self.metadata == Categories::new() {
            return Err(Error::new(
                InvalidInput,
                "This doesn't look like a metadata/package config file, spf package, or installed package.",
            ));
        }

        Ok(())
    }

    // TODO: Make more efficient
    fn display_info(self) {
        fn make_unknown_if_empty(thing: String) -> String {
            if thing.is_empty() {
                "N/A".to_string()
            } else {
                thing
            }
        }

        let package = self.metadata;

        println!("\nName: {}", make_unknown_if_empty(package.name));
        println!("Version: {}", make_unknown_if_empty(package.version));
        println!(
            "Description: {}",
            make_unknown_if_empty(package.description)
        );
        println!("Repository: {}", make_unknown_if_empty(package.repository));
        println!("License: {}", make_unknown_if_empty(package.license));
        println!("Author(s): {}", make_unknown_if_empty(package.authors));
        println!("Architecture: {}", make_unknown_if_empty(package.arch));
        println!("Scripts:");

        println!(
            "    Pre-Install: {}",
            make_unknown_if_empty(package.scripts.pre_install)
        );
        println!(
            "    Post-Install: {}",
            make_unknown_if_empty(package.scripts.post_install)
        );

        println!(
            "    Pre-Uninstall: {}",
            make_unknown_if_empty(package.scripts.pre_uninstall)
        );
        println!(
            "    Post-Uninstall: {}",
            make_unknown_if_empty(package.scripts.post_uninstall)
        );
    }
}

pub fn inspect(input: String) -> Result<(), Error> {
    if input.is_empty() {
        eprintln!("Please provide something to inspect!");
        return Err(Error::from(InvalidInput));
    }

    println!("Loading '{input}'...");

    let mut inspector = Inspector::initialize(input.clone());

    if inspector.determine_type().is_err() {
        inspector.type_ = InputType::MetadataConfig
    }

    if *IN_DEBUG_MODE {
        println!("DEBUG: Type of {input}: {:#?}", inspector.type_)
    }

    match inspector.gather_info() {
        Ok(info) => info,
        Err(err) => {
            eprintln!("\nFailed to inspect '{input}': {err}");
            return Err(err);
        }
    }

    if *IN_DEBUG_MODE {
        println!("{inspector:#?}");
    } else {
        inspector.display_info();
    }

    Ok(())
}
