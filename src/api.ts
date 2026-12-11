import { invoke } from "@tauri-apps/api/core";
import type {
  DriveInfo,
  DuplicateReport,
  HistoryEntry,
  NodeView,
  ReportFormat,
  ScanOverview,
} from "./types";

export const api = {
  listDrives: () => invoke<DriveInfo[]>("list_drives"),
  startScan: (path: string, followSymlinks: boolean, maxDepth: number | null) =>
    invoke<void>("start_scan", { path, followSymlinks, maxDepth }),
  cancelScan: () => invoke<boolean>("cancel_scan"),
  getOverview: () => invoke<ScanOverview | null>("get_overview"),
  getChildren: (nodeId: number, limit?: number) =>
    invoke<NodeView[]>("get_children", { nodeId, limit }),
  getBreadcrumbs: (nodeId: number) => invoke<NodeView[]>("get_breadcrumbs", { nodeId }),
  searchNodes: (query: string, limit?: number) =>
    invoke<NodeView[]>("search_nodes", { query, limit }),
  findDuplicates: (minSize: number) => invoke<DuplicateReport>("find_duplicates", { minSize }),
  cancelDuplicates: () => invoke<boolean>("cancel_duplicates"),
  exportReport: (format: ReportFormat, destination: string, includeDuplicates: boolean) =>
    invoke<string>("export_report", { format, destination, includeDuplicates }),
  historyList: () => invoke<HistoryEntry[]>("history_list"),
  historyClear: () => invoke<void>("history_clear"),
};

export function errorText(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  return String(error);
}
