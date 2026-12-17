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
    input_type: InputType,
    input: String,
    metadata: Categories,
}

impl Inspector {
    fn initialize(input: &str) -> Self {
        Self {
            // Checks metadata if all else fails
            input_type: InputType::MetadataConfig,
            input: input.to_string(),
            metadata: Categories::new(),
        }
    }

    fn determine_type(&mut self) -> Result<(), Error> {
        self.input_type = if Package::from_path(&self.input).is_spf_package() {
            InputType::Spf
        } else if Package::from_installed(&self.input)?.is_already_installed() {
            InputType::Installed
        } else {
            InputType::MetadataConfig
        };

        Ok(())
    }

    fn gather_info(&mut self) -> Result<(), Error> {
        let (metadata, scripts) = match self.input_type {
            InputType::Spf => {
                let package = Package::from_path(&self.input);

                let tmp = temp_dir().to_string_lossy().into_owned();
                let extract_path = format!("{tmp}/{}", package.as_extracted().package_path);

                package.extract(&tmp)?;

                // Get metadata before removing the temp directory so it makes sure cleanup
                // runs
                let meta_result = Meta::from(&format!("{extract_path}/META"));
                let _ = remove_dir_all(&extract_path);
                let meta = meta_result?;

                (Categories::from(&meta), Scripts::from_package(&package)?)
            }
            InputType::Installed => {
                let package = Package::from_installed(&self.input)?;
                let meta = Meta::from(&package.package_path)?;

                (package.metadata, Scripts::from_meta(&meta))
            }
            InputType::MetadataConfig => {
                let meta = Meta::from(&self.input)?;

                (Categories::from(&meta), Scripts::from_meta(&meta))
            }
        };

        self.metadata = metadata;
        self.metadata.scripts = scripts;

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

        let tmp = temp_dir().to_string_lossy().to_string();

        for (type_, data) in script_fields {
            println!(
                "    {type_}: {}",
                make_unknown_if_empty(&data).trim_start_matches(&tmp)
            )
        }
    }
}

pub fn inspect(input: String) -> Result<(), Error> {
    if input.is_empty() {
        eprintln!("Please provide something to inspect!");
        return Err(Error::from(InvalidInput));
    }

    println!("Loading '{input}'...\n");

    let mut inspector = Inspector::initialize(&input);

    if inspector.determine_type().is_err() {
        inspector.input_type = InputType::MetadataConfig
    }

    if *IN_DEBUG_MODE {
        println!("DEBUG: Type of {input}: {:#?}", inspector.input_type)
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
