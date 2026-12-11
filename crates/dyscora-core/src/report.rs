use crate::duplicates::DuplicateReport;
use crate::error::{CoreError, Result};
use crate::model::{FileEntry, ScanSnapshot};
use serde::Serialize;
use std::fs;
use std::path::Path;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportFormat {
    Csv,
    Json,
    Html,
}

impl FromStr for ReportFormat {
    type Err = CoreError;

    fn from_str(value: &str) -> Result<Self> {
        match value.to_ascii_lowercase().as_str() {
            "csv" => Ok(ReportFormat::Csv),
            "json" => Ok(ReportFormat::Json),
            "html" => Ok(ReportFormat::Html),
            other => Err(CoreError::UnsupportedFormat(other.to_string())),
        }
    }
}

impl ReportFormat {
    pub fn extension(&self) -> &'static str {
        match self {
            ReportFormat::Csv => "csv",
            ReportFormat::Json => "json",
            ReportFormat::Html => "html",
        }
    }
}

#[derive(Serialize)]
struct Summary {
    root: String,
    total_bytes: u64,
    file_count: u64,
    dir_count: u64,
    skipped_links: u64,
    error_count: usize,
    cancelled: bool,
    duration_ms: u64,
}

#[derive(Serialize)]
struct FolderLine {
    path: String,
    size: u64,
    file_count: u64,
}

#[derive(Serialize)]
struct ReportDocument {
    generated_unix: u64,
    summary: Summary,
    categories: Vec<CategoryLine>,
    extensions: Vec<ExtensionLine>,
    top_folders: Vec<FolderLine>,
    largest_files: Vec<FileEntry>,
    duplicates: Option<DuplicateSection>,
    errors: Vec<ErrorLine>,
}

#[derive(Serialize)]
struct CategoryLine {
    category: String,
    count: u64,
    size: u64,
}

#[derive(Serialize)]
struct ExtensionLine {
    extension: String,
    category: String,
    count: u64,
    size: u64,
}

#[derive(Serialize)]
struct DuplicateSection {
    candidates: u64,
    total_wasted_bytes: u64,
    groups: Vec<crate::duplicates::DuplicateGroup>,
}

#[derive(Serialize)]
struct ErrorLine {
    path: String,
    message: String,
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn category_name(category: crate::analysis::Category) -> String {
    category.label().to_string()
}

fn build_document(snapshot: &ScanSnapshot, duplicates: Option<&DuplicateReport>) -> ReportDocument {
    let root_children = snapshot.children_of(0);
    let top_folders = root_children
        .iter()
        .filter(|n| n.is_dir)
        .take(100)
        .map(|n| FolderLine {
            path: n.path.clone(),
            size: n.size,
            file_count: n.file_count,
        })
        .collect();

    ReportDocument {
        generated_unix: now_unix(),
        summary: Summary {
            root: snapshot.root.clone(),
            total_bytes: snapshot.total_bytes,
            file_count: snapshot.file_count,
            dir_count: snapshot.dir_count,
            skipped_links: snapshot.skipped_links,
            error_count: snapshot.errors.len(),
            cancelled: snapshot.cancelled,
            duration_ms: snapshot.duration_ms,
        },
        categories: snapshot
            .categories
            .iter()
            .map(|c| CategoryLine {
                category: category_name(c.category),
                count: c.count,
                size: c.size,
            })
            .collect(),
        extensions: snapshot
            .extensions
            .iter()
            .map(|e| ExtensionLine {
                extension: e.extension.clone(),
                category: category_name(e.category),
                count: e.count,
                size: e.size,
            })
            .collect(),
        top_folders,
        largest_files: snapshot.largest_files.clone(),
        duplicates: duplicates.map(|d| DuplicateSection {
            candidates: d.candidates,
            total_wasted_bytes: d.total_wasted_bytes,
            groups: d.groups.clone(),
        }),
        errors: snapshot
            .errors
            .iter()
            .map(|e| ErrorLine {
                path: e.path.clone(),
                message: e.message.clone(),
            })
            .collect(),
    }
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn render_csv(snapshot: &ScanSnapshot) -> String {
    let mut out = String::from("path,size_bytes,category,modified_unix\n");
    for node in snapshot.files() {
        out.push_str(&csv_field(&node.path));
        out.push(',');
        out.push_str(&node.size.to_string());
        out.push(',');
        let category = node
            .category
            .map(|c| c.label().to_string())
            .unwrap_or_default();
        out.push_str(&csv_field(&category));
        out.push(',');
        out.push_str(&node.modified.map(|m| m.to_string()).unwrap_or_default());
        out.push('\n');
    }
    out
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.2} {}", value, UNITS[unit])
    }
}

fn render_html(document: &ReportDocument) -> String {
    let mut out = String::new();
    out.push_str("<!doctype html>\n<html lang=\"en\"><head><meta charset=\"utf-8\">\n");
    out.push_str("<title>Dyscora report</title>\n<style>\n");
    out.push_str("body{font-family:system-ui,Segoe UI,sans-serif;background:#15181d;color:#e6e9ef;margin:32px;}\n");
    out.push_str("h1,h2{color:#8ab4ff;font-weight:600}table{border-collapse:collapse;width:100%;margin-bottom:28px}\n");
    out.push_str("th,td{text-align:left;padding:6px 10px;border-bottom:1px solid #2a2f38;font-size:13px}\n");
    out.push_str("th{color:#9aa4b2;font-weight:500}.num{text-align:right;font-variant-numeric:tabular-nums}\n");
    out.push_str(".cards{display:flex;gap:16px;flex-wrap:wrap;margin-bottom:28px}.card{background:#1d2129;border:1px solid #2a2f38;border-radius:12px;padding:14px 18px;min-width:160px}\n");
    out.push_str(".label{color:#9aa4b2;font-size:12px}.value{font-size:20px;font-weight:600;margin-top:4px}\n");
    out.push_str("</style></head><body>\n");
    out.push_str("<h1>Dyscora disk report</h1>\n");
    out.push_str(&format!(
        "<p>Root: <strong>{}</strong></p>\n",
        html_escape(&document.summary.root)
    ));

    out.push_str("<div class=\"cards\">\n");
    let cards = [
        ("Total size", format_bytes(document.summary.total_bytes)),
        ("Files", document.summary.file_count.to_string()),
        ("Folders", document.summary.dir_count.to_string()),
        ("Errors", document.summary.error_count.to_string()),
        ("Scan time", format!("{:.1} s", document.summary.duration_ms as f64 / 1000.0)),
    ];
    for (label, value) in cards {
        out.push_str(&format!(
            "<div class=\"card\"><div class=\"label\">{label}</div><div class=\"value\">{}</div></div>\n",
            html_escape(&value)
        ));
    }
    out.push_str("</div>\n");

    out.push_str("<h2>Categories</h2><table><tr><th>Category</th><th class=\"num\">Files</th><th class=\"num\">Size</th></tr>\n");
    for c in &document.categories {
        out.push_str(&format!(
            "<tr><td>{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr>\n",
            html_escape(&c.category),
            c.count,
            format_bytes(c.size)
        ));
    }
    out.push_str("</table>\n");

    out.push_str("<h2>Top folders</h2><table><tr><th>Path</th><th class=\"num\">Files</th><th class=\"num\">Size</th></tr>\n");
    for f in &document.top_folders {
        out.push_str(&format!(
            "<tr><td>{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td></tr>\n",
            html_escape(&f.path),
            f.file_count,
            format_bytes(f.size)
        ));
    }
    out.push_str("</table>\n");

    out.push_str("<h2>Largest files</h2><table><tr><th>Path</th><th>Category</th><th class=\"num\">Size</th></tr>\n");
    for f in &document.largest_files {
        out.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td class=\"num\">{}</td></tr>\n",
            html_escape(&f.path),
            f.category.label(),
            format_bytes(f.size)
        ));
    }
    out.push_str("</table>\n");

    if let Some(dup) = &document.duplicates {
        out.push_str(&format!(
            "<h2>Duplicate files</h2><p>{} groups, {} reclaimable across {} candidate files.</p>\n",
            dup.groups.len(),
            format_bytes(dup.total_wasted_bytes),
            dup.candidates
        ));
        out.push_str("<table><tr><th>Hash</th><th class=\"num\">Copies</th><th class=\"num\">Wasted</th><th>Paths</th></tr>\n");
        for g in &dup.groups {
            let paths: Vec<String> = g.paths.iter().map(|p| html_escape(p)).collect();
            out.push_str(&format!(
                "<tr><td>{}</td><td class=\"num\">{}</td><td class=\"num\">{}</td><td>{}</td></tr>\n",
                &g.hash[..12.min(g.hash.len())],
                g.paths.len(),
                format_bytes(g.wasted_bytes),
                paths.join("<br>")
            ));
        }
        out.push_str("</table>\n");
    }

    if !document.errors.is_empty() {
        out.push_str("<h2>Errors</h2><table><tr><th>Path</th><th>Message</th></tr>\n");
        for e in &document.errors {
            out.push_str(&format!(
                "<tr><td>{}</td><td>{}</td></tr>\n",
                html_escape(&e.path),
                html_escape(&e.message)
            ));
        }
        out.push_str("</table>\n");
    }

    out.push_str("</body></html>\n");
    out
}

pub fn render_report(
    snapshot: &ScanSnapshot,
    duplicates: Option<&DuplicateReport>,
    format: ReportFormat,
) -> Result<String> {
    match format {
        ReportFormat::Csv => Ok(render_csv(snapshot)),
        ReportFormat::Json => {
            let document = build_document(snapshot, duplicates);
            Ok(serde_json::to_string_pretty(&document)?)
        }
        ReportFormat::Html => {
            let document = build_document(snapshot, duplicates);
            Ok(render_html(&document))
        }
    }
}

pub fn write_report(
    snapshot: &ScanSnapshot,
    duplicates: Option<&DuplicateReport>,
    format: ReportFormat,
    destination: &Path,
) -> Result<()> {
    let content = render_report(snapshot, duplicates, format)?;
    if let Some(parent) = destination.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(destination, content)?;
    Ok(())
}
