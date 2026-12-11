use crate::analysis::{extension_of, Accumulator};
use crate::error::{CoreError, Result};
use crate::model::{FileEntry, Node, ScanError, ScanProgress, ScanSnapshot};
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashSet};
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const PROGRESS_INTERVAL: Duration = Duration::from_millis(120);

#[derive(Debug, Clone)]
pub struct ScanOptions {
    pub follow_symlinks: bool,
    pub max_depth: Option<u32>,
    pub top_files: usize,
    pub extension_limit: usize,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            follow_symlinks: false,
            max_depth: None,
            top_files: 200,
            extension_limit: 300,
        }
    }
}

#[derive(PartialEq, Eq)]
struct Ranked(FileEntry);

impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .size
            .cmp(&other.0.size)
            .then_with(|| other.0.path.cmp(&self.0.path))
    }
}

impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn is_skipped_link(meta: &Metadata) -> bool {
    if meta.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        return meta.is_dir() && meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0;
    }
    #[cfg(not(windows))]
    {
        false
    }
}

fn unix_seconds(time: std::io::Result<SystemTime>) -> Option<u64> {
    time.ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
}

fn display_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}

pub fn scan(
    root: &Path,
    options: &ScanOptions,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(&ScanProgress),
) -> Result<ScanSnapshot> {
    let metadata = fs::metadata(root).map_err(|_| CoreError::NotFound(root.display().to_string()))?;
    if !metadata.is_dir() {
        return Err(CoreError::NotADirectory(root.display().to_string()));
    }

    let started_unix = unix_seconds(Ok(SystemTime::now())).unwrap_or(0);
    let started = Instant::now();

    let mut nodes: Vec<Node> = vec![Node {
        id: 0,
        parent: None,
        name: display_name(root),
        path: root.to_string_lossy().into_owned(),
        is_dir: true,
        depth: 0,
        size: 0,
        file_count: 0,
        modified: unix_seconds(metadata.modified()),
        category: None,
        children: Vec::new(),
    }];

    let mut errors: Vec<ScanError> = Vec::new();
    let mut accumulator = Accumulator::default();
    let mut largest: BinaryHeap<Reverse<Ranked>> = BinaryHeap::new();
    let mut visited: HashSet<PathBuf> = HashSet::new();
    let mut skipped_links: u64 = 0;
    let mut files: u64 = 0;
    let mut dirs: u64 = 0;
    let mut bytes: u64 = 0;
    let mut cancelled = false;

    if let Ok(canonical) = fs::canonicalize(root) {
        visited.insert(canonical);
    }

    let mut stack: Vec<(u32, PathBuf)> = vec![(0, root.to_path_buf())];
    let mut last_emit = Instant::now();

    'walk: while let Some((parent_id, dir)) = stack.pop() {
        if cancel.load(AtomicOrdering::Relaxed) {
            cancelled = true;
            break;
        }

        let read_dir = match fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(err) => {
                errors.push(ScanError {
                    path: dir.to_string_lossy().into_owned(),
                    message: err.to_string(),
                });
                continue;
            }
        };

        for entry in read_dir {
            if cancel.load(AtomicOrdering::Relaxed) {
                cancelled = true;
                break 'walk;
            }

            let entry = match entry {
                Ok(e) => e,
                Err(err) => {
                    errors.push(ScanError {
                        path: dir.to_string_lossy().into_owned(),
                        message: err.to_string(),
                    });
                    continue;
                }
            };

            let path = entry.path();
            let link_meta = match entry.metadata() {
                Ok(m) => m,
                Err(err) => {
                    errors.push(ScanError {
                        path: path.to_string_lossy().into_owned(),
                        message: err.to_string(),
                    });
                    continue;
                }
            };

            if is_skipped_link(&link_meta) && !options.follow_symlinks {
                skipped_links += 1;
                continue;
            }

            let meta = if options.follow_symlinks && link_meta.file_type().is_symlink() {
                match fs::metadata(&path) {
                    Ok(m) => m,
                    Err(err) => {
                        errors.push(ScanError {
                            path: path.to_string_lossy().into_owned(),
                            message: err.to_string(),
                        });
                        continue;
                    }
                }
            } else {
                link_meta
            };

            let parent_depth = nodes[parent_id as usize].depth;
            let id = nodes.len() as u32;
            let name = entry.file_name().to_string_lossy().into_owned();
            let path_string = path.to_string_lossy().into_owned();

            if meta.is_dir() {
                if options.follow_symlinks {
                    let canonical = match fs::canonicalize(&path) {
                        Ok(c) => c,
                        Err(_) => path.clone(),
                    };
                    if !visited.insert(canonical) {
                        skipped_links += 1;
                        continue;
                    }
                }

                nodes.push(Node {
                    id,
                    parent: Some(parent_id),
                    name,
                    path: path_string.clone(),
                    is_dir: true,
                    depth: parent_depth + 1,
                    size: 0,
                    file_count: 0,
                    modified: unix_seconds(meta.modified()),
                    category: None,
                    children: Vec::new(),
                });
                nodes[parent_id as usize].children.push(id);
                dirs += 1;

                let may_descend = options
                    .max_depth
                    .map_or(true, |max| parent_depth + 1 < max);
                if may_descend {
                    stack.push((id, path));
                }
            } else {
                let size = meta.len();
                let extension = extension_of(&name).to_string();
                let category = accumulator.record(&extension, size);
                let modified = unix_seconds(meta.modified());

                nodes.push(Node {
                    id,
                    parent: Some(parent_id),
                    name,
                    path: path_string.clone(),
                    is_dir: false,
                    depth: parent_depth + 1,
                    size,
                    file_count: 1,
                    modified,
                    category: Some(category),
                    children: Vec::new(),
                });
                nodes[parent_id as usize].children.push(id);
                files += 1;
                bytes += size;

                largest.push(Reverse(Ranked(FileEntry {
                    path: path_string.clone(),
                    size,
                    modified,
                    category,
                })));
                if largest.len() > options.top_files {
                    largest.pop();
                }
            }

            if last_emit.elapsed() >= PROGRESS_INTERVAL {
                progress(&ScanProgress {
                    files,
                    dirs,
                    bytes,
                    errors: errors.len() as u64,
                    current_path: path_string,
                });
                last_emit = Instant::now();
            }
        }
    }

    for index in (1..nodes.len()).rev() {
        let (parent, size, count) = {
            let node = &nodes[index];
            (node.parent.unwrap_or(0) as usize, node.size, node.file_count)
        };
        nodes[parent].size += size;
        nodes[parent].file_count += count;
    }

    let sizes: Vec<u64> = nodes.iter().map(|n| n.size).collect();
    for node in nodes.iter_mut() {
        node.children
            .sort_by_key(|&child| Reverse(sizes[child as usize]));
    }

    let largest_files: Vec<FileEntry> = largest
        .into_sorted_vec()
        .into_iter()
        .map(|Reverse(Ranked(entry))| entry)
        .collect();

    let (extensions, categories) = accumulator.into_stats(options.extension_limit);

    progress(&ScanProgress {
        files,
        dirs,
        bytes,
        errors: errors.len() as u64,
        current_path: String::new(),
    });

    Ok(ScanSnapshot {
        root: root.to_string_lossy().into_owned(),
        total_bytes: nodes[0].size,
        file_count: nodes[0].file_count,
        dir_count: dirs,
        skipped_links,
        nodes,
        extensions,
        categories,
        largest_files,
        errors,
        cancelled,
        started_unix,
        duration_ms: started.elapsed().as_millis() as u64,
    })
}
