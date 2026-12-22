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
    io::Error,
    path::{Path, PathBuf},
};

use tar::{Archive, Builder};

use crate::libs::metadata::{Meta, PackagedPaths, Scripts};

/// Implementation of an spf package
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
    /// let name_of_package = String::from("test");
    ///
    /// let package = Package::new(name_of_package);
    ///
    /// // Note: if no output path is provided, the resulting package (if built)
    /// // will be `test.spf`
    /// ```
    pub fn new(name: &str) -> Self {
        // This sets the
        let mut package_path = PathBuf::from(name);
        package_path.set_extension("spf");

        Self {
            name: name.to_string(),
            package_path,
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
    pub fn from(package_path: impl AsRef<Path>) -> Result<Self, Error> {
        let metadata = Meta::from_package(&package_path)?;
        let categories = metadata.clone().categories;

        let mut package = Self {
            name: categories.name,
            package_path: package_path.as_ref().to_path_buf(),
            metadata,
            paths: Vec::new(),
        };

        package.paths = package.get_packaged_fs().unwrap_or_default();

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
    pub fn from_path(package_path: impl AsRef<Path>) -> Self {
        Self {
            name: String::new(),
            package_path: package_path.as_ref().to_path_buf(),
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
    #[allow(unused)]
    pub fn as_extracted(&self) -> Self {
        Self {
            name: self.name.clone(),
            package_path: self
                .package_path
                .file_stem()
                .map(PathBuf::from)
                .unwrap_or_default(),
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
    /// let package_path = String::from("test/spf.spf");
    /// let package = Package::from(package_path)?;
    ///
    /// package.extract(".")?;
    ///
    /// package.as_extracted().get_packaged_fs()?;
    /// ```
    pub fn get_packaged_fs(&self) -> Result<Vec<PathBuf>, Box<dyn stdError>> {
        let paths: Vec<PathBuf> = glob(&format!("{}/**/*", self.package_path.to_string_lossy()))?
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
    /// let package = Package::new(name_of_package);
    ///
    /// let dest = "/dest/file/location";
    /// let source = "./source/file";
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
        let package_file = PathBuf::from(&self.package_path);

        let extracted_path = package_file.file_stem().unwrap_or_default();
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
            let package_path = PackagedPaths::from_formatted(path.to_string_lossy().to_string());
            package_path.verify()?;

            let relative: PathBuf = package_path.dest.components().skip(1).collect();
            let dest = extracted_pathbuf.join(relative);

            if let Some(parent_dir) = dest.parent() {
                create_dir_all(parent_dir)?;
            }

            copy(&package_path.source, &dest)?;
        }

        let archive_file = File::create(&self.package_path)?;
        let mut archive = Builder::new(XzEncoder::new(&archive_file, 6));

        if let Some(archive_root) = extracted_pathbuf.file_name() {
            archive.append_dir_all(archive_root, &extracted_pathbuf)?;
        }

        archive.finish()?;

        remove_dir_all(extracted_pathbuf)?;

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
        let tmp = temp_dir();

        let location = tmp.join(self.package_path.file_stem().unwrap_or_default());

        if Path::new(&location).exists() {
            remove_dir_all(&location)?;
        }

        self.extract(tmp)?;

        Ok(location.to_string_lossy().into_owned())
    }
}
