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
    libs::{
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
        self.type_ = if Package::from_path(self.input.clone()).is_spf_package() {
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
                let package = Package::from_path(self.input.clone());

                let extract_path = &format!(
                    "{}/{}",
                    temp_dir().to_string_lossy(),
                    package.as_extracted().package_path
                );

                package.extract(&temp_dir().to_string_lossy())?;

                let meta_res = Meta::from(&format!("{extract_path}/META"));

                remove_dir_all(extract_path)?;

                let meta = meta_res?;

                self.metadata = Categories::from(meta);
                self.metadata.scripts = Scripts::from_package(package)?;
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

    fn display_info(self) {
        fn make_unknown_if_empty(thing: &str) -> &str {
            if thing.is_empty() { "N/A" } else { thing }
        }

        let package = self.metadata;

        let fields = [
            ("Name", package.name),
            ("Version", package.version),
            ("Description", package.description),
            ("Repository", package.repository),
            ("License", package.license),
            ("Author(s)", package.authors),
            ("Architecture", package.arch),
        ];

        for (cat, data) in fields {
            println!("{cat}: {}", make_unknown_if_empty(&data))
        }

        println!("Scripts:");

        let scripts = package.scripts;

        let script_fields = [
            ("Pre-Install", scripts.pre_install),
            ("Post-Install", scripts.post_install),
            ("Pre-Uninstall", scripts.pre_uninstall),
            ("Post-Uninstall", scripts.post_uninstall),
        ];

        for (type_, data) in script_fields {
            println!("    {type_}: {}", make_unknown_if_empty(&data))
        }
    }
}

pub fn inspect(input: String) -> Result<(), Error> {
    if input.is_empty() {
        eprintln!("Please provide something to inspect!");
        return Err(Error::from(InvalidInput));
    }

    println!("Loading '{input}'...\n");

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
            eprintln!("Failed to inspect '{input}': {err}");
            return Err(err);
        }
    }

    if *IN_DEBUG_MODE {
        println!("\n{inspector:#?}");
    } else {
        inspector.display_info();
    }

    Ok(())
}
