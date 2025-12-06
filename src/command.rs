use std::{
    env, fs,
    path::{Path, PathBuf},
};

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use lazy_static::lazy_static;
use regex::Regex;
use syn::Item;
use walkdir::WalkDir;

use crate::storage::{JsonStorage, Snippet, Storage, StorageManager};

lazy_static! {
    static ref SYRS_CONFIG_PATH: PathBuf = {
        dotenvy::dotenv().ok();

        let base = env::var("CONFIG_PATH").unwrap_or_else(|e| {
            panic!("CONFIG_PATH is not set {}", e);
        });
        let name = env::var("CONFIG_NAME").unwrap_or_else(|e| {
            panic!("CONFIG_NAME is not set {}", e);
        });

        let full_path = Path::new(&base).join(&name);
        if !full_path.exists() {
            if let Some(parent) = full_path.parent() {
                fs::create_dir_all(parent).unwrap_or_else(|e| {
                    panic!("Failed to create directory: {}", e);
                });
            }

            fs::File::create(&full_path).unwrap_or_else(|e| {
                panic!("Failed to create file: {}", e);
            });
        }

        full_path
    };
}

#[derive(Debug, Parser)]
pub struct SyrsCommand {
    #[clap(short = 'c', long = "config", default_value = SYRS_CONFIG_PATH.to_str().unwrap())]
    path_to_config: String,
    #[clap(short, long = "path")]
    path_to_files: String,
    #[clap(short, long, required = true)]
    pattern: String,

    #[clap(short, long)]
    save: bool,
}

impl SyrsCommand {
    fn regex(&self) -> Result<Regex> {
        Ok(Regex::new(&self.pattern)?)
    }
    fn file_content(&self) -> Result<String> {
        Ok(fs::read_to_string(&self.path_to_files)?)
    }
    fn files_content(&self) -> Result<Vec<String>> {
        let mut files_content = Vec::new();
        for e in WalkDir::new(&self.path_to_files) {
            let e = e?;
            if e.path().extension().map(|e| e == "rs").unwrap_or(false) {
                let content = fs::read_to_string(e.path())?;
                files_content.push(content);
            }
        }
        if files_content.is_empty() {
            anyhow::bail!("Files not found");
        }
        Ok(files_content)
    }

    fn get_match(&self, re: &Regex, item: Item) -> Option<Snippet> {
        match item {
            Item::Fn(f) => {
                let name = f.sig.ident.to_string();
                if re.is_match(&name) {
                    return Some(Snippet::new(name, quote::quote!(#f).to_string()));
                }
                None
            }
            _ => None,
        }
    }

    fn analyze_file(&self, re: &Regex) -> Result<Vec<Snippet>> {
        let content = self.file_content()?;

        let syntax = syn::parse_file(&content)?;

        let mut matches = Vec::new();

        for item in syntax.items {
            if let Some(m) = self.get_match(&re, item) {
                matches.push(m);
            }
        }

        Ok(matches)
    }

    fn analyze_files(&self, re: &Regex) -> Result<Vec<Snippet>> {
        let contents = self.files_content()?;
        log::info!("Found {} files", contents.len());

        let mut matches = Vec::new();

        for content in contents {
            let syntax = syn::parse_file(&content)?;

            let mut local_matches = Vec::new();

            for item in syntax.items {
                if let Some(m) = self.get_match(&re, item) {
                    local_matches.push(m);
                }
            }

            matches = [matches, local_matches].concat();
        }

        Ok(matches)
    }

    pub fn execute(&self) -> Result<()> {
        let re = self.regex()?;
        let results = if Path::new(&self.path_to_files).is_file() {
            self.analyze_file(&re)?
        } else {
            self.analyze_files(&re)?
        };

        if self.save {
            let mut storage: StorageManager<JsonStorage> =
                StorageManager::new(&self.path_to_config);
            storage.load()?;

            for result in results {
                if let Some(ref mut storage) = storage.storage {
                    storage.add(result);
                }
            }
        } else {
            for result in results {
                println!("{}", result.content);
            }
        }

        Ok(())
    }
}
