//! Functions related to and providing tools for retrieving spf package
//! metadata.
//!
//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use crate::{VERSION, libs::package::Package};
use std::{
    ffi::OsStr,
    fs::{read_to_string, remove_dir_all},
    io::{Error, ErrorKind},
    path::{Path, PathBuf},
};

/// Where spf package metadata is installed to.
pub static PACKAGE_INSTALL_PATH: &str = "/usr/share/spf/packages/";

/// Constructs the definitions of paths of package scripts.
///
/// NOTE: These can both store paths and raw script contents.
///
/// The data type will be [`String`] rather than [`Path`] or
/// something because of this.
///
/// They all have their own roles:
///
/// - `pre_install` is ran during the installation, **BEFORE**
///   files are copied
/// - `post_install` is ran after the installation, **AFTER**
///   files have been copied
/// - `pre_uninstall` is ran during package removal, **BEFORE**
///   files are removed
/// - `pre_uninstall` is ran after package removal, **AFTER**
///   files are removed
#[derive(Clone, Debug, PartialEq)]
pub struct Scripts {
    /// Ran during the installation, **BEFORE** files are copied
    pub pre_install: String,

    /// Ran after the installation, **AFTER** files are copied
    pub post_install: String,

    /// Ran during package removal, **BEFORE** files are removed
    pub pre_uninstall: String,

    /// Ran after package removal, **AFTER** files are removed
    pub post_uninstall: String,
}

impl Scripts {
    /// Identifier for the standard pre-install script
    pub const PREINST: &str = "PREINST";

    /// Identifier for the standard post-install script
    pub const POSTINST: &str = "POSTINST";

    /// Identifier for the standard pre-uninstall script
    pub const PREUNINST: &str = "PREUNINST";

    /// Identifier for the standard post-uninstall script
    pub const POSTUNINST: &str = "POSTUNINST";

    /// A list of the types of scripts, useful in loops.
    ///
    /// ---
    ///
    /// Excerpt from `Scripts::file_is_script()`:
    ///
    /// ```
    /// for script_type in Self::TYPES {
    ///    if path.ends_with(script_type) {
    ///        return script_type.to_string();
    ///    }
    ///}
    /// ```
    pub const TYPES: [&str; 4] = [
        Self::PREINST,
        Self::POSTINST,
        Self::PREUNINST,
        Self::POSTUNINST,
    ];

    /// New instance of package scripts
    pub const fn new() -> Self {
        Self {
            pre_install: String::new(),
            post_install: String::new(),
            pre_uninstall: String::new(),
            post_uninstall: String::new(),
        }
    }

    /// Collects the paths of found installer scripts from a package.
    ///
    /// ```
    /// let package_path = "test.spf".to_string();
    ///
    /// // File root:
    /// // /usr
    /// // /META
    /// // /PREINST
    /// // /POSTUNINST
    ///
    /// let scripts = Scripts::from(package_path)?;
    ///
    /// assert_eq!("test/PREINST", scripts.pre_install)
    /// ```
    pub fn from_package(package: &Package) -> Result<Self, Error> {
        // Makes sure a non-.spf package isn't removed by accident
        let mut enable_deletion = false;

        let package_path = if package.is_spf_package() {
            enable_deletion = true;

            &package.extract_to_tmp_and_return_location()?
        } else {
            &package.package_path
        };

        let mut retrieved_fs = Package::from_path(package_path)
            .get_packaged_fs()
            .unwrap_or_default();

        retrieved_fs.retain(|path| Scripts::file_is_script(path));

        if Path::new(package_path).exists() && enable_deletion {
            remove_dir_all(package_path)?;
        }

        let mut scripts = Self::new();

        for mut path in retrieved_fs {
            path = path.components().skip(2).collect::<PathBuf>();

            let stripped_path = PathBuf::from("/")
                .join(path)
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();

            match stripped_path.as_str() {
                Self::PREINST => scripts.pre_install = stripped_path,
                Self::POSTINST => scripts.post_install = stripped_path,
                Self::PREUNINST => scripts.pre_uninstall = stripped_path,
                Self::POSTUNINST => scripts.post_uninstall = stripped_path,
                _ => continue,
            }
        }

        Ok(scripts)
    }

    /// Gets the script values from a package metadata contents
    ///
    /// ```
    /// // Scripts:
    /// // Post Install: ./this
    /// // Pre Uninstall: ./that/file
    ///
    /// let meta = Meta::from("./meta/file")?;
    ///
    /// let scripts = Scripts::from_meta(&meta);
    ///
    /// assert_eq!("./this", scripts.post_install);
    /// assert_eq!("./that/file", scripts.pre_uninstall);
    /// ```
    pub fn from_meta(meta: &Meta) -> Self {
        Self {
            pre_install: meta.load_value(Self::PREINST),
            post_install: meta.load_value(Self::POSTINST),
            pre_uninstall: meta.load_value(Self::PREUNINST),
            post_uninstall: meta.load_value(Self::POSTUNINST),
        }
    }

    /// Determine the type of script using a path that is one of the script.
    ///
    /// Useful in loops.
    ///
    /// ```
    /// // Older excerpt from src/cli/commands/install.rs
    ///
    /// for script in uninst_scripts {
    ///     let const_val = Scripts::from_file(&script);
    ///
    ///     let pre_uninstall_contents = read_to_string(&script)?;
    ///     if Path::new(&script).exists() {
    ///         project_meta_file.write_all(
    ///             Meta::get_setting_from_key_and_value(&const_val, &pre_uninstall_contents)
    ///                 .as_bytes(),
    ///         )?
    ///     }
    /// }
    /// ````
    pub fn from_file(path: impl AsRef<Path>) -> String {
        Self::TYPES
            .iter()
            .find(|&script_type| path.as_ref().ends_with(script_type))
            .map_or_default(|script| script.to_string())
    }

    /// Determines if a file path is a script.
    ///
    /// All it does is check if it ends with one of the four script names.
    ///
    /// ```
    /// let path = &format!("./scripts/{}", Self::PREUNINST);
    ///
    /// assert!(file_is_script(path))
    /// ```
    pub fn file_is_script(path: impl AsRef<Path>) -> bool {
        Self::TYPES
            .iter()
            .any(|&script| path.as_ref().file_name() == Some(OsStr::new(script)))
    }
}

/// These are the available categories for `spf` packages.
///
/// Every entry is stored as [`String`], and is public.
#[derive(Clone, Debug, PartialEq)]
pub struct Categories {
    /// Package name
    pub name: String,

    /// Package version
    pub version: String,

    /// Package description
    pub description: String,

    /// Package homepage, repository, or source
    pub repository: String,

    /// Package license
    pub license: String,

    /// Package authors/maintainers
    pub authors: String,

    /// Package architecture
    pub arch: String,

    /// Package pre/post install/uninstall scripts
    pub scripts: Scripts,
}

impl Categories {
    /// Name of the package as the written key
    pub const PROJECT_NAME: &str = "PROJECT_NAME";

    /// Version of the package as the written key
    pub const VERSION: &str = "VERSION";

    /// Description of the package as the written key
    pub const DESCRIPTION: &str = "DESCRIPTION";

    /// Source, source code, repository, or homepage of the
    /// package as the written key
    pub const REPOSITORY: &str = "REPOSITORY";

    /// Package license(s) as the written key
    pub const LICENSE: &str = "LICENSE";

    /// Package author(s) as the written key
    pub const AUTHORS: &str = "AUTHORS";

    /// Package architecture as the written key
    pub const ARCH: &str = "ARCH";

    /// Create new instance of categories.
    pub const fn new() -> Self {
        Self {
            name: String::new(),
            version: String::new(),
            description: String::new(),
            repository: String::new(),
            license: String::new(),
            authors: String::new(),
            arch: String::new(),
            scripts: Scripts::new(),
        }
    }

    /// Get the metadata categories from an existing [`Meta`] instance using
    /// [`Meta::load_value`].
    ///
    /// This comes in handy when the [`Meta`] instance already has the contents
    /// covered, but not the categories itself.
    ///
    /// ```
    /// let meta_file_contents = read_to_string("META")?;
    ///
    /// let mut meta = Meta {
    ///     contents: meta_file_contents,
    ///     categories: Categories::new(),
    /// };
    ///
    /// let categories = Categories::from(&meta);
    ///
    /// meta.categories = categories;
    /// ```
    pub fn from(meta: &Meta) -> Self {
        Self {
            name: meta.load_value(Self::PROJECT_NAME),
            version: meta.load_value(Self::VERSION),
            description: meta.load_value(Self::DESCRIPTION),
            repository: meta.load_value(Self::REPOSITORY),
            license: meta.load_value(Self::LICENSE),
            authors: meta.load_value(Self::AUTHORS),
            arch: meta.load_value(Self::ARCH),
            scripts: Scripts::from_meta(meta),
        }
    }
}

/// [`Meta`] refers to the metadata found within either a .spf package or an already installed
/// package that has its metadata stored at `/usr/share/spf/packages/` ([`PACKAGE_INSTALL_PATH`]).
///
/// - `meta_file_contents` refers to the actually text (the metadata itself) inside the file.
/// - `categories` refers to the actual metadata itself, using [`Categories`].
///
/// You can load package metadata by using [`Meta::from`], and then you can extract a value from
/// a category by using [`Meta::load_value`].
///
/// ```
/// // Example: Loading the package's name
///
/// // The metadata file to load
/// let package_metadata_location = "/usr/share/spf/packages/some_package";
///
/// // Load the contents of the metadata file
/// let metadata_contents = Meta::from(package_metadata_location)?;
///
/// // The category to extract the value from
/// let category_to_extract = "PROJECT_NAME";
///
/// // The extracted project name
/// let extracted_value = metadata_contents.load_value(category_to_extract)?;
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Meta {
    pub contents: String,
    pub categories: Categories,
}

impl Meta {
    /// Create a new metadata instance
    pub const fn new() -> Self {
        Self {
            contents: String::new(),
            categories: Categories::new(),
        }
    }

    /// Loads the contents of the metadata file provided as `loaded_meta_file`.
    ///
    /// Stored as [`String`].
    ///
    /// ```
    /// // Metadata file to load
    /// let metadata_file = "/usr/share/spf/packages/some_package";
    ///
    /// // `metadata_contents` contains the loaded metadata from desired location
    /// // (`metadata_file` in this case).
    /// let metadata_contents = Meta::from(metadata_file)?;
    /// ```
    pub fn from(loaded_meta_file_path: impl AsRef<Path>) -> Result<Self, Error> {
        let meta_file_contents = read_to_string(loaded_meta_file_path)?;

        let mut meta = Self {
            contents: meta_file_contents,
            categories: Categories::new(),
        };

        meta.categories = Categories::from(&meta);

        Ok(meta)
    }

    /// Loads metadata from a spf package as struct [`Meta`]
    ///
    /// ```
    /// let package_path = "package.spf";
    ///
    /// let meta = Meta::from_package(package_path)?;
    /// ```
    pub fn from_package(package_path: impl AsRef<Path>) -> Result<Self, Error> {
        let package = Package::from_path(package_path);

        let extract_path = package.extract_to_tmp_and_return_location()?;

        let mut meta_result = Meta::from(extract_path.join("META"))?;
        meta_result.categories.scripts = Scripts::from_package(&package)?;

        let _ = remove_dir_all(&extract_path);

        Ok(meta_result)
    }

    /// Extracts the desired value from the metadata loaded by [`Meta::from`].
    ///
    /// Returned as [`String`].
    ///
    /// ```
    /// // Metadata file to load
    /// let metadata_file = "/usr/share/spf/packages/some_package";
    ///
    /// // `metadata_contents` contains the loaded metadata from desired location
    /// // (`metadata_file` in this case).
    /// let metadata_contents = Meta::from(metadata_file)?;
    ///
    /// // For example, load from the package architecture
    /// let category_to_extract_value = "ARCH";
    ///
    /// // Retrieved the stored architecture
    /// let extracted_value = metadata_contents.load_value(category_to_extract_value)?
    /// ```
    pub fn load_value(&self, category_to_find: &str) -> String {
        let string_prior_to_value = &format!("{category_to_find} =");

        self.contents
            .split('\n')
            // Find the line that contains the category.
            //
            // Must not be a comment, and it must start with the
            // category + the value identifier (`string_prior_to_value`)
            .find(|entry| entry.starts_with(string_prior_to_value) && !entry.starts_with('#'))
            .unwrap_or_default()
            // Return the value of the category by stripping out the category name
            .trim_start_matches(string_prior_to_value)
            .trim()
            .to_string()
    }

    /// Make a formatted setting from a key and value.
    ///
    /// ```
    /// let key = Categories::ARCH;
    /// let value = "x86_64";
    ///
    /// // Setting: `ARCH = x86_64`
    /// let setting = Meta::get_setting_from_key_and_value(key, value);
    ///
    /// assert_eq!("ARCH = x86_64".to_string(), setting)
    /// ```
    pub fn get_setting_from_key_and_value(key: &str, value: &str) -> String {
        format!("{key} = {value}")
    }

    /// Create the contents of the spf package metadata.
    ///
    /// Inputs:
    /// - `metadata` ([`Categories`]): The metadata you want to be constructed
    ///
    /// ```
    /// let meta = Meta::from("sample.spf")?;
    ///
    /// let metadata = meta.categories;
    ///
    /// let metadata_contents = construct_contents(metadata);
    /// ```
    pub fn construct_contents(metadata: &Categories) -> Vec<String> {
        vec![
            format!("### PACKAGED WITH SPF {VERSION} ###\n"),
            format!("{} = {}", Categories::PROJECT_NAME, metadata.name),
            format!("{} = {}", Categories::VERSION, metadata.version),
            format!("{} = {}", Categories::DESCRIPTION, metadata.description),
            format!("{} = {}", Categories::REPOSITORY, metadata.repository),
            format!("{} = {}", Categories::LICENSE, metadata.license),
            format!("{} = {}", Categories::AUTHORS, metadata.authors),
            format!("{} = {}", Categories::ARCH, metadata.arch),
        ]
    }

    /// Loads the packages from a package build config.
    ///
    /// Only collects entries between `:::PATH DEFINE START:::` and `:::PATH DEFINE END:::`.
    ///
    /// ```
    /// let package_config_path = "spf_config";
    /// let package = Meta::from("sample.spf")?;
    ///
    /// let paths = package.get_paths();
    /// ```
    pub fn get_paths(&self) -> Vec<PackagedPaths> {
        let mut paths = Vec::new();

        let mut header_is_read = false;

        for entry in self.contents.lines() {
            if entry == PackagedPaths::START_HEADER {
                header_is_read = true;
                continue;
            } else if !header_is_read {
                continue;
            } else if entry == PackagedPaths::END_HEADER {
                break;
            }

            paths.push(PackagedPaths::from_formatted(entry.to_string()));
        }

        paths
    }
}

/// Construct paths used in metadata.
///
/// These paths can be written as:
///
/// `./source/file:/dest/location`
///
/// - `./source/file` is the source of the file
/// - `/dest/location` is the destination of the file
/// - `:` separates the two, and is used for parsing
///
/// You can load this string into [`PackagedPaths`] using
/// [`PackagedPaths::from_formatted`]:
///
/// ```
/// let source = PathBuf::from("./source/file");
/// let dest = PathBuf::from("/dest/location");
///
/// let packaged_paths = "./source/file:/dest/location".to_string();
///
/// let manual: PackagedPaths = {
///     source,
///     dest,
///     packaged_paths,
/// };
///
/// // The string is parsed and converted into the respective paths.
/// // BTW, `packaged_paths` (in this example `manual.packaged_paths`)
/// // is preserved.
/// let parsed = PackagedPaths::from_formatted(manual.packaged_paths);
///
/// // They should both match, as they were constructed with similar
/// // variables.
/// assert_eq!(manual, parsed);
///
/// // All of these should match for the same reason.
/// assert_eq!(manual.source, parsed.source, source);
/// assert_eq!(manual.dest, parsed.dest, dest);
/// assert_eq!(manual.packaged_paths, parsed.packaged_paths, packaged_paths);
/// ```
#[derive(Clone, Debug)]
pub struct PackagedPaths {
    /// Source of the selected file
    pub source: PathBuf,

    /// Destination of the source file
    pub dest: PathBuf,

    /// How paths are stored in a package config.
    ///
    /// It would be something like:
    ///
    /// `./source/file:/dest/of/file`
    ///
    /// - `./source/file` is the source file
    /// - `/dest/of/file` is the destination of the file
    pub packaged_paths: String,
}

impl PackagedPaths {
    /// The header that starts the section in a package builder files
    /// that defines the paths.
    pub const START_HEADER: &str = ":::PATH DEFINE START:::";

    /// The header that ends the section in a package builder files
    /// that defines the paths.
    pub const END_HEADER: &str = ":::PATH DEFINE END:::";

    /// Take separate source and destination paths and convert them to
    /// [`PackagedPaths`].
    ///
    /// ```
    /// let source = "./source/file";
    /// let dest = "/dest/location/file";
    ///
    /// let paths = PackagedPaths::from_source_dest(source, dest);
    ///
    /// assert_eq!(source, paths.source);
    /// assert_eq!(dest, paths.dest);
    /// ```
    pub fn from_source_dest<P>(source: P, dest: P) -> Self
    where
        P: AsRef<Path>,
    {
        fn make_pathbuf(thing: impl AsRef<Path>) -> PathBuf {
            thing.as_ref().to_path_buf()
        }

        Self {
            source: make_pathbuf(&source),
            dest: make_pathbuf(&dest),
            packaged_paths: Self::into_spf_path(source, dest),
        }
    }

    /// Take a packaged location path and convert it to [`PackagedPaths`].
    ///
    /// ```
    /// let config = "./source/file:/dest/location/file".to_string();
    ///
    /// let paths = PackagedPaths::from_formatted(config);
    ///
    /// assert_eq!(config, paths.packaged_path);
    /// ```
    pub fn from_formatted(packaged_paths: String) -> Self {
        fn make_pathbuf(thing: Option<&str>) -> PathBuf {
            PathBuf::from(thing.unwrap_or_default())
        }

        let mut paths_split = packaged_paths.split(':');

        let (source, dest) = (paths_split.next(), paths_split.next_back());

        Self {
            source: make_pathbuf(source),
            dest: make_pathbuf(dest),
            packaged_paths,
        }
    }

    /// Takes the source and dest paths, and formats them into what is inside a
    /// package's config.
    ///
    /// ```
    /// let source = "./source/path";
    /// let dest = "/dest/path";
    ///
    /// let spf_formatted = PackagePaths::into_spf_path(source, dest);
    ///
    /// assert_eq!(spf_formatted, &format!("{source}:{dest}"));
    /// ```
    pub fn into_spf_path<P>(source: P, dest: P) -> String
    where
        P: AsRef<Path>,
    {
        fn make_str(thing: impl AsRef<Path>) -> String {
            thing.as_ref().to_string_lossy().to_string()
        }

        format!("{}:{}", make_str(source), make_str(dest))
    }

    /// Make sure that the paths entered follow the standards correctly.
    ///
    /// Checks if:
    ///
    /// - Source package is entered and exists
    /// - Destination package is entered and starts from the root directory
    ///
    /// ```
    /// let src = "./source/package";
    /// let dest = "/dest/to/location";
    ///
    /// PackagePaths::verify_src_dest(src, dest)?; // Succeeds because all checks are passed
    /// ```
    pub fn verify(&self) -> Result<(), Error> {
        if self.source.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidFilename,
                "No source path provided",
            ));
        } else if !Path::new(&self.source).exists() {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("Source path not found: {}", self.source.display()),
            ));
        }

        if self.dest.is_empty() {
            return Err(Error::new(
                ErrorKind::InvalidFilename,
                "No destination path provided",
            ));
        } else if !self.dest.starts_with("/") {
            return Err(Error::new(
                ErrorKind::InvalidFilename,
                format!(
                    "Destination path must start from the root: {}",
                    self.dest.display()
                ),
            ));
        }

        Ok(())
    }
}
