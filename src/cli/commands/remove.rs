//! Shared functions and variables that assist with returning system properties.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::{
    collections::HashSet,
    env::current_exe,
    fs::{remove_dir_all, remove_file},
    io::{
        Error,
        ErrorKind::{InvalidInput, NotFound, PermissionDenied},
        stdin,
    },
    path::Path,
};

use crate::{
    cli::args::{IN_DEBUG_MODE, USING_AUTO_CONFIRM},
    libs::{metadata::Scripts, package::Package},
};

use nix::unistd::Uid;
use self_replace::self_replace;

#[derive(Debug)]
struct Remover {
    provided_packages: Vec<String>,
    installed: Vec<String>,
    not_installed: Vec<String>,
}

impl Remover {
    fn gather_packages(provided_packages: Vec<String>) -> Self {
        let mut remover = Self {
            provided_packages,
            installed: Vec::new(),
            not_installed: Vec::new(),
        };

        remover.sanitize();

        remover
    }

    fn sanitize(&mut self) {
        let package_set: HashSet<_> = self.provided_packages.drain(..).collect();

        self.provided_packages.clear();

        self.provided_packages.extend(package_set);
    }

    fn determine_installed(&mut self) {
        let (mut not_installed_packages, mut installed_packages) = (Vec::new(), Vec::new());

        for package in self.provided_packages.clone() {
            if !Package::new(&package).is_already_installed() {
                not_installed_packages.push(package);
            } else {
                installed_packages.push(package);
            }
        }

        self.not_installed = not_installed_packages;
        self.installed = installed_packages;
    }

    fn verify(&self) -> Result<(), Error> {
        if !self.not_installed.is_empty() {
            eprintln!(
                "\nError: The following packages are not installed:\n\n{}\n",
                self.not_installed.join("\n")
            );

            Err(Error::from(NotFound))
        } else {
            Ok(())
        }
    }

    fn initialize_removal(&self) -> Result<(), Error> {
        println!(
            "\nAre you sure that you want to remove the following:\n\n{}\n\n(Y/N)",
            self.installed.join("\n")
        );

        let mut proceed_to_remove = String::new();
        stdin().read_line(&mut proceed_to_remove)?;

        if proceed_to_remove.trim().to_lowercase() != "y" {
            println!("\nAborted.");

            Err(Error::from(InvalidInput))
        } else {
            Ok(())
        }
    }

    fn remove_installed(&self) -> Result<(), Error> {
        fn restore_newlines(string: &str) -> String {
            string.replace("\\n", "\n")
        }

        for package in &self.installed {
            println!("Removing {package}...");

            let package_as_package = Package::from_installed(package)?;

            let scripts = &package_as_package.metadata.categories.scripts;

            if *IN_DEBUG_MODE {
                println!("DEBUG: Scripts: {scripts:#?}");
            }

            if !scripts.pre_uninstall.is_empty() {
                println!("    Running pre-removal script(s)...");

                match Scripts::run(&restore_newlines(&scripts.post_uninstall)) {
                    Ok(()) => (),
                    Err(err) => {
                        eprintln!(
                            "Failed to run pre-removal script(s) for package '{}': {err}",
                            package_as_package.name
                        );
                        return Err(err);
                    }
                }
            }

            println!("    Removing installed files...");

            for path in &package_as_package.paths {
                let path_as_path = Path::new(&path);

                if !path_as_path.exists() {
                    println!("        Path '{path}' not found... Skipping...");
                    continue;
                } else {
                    if *IN_DEBUG_MODE {
                        println!("        Removing '{path}'...");
                    }
                }

                if path_as_path.is_dir() {
                    remove_dir_all(path)?;
                } else {
                    if path == &current_exe()?.to_string_lossy() {
                        self_replace(path)?;
                    }

                    remove_file(path)?;
                }
            }

            if !scripts.post_uninstall.is_empty() {
                println!("    Running post-removal script(s)...");

                match Scripts::run(&restore_newlines(&scripts.post_uninstall)) {
                    Ok(()) => (),
                    Err(err) => {
                        eprintln!(
                            "Failed to run post-removal script(s) for package '{}': {err}",
                            package_as_package.name
                        );
                        return Err(err);
                    }
                }
            }

            println!("    Removing package entry...");
            let package_entry = package_as_package.get_install_location();
            remove_file(package_entry)?;
        }

        Ok(())
    }
}

pub fn remove_packages(packages: Vec<String>) -> Result<(), Error> {
    if !Uid::effective().is_root() {
        eprintln!("Root permissions are required to remove packages.");
        return Err(Error::from(PermissionDenied));
    }

    if packages.is_empty() {
        eprintln!("Please provide package(s) to remove!");
        return Err(Error::from(InvalidInput));
    }

    println!("Initializing...");
    let mut remover = Remover::gather_packages(packages);

    println!("Evaluating installed...");
    remover.determine_installed();
    remover.verify()?;

    if !*USING_AUTO_CONFIRM {
        match remover.initialize_removal() {
            Ok(()) => (),
            Err(err) => return Err(err),
        }
    }

    println!("\nRemoving Packages...\n");
    match remover.remove_installed() {
        Ok(()) => println!("Done!"),
        Err(err) => {
            eprintln!("Failed to remove package(s): {err}");
            return Err(err);
        }
    };

    Ok(())
}
