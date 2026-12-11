import { useEffect, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { Download, FolderOpen, HardDrive } from "lucide-react";
import type { DuplicateReport, NodeView, ReportFormat, ScanOverview } from "../types";
import {
  categoryColor,
  categoryLabel,
  formatBytes,
  formatDate,
  formatDuration,
  formatNumber,
  formatPercent,
  percentOf,
} from "../format";
import { api, errorText } from "../api";
import { Bar, EmptyState, Panel, StatCard } from "./Ui";

const FORMATS: { format: ReportFormat; label: string; description: string }[] = [
  { format: "html", label: "HTML", description: "Styled, shareable page" },
  { format: "json", label: "JSON", description: "Machine readable summary" },
  { format: "csv", label: "CSV", description: "Every file, one row each" },
];

export function Overview({
  overview,
  duplicates,
  onOpenErrors,
  onOpenFolder,
  onNotice,
}: {
  overview: ScanOverview | null;
  duplicates: DuplicateReport | null;
  onOpenErrors: () => void;
  onOpenFolder: (id: number) => void;
  onNotice: (kind: "error" | "info", text: string) => void;
}) {
  const [includeDuplicates, setIncludeDuplicates] = useState(false);
  const [exporting, setExporting] = useState<ReportFormat | null>(null);

  if (!overview) {
    return (
      <EmptyState
        icon={<HardDrive size={40} />}
        title="No scan yet"
        text="Pick a drive in the sidebar or choose a folder above, then start a scan to see where your space goes."
      />
    );
  }

  const totalCategoryBytes = overview.categories.reduce((acc, c) => acc + c.size, 0);

  const exportReport = async (format: ReportFormat) => {
    try {
      const destination = await save({
        defaultPath: `dyscora-report.${format}`,
        filters: [{ name: format.toUpperCase(), extensions: [format] }],
      });
      if (!destination) return;
      setExporting(format);
      const written = await api.exportReport(format, destination, includeDuplicates && duplicates !== null);
      onNotice("info", `Report saved to ${written}`);
    } catch (error) {
      onNotice("error", errorText(error));
    } finally {
      setExporting(null);
    }
  };

  return (
    <div className="stack">
      <div className="overview-head">
        <div>
          <h1>{overview.root}</h1>
          <p className="muted">
            Scanned {formatDate(overview.started_unix)} · {formatDuration(overview.duration_ms)}
            {overview.cancelled ? " · Cancelled, results are partial" : ""}
          </p>
        </div>
        <button type="button" className="ghost-button" onClick={() => revealItemInDir(overview.root)}>
          <FolderOpen size={16} />
          Reveal
        </button>
      </div>

      <div className="stat-grid">
        <StatCard label="Total size" value={formatBytes(overview.total_bytes)} />
        <StatCard label="Files" value={formatNumber(overview.file_count)} />
        <StatCard label="Folders" value={formatNumber(overview.dir_count)} />
        <StatCard
          label="Errors"
          value={formatNumber(overview.error_count)}
          hint={overview.error_count > 0 ? "Permission or access problems" : "None"}
        />
        <StatCard
          label="Links skipped"
          value={formatNumber(overview.skipped_links)}
          hint="Symlinks and junctions"
        />
      </div>

      <div className="grid-two">
        <Panel title="Space by type" subtitle="Share of scanned bytes per file category">
          <div className="stacked-bar" aria-hidden="true">
            {overview.categories
              .filter((c) => c.size > 0)
              .map((c) => (
                <div
                  key={c.category}
                  title={`${categoryLabel(c.category)}: ${formatBytes(c.size)}`}
                  style={{
                    width: `${percentOf(c.size, totalCategoryBytes)}%`,
                    background: categoryColor(c.category),
                  }}
                />
              ))}
          </div>
          <ul className="legend-list">
            {overview.categories.map((c) => (
              <li key={c.category}>
                <span className="swatch" style={{ background: categoryColor(c.category) }} />
                <span className="legend-name">{categoryLabel(c.category)}</span>
                <span className="muted small">{formatNumber(c.count)} files</span>
                <span className="legend-size">{formatBytes(c.size)}</span>
                <span className="legend-percent">{formatPercent(c.size, totalCategoryBytes)}</span>
              </li>
            ))}
          </ul>
        </Panel>

        <Panel
          title="Largest folders"
          subtitle="Direct children of the scanned root, by total size"
          actions={
            overview.errors.length > 0 ? (
              <button type="button" className="ghost-button" onClick={onOpenErrors}>
                View {formatNumber(overview.error_count)} errors
              </button>
            ) : null
          }
        >
          <TopFolders scanKey={`${overview.started_unix}-${overview.root}`} onOpenFolder={onOpenFolder} />
        </Panel>
      </div>

      <Panel
        title="Reports"
        subtitle="Export this scan. Files are written only where you choose."
        actions={
          <label className="checkbox">
            <input
              type="checkbox"
              checked={includeDuplicates}
              disabled={duplicates === null}
              onChange={(event) => setIncludeDuplicates(event.target.checked)}
            />
            Include duplicate results
          </label>
        }
      >
        <div className="report-grid">
          {FORMATS.map((item) => (
            <button
              key={item.format}
              type="button"
              className="report-card"
              disabled={exporting !== null}
              onClick={() => exportReport(item.format)}
            >
              <Download size={18} />
              <span className="report-title">{item.label}</span>
              <span className="muted small">{item.description}</span>
              {exporting === item.format ? <span className="small">Saving…</span> : null}
            </button>
          ))}
        </div>
      </Panel>
    </div>
  );
}

function TopFolders({ scanKey, onOpenFolder }: { scanKey: string; onOpenFolder: (id: number) => void }) {
  const [folders, setFolders] = useState<NodeView[] | null>(null);
  const [failed, setFailed] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    setFolders(null);
    api
      .getChildren(0, 200)
      .then((children) => {
        if (active) setFolders(children.filter((child) => child.is_dir).slice(0, 12));
      })
      .catch((error) => {
        if (active) setFailed(errorText(error));
      });
    return () => {
      active = false;
    };
  }, [scanKey]);

  if (failed) return <p className="muted">{failed}</p>;
  if (folders === null) return <p className="muted">Loading folders…</p>;
  if (folders.length === 0) return <p className="muted">This location has no subfolders.</p>;

  const largest = folders[0].size;
  return (
    <ul className="folder-list">
      {folders.map((folder) => (
        <li key={folder.id}>
          <button type="button" className="folder-row" onClick={() => onOpenFolder(folder.id)}>
            <span className="folder-name" title={folder.path}>{folder.name}</span>
            <span className="muted small">{formatNumber(folder.file_count)} files</span>
            <span className="folder-size">{formatBytes(folder.size)}</span>
          </button>
          <Bar percent={percentOf(folder.size, largest)} color="var(--accent)" />
        </li>
      ))}
    </ul>
  );
}
