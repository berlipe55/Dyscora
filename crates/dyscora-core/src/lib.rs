pub mod analysis;
pub mod duplicates;
pub mod error;
pub mod history;
pub mod model;
pub mod report;
pub mod scanner;

#[cfg(windows)]
pub mod drives;

pub use analysis::{Category, CategoryStat, ExtensionStat};
pub use duplicates::{find_duplicates, DuplicateGroup, DuplicateReport};
pub use error::{CoreError, Result};
pub use history::{HistoryEntry, ScanHistory};
pub use model::{FileEntry, Node, ScanError, ScanProgress, ScanSnapshot};
pub use report::{render_report, write_report, ReportFormat};
pub use scanner::{scan, ScanOptions};
