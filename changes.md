# spf changelog

Scroll all the way down to see the latest releases.

Waiting for new features? Check out the status of them in these related pages:

- [SPF Roadmap](roadmap.md)
- [TODO list](todo.md)

> [!IMPORTANT]  
> Last updated: `December 28 2026 @ 10:19 AM EST`

---

## v1.0.0 🎉

**Full Changelog**:
<https://github.com/owen-debiasio/spf/compare/v0.9.0...v1.0.0>

Finally! This update has been the biggest for spf so far! This update brings
loads of new features, code rewrites, and many more!

### Added

- Configuring of spf cli via a `.toml`-based configuration file, located in
  `/etc/spf.toml`
  - The following keys have been added:
    - `shell` (string), determines the shell used to run package scripts

### Changed

- Console output for creating packages has been modified slightly
- When inspecting a package, scripts will either be shows as `Yes` or `No`
  depending on if they have that type of script
- You can now configure which shell is used when running package scripts
- You can now fully customize where the template is generated to when running
  `spf template`. Path compatability has been fixed.
- When installing an spf package via the official spf package, the new template
  source (when running `spf template`) will be installed from
  `./sample/example_config` to `/usr/share/spf/template`
- Updated description of command `template` to better reflect what it is

### Fixed

- Command `inspect` doesn't properly detect non-spf related things

### Developers

These are changes that mainly affect people developing or building spf.

#### Added

- Dependencies `toml` and `serde` (latest versions)

#### Changed

- Instead of using individual strings to represent paths, structs such as `Path`
  and `PathBuf` will be used instead.
- Static `VERSION` has been moved to `cli::utils`
- Static `VERSION` now gets the version from `Cargo.toml`
- In `cli::commands::general`, functions/commands like `extract` and `template`
  get their own modules.

#### Removed and Retired

- The following were unused:
  - `Args.all`
  - `Meta::write_config()`
  - `PackagedPaths::new()`

## v0.9.0

**Full Changelog**:
<https://github.com/owen-debiasio/spf/compare/v0.8.0...v0.9.0>

Hi all, this update brings many changes, new features, and
efficiency/performance improvements. The internal changes in this update will be
laying the ground for new refactors and codebase changes coming next update
(v1.0.0)!

### Added

- Command `extract`: Extracts a `.spf` package (version `v0.9.0` and later) to a
  desired location
- Add pre/post install/uninstall scripts that are ran when installing or
  removing a package.

### Removed

- Mention(s) of the meta define headers `:::META DEFINE START:::` and
  `:::META DEFINE END:::`, as they are not needed
- Debug message in command `list` that lets the user know the found package
  doesn't contain the entered string

### Changed

- When installing packages, the packages are now extracted to the respective
  temporary directories such as `/tmp/`
- Packages are now built with `xz` compresssion.
- The command usage screen has been slightly tweaked
- If no output location is provided when building a package, set it to
  `<name>.spf`
- When installing a package, you now need to pass `--debug` to see which files
  are being copied
- Output feedback displayed when installing a package has been improved to
  better show each step
- When creating a package config template, more placeholder items are used
- Command `inspect` has been rewritten (again), with a cleaner output.
- When adding paths that contain `:` (a colon) to a new package using command
  `create` (NOT the library), it will throw an error.

### Fixed

- Command description for command `extract` being the same as command `inspect`

### Developers

These are changes that mainly affect people developing or building spf.

> [!NOTE]  
> Due to lots of internal changes, some entries in this section may be missing.
> Lots of smaller changes have been left out, as they are insignificant.

#### Added

- Dependencies have been added: `nix`, `xz2`
- There's a new spf sample suite, contains example pre/post install/uninstall
  scripts, example config, example packaged files, and an example spf package.
- Enum `Flags`, provides utilities to parse and manage passed flags
- Command `Args::from_passed()`, takes all args that are passed (via
  `Args::return_args()`), and formats them into correct positions in a new
  struct in `Args`

#### Changed

- spf is now built using `clang` and `mold`
- A few optimizations were added in [Cargo.toml](Cargo.toml) to speed up compile
  times
- The spf binary is now stripped
- `./src/libs` has been cleaned up
- `Package::from_path()` has been added with the purpose of loading and storing
  the path of the package only.
- Changed how args are used in the cli libraries, user is not affected. All
  necesarry functions are in the struct `spf::cli::args::Args` now.

#### Removed and retired

- Removed `libs::sys`, and functions and consts inside of it
- Moved `libs::spf::*` to `libs::*`.

## v0.8.0

**Full Changelog**:
<https://github.com/owen-debiasio/spf/compare/v0.7.0...v0.8.0>

This is another HUGE release (Bigger than v0.7.0)! Instead of this release
focusing on features, this update mainly focuses on the inside of spf. This
means the libraries and what's going on inside.

### Added

- Introduce debug mode, activated when passing `--debug`
- Add flag `--yes`, autoconfirms any prompt

### Changed

- Errors are now more descriptive
- Make creation output look nicer when building a `.spf` package
- Improved cleanup after failure of an action

### Removed

- Removed command `convert`: I've lost interest in maintaining it, it's grown
  too complicated, and it's not needed here.

### Fixed

- Fix arguments being parsed incorrectly
- Fix paths being written in package installation files
- Fix files not being copied/overwritten properly
- Fix incorrect output for incorrect inputs

### Developers

These are changes that mainly affect people developing or building spf.

#### Added

- New and improved package builder: [./packages/build.py](./packages/build.py)
- Introduce new and improved spf package and metadata libraries. Some are
  independent to the command, some are global.
- Added the ability to skip code linting/formatting
  [./dev/install.bash](./dev/install.bash). Pass `--skip-format` to use.
- Added the ability use debug mode in [./dev/install.bash](./dev/install.bash).
  Pass `--debug` to use.
- Added the ability to autoconfirm prompts in
  [./dev/install.bash](./dev/install.bash). Pass `--yes` to use.

#### Changed

- Overhauled the file structure in [./src](./src/)
- [./dev/install.bash](./dev/install.bash) now uses
  [./packages/build.py](./packages/build.py) to build/install packages (if your
  cpu is supported). Otherwise, use the old way.
- Rewrite command(s): `create`, `inspect`, `remove`, `list`, and `install` with
  native spf libraries.
- Make [./dev/clean.bash](./dev/clean.bash) only remove `./packages/artifacts`
  if present
- spf is now built with Clang + Mold. I chose this setup because it works better
  on my hardware. Applies to both `x86_64` and `aarch64` builds.
- [./dev/update.bash](./dev/update.bash) now creates a commit with the message:
  `Update to <version>` before pushing the tag

#### Removed and Retired

- Retired `./dev/package.bash` as the build script for packages, replaced by
  [./packages/build.py](./packages/build.py)
- Remove dependencies: `deb-rs2`, `flate2`, `rpm`, `deb-rust`, `rust-ar`,
  `file_diff`, `hostname`, `cmd-exists`
- Retire `sys::error` and `spf::fs`. They are no longer needed.

## v0.7.0

This is a HUGE release! Looking at this list, it may not be too much.
Internally, there are lots and lots of important changes that will continue to
shape spf.

**Full Changelog**:
<https://github.com/owen-debiasio/spf/compare/v0.6.0...v0.7.0>

<details>
<summary>Show details</summary>

- An overwhelming amount of refactoring, more to come.
- Use dependency `xz2` by @alexcrichton, replacing `xz`.
- Add support for converting `.spf` packages to `.rpm` packages (and vice versa)
- Added a Docker container for use with testing or developing the latest build
  of spf.
- Update documentation for conversion.
- The mirror to Codeberg is now available.
  [Find it here](https://codeberg.org/owen-debiasio/spf)

</details>

## v0.6.0

<details>
<summary>Show details</summary>

- Add support for converting `.deb` packages to `.spf` packages (and vice versa)
  using command `convert`
- Fix package reinstallation (At the cost of wiping my own drive while fixing
  it)
- Code optimizations & random fixes
- Tar is now used natively
- Overhauled package architecture system
  - There is now a list of supported architectures: `x86_64`, `x86`, `aarch64`,
    `arm`

</details>

## v0.5.2

<details>
<summary>Show details</summary>

- Optimized error handling
- Code optimizations
- Made command example output in `available_commands` look nicer
- Add support for metadata field `REPOSITORY`, which displays the source of the
  program

</details>

## v0.5.1

<details>
<summary>Show details</summary>

- Optimized the listing of packages when you are removing packages
- Code optimizations
- A list of supported architectures must be fulfilled when packaging.
- The existence of command `tar` is checked during the init process
- Add better `.deb` and `.rpm` package metadata

</details>

## v0.5.0

<details>
<summary>Show details</summary>

- Improve code documentation
- Improve how metadata is retrieved using a more efficient method
- Add support for Linux `aarch64` systems
- Add flag `--ignore-args`: Allows you to the installation of a package with
  architecture
- You will be blocked from installing a `.spf` package with a different
  architecture unless you pass `--ignore-args`.
- Allow details to be hidden for older changelog entries

</details>

## v0.4.0

<details>
<summary>Show details</summary>

- Improve output when listing commands to now let you know that a command
  doesn't match the input string
- Code optimizations
- Enhanced and optimized errors.
  - Use native functions like `panic!()` or `.expect()` instead of custom error
    handlers to avoid complexity and improve code readability
- Add logo to readme, located at `assets/logo.png`
- You can now easily update spf from a `.spf` package
- `./dev/install.bash` now runs `./dev/format.bash`
- You can now remove spf using spf
- Add Github workflows for Bash scripts, Rust code, and Markdown files

</details>

## v0.3.0

<details>
<summary>Show details</summary>

- Changes to command `list`:
  - If there are no commands installed, an error will now be thrown
  - Other tweaks
- Code optimizations
- Add command `inspect`: Inspect metadata of a package
  - Can inspect either a `.spf` package or an already installed package
  - Usage: `$ spf inspect <package to inspect>`
- Add support for `.deb` and `.rpm` packages
- Add more suggested tools for linting/formatting

</details>

## v0.2.0

<details>
<summary>Show details</summary>

- Add script to clean up generated packages in `./packages/`
- Add command `template`: Used to generate package metadata template
- Added safeguard when removing spf using spf.
  - If you want to remove spf using spf, you must use the standalone binary.
- Enhanced the cleaning functionality of `./dev/package.sh` and
  `./package/clean.bash`
- Enhanced error reporting
- Many, many code optimizations
- Fix files not being deleted when removing a package
- Add a header at the top of a packages META file displaying what version of spf
  that package was packaged with
- Fix issues with file copying and installing

</details>

## v0.1.0

- Initial release
