import { useMemo, useState } from "react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { FileSearch, Layers } from "lucide-react";
import type { Category, ScanOverview } from "../types";
import {
  baseName,
  categoryColor,
  categoryLabel,
  formatBytes,
  formatDate,
  formatNumber,
  formatPercent,
} from "../format";
import { Bar, EmptyState, Panel } from "./Ui";

const ALL = "all" as const;

export function FileInsights({ overview }: { overview: ScanOverview | null }) {
  const [categoryFilter, setCategoryFilter] = useState<Category | typeof ALL>(ALL);
  const [extensionQuery, setExtensionQuery] = useState("");

  const extensions = useMemo(() => {
    if (!overview) return [];
    const needle = extensionQuery.trim().toLowerCase();
    return overview.extensions
      .filter((item) => categoryFilter === ALL || item.category === categoryFilter)
      .filter((item) => needle === "" || item.extension.includes(needle));
  }, [overview, categoryFilter, extensionQuery]);

  if (!overview) {
    return (
      <EmptyState
        icon={<Layers size={40} />}
        title="No file data yet"
        text="Run a scan to see the largest files and the space used by each file type."
      />
    );
  }

  const maxExtension = extensions.reduce((acc, item) => Math.max(acc, item.size), 0);
  const largest = overview.largest_files;
  const maxLargest = largest[0]?.size ?? 0;

  return (
    <div className="stack">
      <Panel
        title="Largest files"
        subtitle={`Top ${formatNumber(largest.length)} files in this scan`}
      >
        {largest.length === 0 ? (
          <EmptyState icon={<FileSearch size={36} />} title="No files" text="The scanned location contains no readable files." />
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th>File</th>
                <th>Type</th>
                <th>Modified</th>
                <th className="num">Size</th>
                <th aria-label="Actions" />
              </tr>
            </thead>
            <tbody>
              {largest.map((file) => (
                <tr key={file.path}>
                  <td>
                    <div className="file-cell">
                      <span className="file-name">{baseName(file.path)}</span>
                      <span className="muted small path-ellipsis" title={file.path}>{file.path}</span>
                      <Bar percent={maxLargest > 0 ? (file.size / maxLargest) * 100 : 0} color={categoryColor(file.category)} />
                    </div>
                  </td>
                  <td>
                    <span className="chip" style={{ borderColor: categoryColor(file.category), color: categoryColor(file.category) }}>
                      {categoryLabel(file.category)}
                    </span>
                  </td>
                  <td className="muted small">{formatDate(file.modified)}</td>
                  <td className="num">{formatBytes(file.size)}</td>
                  <td>
                    <button type="button" className="small-button" onClick={() => revealItemInDir(file.path)}>
                      Show
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Panel>

      <Panel
        title="File extensions"
        subtitle="Space used per extension across the whole scan"
        actions={
          <div className="panel-filters">
            <select
              value={categoryFilter}
              onChange={(event) => setCategoryFilter(event.target.value as Category | typeof ALL)}
              aria-label="Filter by category"
            >
              <option value={ALL}>All categories</option>
              {overview.categories.map((c) => (
                <option key={c.category} value={c.category}>
                  {categoryLabel(c.category)}
                </option>
              ))}
            </select>
            <input
              type="search"
              placeholder="Filter extension"
              value={extensionQuery}
              onChange={(event) => setExtensionQuery(event.target.value)}
              aria-label="Filter extension"
            />
          </div>
        }
      >
        {extensions.length === 0 ? (
          <p className="muted">No extensions match the current filter.</p>
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th>Extension</th>
                <th>Category</th>
                <th className="num">Files</th>
                <th className="num">Size</th>
                <th className="num">Share</th>
                <th className="extension-bar-col" />
              </tr>
            </thead>
            <tbody>
              {extensions.map((item) => (
                <tr key={`${item.extension}-${item.category}`}>
                  <td className="mono">.{item.extension}</td>
                  <td>{categoryLabel(item.category)}</td>
                  <td className="num">{formatNumber(item.count)}</td>
                  <td className="num">{formatBytes(item.size)}</td>
                  <td className="num">{formatPercent(item.size, overview.total_bytes)}</td>
                  <td className="extension-bar-col">
                    <Bar percent={maxExtension > 0 ? (item.size / maxExtension) * 100 : 0} color={categoryColor(item.category)} />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Panel>
    </div>
  );
}
