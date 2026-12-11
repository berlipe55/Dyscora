export type Category =
  | "video"
  | "audio"
  | "image"
  | "document"
  | "archive"
  | "code"
  | "executable"
  | "data"
  | "system"
  | "other";

export type DriveKind = "fixed" | "removable" | "network" | "optical" | "ram" | "unknown";

export type ReportFormat = "csv" | "json" | "html";

export interface DriveInfo {
  letter: string;
  root: string;
  kind: DriveKind;
  total_bytes: number;
  free_bytes: number;
  used_bytes: number;
}

export interface ScanProgress {
  files: number;
  dirs: number;
  bytes: number;
  errors: number;
  current_path: string;
}

export interface ScanError {
  path: string;
  message: string;
}

export interface ExtensionStat {
  extension: string;
  category: Category;
  count: number;
  size: number;
}

export interface CategoryStat {
  category: Category;
  count: number;
  size: number;
}

export interface FileEntry {
  path: string;
  size: number;
  modified: number | null;
  category: Category;
}

export interface ScanOverview {
  root: string;
  total_bytes: number;
  file_count: number;
  dir_count: number;
  skipped_links: number;
  error_count: number;
  errors: ScanError[];
  cancelled: boolean;
  started_unix: number;
  duration_ms: number;
  extensions: ExtensionStat[];
  categories: CategoryStat[];
  largest_files: FileEntry[];
}

export interface ScanFinished {
  overview: ScanOverview;
  history_error: string | null;
}

export interface NodeView {
  id: number;
  parent: number | null;
  name: string;
  path: string;
  is_dir: boolean;
  size: number;
  file_count: number;
  child_count: number;
  modified: number | null;
  category: Category | null;
}

export interface DuplicateGroup {
  hash: string;
  size: number;
  paths: string[];
  wasted_bytes: number;
}

export interface DuplicateReport {
  groups: DuplicateGroup[];
  candidates: number;
  total_wasted_bytes: number;
  errors: ScanError[];
  cancelled: boolean;
}

export interface HistoryEntry {
  id: string;
  root: string;
  started_unix: number;
  duration_ms: number;
  total_bytes: number;
  file_count: number;
  dir_count: number;
  error_count: number;
  cancelled: boolean;
}

export type View = "overview" | "explorer" | "files" | "duplicates" | "history";
