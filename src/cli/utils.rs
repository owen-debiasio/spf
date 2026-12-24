//! Extended spf library. This contains things that shouldn't be in the
//! standard one. This includes things specific to the spf cli or things
//! that involve
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    error::Error as stdError,
    io::Error,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use glob::glob;

use crate::{
    cli::{args::IN_DEBUG_MODE, config::CONFIG},
    libs::{
        metadata::{Meta, PACKAGE_INSTALL_PATH, Scripts},
        package::Package,
    },
};

/// Retrieve spf version as a minimal string
///
/// Example: `v0.1.0`, `v1.0.0`, etc.
///
/// ```
/// let spf_version = VERSION;
/// println!("{spf_version}")
/// ```
pub static VERSION: &str = env!("CARGO_PKG_VERSION");

/// A list of supported architectures.
///
/// Entry `universal` means to work on any system.
///
/// Stored as [[`str`]; 5]
pub static SUPPORTED_ARCHS: [&str; 5] = ["universal", "x86", "x86_64", "arm", "aarch64"];

impl Package {
    /// Determines the install location of a package using the package name.
    ///
    /// ```
    /// let package_name = String::from("test");
    /// let package = Package::new(package_name);
    ///
    /// let install_location = package.get_install_location();
    ///
    /// assert_eq!(
    ///     format!("{PACKAGE_INSTALL_PATH}/{package_name}"),
    ///     String::from(install_location.to_string_lossy())
    /// );
    /// ```
    pub fn get_install_location(&self) -> PathBuf {
        PathBuf::from(PACKAGE_INSTALL_PATH).join(&self.name)
    }

    /// Takes an installed package and returns the determined installed paths.
    ///
    /// ```
    /// let package_name = String::from("test");
    /// let package = Package::new(package_name);
    ///
    /// let installed_paths = package.get_installed_paths()?;
    /// ```
    pub fn get_installed_paths(&self) -> Result<Vec<PathBuf>, Error> {
        let mut installed_paths = Vec::new();

        let found_paths = Meta::from(&self.package_path)?.get_paths();

        for path in found_paths {
            installed_paths.push(PathBuf::from(path.packaged_paths));
        }

        Ok(installed_paths)
    }

    /// Loads an installed package.
    ///
    /// This loads the name, metadata, installed paths, and the metadata path itself.
    ///
    /// ```
    /// let package_name = String::from("test");
    /// let installed_package = Package::from_installed(package_name)?;
    ///
    /// assert_eq!(package_name, installed_package.metadata.name)
    /// ```
    pub fn from_installed(name: &str) -> Result<Self, Error> {
        let mut package = Self::new(name);

        package.package_path = package.get_install_location();
        package.metadata = Meta::from(&package.package_path)?;

        package.paths.extend(package.get_installed_paths()?);

        Ok(package)
    }

    /// Determines if an spf package is already installed.
    ///
    /// ```
    /// let package_name = String::from("test");
    /// let package = Package::from_installed(package_name)?;
    ///
    /// assert!(package.is_already_installed())
    /// ```
    pub fn is_already_installed(&self) -> bool {
        self.get_install_location().exists()
    }

    /// Get a list of the names of installed packages.
    ///
    /// ```
    /// // Installed packages: spf, package1, thing
    ///
    /// let installed_packages = Package::get_installed_names()?;
    ///
    /// println!("installed_packages:?");
    ///
    /// // Output: ["spf", "package1", "thing"]
    /// ```
    pub fn get_installed_names() -> Result<Vec<String>, Box<dyn stdError>> {
        let mut names = Vec::new();

        for meta_path in glob(&format!("{PACKAGE_INSTALL_PATH}/*"))? {
            let package_name = Meta::from(meta_path?)?.categories.name;
            names.push(package_name);
        }

        Ok(names)
    }
}

impl Scripts {
    /// Runs a script. Could be either a file or raw script contents.
    ///
    /// `bash` is used as a fallback if no shell is provided otherwise
    /// in the config path.
    ///
    /// Using a script file
    /// ```
    /// let script_file = "./script.bash".to_string();
    ///
    /// Script::run(script_file)?;
    /// ```
    ///
    /// Using raw script code
    /// ```
    /// let code = "echo hi";
    ///
    /// Script::run(code)?;
    /// ```
    pub fn run(script: &str) -> Result<(), Error> {
        let std = if *IN_DEBUG_MODE {
            Stdio::inherit()
        } else {
            Stdio::null()
        };

        let shell = CONFIG.shell.as_deref().unwrap_or("bash");

        if *IN_DEBUG_MODE {
            println!("DEBUG: Script runner is using shell: {shell}")
        }

        let mut command = Command::new(shell);

        let runner = if Path::new(script).exists() {
            command.arg(script)
        } else {
            command.args(["-c", script])
        };

        runner.stdout(std).status()?;

        Ok(())
    }
}
