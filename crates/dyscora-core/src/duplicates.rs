use crate::model::{ScanError, ScanSnapshot};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, Ordering};

const PARTIAL_HASH_BYTES: u64 = 64 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub hash: String,
    pub size: u64,
    pub paths: Vec<String>,
    pub wasted_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DuplicateReport {
    pub groups: Vec<DuplicateGroup>,
    pub candidates: u64,
    pub total_wasted_bytes: u64,
    pub errors: Vec<ScanError>,
    pub cancelled: bool,
}

fn hash_file(path: &str, limit: Option<u64>) -> io::Result<String> {
    let file = File::open(path)?;
    let mut hasher = blake3::Hasher::new();
    match limit {
        Some(bytes) => {
            io::copy(&mut file.take(bytes), &mut hasher)?;
        }
        None => {
            io::copy(&mut { file }, &mut hasher)?;
        }
    }
    Ok(hasher.finalize().to_hex().to_string())
}

struct Hashed {
    size: u64,
    path: String,
    hash: String,
}

fn hash_stage(
    items: Vec<(u64, String)>,
    limit: Option<u64>,
    cancel: &AtomicBool,
) -> (Vec<Hashed>, Vec<ScanError>, bool) {
    let results: Vec<std::result::Result<Option<Hashed>, ScanError>> = items
        .into_par_iter()
        .map(|(size, path)| {
            if cancel.load(Ordering::Relaxed) {
                return Ok(None);
            }
            match hash_file(&path, limit) {
                Ok(hash) => Ok(Some(Hashed { size, path, hash })),
                Err(err) => Err(ScanError {
                    path,
                    message: err.to_string(),
                }),
            }
        })
        .collect();

    let mut hashed = Vec::new();
    let mut errors = Vec::new();
    let mut skipped = false;
    for result in results {
        match result {
            Ok(Some(item)) => hashed.push(item),
            Ok(None) => skipped = true,
            Err(err) => errors.push(err),
        }
    }
    (hashed, errors, skipped)
}

fn group_by_key(items: Vec<Hashed>) -> Vec<Vec<Hashed>> {
    let mut map: HashMap<(u64, String), Vec<Hashed>> = HashMap::new();
    for item in items {
        map.entry((item.size, item.hash.clone()))
            .or_default()
            .push(item);
    }
    map.into_values().filter(|g| g.len() > 1).collect()
}

pub fn find_duplicates(
    snapshot: &ScanSnapshot,
    min_size: u64,
    cancel: &AtomicBool,
) -> DuplicateReport {
    let mut by_size: HashMap<u64, Vec<String>> = HashMap::new();
    for node in snapshot.files() {
        if node.size >= min_size.max(1) {
            by_size
                .entry(node.size)
                .or_default()
                .push(node.path.clone());
        }
    }

    let candidates: Vec<(u64, String)> = by_size
        .into_iter()
        .filter(|(_, paths)| paths.len() > 1)
        .flat_map(|(size, paths)| paths.into_iter().map(move |p| (size, p)))
        .collect();
    let candidate_count = candidates.len() as u64;

    let mut errors = Vec::new();
    let mut cancelled = false;

    let (partial, partial_errors, skipped) = hash_stage(candidates, Some(PARTIAL_HASH_BYTES), cancel);
    errors.extend(partial_errors);
    cancelled |= skipped;

    let partial_groups = group_by_key(partial);

    let full_input: Vec<(u64, String)> = partial_groups
        .into_iter()
        .flatten()
        .map(|h| (h.size, h.path))
        .collect();

    let (full, full_errors, skipped) = hash_stage(full_input, None, cancel);
    errors.extend(full_errors);
    cancelled |= skipped;

    let mut groups: Vec<DuplicateGroup> = group_by_key(full)
        .into_iter()
        .map(|members| {
            let size = members[0].size;
            let hash = members[0].hash.clone();
            let mut paths: Vec<String> = members.into_iter().map(|m| m.path).collect();
            paths.sort();
            let wasted_bytes = size * (paths.len() as u64 - 1);
            DuplicateGroup {
                hash,
                size,
                paths,
                wasted_bytes,
            }
        })
        .collect();
    groups.sort_by(|a, b| b.wasted_bytes.cmp(&a.wasted_bytes).then_with(|| a.paths[0].cmp(&b.paths[0])));

    let total_wasted_bytes = groups.iter().map(|g| g.wasted_bytes).sum();

    DuplicateReport {
        groups,
        candidates: candidate_count,
        total_wasted_bytes,
        errors,
        cancelled,
    }
}
