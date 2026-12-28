//! Copyright (C) 2026 Owen Debiasio <owen.debiasio@gmail.com>
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::process::exit;

use crate::cli::{
    args::{Args, Flags, IN_DEBUG_MODE},
    commands::{
        create::create,
        general::{extract::extractor, template::gen_meta_template},
        inspect::inspect,
        install::spf_install,
        list::list_packages,
        remove::remove_packages,
    },
    utils::VERSION,
};

use anyhow::{Result, bail};

mod cli;
mod libs;

fn main() {
    println!("spf-v{VERSION}\n");

    let collected_args = Args::from_passed();

    if *IN_DEBUG_MODE {
        println!("WARNING: Debug mode on!\n");

        println!("DEBUG: Collected args: {collected_args:?}\n")
    }

    match parse_spf_cli(collected_args.clone()) {
        Ok(()) => exit(0),
        Err(err) => {
            if !collected_args.root.is_empty() && !err.to_string().is_empty() {
                println!("Error: {err}");
            }

            exit(1)
        }
    }
}

/// Parses arguments passed, and maps them to the available commands and actions
/// in spf.
///
/// ```
/// let args = vec![String::from("arg1"), String::from("arg1"), String::from("arg1")];
///
/// let collected_args = Args {
///    all: args,
///    root: args.first(),
///    second: args.get(1),
///    third: args.get(2),
/// };
///
/// parse_spf_cli(collected_args)?;
/// ```
fn parse_spf_cli(collected_args: Args) -> Result<()> {
    match collected_args.root.as_str() {
        "create" => create(collected_args.second, collected_args.third)?,

        "install" => spf_install(collected_args.second)?,

        "remove" => {
            let packages = collected_args.commands.into_iter().skip(1).collect();
            remove_packages(packages)?;
        }

        "extract" => extractor(&collected_args.second, &collected_args.third)?,

        "list" => list_packages(&collected_args.second)?,

        "template" => gen_meta_template(collected_args.second.into())?,

        "inspect" => inspect(collected_args.second)?,

        _ => {
            if Flags::Version.is_passed() {
                println!(
                    "Written by Owen DeBiasio <owen.debiasio@gmail.com>. Licensed under GPL-3.0-or-later.\n\
                    spf has NO WARRANTY and is not responsible for breaking your system."
                )
            } else {
                available_commands();

                bail!("");
            }
        }
    }

    Ok(())
}

/// All this does is list the available commands, flags, and args for spf. Does nothing else.
fn available_commands() {
    println!(
        "\
        Available Commands:\n\n  \
          create     <metadata file> <destination>         Create package\n  \
          install    <.spf package location>               Install package\n  \
          remove     <package(s)>                          Uninstall package(s)\n  \
          list       <(optional) string to match>          List installed packages\n  \
          template   <(optional) destination>              Generate package build config template\n  \
          inspect    <package>                             Inspect metadata of a package\n  \
          extract    <package> <(optional) destination>    Extract a package to a location
        \n\
        Available options:\n\n \
          --version        Display spf version\n \
          --ignore-arch    Force the installation of a package with a different architecture\n \
          --debug          Display debug information as spf runs\n \
          --yes            Automatically confirms any prompt"
    );
}
