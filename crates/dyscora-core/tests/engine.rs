use dyscora_core::analysis::Category;
use dyscora_core::duplicates::find_duplicates;
use dyscora_core::history::{HistoryEntry, ScanHistory};
use dyscora_core::report::{render_report, ReportFormat};
use dyscora_core::scanner::{scan, ScanOptions};
use dyscora_core::CoreError;
use std::fs;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use tempfile::TempDir;

fn write_file(path: &Path, bytes: usize) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, vec![b'x'; bytes]).unwrap();
}

fn run_scan(root: &Path) -> dyscora_core::ScanSnapshot {
    let cancel = AtomicBool::new(false);
    scan(root, &ScanOptions::default(), &cancel, &mut |_| {}).unwrap()
}

fn fixture() -> TempDir {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    write_file(&root.join("videos/clip.mp4"), 4000);
    write_file(&root.join("videos/nested/deep.mkv"), 1000);
    write_file(&root.join("docs/report.PDF"), 300);
    write_file(&root.join("docs/notes.txt"), 50);
    write_file(&root.join("src/main.rs"), 120);
    write_file(&root.join("README"), 10);
    dir
}

#[test]
fn folder_sizes_roll_up_recursively() {
    let dir = fixture();
    let snapshot = run_scan(dir.path());

    assert_eq!(snapshot.total_bytes, 4000 + 1000 + 300 + 50 + 120 + 10);
    assert_eq!(snapshot.file_count, 6);
    assert_eq!(snapshot.dir_count, 4);
    assert!(!snapshot.cancelled);

    let root_children = snapshot.children_of(0);
    assert_eq!(root_children[0].name, "videos");
    assert_eq!(root_children[0].size, 5000);
    assert_eq!(root_children[0].file_count, 2);
    assert!(root_children.windows(2).all(|w| w[0].size >= w[1].size));
}

#[test]
fn files_are_categorized_case_insensitively() {
    let dir = fixture();
    let snapshot = run_scan(dir.path());

    let docs = snapshot
        .categories
        .iter()
        .find(|c| c.category == Category::Document)
        .unwrap();
    assert_eq!(docs.count, 2);
    assert_eq!(docs.size, 350);

    let video = snapshot
        .categories
        .iter()
        .find(|c| c.category == Category::Video)
        .unwrap();
    assert_eq!(video.count, 2);

    let other = snapshot
        .categories
        .iter()
        .find(|c| c.category == Category::Other)
        .unwrap();
    assert_eq!(other.count, 1);
}

#[test]
fn extension_stats_and_largest_files_are_sorted() {
    let dir = fixture();
    let snapshot = run_scan(dir.path());

    assert_eq!(snapshot.extensions[0].extension, "mp4");
    assert_eq!(snapshot.largest_files[0].size, 4000);
    assert!(snapshot
        .largest_files
        .windows(2)
        .all(|w| w[0].size >= w[1].size));
}

#[test]
fn largest_files_respects_limit() {
    let dir = fixture();
    let cancel = AtomicBool::new(false);
    let options = ScanOptions {
        top_files: 2,
        ..ScanOptions::default()
    };
    let snapshot = scan(dir.path(), &options, &cancel, &mut |_| {}).unwrap();
    assert_eq!(snapshot.largest_files.len(), 2);
    assert_eq!(snapshot.largest_files[1].size, 1000);
}

#[test]
fn max_depth_limits_descent() {
    let dir = fixture();
    let cancel = AtomicBool::new(false);
    let options = ScanOptions {
        max_depth: Some(1),
        ..ScanOptions::default()
    };
    let snapshot = scan(dir.path(), &options, &cancel, &mut |_| {}).unwrap();
    assert!(snapshot.nodes.iter().all(|n| n.depth <= 1));
    assert_eq!(snapshot.file_count, 1);
    assert_eq!(snapshot.dir_count, 3);
}

#[test]
fn missing_root_is_reported() {
    let cancel = AtomicBool::new(false);
    let result = scan(
        Path::new("Z:\\definitely\\missing\\dyscora"),
        &ScanOptions::default(),
        &cancel,
        &mut |_| {},
    );
    assert!(matches!(result, Err(CoreError::NotFound(_))));
}

#[test]
fn file_root_is_rejected() {
    let dir = fixture();
    let cancel = AtomicBool::new(false);
    let result = scan(
        &dir.path().join("README"),
        &ScanOptions::default(),
        &cancel,
        &mut |_| {},
    );
    assert!(matches!(result, Err(CoreError::NotADirectory(_))));
}

#[test]
fn cancellation_returns_partial_snapshot() {
    let dir = fixture();
    let cancel = AtomicBool::new(true);
    let snapshot = scan(dir.path(), &ScanOptions::default(), &cancel, &mut |_| {}).unwrap();
    assert!(snapshot.cancelled);
    assert_eq!(snapshot.file_count, 0);
}

#[test]
fn cancellation_from_progress_callback_stops_walk() {
    let dir = TempDir::new().unwrap();
    for i in 0..200 {
        write_file(&dir.path().join(format!("d{}/f{}.bin", i % 10, i)), 16);
    }
    let cancel = AtomicBool::new(false);
    let mut calls = 0;
    let snapshot = scan(dir.path(), &ScanOptions::default(), &cancel, &mut |_| {
        calls += 1;
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    })
    .unwrap();
    assert!(calls >= 1);
    assert!(snapshot.cancelled || snapshot.file_count == 200);
}

#[cfg(unix)]
#[test]
fn symlinks_are_not_followed_by_default() {
    let dir = fixture();
    let link_target = dir.path().join("videos");
    std::os::unix::fs::symlink(&link_target, dir.path().join("link_to_videos")).unwrap();

    let snapshot = run_scan(dir.path());
    assert_eq!(snapshot.skipped_links, 1);
    assert_eq!(snapshot.file_count, 6);
}

#[cfg(unix)]
#[test]
fn unreadable_directories_are_recorded_not_fatal() {
    use std::os::unix::fs::PermissionsExt;
    let dir = fixture();
    let locked = dir.path().join("locked");
    write_file(&locked.join("secret.bin"), 10);
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();

    let locked_is_enforced = fs::read_dir(&locked).is_err();
    let snapshot = run_scan(dir.path());
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).unwrap();

    if locked_is_enforced {
        assert_eq!(snapshot.errors.len(), 1);
        assert!(snapshot.errors[0].path.ends_with("locked"));
    }
    assert!(snapshot.file_count >= 6);
}

#[test]
fn duplicates_are_detected_by_content() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("a")).unwrap();
    fs::create_dir_all(root.join("b")).unwrap();
    fs::write(root.join("a/copy1.bin"), b"identical payload 123").unwrap();
    fs::write(root.join("b/copy2.bin"), b"identical payload 123").unwrap();
    fs::write(root.join("a/same-size-diff.bin"), b"different payload 456").unwrap();
    fs::write(root.join("unique.bin"), b"only one of this size!!").unwrap();

    let snapshot = run_scan(root);
    let cancel = AtomicBool::new(false);
    let report = find_duplicates(&snapshot, 1, &cancel);

    assert_eq!(report.groups.len(), 1);
    let group = &report.groups[0];
    assert_eq!(group.paths.len(), 2);
    assert_eq!(group.size, 21);
    assert_eq!(group.wasted_bytes, 21);
    assert_eq!(report.total_wasted_bytes, 21);
    assert!(report.errors.is_empty());
}

#[test]
fn duplicate_detection_respects_minimum_size() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.bin"), b"tiny").unwrap();
    fs::write(dir.path().join("b.bin"), b"tiny").unwrap();
    let snapshot = run_scan(dir.path());
    let cancel = AtomicBool::new(false);
    assert_eq!(find_duplicates(&snapshot, 1024, &cancel).groups.len(), 0);
    assert_eq!(find_duplicates(&snapshot, 1, &cancel).groups.len(), 1);
}

#[test]
fn duplicate_detection_honours_cancellation() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.bin"), b"same").unwrap();
    fs::write(dir.path().join("b.bin"), b"same").unwrap();
    let snapshot = run_scan(dir.path());
    let cancel = AtomicBool::new(true);
    let report = find_duplicates(&snapshot, 1, &cancel);
    assert!(report.cancelled);
    assert!(report.groups.is_empty());
}

#[test]
fn csv_report_contains_every_file_and_escapes_fields() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("plain.txt"), b"abc").unwrap();
    fs::write(dir.path().join("has,comma.txt"), b"abcd").unwrap();
    let snapshot = run_scan(dir.path());

    let csv = render_report(&snapshot, None, ReportFormat::Csv).unwrap();
    let lines: Vec<&str> = csv.lines().collect();
    assert_eq!(lines[0], "path,size_bytes,category,modified_unix");
    assert_eq!(lines.len(), 3);
    assert!(csv.contains("\"") && csv.contains("has,comma.txt\""));
}

#[test]
fn json_report_is_valid_and_contains_summary() {
    let dir = fixture();
    let snapshot = run_scan(dir.path());
    let cancel = AtomicBool::new(false);
    let duplicates = find_duplicates(&snapshot, 1, &cancel);

    let json = render_report(&snapshot, Some(&duplicates), ReportFormat::Json).unwrap();
    let value: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(value["summary"]["file_count"], 6);
    assert_eq!(value["summary"]["total_bytes"], 5480);
    assert!(value["duplicates"]["groups"].is_array());
    assert!(value["largest_files"].as_array().unwrap().len() <= 200);
}

#[test]
fn html_report_escapes_paths() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a&b'c.txt"), b"hello").unwrap();
    let snapshot = run_scan(dir.path());
    let html = render_report(&snapshot, None, ReportFormat::Html).unwrap();
    assert!(html.contains("a&amp;b&#39;c.txt"));
    assert!(!html.contains("a&b'c.txt"));
    assert!(html.starts_with("<!doctype html>"));
}

#[test]
fn report_format_parsing() {
    assert_eq!("CSV".parse::<ReportFormat>().unwrap(), ReportFormat::Csv);
    assert_eq!("json".parse::<ReportFormat>().unwrap(), ReportFormat::Json);
    assert!("pdf".parse::<ReportFormat>().is_err());
}

#[test]
fn history_keeps_newest_entries_and_limit() {
    let dir = TempDir::new().unwrap();
    let history = ScanHistory::new(dir.path().join("history.json"), 2);
    assert!(history.load().unwrap().is_empty());

    for i in 0..3 {
        history
            .record(HistoryEntry {
                id: format!("scan-{i}"),
                root: "C:\\".into(),
                started_unix: i,
                duration_ms: 10,
                total_bytes: 100,
                file_count: 5,
                dir_count: 2,
                error_count: 0,
                cancelled: false,
            })
            .unwrap();
    }

    let entries = history.load().unwrap();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].id, "scan-2");
    assert_eq!(entries[1].id, "scan-1");

    history.clear().unwrap();
    assert!(history.load().unwrap().is_empty());
}

#[test]
fn corrupt_history_is_reported_as_error() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("history.json");
    fs::write(&path, "{ not json").unwrap();
    let history = ScanHistory::new(&path, 5);
    assert!(matches!(history.load(), Err(CoreError::Format(_))));
}
