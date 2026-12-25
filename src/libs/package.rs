//! Library for managing spf files
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use glob::glob;
use xz2::{read::XzDecoder, write::XzEncoder};

use std::{
    env::temp_dir,
    error::Error as stdError,
    fs::{File, copy, create_dir, create_dir_all, remove_dir_all, write},
    io::{
        Error,
        ErrorKind::{AlreadyExists, NotFound},
    },
    path::{Path, PathBuf},
};

use tar::{Archive, Builder};

use crate::libs::metadata::{Meta, PackagedPaths, Scripts};

/// Implementation of an spf package.
///
/// With this, you can easily build your own packages.
///
/// ### Initialization
///
/// Here, we can create the package with the name of `test`. the
/// code below initializes the package, but only defines the name.
///
/// ```
/// let mut package = Package::new("test");
/// ```
///
/// ### Metadata
///
/// Metadata is also required to determine versions, and also
/// to just identify the package:
///
/// ```
/// // Let's say that the package config file is located in
/// // `./example-config`:
/// let package_config = "./example-config"
///
/// // The metadata is loaded here, provided that the config
/// // is formatted properly.
/// let meta = Meta::from(package_config)?;
///
/// // Here is where you actually set the metadata.
/// package.set_metadata(&package_config)
/// ```
///
/// ### Adding Paths
///
/// You can also choose which paths are copied and installed.
///
/// ```
/// // This is the file that is copied
/// let source = "./source/file";
///
/// // This is the location where the source file is copied
/// // and installed to.
/// let dest = "/dest/location";
///
/// // The paths are then stored within the package instance's
/// // memory
/// package.add_path(source, dest);
/// ```
///
/// ### Define Output Location (OPTIONAL)
///
/// Although *not* required, it's not a bad idea to specify where
/// you want your package to be built.
///
/// NOTE: By default, the package is built to `./<package-name>.spf`,
/// given you don't provide an output location. In this case, the
/// default output location would be `./test.spf`.
///
/// ```
/// // Let's make the builder build the package to `./test-output.spf`,
/// // rather than `./test.spf`
/// let output = "./test-output.spf";
///
/// package.set_output_location(output);
/// ```
///
/// ### Building
///
/// Once all the information needed is provided, you are free to build
/// the package.
///
/// ```
/// package.build().unwrap();
/// ```
///
/// ### Verifying
///
/// If all goes well, the package should be located in your specified
/// output location.
///
/// To verify package metadata, you can run `spf inspect` on the package.
///
/// Note: In this case, the package would be located in `./test-output.spf`.
///
/// ```bash
/// spf inspect test-output.spf
/// ```
///
/// To verify the packaged filesystem, you can either install it using
/// `spf install`...
///
/// ```bash
/// spf install test-output.spf
/// ```
///
/// ...or extract it using `spf extract`.
///
/// ```bash
/// spf extract test-output.spf
/// ```
///
/// Congrats! you have built your first package.
#[derive(Clone, Debug)]
pub struct Package {
    /// Name of the package
    pub name: String,

    /// Path of the package (extracted or .spf file)
    pub package_path: PathBuf,

    /// The package metadata
    pub metadata: Meta,

    /// Paths inside the file. Could be be packaged paths or the
    /// installed paths,
    pub paths: Vec<PathBuf>,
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
    /// let name_of_package = "test";
    ///
    /// let package = Package::new(name_of_package);
    ///
    /// // Note: if no output path is provided, the resulting package (if built)
    /// // will be `test.spf`
    /// ```
    pub fn new(name: &str) -> Self {
        // This sets the default output, which ends up being kept
        // if there no output location is specified (only when building).
        let mut package_path = PathBuf::from(name);
        package_path.set_extension("spf");

        Self {
            name: name.to_string(),
            package_path,
            metadata: Meta::new(),
            paths: Vec::new(),
        }
    }

    /// Loads an spf package and stores the path only.
    ///
    /// ```
    /// let package_path = "test/spf.spf";
    /// let package = Package::from_path(package_path)?;
    ///
    /// assert_eq!(
    ///     package_path.to_string(),
    ///     package.package_path
    ///         .to_string_lossy()
    ///         .to_string(),
    /// )
    /// ```
    pub fn from_path(package_path: impl AsRef<Path>) -> Self {
        Self {
            name: String::new(),
            package_path: package_path.as_ref().to_path_buf(),
            metadata: Meta::new(),
            paths: Vec::new(),
        }
    }

    /// Extracts an spf package to a location.
    ///
    /// ```
    /// let package_path = "test/spf.spf";
    /// let package = Package::from_path(package_path);
    ///
    /// let destination = "./output";
    /// package.extract(destination).unwrap();
    /// ```
    pub fn extract(&self, destination: impl AsRef<Path>) -> Result<(), Error> {
        let archive = File::open(&self.package_path)?;

        Archive::new(XzDecoder::new(archive)).unpack(destination)?;

        Ok(())
    }

    /// Retrieves the installed filesystem inside an extracted package.
    ///
    /// If the package path isn't one that's extracted, **it will fail**.
    ///
    /// ```
    /// let package_path = "test/spf.spf";
    /// let mut package = Package::from_path(package_path);
    ///
    /// package.extract(".").unwrap();
    ///
    /// let extracted_pacakge = package.file_stem().unwrap_or_default();
    ///
    /// package.get_packaged_fs().unwrap()
    /// ```
    pub fn get_packaged_fs(&self) -> Result<Vec<PathBuf>, Box<dyn stdError>> {
        let paths = glob(&format!("{}/**/*", self.package_path.to_string_lossy()))?
            .collect::<Result<_, _>>()?;

        Ok(paths)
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
        self.package_path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("spf"))
            && self.package_path.is_file()
            && self.package_path.exists()
    }
}

// This implementation is for building a package.
impl Package {
    /// Sets the package metadata.
    ///
    /// ```
    /// let name_of_package = "test";
    /// let mut package = Package::new(name_of_package);
    ///
    /// // I recommend loading metadata from a package config
    /// // rather than manually filling the struct out yourself
    /// let package_config = "./packagecfg";
    /// let metadata = Meta::from(package_config);
    ///
    /// package.set_metadata(&metadata);
    /// ```
    pub fn set_metadata(&mut self, metadata: &Meta) {
        self.metadata = metadata.to_owned();
    }

    /// Defines the output location of the package.
    ///
    /// ```
    /// let name_of_package = "test";
    /// let mut package = Package::new(name_of_package);
    ///
    /// let output = "./test_output.spf";
    /// package.set_output_location(output);
    /// ```
    pub fn set_output_location(&mut self, package_path: impl AsRef<Path>) {
        self.package_path = package_path.as_ref().to_path_buf();
    }

    /// Adds the definition of source and destination paths.
    ///
    /// Directories and files are both supported.
    ///
    /// ```
    /// let name_of_package = "test";
    ///
    /// let mut package = Package::new(name_of_package);
    ///
    /// let source = "./source/file";
    /// let dest = "/dest/file/location";
    ///
    /// package.add_path(source, dest);
    /// ```
    pub fn add_path<P>(&mut self, source: P, dest: P)
    where
        P: AsRef<Path>,
    {
        let path_config = PackagedPaths::from_source_dest(source, dest).packaged_paths;

        self.paths.push(PathBuf::from(path_config));
    }

    /// Builds and assembles the package.
    ///
    /// ```
    /// // Initialize the package
    /// let name_of_package = "test";
    /// let mut package = Package::new(name_of_package);
    ///
    /// // Define its metadata
    /// // (Here, metadata is loaded from a package config)
    /// let metadata = Meta::from("./packagecfg");
    /// package.add_metadata(&metadata);
    ///
    /// // Define paths if needed
    /// package.set_output_location("./test_output.spf");
    /// package.add_path("./target/debug/spf", "/usr/bin/spf");
    ///
    /// // Build it
    /// package.build().unwrap()
    /// ```
    pub fn build(self) -> Result<(), Error> {
        let extracted_path = self.package_path.file_stem().unwrap_or_default();
        let extracted_pathbuf = PathBuf::from(extracted_path);

        if extracted_pathbuf.exists() {
            remove_dir_all(&extracted_pathbuf)?;
        }

        create_dir(extracted_path)?;

        write(
            extracted_pathbuf.join("META"),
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
                copy(src_path, extracted_pathbuf.join(dest_name))?;
            }
        }

        for path in self.paths {
            let package_path = PackagedPaths::from_formatted(&path.to_string_lossy());
            package_path.verify()?;

            let relative: PathBuf = package_path.dest.components().skip(1).collect();
            let dest = extracted_pathbuf.join(relative);

            if let Some(parent_dir) = dest.parent() {
                create_dir_all(parent_dir).or_else(|err| match err.kind() {
                    AlreadyExists => Ok(()),
                    _ => Err(err),
                })?
            }

            copy(&package_path.source, &dest)?;
        }

        let archive_file = File::create(&self.package_path)?;
        let mut archive = Builder::new(XzEncoder::new(&archive_file, 6));

        if let Some(archive_root) = extracted_pathbuf.file_name() {
            archive.append_dir_all(archive_root, &extracted_pathbuf)?;
        }

        archive.finish()?;

        remove_dir_all(extracted_pathbuf).or_else(|error| match error.kind() {
            NotFound => Ok(()),
            _ => Err(error),
        })?;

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
    /// assert_eq!(location, PathBuf::from("/tmp/package"));
    /// ```
    pub fn extract_to_tmp_and_return_location(&self) -> Result<PathBuf, Error> {
        let tmp = temp_dir();

        let location = tmp.join(self.package_path.file_stem().unwrap_or_default());

        remove_dir_all(&location).or_else(|error| match error.kind() {
            NotFound => Ok(()),
            _ => Err(error),
        })?;

        self.extract(tmp)?;

        Ok(location)
    }
}
