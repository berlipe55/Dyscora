import {
  Copy,
  Files,
  FolderTree,
  Gauge,
  History as HistoryIcon,
  HardDrive,
  Moon,
  Sun,
  Usb,
  Wifi,
  Disc3,
  MemoryStick,
  CircleHelp,
} from "lucide-react";
import type { ReactNode } from "react";
import type { DriveInfo, DriveKind, View } from "../types";
import { formatBytes, formatPercent } from "../format";
import { Bar } from "./Ui";

const NAV_ITEMS: { view: View; label: string; icon: ReactNode }[] = [
  { view: "overview", label: "Overview", icon: <Gauge size={18} /> },
  { view: "explorer", label: "Explorer", icon: <FolderTree size={18} /> },
  { view: "files", label: "Files & types", icon: <Files size={18} /> },
  { view: "duplicates", label: "Duplicates", icon: <Copy size={18} /> },
  { view: "history", label: "History", icon: <HistoryIcon size={18} /> },
];

function driveIcon(kind: DriveKind): ReactNode {
  switch (kind) {
    case "removable":
      return <Usb size={16} />;
    case "network":
      return <Wifi size={16} />;
    case "optical":
      return <Disc3 size={16} />;
    case "ram":
      return <MemoryStick size={16} />;
    case "fixed":
      return <HardDrive size={16} />;
    default:
      return <CircleHelp size={16} />;
  }
}

export function Sidebar({
  view,
  onView,
  drives,
  scanning,
  activeRoot,
  onScanDrive,
  theme,
  onToggleTheme,
}: {
  view: View;
  onView: (view: View) => void;
  drives: DriveInfo[];
  scanning: boolean;
  activeRoot: string | null;
  onScanDrive: (root: string) => void;
  theme: "dark" | "light";
  onToggleTheme: () => void;
}) {
  return (
    <aside className="sidebar">
      <div className="brand">
        <img src="/logo.png" alt="" width={36} height={36} />
        <div>
          <div className="brand-name">Dyscora</div>
          <div className="brand-sub">Disk analyzer</div>
        </div>
      </div>

      <nav className="nav" aria-label="Main">
        {NAV_ITEMS.map((item) => (
          <button
            key={item.view}
            type="button"
            className={`nav-item ${view === item.view ? "active" : ""}`}
            onClick={() => onView(item.view)}
          >
            {item.icon}
            <span>{item.label}</span>
          </button>
        ))}
      </nav>

      <div className="sidebar-section">
        <span className="section-label">Drives</span>
        {drives.length === 0 ? <p className="muted small">No drives detected.</p> : null}
        {drives.map((drive) => (
          <div key={drive.root} className={`drive-card ${activeRoot === drive.root ? "active" : ""}`}>
            <div className="drive-head">
              <span className="drive-icon">{driveIcon(drive.kind)}</span>
              <span className="drive-name">{drive.letter}: {drive.kind}</span>
              <button
                type="button"
                className="small-button"
                disabled={scanning}
                onClick={() => onScanDrive(drive.root)}
              >
                Scan
              </button>
            </div>
            <Bar
              percent={drive.total_bytes > 0 ? (drive.used_bytes / drive.total_bytes) * 100 : 0}
              color="var(--accent)"
            />
            <div className="drive-meta">
              {formatBytes(drive.used_bytes)} of {formatBytes(drive.total_bytes)} used ·{" "}
              {formatPercent(drive.used_bytes, drive.total_bytes)}
            </div>
          </div>
        ))}
      </div>

      <div className="sidebar-footer">
        <button type="button" className="theme-toggle" onClick={onToggleTheme}>
          {theme === "dark" ? <Sun size={16} /> : <Moon size={16} />}
          <span>{theme === "dark" ? "Light theme" : "Dark theme"}</span>
        </button>
        <span className="muted small">v1.0.0 · MIT</span>
      </div>
    </aside>
  );
}
