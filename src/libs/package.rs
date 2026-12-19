//! Library for managing spf files
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use glob::glob;
use xz2::{read::XzDecoder, write::XzEncoder};

use std::{
    env::temp_dir,
    fs::{File, copy, create_dir, create_dir_all, remove_dir_all, write},
    io::{Error, ErrorKind},
    path::Path,
};

use tar::{Archive, Builder};

use crate::libs::metadata::{Meta, PackagedPaths, Scripts};

/// Implementation of an spf package
#[derive(Clone, Debug)]
pub struct Package {
    /// Name of the package
    pub name: String,

    /// Path of the package (extracted or .spf file)
    pub package_path: String,

    /// The package metadata
    pub metadata: Meta,

    /// Paths inside the file. Could be be packaged paths or the
    /// installed paths,
    pub paths: Vec<String>,
}

// This implementation is for intializing, loading, and other utilities
impl Package {
    /// Initializes an spf package.
    ///
    /// Only the name of the package must be provided here.
    ///
    /// **NOTE**:
    /// The name is NOT the name of the package FILE, it serves as the name
    /// of the package in the metadata.
    ///
    /// By default, the output path will be `<name>.spf`
    ///
    /// ```
    /// let name_of_package = String::from("test");
    ///
    /// let package = Package::new(name_of_package);
    /// ```
    pub fn new(name: &str) -> Self {
        let default_output = format!("{name}.spf");

        Self {
            name: name.to_string(),
            package_path: default_output,
            metadata: Meta::new(),
            paths: Vec::new(),
        }
    }

    /// Retrieve all information from a package
    ///
    /// This includes:
    ///
    /// - Name
    /// - Metadata
    /// - Path of package
    /// - Packaged paths
    ///
    /// ```
    /// let package = Package::from("./path/to/package.spf")?;
    ///
    /// ```
    #[allow(unused)]
    pub fn from(package_path: &str) -> Result<Self, Error> {
        let metadata = Meta::from_package(package_path)?;
        let categories = metadata.clone().categories;

        let mut package = Self {
            name: categories.name,
            package_path: package_path.to_string(),
            metadata,
            paths: Vec::new(),
        };

        package.paths = package.get_packaged_fs()?;

        Ok(package)
    }

    /// Loads an spf package and stores the path only.
    ///
    /// ```
    /// let package_path = String::from("test/spf.spf");
    /// let package = Package::from_path(package_path)?;
    ///
    /// assert_eq!(package_path, package.package_path)
    /// ```
    pub fn from_path(package_path: &str) -> Self {
        Self {
            name: String::new(),
            package_path: package_path.to_string(),
            metadata: Meta::new(),
            paths: Vec::new(),
        }
    }

    /// Treats the package path as it would be if the package
    /// would be extracted.
    ///
    /// Everything else (metadata, name, etc) remains the same.
    ///
    /// ```
    /// let package_path = String::from("test/spf.spf");
    /// let package = Package::from(package_path)?;
    ///
    /// assert_eq!("test/spf", package.as_extracted().package_path)
    /// ```
    pub fn as_extracted(&self) -> Self {
        let package_path = Path::new(&self.package_path.trim_end_matches("spf"))
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        Self {
            name: self.name.clone(),
            package_path,
            metadata: self.metadata.clone(),
            paths: self.paths.clone(),
        }
    }

    /// Extracts an spf package to a location.
    ///
    /// Since the package is a `tar` file, use [`extract_archive`] with
    /// [`ArchiveType::Tar`].
    ///
    /// ```
    /// let package_path = String::from("test/spf.spf");
    /// let package = Package::from(package_path)?;
    ///
    /// let destination = "./output";
    /// package.extract(destination)?;
    /// ```
    pub fn extract(&self, destination: &str) -> Result<(), Error> {
        let archive = File::open(&self.package_path)?;

        Archive::new(XzDecoder::new(archive)).unpack(destination)?;

        Ok(())
    }

    /// Retrieves the installed filesystem inside an extracted package.
    ///
    /// If the package path isn't one that's extracted, **it will fail**.
    ///
    /// ```
    /// let package_path = String::from("test/spf.spf");
    /// let package = Package::from(package_path)?;
    ///
    /// package.extract(".")?;
    ///
    /// package.as_extracted().get_packaged_fs()?;
    /// ```
    pub fn get_packaged_fs(&self) -> Result<Vec<String>, Error> {
        let package_extracted = &self.package_path;

        let collected_paths = match glob(&format!("{package_extracted}/**/*")) {
            Ok(paths) => paths,
            Err(err) => {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    format!("Failed to read path `{package_extracted}`: {err}"),
                ));
            }
        };

        let paths_clean: Vec<String> = collected_paths
            .map(|path| path.unwrap_or_default().to_string_lossy().to_string())
            .collect();

        Ok(paths_clean)
    }

    /// Verifies if the package loaded is an spf package.
    ///
    /// It checks if the file extension is `spf`. Returns true if it is,
    /// otherwise it returns false.
    ///
    /// ```
    /// let package_path = String::from("test.spf");
    ///
    /// let package = Package::from(package_path);
    ///
    /// assert_eq!(package.is_spf_package(), true)
    /// ```
    pub fn is_spf_package(&self) -> bool {
        let path = Path::new(&self.package_path);
        path.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("spf"))
            && path.is_file()
            && path.exists()
    }
}

// This implementation is for building a package.
impl Package {
    /// Sets the package metadata.
    ///
    /// Using the [`Categories`] struct, this defines what metadata the
    /// package will contain.
    ///
    /// ```
    /// let name_of_package = "test";
    /// let package = Package::new(name_of_package);
    ///
    /// package.set_metadata(Meta::new());
    /// ```
    pub fn set_metadata(&mut self, metadata: &Meta) {
        self.metadata = metadata.to_owned();
    }

    /// Defines the output location of the package.
    ///
    /// ```
    /// let name_of_package = "test";
    /// let package = Package::new(name_of_package);
    ///
    /// let output = String::from("./test_output.spf");
    /// package.set_output_location(output);
    /// ```
    pub fn set_output_location(&mut self, package_path: &str) {
        self.package_path = package_path.to_string();
    }

    /// Adds the definition of source and destination paths.
    ///
    /// Directories and files are both supported.
    ///
    /// ```
    /// let name_of_package = "test";
    ///
    /// let package = Package::new(name_of_package);
    ///
    /// let dest = "/dest/file/location";
    /// let source = "./source/file";
    ///
    /// package.add_path(source, dest);
    /// ```
    pub fn add_path(&mut self, source: &str, dest: &str) {
        self.paths
            .push(PackagedPaths::from_source_dest(source, dest).packaged_paths);
    }

    /// Builds and assembles the package.
    ///
    /// ```
    /// let name_of_package = "test";
    /// let package = Package::new(name_of_package);
    ///
    /// package.add_metadata(Categories::new());
    /// package.set_output_location("./test_output.spf");
    /// package.add_path("./target/debug/spf");
    ///
    /// package.build()?
    /// ```
    pub fn build(self) -> Result<(), Error> {
        let raw_folder_name = Path::new(&self.package_path)
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();

        let raw_folder_path = raw_folder_name.trim_end_matches(".spf");
        let raw_folder = Path::new(raw_folder_path);

        if raw_folder.exists() {
            remove_dir_all(raw_folder_path)?;
        }

        create_dir(raw_folder_path)?;

        write(
            format!("{raw_folder_path}/META"),
            Meta::construct_contents(&self.metadata.categories).join("\n"),
        )?;

        let scripts = self.metadata.categories.scripts;

        let script_mappings = [
            (&scripts.pre_install, Scripts::PREINST),
            (&scripts.post_install, Scripts::POSTINST),
            (&scripts.pre_uninstall, Scripts::PREUNINST),
            (&scripts.post_uninstall, Scripts::POSTUNINST),
        ];

        for (src, dest_name) in script_mappings {
            let src_path = Path::new(src);
            if src_path.exists() {
                copy(src_path, Path::new(raw_folder_path).join(dest_name))?;
            }
        }

        for path in self.paths {
            let package_path = PackagedPaths::from_formatted(path);

            package_path.verify()?;

            // Fucking bindings man... lmk if there's a better way around this
            let file_dest_str = format!("{raw_folder_path}{}", package_path.dest);
            let file_dest = Path::new(&file_dest_str);

            if let Some(parent_dir) = file_dest.parent() {
                create_dir_all(parent_dir)?;
            }

            copy(package_path.source, file_dest)?;
        }

        let archive_file = File::create(&self.package_path)?;

        let mut archive = Builder::new(XzEncoder::new(&archive_file, 6));

        if let Some(path) = raw_folder.file_name() {
            archive.append_dir_all(path, raw_folder_path)?;
        }

        archive.finish()?;

        remove_dir_all(raw_folder_path)?;

        Ok(())
    }
}

impl Package {
    /// Extracts the package to the temporary directory, then returns the
    /// path it is in.
    ///
    /// ```
    /// let package = Package::from_path("./this/package.spf")?;
    ///
    /// let location = package.extract_to_tmp_and_return_location()?;
    ///
    /// // On Linux:
    /// assert_eq!(location, "/tmp/package".to_string());
    /// ```
    pub fn extract_to_tmp_and_return_location(&self) -> Result<String, Error> {
        let tmp = temp_dir().to_string_lossy().into_owned();
        let location = format!("{tmp}/{}", self.as_extracted().package_path);

        if Path::new(&location).exists() {
            remove_dir_all(&location)?;
        }

        self.extract(&tmp)?;

        Ok(location)
    }
}
