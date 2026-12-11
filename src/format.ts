import type { Category } from "./types";

const UNITS = ["B", "KB", "MB", "GB", "TB", "PB"];

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  if (unit === 0) return `${bytes} B`;
  const digits = value >= 100 ? 0 : value >= 10 ? 1 : 2;
  return `${value.toFixed(digits)} ${UNITS[unit]}`;
}

export function formatNumber(value: number): string {
  return value.toLocaleString();
}

export function formatDate(unix: number | null): string {
  if (unix === null) return "—";
  return new Date(unix * 1000).toLocaleString();
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${ms} ms`;
  const seconds = ms / 1000;
  if (seconds < 60) return `${seconds.toFixed(1)} s`;
  const minutes = Math.floor(seconds / 60);
  const rest = Math.round(seconds % 60);
  return `${minutes} min ${rest} s`;
}

export function percentOf(part: number, total: number): number {
  return total > 0 ? (part / total) * 100 : 0;
}

export function formatPercent(part: number, total: number): string {
  return `${percentOf(part, total).toFixed(1)}%`;
}

const CATEGORY_LABELS: Record<Category, string> = {
  video: "Video",
  audio: "Audio",
  image: "Images",
  document: "Documents",
  archive: "Archives",
  code: "Code",
  executable: "Executables",
  data: "Data",
  system: "System",
  other: "Other",
};

export function categoryLabel(category: Category | null): string {
  return category ? CATEGORY_LABELS[category] : "Folder";
}

export const CATEGORY_COLORS: Record<Category, string> = {
  video: "#8b5cf6",
  audio: "#ec4899",
  image: "#14b8a6",
  document: "#3b82f6",
  archive: "#f59e0b",
  code: "#22c55e",
  executable: "#ef4444",
  data: "#06b6d4",
  system: "#64748b",
  other: "#94a3b8",
};

export function categoryColor(category: Category | null): string {
  return category ? CATEGORY_COLORS[category] : "#2f6fe4";
}

export function baseName(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts.length > 0 ? parts[parts.length - 1] : path;
}
