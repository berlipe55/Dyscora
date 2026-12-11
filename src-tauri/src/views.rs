use dyscora_core::analysis::{Category, CategoryStat, ExtensionStat};
use dyscora_core::model::{FileEntry, Node, ScanError, ScanSnapshot};
use serde::Serialize;

pub const MAX_ERRORS_SENT: usize = 500;

#[derive(Debug, Clone, Serialize)]
pub struct NodeView {
    pub id: u32,
    pub parent: Option<u32>,
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub file_count: u64,
    pub child_count: usize,
    pub modified: Option<u64>,
    pub category: Option<Category>,
}

impl NodeView {
    pub fn from_node(snapshot: &ScanSnapshot, node: &Node) -> Self {
        Self {
            id: node.id,
            parent: node.parent,
            name: node.name.clone(),
            path: node.path.clone(),
            is_dir: node.is_dir,
            size: node.size,
            file_count: node.file_count,
            child_count: snapshot.node(node.id).map_or(0, |n| n.children.len()),
            modified: node.modified,
            category: node.category,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanOverview {
    pub root: String,
    pub total_bytes: u64,
    pub file_count: u64,
    pub dir_count: u64,
    pub skipped_links: u64,
    pub error_count: usize,
    pub errors: Vec<ScanError>,
    pub cancelled: bool,
    pub started_unix: u64,
    pub duration_ms: u64,
    pub extensions: Vec<ExtensionStat>,
    pub categories: Vec<CategoryStat>,
    pub largest_files: Vec<FileEntry>,
}

impl ScanOverview {
    pub fn from_snapshot(snapshot: &ScanSnapshot) -> Self {
        Self {
            root: snapshot.root.clone(),
            total_bytes: snapshot.total_bytes,
            file_count: snapshot.file_count,
            dir_count: snapshot.dir_count,
            skipped_links: snapshot.skipped_links,
            error_count: snapshot.errors.len(),
            errors: snapshot
                .errors
                .iter()
                .take(MAX_ERRORS_SENT)
                .cloned()
                .collect(),
            cancelled: snapshot.cancelled,
            started_unix: snapshot.started_unix,
            duration_ms: snapshot.duration_ms,
            extensions: snapshot.extensions.clone(),
            categories: snapshot.categories.clone(),
            largest_files: snapshot.largest_files.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanFinished {
    pub overview: ScanOverview,
    pub history_error: Option<String>,
}
