import { FolderOpen, Play, Square } from "lucide-react";
import type { ScanProgress } from "../types";
import { formatBytes, formatNumber } from "../format";
import { open } from "@tauri-apps/plugin-dialog";

export interface ScanOptionsState {
  followSymlinks: boolean;
  maxDepth: number | null;
}

const DEPTH_CHOICES: { label: string; value: number | null }[] = [
  { label: "Unlimited depth", value: null },
  { label: "Depth 3", value: 3 },
  { label: "Depth 6", value: 6 },
  { label: "Depth 10", value: 10 },
];

export function ScanBar({
  path,
  onPathChange,
  scanning,
  progress,
  options,
  onOptionsChange,
  onStart,
  onCancel,
}: {
  path: string;
  onPathChange: (value: string) => void;
  scanning: boolean;
  progress: ScanProgress | null;
  options: ScanOptionsState;
  onOptionsChange: (next: ScanOptionsState) => void;
  onStart: (path: string) => void;
  onCancel: () => void;
}) {
  const browse = async () => {
    const selected = await open({ directory: true, multiple: false, title: "Choose a folder to analyze" });
    if (typeof selected === "string") {
      onPathChange(selected);
    }
  };

  return (
    <div className="scan-bar">
      <div className="scan-row">
        <div className="path-input">
          <input
            type="text"
            value={path}
            placeholder="Folder or drive to analyze, for example C:\\"
            onChange={(event) => onPathChange(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === "Enter" && path.trim() && !scanning) onStart(path.trim());
            }}
            disabled={scanning}
            aria-label="Path to analyze"
          />
          <button type="button" className="ghost-button" onClick={browse} disabled={scanning}>
            <FolderOpen size={16} />
            Browse
          </button>
        </div>

        {scanning ? (
          <button type="button" className="danger-button" onClick={onCancel}>
            <Square size={15} />
            Cancel scan
          </button>
        ) : (
          <button
            type="button"
            className="primary-button"
            disabled={!path.trim()}
            onClick={() => onStart(path.trim())}
          >
            <Play size={15} />
            Start scan
          </button>
        )}
      </div>

      <div className="scan-options">
        <label className="checkbox">
          <input
            type="checkbox"
            checked={options.followSymlinks}
            disabled={scanning}
            onChange={(event) => onOptionsChange({ ...options, followSymlinks: event.target.checked })}
          />
          Follow symbolic links
        </label>
        <label className="select-label">
          Depth
          <select
            value={options.maxDepth ?? "unlimited"}
            disabled={scanning}
            onChange={(event) =>
              onOptionsChange({
                ...options,
                maxDepth: event.target.value === "unlimited" ? null : Number(event.target.value),
              })
            }
          >
            {DEPTH_CHOICES.map((choice) => (
              <option key={choice.label} value={choice.value ?? "unlimited"}>
                {choice.label}
              </option>
            ))}
          </select>
        </label>
      </div>

      {scanning ? (
        <div className="progress">
          <div className="progress-track">
            <div className="progress-indeterminate" />
          </div>
          <div className="progress-stats">
            <span>{formatNumber(progress?.files ?? 0)} files</span>
            <span>{formatNumber(progress?.dirs ?? 0)} folders</span>
            <span>{formatBytes(progress?.bytes ?? 0)} scanned</span>
            <span>{formatNumber(progress?.errors ?? 0)} errors</span>
          </div>
          <div className="progress-path" title={progress?.current_path ?? ""}>
            {progress?.current_path || "Preparing scan…"}
          </div>
        </div>
      ) : null}
    </div>
  );
}
