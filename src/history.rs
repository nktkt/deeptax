use crate::deepseek::ChatMessage;
use crate::i18n::Lang;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Conversation {
    pub id: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub lang: Lang,
    pub law_id: Option<String>,
    pub law_title: Option<String>,
    pub law_num: Option<String>,
    pub messages: Vec<ChatMessage>,
    #[serde(default)]
    pub custom_title: Option<String>,
}

impl Conversation {
    pub fn new(
        lang: Lang,
        law_id: Option<String>,
        law_title: Option<String>,
        law_num: Option<String>,
    ) -> Self {
        let now = unix_now();
        Self {
            id: format!("{now:013}"),
            created_at: now / 1000,
            updated_at: now / 1000,
            lang,
            law_id,
            law_title,
            law_num,
            messages: Vec::new(),
            custom_title: None,
        }
    }

    pub fn touch(&mut self) {
        self.updated_at = unix_now() / 1000;
    }

    pub fn title(&self) -> String {
        if let Some(t) = &self.custom_title {
            if !t.trim().is_empty() {
                return t.clone();
            }
        }
        if let Some(t) = &self.law_title {
            return t.clone();
        }
        if let Some(m) = self.messages.iter().find(|m| m.role == "user") {
            let s: String = m.content.chars().take(40).collect();
            return s;
        }
        format!("(untitled {})", self.id)
    }

    pub fn turn_count(&self) -> usize {
        self.messages.iter().filter(|m| m.role == "assistant").count()
    }
}

#[derive(Debug, Clone)]
pub struct History {
    dir: PathBuf,
    pub items: Vec<Conversation>,
}

impl History {
    pub fn open() -> Result<Self> {
        let dir = config_dir().join("history");
        std::fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
        let mut items = Vec::new();
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("json") {
                continue;
            }
            match load_one(&path) {
                Ok(c) => items.push(c),
                Err(_) => continue,
            }
        }
        items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(Self { dir, items })
    }

    pub fn save(&mut self, conv: &Conversation) -> Result<()> {
        let path = self.dir.join(format!("{}.json", conv.id));
        let json = serde_json::to_vec_pretty(conv)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, &json).with_context(|| format!("write {}", tmp.display()))?;
        std::fs::rename(&tmp, &path).with_context(|| format!("rename {}", path.display()))?;
        if let Some(pos) = self.items.iter().position(|c| c.id == conv.id) {
            self.items[pos] = conv.clone();
        } else {
            self.items.push(conv.clone());
        }
        self.items.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(())
    }

    pub fn delete(&mut self, idx: usize) -> Result<()> {
        if idx >= self.items.len() {
            return Ok(());
        }
        let id = self.items[idx].id.clone();
        let path = self.dir.join(format!("{id}.json"));
        if path.exists() {
            std::fs::remove_file(&path).with_context(|| format!("delete {}", path.display()))?;
        }
        self.items.remove(idx);
        Ok(())
    }
}

fn load_one(path: &Path) -> Result<Conversation> {
    let bytes = std::fs::read(path)?;
    let c: Conversation = serde_json::from_slice(&bytes)?;
    Ok(c)
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn config_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".config/deeptax")
    } else {
        PathBuf::from(".deeptax")
    }
}

// ---------- search history persistence ----------

pub fn load_search_history() -> Vec<String> {
    let path = config_dir().join("search_history.json");
    let Ok(bytes) = std::fs::read(&path) else { return Vec::new() };
    serde_json::from_slice::<Vec<String>>(&bytes).unwrap_or_default()
}

pub fn save_search_history(items: &[String]) -> Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join("search_history.json");
    let json = serde_json::to_vec_pretty(items)?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, &json).with_context(|| format!("write {}", tmp.display()))?;
    std::fs::rename(&tmp, &path).ok();
    Ok(())
}

// ---------- model preference persistence ----------

pub fn load_model_pref() -> Option<String> {
    let path = config_dir().join("model.txt");
    let raw = std::fs::read_to_string(path).ok()?;
    let s = raw.trim();
    if s.is_empty() { None } else { Some(s.to_string()) }
}

pub fn save_model_pref(model: &str) -> Result<()> {
    let dir = config_dir();
    std::fs::create_dir_all(&dir).ok();
    let path = dir.join("model.txt");
    let tmp = path.with_extension("txt.tmp");
    std::fs::write(&tmp, model).with_context(|| format!("write {}", tmp.display()))?;
    std::fs::rename(&tmp, &path).ok();
    Ok(())
}
