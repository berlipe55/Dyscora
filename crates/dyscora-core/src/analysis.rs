use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Video,
    Audio,
    Image,
    Document,
    Archive,
    Code,
    Executable,
    Data,
    System,
    Other,
}

impl Category {
    pub const ALL: [Category; 10] = [
        Category::Video,
        Category::Audio,
        Category::Image,
        Category::Document,
        Category::Archive,
        Category::Code,
        Category::Executable,
        Category::Data,
        Category::System,
        Category::Other,
    ];

    pub fn from_extension(extension: &str) -> Self {
        match extension.to_ascii_lowercase().as_str() {
            "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg" => {
                Category::Video
            }
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "m4a" | "wma" | "opus" => Category::Audio,
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp" | "heic" | "svg"
            | "ico" | "raw" | "psd" => Category::Image,
            "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "md" | "odt"
            | "rtf" | "epub" => Category::Document,
            "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "iso" | "cab" => Category::Archive,
            "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "java" | "c" | "cpp" | "h" | "hpp"
            | "cs" | "go" | "html" | "css" | "json" | "toml" | "yaml" | "yml" | "xml" | "sh"
            | "bat" | "ps1" => Category::Code,
            "exe" | "msi" | "dll" | "msix" | "appx" => Category::Executable,
            "db" | "sqlite" | "mdb" | "csv" | "parquet" | "bin" | "dat" => Category::Data,
            "log" | "tmp" | "cache" | "dmp" | "etl" | "evtx" | "pf" | "sys" => Category::System,
            _ => Category::Other,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Category::Video => "Video",
            Category::Audio => "Audio",
            Category::Image => "Images",
            Category::Document => "Documents",
            Category::Archive => "Archives",
            Category::Code => "Code",
            Category::Executable => "Executables",
            Category::Data => "Data",
            Category::System => "System",
            Category::Other => "Other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionStat {
    pub extension: String,
    pub category: Category,
    pub count: u64,
    pub size: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CategoryStat {
    pub category: Category,
    pub count: u64,
    pub size: u64,
}

#[derive(Debug, Default)]
pub struct Accumulator {
    extensions: HashMap<String, (Category, u64, u64)>,
    categories: HashMap<Category, (u64, u64)>,
}

impl Accumulator {
    pub fn record(&mut self, extension: &str, size: u64) -> Category {
        let key = if extension.is_empty() {
            String::from("(none)")
        } else {
            extension.to_ascii_lowercase()
        };
        let category = if extension.is_empty() {
            Category::Other
        } else {
            Category::from_extension(extension)
        };
        let ext_entry = self.extensions.entry(key).or_insert((category, 0, 0));
        ext_entry.1 += 1;
        ext_entry.2 += size;
        let cat_entry = self.categories.entry(category).or_insert((0, 0));
        cat_entry.0 += 1;
        cat_entry.1 += size;
        category
    }

    pub fn into_stats(self, extension_limit: usize) -> (Vec<ExtensionStat>, Vec<CategoryStat>) {
        let mut extensions: Vec<ExtensionStat> = self
            .extensions
            .into_iter()
            .map(|(extension, (category, count, size))| ExtensionStat {
                extension,
                category,
                count,
                size,
            })
            .collect();
        extensions.sort_by(|a, b| b.size.cmp(&a.size).then_with(|| a.extension.cmp(&b.extension)));
        extensions.truncate(extension_limit);

        let mut categories: Vec<CategoryStat> = Category::ALL
            .iter()
            .map(|&category| {
                let (count, size) = self.categories.get(&category).copied().unwrap_or((0, 0));
                CategoryStat {
                    category,
                    count,
                    size,
                }
            })
            .collect();
        categories.sort_by_key(|c| std::cmp::Reverse(c.size));
        (extensions, categories)
    }
}

pub fn extension_of(name: &str) -> &str {
    match name.rfind('.') {
        Some(idx) if idx > 0 && idx + 1 < name.len() => &name[idx + 1..],
        _ => "",
    }
}
