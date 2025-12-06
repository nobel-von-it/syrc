mod command;
mod storage;

use anyhow::Result;
use clap::Parser;
use regex::Regex;
use std::{env, fs};
use syn::Item;

use crate::command::SyrsCommand;

fn main() -> Result<()> {
    let command = SyrsCommand::parse();

    command.execute()?;
    Ok(())
}
