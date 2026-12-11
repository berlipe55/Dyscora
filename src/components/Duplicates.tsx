import { useState } from "react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { Copy, Square, Play } from "lucide-react";
import type { DuplicateReport } from "../types";
import { api, errorText } from "../api";
import { formatBytes, formatNumber } from "../format";
import { EmptyState, Panel, StatCard } from "./Ui";

const MIN_SIZE_CHOICES: { label: string; bytes: number }[] = [
  { label: "1 byte and up", bytes: 1 },
  { label: "1 KB and up", bytes: 1024 },
  { label: "1 MB and up", bytes: 1024 * 1024 },
  { label: "100 MB and up", bytes: 100 * 1024 * 1024 },
];

export function Duplicates({
  hasScan,
  report,
  onReport,
  onError,
}: {
  hasScan: boolean;
  report: DuplicateReport | null;
  onReport: (report: DuplicateReport) => void;
  onError: (text: string) => void;
}) {
  const [minSize, setMinSize] = useState(MIN_SIZE_CHOICES[2].bytes);
  const [running, setRunning] = useState(false);

  if (!hasScan) {
    return (
      <EmptyState
        icon={<Copy size={40} />}
        title="Scan first"
        text="Duplicate detection works on a finished scan. Hashing uses BLAKE3 with a partial-hash pre-check, so only likely matches are read in full."
      />
    );
  }

  const run = async () => {
    setRunning(true);
    try {
      onReport(await api.findDuplicates(minSize));
    } catch (error) {
      onError(errorText(error));
    } finally {
      setRunning(false);
    }
  };

  const cancel = async () => {
    try {
      await api.cancelDuplicates();
    } catch (error) {
      onError(errorText(error));
    }
  };

  return (
    <div className="stack">
      <Panel
        title="Duplicate files"
        subtitle="Files with identical content. Dyscora only reports them and never deletes anything."
        actions={
          <div className="panel-filters">
            <select
              value={minSize}
              onChange={(event) => setMinSize(Number(event.target.value))}
              disabled={running}
              aria-label="Minimum file size"
            >
              {MIN_SIZE_CHOICES.map((choice) => (
                <option key={choice.bytes} value={choice.bytes}>
                  {choice.label}
                </option>
              ))}
            </select>
            {running ? (
              <button type="button" className="danger-button" onClick={cancel}>
                <Square size={15} />
                Stop
              </button>
            ) : (
              <button type="button" className="primary-button" onClick={run}>
                <Play size={15} />
                Find duplicates
              </button>
            )}
          </div>
        }
      >
        {running ? <p className="muted">Hashing candidate files. This can take a while on large drives.</p> : null}
        {!running && report === null ? (
          <p className="muted">Run the search to list identical files and the space you could reclaim.</p>
        ) : null}
      </Panel>

      {report !== null && !running ? (
        <>
          <div className="stat-grid">
            <StatCard label="Duplicate groups" value={formatNumber(report.groups.length)} />
            <StatCard label="Reclaimable" value={formatBytes(report.total_wasted_bytes)} hint="Space beyond one copy per group" />
            <StatCard label="Candidates checked" value={formatNumber(report.candidates)} hint="Files sharing a size" />
            <StatCard label="Read errors" value={formatNumber(report.errors.length)} />
          </div>

          {report.cancelled ? <p className="notice notice-info">The search was stopped early, so results are partial.</p> : null}

          {report.groups.length === 0 ? (
            <p className="muted">No duplicate files were found at this size threshold.</p>
          ) : (
            report.groups.map((group) => (
              <Panel
                key={group.hash}
                title={`${group.paths.length} identical copies · ${formatBytes(group.size)} each`}
                subtitle={`Reclaimable ${formatBytes(group.wasted_bytes)} · hash ${group.hash.slice(0, 16)}`}
              >
                <ul className="path-list">
                  {group.paths.map((path) => (
                    <li key={path}>
                      <span className="path-ellipsis mono small" title={path}>{path}</span>
                      <button type="button" className="small-button" onClick={() => revealItemInDir(path)}>
                        Show
                      </button>
                    </li>
                  ))}
                </ul>
              </Panel>
            ))
          )}

          {report.errors.length > 0 ? (
            <Panel title="Files that could not be read">
              <ul className="path-list">
                {report.errors.slice(0, 200).map((item) => (
                  <li key={item.path}>
                    <span className="path-ellipsis mono small" title={item.path}>{item.path}</span>
                    <span className="muted small">{item.message}</span>
                  </li>
                ))}
              </ul>
            </Panel>
          ) : null}
        </>
      ) : null}
    </div>
  );
}
