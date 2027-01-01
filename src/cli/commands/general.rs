//! Basic command line utilities that don't need separate source files.
//!
//! Copyright (C) 2027 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

pub mod extract {
    use std::{env::current_dir, path::Path};

    use crate::libs::package::Package;

    use anyhow::{Result, bail};

    pub fn extractor<P>(package_path: P, output: P) -> Result<()>
    where
        P: AsRef<Path>,
    {
        let package = Package::from_path(package_path);

        if package.package_path.is_empty() {
            bail!("Please provide a package.");
        } else if !package.package_path.exists() {
            bail!("Package '{}' not found!", package.package_path.display());
        } else if !package.is_spf_package() {
            bail!(
                "Package '{}' does not look like a valid package!",
                package.package_path.display()
            );
        }

        let mut output = output.as_ref().to_path_buf();

        output = if output.is_empty() || output == current_dir()? {
            current_dir()?
        } else {
            output
        };

        println!(
            "Extracting '{}' to '{}'...",
            package.package_path.display(),
            output.display()
        );

        match package.extract(&output) {
            Ok(()) => println!("\nDone! Extracted package to: {}", output.display()),
            Err(err) => {
                bail!(
                    "Failed to extract archive {}: {err}",
                    package.package_path.display()
                );
            }
        }

        Ok(())
    }
}

pub mod template {
    use std::{env::current_dir, fs::copy, path::PathBuf};

    use anyhow::Result;

    static TEMPLATE_LOCATION: &str = "/usr/share/spf/template";

    pub fn gen_meta_template(mut output_location: PathBuf) -> Result<()> {
        let default_name = "spf_template";

        if output_location.is_empty() {
            output_location = current_dir()?.join(default_name)
        } else if output_location.is_dir() {
            output_location = output_location.join(default_name)
        }

        copy(TEMPLATE_LOCATION, &output_location)?;

        println!("Generated template at: {}", output_location.display());

        Ok(())
    }
}
