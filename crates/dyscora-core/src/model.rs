use crate::analysis::{Category, CategoryStat, ExtensionStat};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    pub path: String,
    pub size: u64,
    pub modified: Option<u64>,
    pub category: Category,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: u32,
    pub parent: Option<u32>,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub depth: u32,
    pub size: u64,
    pub file_count: u64,
    pub modified: Option<u64>,
    pub category: Option<Category>,
    pub children: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScanError {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScanProgress {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub errors: u64,
    pub current_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSnapshot {
    pub root: String,
    pub nodes: Vec<Node>,
    pub total_bytes: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub skipped_links: u64,
    pub extensions: Vec<ExtensionStat>,
    pub categories: Vec<CategoryStat>,
    pub largest_files: Vec<FileEntry>,
    pub errors: Vec<ScanError>,
    pub cancelled: bool,
    pub started_unix: u64,
    pub duration_ms: u64,
}

impl ScanSnapshot {
    pub fn node(&self, id: u32) -> Option<&Node> {
        self.nodes.get(id as usize)
    }

    pub fn children_of(&self, id: u32) -> Vec<&Node> {
        self.node(id)
            .map(|n| n.children.iter().filter_map(|&c| self.node(c)).collect())
            .unwrap_or_default()
    }

    pub fn files(&self) -> impl Iterator<Item = &Node> {
        self.nodes.iter().filter(|n| !n.is_dir)
    }
}
