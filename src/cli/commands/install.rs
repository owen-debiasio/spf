//! The installation process of an spf package.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use nix::unistd::Uid;
use self_replace::self_replace;
use semver::Version;

use std::{
    env::{consts::ARCH, current_exe, temp_dir},
    fs::{OpenOptions, copy, create_dir_all, read_to_string, remove_dir_all, remove_file},
    io::{
        Error,
        ErrorKind::{InvalidFilename, NotFound, PermissionDenied, Unsupported},
        Write, stdin,
    },
    path::{Path, PathBuf},
};

use crate::{
    cli::{
        args::{Flags, IN_DEBUG_MODE, USING_AUTO_CONFIRM},
        utils::SUPPORTED_ARCHS,
    },
    libs::{
        metadata::{Categories, Meta, PACKAGE_INSTALL_PATH, PackagedPaths, Scripts},
        package::Package,
    },
};

#[derive(Debug)]
struct Installer {
    package: Package,
    extracted_path: PathBuf,
    extracted_meta: PathBuf,
    is_confirmed: bool,
}

impl Installer {
    fn cleanup(&self) -> Result<(), Error> {
        remove_dir_all(&self.extracted_path)?;
        Ok(())
    }

    fn load(mut package: Package) -> Result<Self, Error> {
        let temp_dir = temp_dir();

        let extracted_path = PathBuf::from(&temp_dir).join(
            package
                .package_path
                .file_stem()
                .map(PathBuf::from)
                .unwrap_or_default(),
        );

        if extracted_path.is_empty() {
            println!("Failed to determine path to extract to!");
            return Err(Error::from(InvalidFilename));
        }

        if extracted_path.exists() {
            remove_dir_all(&extracted_path)?
        }

        package.extract(temp_dir)?;

        let extracted_meta = &extracted_path.join("META");
        let metadata = Meta::from(extracted_meta)?;

        package.name = metadata.categories.name.to_owned();
        package.metadata = metadata;

        let make_script_path =
            |script: &str| -> String { format!("{}/{script}", extracted_path.to_string_lossy()) };

        package.metadata.categories.scripts = Scripts {
            pre_install: make_script_path(Scripts::PREINST),
            post_install: make_script_path(Scripts::POSTINST),
            pre_uninstall: make_script_path(Scripts::PREUNINST),
            post_uninstall: make_script_path(Scripts::POSTUNINST),
        };

        for path in Package::from_path(&extracted_path)
            .get_packaged_fs()
            .unwrap_or_default()
        {
            if path.file_name().unwrap_or_default() == "META" {
                continue;
            }

            package.paths.push(path);
        }

        Ok(Self {
            package,
            extracted_path,
            extracted_meta: extracted_meta.to_owned(),
            is_confirmed: false,
        })
    }

    fn initialize(&mut self) -> Result<(), Error> {
        if *USING_AUTO_CONFIRM {
            self.is_confirmed = true;

            return Ok(());
        }

        let install_type = self.package.check_version()?;
        let message = install_type.as_message();

        if *IN_DEBUG_MODE {
            println!("DEBUG: Install Type: {install_type:?}, using message '{message}'")
        }

        let metadata = &self.package.metadata.categories;

        println!(
            "Do you want to proceed to {message} {}-{}?\n\n\
        Description: {}\n\
        Repository: {}\n\
        License(s): {}\n\
        Author(s): {}\n\
        Arch: {}\n\n\
        (Y/N)",
            metadata.name,
            metadata.version,
            metadata.description,
            metadata.repository,
            metadata.license,
            metadata.authors,
            metadata.arch
        );

        let mut proceed_to_install = String::new();
        stdin().read_line(&mut proceed_to_install)?;

        // Space out output a lil bit
        println!();

        proceed_to_install = proceed_to_install.trim().to_lowercase();

        self.is_confirmed = proceed_to_install == "y" || proceed_to_install.is_empty();

        Ok(())
    }

    fn install(&self) -> Result<(), Error> {
        println!("    Initializing...");

        create_dir_all(PACKAGE_INSTALL_PATH)?;

        let scripts = &self.package.metadata.categories.scripts;

        if *IN_DEBUG_MODE {
            println!("DEBUG: Scripts: {scripts:#?}");
        }
        if Path::new(&scripts.pre_install).exists() {
            println!("    Running pre-install script(s)...");

            match Scripts::run(&scripts.pre_install) {
                Ok(()) => (),
                Err(err) => {
                    println!("Failed to run pre-install script(s): {err}");
                    return Err(err);
                }
            }
        }

        println!("        Copying package metadata...");
        let installed_package_meta = Path::new(PACKAGE_INSTALL_PATH).join(&self.package.name);

        copy(&self.extracted_meta, &installed_package_meta)?;
        remove_file(&self.extracted_meta)?;

        let mut project_meta_file = OpenOptions::new()
            .append(true)
            .open(installed_package_meta)?;

        for script in [&scripts.pre_uninstall, &scripts.post_uninstall] {
            if !Path::new(&script).exists() {
                continue;
            }

            let contents = &read_to_string(script)?.replace("\n", "\\n");

            project_meta_file.write_all(
                format!(
                    "\n{}\n",
                    Meta::get_setting_from_key_and_value(
                        &Scripts::from_file(script), // Key
                        contents.trim()              // Value
                    )
                )
                .as_bytes(),
            )?
        }

        project_meta_file.write_all(format!("\n{}\n", PackagedPaths::START_HEADER).as_bytes())?;

        println!("    Copying Files...");

        for source in &self.package.paths {
            let mut dest: PathBuf = source.components().skip(3).collect();
            dest = PathBuf::from("/").join(dest);

            if Scripts::file_is_script(&dest) {
                continue;
            } else if Path::new(&source).is_dir() {
                create_dir_all(dest)?
            } else {
                if *IN_DEBUG_MODE {
                    println!(
                        "        Copying \"{}\" -> \"{}\"",
                        source.display(),
                        dest.display()
                    );
                }

                // Replace the spf binary to prevent crashes. For some shitty reason
                // it will crash otherwise. Don't ask me.
                let spf_binary_path = current_exe()?;
                if *dest == spf_binary_path && spf_binary_path.exists() {
                    self_replace(&dest)?;
                }

                copy(source, &dest)?;

                project_meta_file.write_all(format!("{}\n", dest.to_string_lossy()).as_bytes())?;
            }
        }

        if Path::new(&scripts.post_install).exists() {
            println!("    Running post-install script(s)...");

            match Scripts::run(&scripts.post_install) {
                Ok(()) => (),
                Err(err) => {
                    println!("Failed to run post-install script(s): {err}");
                    return Err(err);
                }
            }
        }

        Ok(())
    }
}

pub fn spf_install(package_path: String) -> Result<(), Error> {
    if !Uid::effective().is_root() {
        println!("Root permissions are required to install packages.");
        return Err(Error::from(PermissionDenied));
    } else if package_path.is_empty() {
        println!("Please provide an .spf package file.");

        return Err(Error::from(NotFound));
    }

    println!("Loading package '{package_path}'...\n");

    let package = Package::from_path(&package_path);

    let mut installer_information = match Installer::load(package) {
        Ok(info) => info,
        Err(err) => {
            println!(
                "Failed to load package '{package_path}': {err}\n\
                \nTip: Are you trying to install a package built using spf version v0.8.0 or earlier?\n\
                You will need to rebuild it in order to install it."
            );
            return Err(err);
        }
    };

    if *IN_DEBUG_MODE {
        println!("DEBUG: Installer information:\n{installer_information:#?}")
    }

    let categories = installer_information.package.metadata.categories.to_owned();

    if !Flags::IgnoreArch.is_passed() && !categories.arch_is_compat() {
        println!(
            "Package architecture: {} doesn't match current system architecture ({ARCH}).\n\
            NOTE: Bypass by passing: `--ignore-arch`",
            categories.arch
        );

        installer_information.cleanup()?;

        return Err(Error::from(Unsupported));
    } else {
        match installer_information.initialize() {
            Ok(()) => (),
            Err(err) => {
                println!(
                    "Failed to initialize installation for '{}': {err}",
                    installer_information.package.package_path.display()
                );
                return Err(err);
            }
        }

        if installer_information.is_confirmed {
            println!("Installing...");

            let name = &installer_information.package.name;

            match installer_information.install() {
                Ok(()) => {
                    println!("\nDone! Installed '{name}'!");
                }
                Err(err) => {
                    println!("\nFailed to install '{name}': {err}");

                    installer_information.cleanup()?;

                    return Err(err);
                }
            }
        } else {
            println!("\nAborted.");
        }
    }

    installer_information.cleanup()?;

    Ok(())
}

#[derive(Debug)]
enum InstallStatus {
    Install,
    Update,
    Downgrade,
    Reinstall,
}

impl InstallStatus {
    fn as_message(&self) -> &str {
        match self {
            Self::Install => "install",
            Self::Update => "update",
            Self::Downgrade => "downgrade",
            Self::Reinstall => "reinstall",
        }
    }
}

impl Categories {
    fn arch_is_compat(&self) -> bool {
        SUPPORTED_ARCHS.contains(&&*self.arch)
    }
}

impl Package {
    fn check_version(&self) -> Result<InstallStatus, Error> {
        if !self.is_already_installed() {
            return Ok(InstallStatus::Install);
        }

        let installed = Self::from_installed(&self.name)
            .unwrap_or(self.to_owned())
            .metadata
            .categories
            .version;

        let (package_version, installed_version) = (&*self.metadata.categories.version, installed);

        if package_version == installed_version {
            return Ok(InstallStatus::Reinstall);
        }

        fn parse_version(old: &str, new: &str) -> Result<InstallStatus, semver::Error> {
            if Version::parse(old)? <= Version::parse(new)? {
                Ok(InstallStatus::Update)
            } else {
                Ok(InstallStatus::Downgrade)
            }
        }

        let update_status = parse_version(
            installed_version.trim_start_matches("v"),
            package_version.trim_start_matches("v"),
        )
        .unwrap_or(InstallStatus::Update);

        Ok(update_status)
    }
}
