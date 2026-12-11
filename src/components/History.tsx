import { useEffect, useState } from "react";
import { History as HistoryIcon, RotateCw, Trash2 } from "lucide-react";
import type { HistoryEntry } from "../types";
import { api, errorText } from "../api";
import { formatBytes, formatDate, formatDuration, formatNumber } from "../format";
import { EmptyState, Panel } from "./Ui";

export function History({
  version,
  scanning,
  onRescan,
  onError,
}: {
  version: number;
  scanning: boolean;
  onRescan: (root: string) => void;
  onError: (text: string) => void;
}) {
  const [entries, setEntries] = useState<HistoryEntry[] | null>(null);
  const [confirming, setConfirming] = useState(false);

  useEffect(() => {
    let active = true;
    api
      .historyList()
      .then((list) => {
        if (active) setEntries(list);
      })
      .catch((error) => {
        if (active) onError(errorText(error));
      });
    return () => {
      active = false;
    };
  }, [version, onError]);

  const clear = async () => {
    try {
      await api.historyClear();
      setEntries([]);
      setConfirming(false);
    } catch (error) {
      onError(errorText(error));
    }
  };

  if (entries === null) {
    return <p className="muted">Loading scan history…</p>;
  }

  if (entries.length === 0) {
    return (
      <EmptyState
        icon={<HistoryIcon size={40} />}
        title="No scans recorded"
        text="Every completed or cancelled scan is listed here so you can compare runs and repeat them quickly."
      />
    );
  }

  return (
    <Panel
      title="Scan history"
      subtitle={`The ${formatNumber(entries.length)} most recent scans on this computer, stored locally`}
      actions={
        confirming ? (
          <div className="panel-filters">
            <span className="small">Delete all history?</span>
            <button type="button" className="danger-button" onClick={clear}>
              Yes, delete
            </button>
            <button type="button" className="ghost-button" onClick={() => setConfirming(false)}>
              Keep
            </button>
          </div>
        ) : (
          <button type="button" className="ghost-button" onClick={() => setConfirming(true)}>
            <Trash2 size={15} />
            Clear history
          </button>
        )
      }
    >
      <table className="data-table">
        <thead>
          <tr>
            <th>Location</th>
            <th>When</th>
            <th className="num">Size</th>
            <th className="num">Files</th>
            <th className="num">Duration</th>
            <th>Status</th>
            <th aria-label="Actions" />
          </tr>
        </thead>
        <tbody>
          {entries.map((entry) => (
            <tr key={entry.id}>
              <td className="mono">{entry.root}</td>
              <td className="muted small">{formatDate(entry.started_unix)}</td>
              <td className="num">{formatBytes(entry.total_bytes)}</td>
              <td className="num">{formatNumber(entry.file_count)}</td>
              <td className="num">{formatDuration(entry.duration_ms)}</td>
              <td>
                <span className={`chip ${entry.cancelled ? "chip-warn" : "chip-ok"}`}>
                  {entry.cancelled ? "Cancelled" : "Complete"}
                </span>
                {entry.error_count > 0 ? <span className="muted small"> · {entry.error_count} errors</span> : null}
              </td>
              <td>
                <button type="button" className="small-button" disabled={scanning} onClick={() => onRescan(entry.root)}>
                  <RotateCw size={13} />
                  Scan again
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </Panel>
  );
}
