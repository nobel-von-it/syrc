use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub trait Storage {
    fn load<P: AsRef<Path>>(path: P) -> Result<Self>
    where
        Self: Sized;
    fn save<P: AsRef<Path>>(&self, path: P) -> Result<()>;

    fn get<S: AsRef<str>>(&self, name: S) -> Option<&Snippet>;
    fn set<S: AsRef<str>>(&mut self, name: S, snippet: Snippet) -> Option<Snippet>;

    fn add(&mut self, snippet: Snippet) -> Option<Snippet>;
    fn remove<S: AsRef<str>>(&mut self, name: S) -> Option<Snippet>;

    fn list(&self) -> &[Snippet];
}

#[derive(Debug)]
pub struct StorageManager<S: Storage + Sized> {
    path: PathBuf,
    pub storage: Option<S>,
}

impl<S: Storage + Sized> StorageManager<S> {
    pub fn new<P: AsRef<Path>>(path: P) -> Self {
        Self {
            path: path.as_ref().to_path_buf(),
            storage: None,
        }
    }
    pub fn load(&mut self) -> Result<()> {
        self.storage = Some(S::load(&self.path)?);
        Ok(())
    }
    pub fn save(&self) -> Result<()> {
        if let Some(storage) = &self.storage {
            return storage.save(&self.path);
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct JsonStorage {
    items: Vec<Snippet>,
}

impl Storage for JsonStorage {
    fn load<P: AsRef<Path>>(path: P) -> Result<Self>
    where
        Self: Sized,
    {
        let path = path.as_ref();
        if !path.exists() {
            fs::File::create(path)?;
            return Ok(JsonStorage { items: vec![] });
        }

        let items = serde_json::from_str(&fs::read_to_string(path)?)?;
        Ok(JsonStorage { items })
    }
    fn save<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let path = path.as_ref();
        if !path.exists() {
            anyhow::bail!("Path does not exist");
        }

        fs::write(path, serde_json::to_string_pretty(&self)?)?;
        Ok(())
    }

    fn get<S: AsRef<str>>(&self, name: S) -> Option<&Snippet> {
        self.items.iter().find(|i| i.name == name.as_ref())
    }
    fn set<S: AsRef<str>>(&mut self, name: S, snippet: Snippet) -> Option<Snippet> {
        self.items
            .iter_mut()
            .find(|i| i.name == name.as_ref())
            .map(|i| std::mem::replace(i, snippet))
    }
    fn add(&mut self, snippet: Snippet) -> Option<Snippet> {
        let sname = snippet.name.clone();
        if self.get(&sname).is_some() {
            return self.set(&sname, snippet);
        }
        self.items.push(snippet);
        None
    }
    fn remove<S: AsRef<str>>(&mut self, name: S) -> Option<Snippet> {
        self.items
            .iter()
            .position(|i| i.name == name.as_ref())
            .map(|i| self.items.remove(i))
    }
    fn list(&self) -> &[Snippet] {
        &self.items
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Snippet {
    pub name: String,
    pub content: String,
}

impl Snippet {
    pub fn new(name: String, content: String) -> Self {
        Self { name, content }
    }
}
