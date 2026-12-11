import { useEffect, useMemo, useState } from "react";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { ChevronRight, File, Folder, FolderOpen, Search, ArrowUp } from "lucide-react";
import type { NodeView } from "../types";
import { api, errorText } from "../api";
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
import { Treemap } from "./Treemap";

type SortKey = "size" | "name" | "files";

export function Explorer({
  trail,
  children,
  currentId,
  onNavigate,
  onError,
  hasScan,
}: {
  trail: NodeView[];
  children: NodeView[];
  currentId: number;
  onNavigate: (id: number) => void;
  onError: (text: string) => void;
  hasScan: boolean;
}) {
  const [selected, setSelected] = useState<NodeView | null>(null);
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<NodeView[] | null>(null);
  const [sort, setSort] = useState<SortKey>("size");

  useEffect(() => {
    setSelected(null);
  }, [currentId]);

  useEffect(() => {
    const needle = query.trim();
    if (needle.length < 2) {
      setResults(null);
      return;
    }
    let active = true;
    const timer = window.setTimeout(() => {
      api
        .searchNodes(needle, 300)
        .then((found) => {
          if (active) setResults(found);
        })
        .catch((error) => {
          if (active) onError(errorText(error));
        });
    }, 250);
    return () => {
      active = false;
      window.clearTimeout(timer);
    };
  }, [query, onError]);

  const parentId = trail.length > 1 ? trail[trail.length - 2].id : null;
  const current = trail[trail.length - 1];

  const sortedChildren = useMemo(() => {
    const items = [...children];
    if (sort === "name") items.sort((a, b) => a.name.localeCompare(b.name));
    if (sort === "files") items.sort((a, b) => b.file_count - a.file_count);
    if (sort === "size") items.sort((a, b) => b.size - a.size);
    return items;
  }, [children, sort]);

  const maxSize = children.reduce((acc, child) => Math.max(acc, child.size), 0);
  const folderTotal = current?.size ?? 0;

  const openResult = (node: NodeView) => {
    setQuery("");
    setResults(null);
    if (node.is_dir) {
      onNavigate(node.id);
      return;
    }
    if (node.parent !== null) onNavigate(node.parent);
    setSelected(node);
  };

  const activate = (node: NodeView) => {
    if (node.is_dir) {
      onNavigate(node.id);
    } else {
      setSelected(node);
    }
  };

  if (!hasScan || !current) {
    return (
      <EmptyState
        icon={<FolderOpen size={40} />}
        title="Nothing to explore yet"
        text="Run a scan first. The explorer lets you drill into folders with the treemap and the list."
      />
    );
  }

  return (
    <div className="explorer">
      <div className="explorer-toolbar">
        <nav className="breadcrumbs" aria-label="Current location">
          {parentId !== null ? (
            <button type="button" className="icon-button" onClick={() => onNavigate(parentId)} aria-label="Up one level">
              <ArrowUp size={16} />
            </button>
          ) : null}
          {trail.map((crumb, index) => (
            <span key={crumb.id} className="crumb">
              {index > 0 ? <ChevronRight size={14} /> : null}
              <button
                type="button"
                className={index === trail.length - 1 ? "crumb-current" : "crumb-link"}
                onClick={() => onNavigate(crumb.id)}
                title={crumb.path}
              >
                {crumb.name}
              </button>
            </span>
          ))}
        </nav>
        <div className="search-box">
          <Search size={16} />
          <input
            type="search"
            placeholder="Search names in this scan"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            aria-label="Search names in this scan"
          />
        </div>
      </div>

      {results !== null ? (
        <Panel title={`Results for “${query.trim()}”`} subtitle={`${results.length} matches, largest first`}>
          {results.length === 0 ? (
            <p className="muted">No names match this search.</p>
          ) : (
            <ul className="result-list">
              {results.map((node) => (
                <li key={node.id}>
                  <button type="button" className="result-row" onClick={() => openResult(node)}>
                    {node.is_dir ? <Folder size={16} /> : <File size={16} />}
                    <span className="result-name">{node.name}</span>
                    <span className="result-path muted small" title={node.path}>{node.path}</span>
                    <span className="folder-size">{formatBytes(node.size)}</span>
                  </button>
                </li>
              ))}
            </ul>
          )}
        </Panel>
      ) : (
        <div className="explorer-grid">
          <div className="explorer-main">
            <Panel
              title={current.name}
              subtitle={`${formatBytes(folderTotal)} · ${formatNumber(current.file_count)} files · ${formatNumber(children.length)} items`}
            >
              {children.length === 0 ? (
                <p className="muted">This folder is empty or contains only unreadable entries.</p>
              ) : (
                <Treemap items={children} onActivate={activate} onSelect={setSelected} selectedId={selected?.id ?? null} />
              )}
            </Panel>

            <Panel
              title="Contents"
              actions={
                <div className="segmented" role="group" aria-label="Sort order">
                  {(["size", "name", "files"] as SortKey[]).map((key) => (
                    <button
                      key={key}
                      type="button"
                      className={sort === key ? "active" : ""}
                      onClick={() => setSort(key)}
                    >
                      {key === "size" ? "Size" : key === "name" ? "Name" : "Files"}
                    </button>
                  ))}
                </div>
              }
            >
              <ul className="item-list">
                {sortedChildren.map((node) => (
                  <li key={node.id}>
                    <button
                      type="button"
                      className={`item-row ${selected?.id === node.id ? "selected" : ""}`}
                      onClick={() => activate(node)}
                      onDoubleClick={() => (node.is_dir ? onNavigate(node.id) : revealItemInDir(node.path))}
                    >
                      {node.is_dir ? (
                        <Folder size={16} className="item-icon folder" />
                      ) : (
                        <File size={16} className="item-icon" style={{ color: categoryColor(node.category) }} />
                      )}
                      <span className="item-name">{node.name}</span>
                      {node.is_dir ? (
                        <span className="muted small">{formatNumber(node.child_count)} items</span>
                      ) : (
                        <span className="muted small">{categoryLabel(node.category)}</span>
                      )}
                      <span className="item-bar">
                        <Bar percent={maxSize > 0 ? (node.size / maxSize) * 100 : 0} color={categoryColor(node.category)} />
                      </span>
                      <span className="folder-size">{formatBytes(node.size)}</span>
                      <span className="muted small item-share">{formatPercent(node.size, folderTotal)}</span>
                    </button>
                  </li>
                ))}
              </ul>
            </Panel>
          </div>

          <aside className="details">
            {selected ? (
              <div className="details-card">
                <span className="details-kind">{selected.is_dir ? "Folder" : categoryLabel(selected.category)}</span>
                <h3 title={selected.path}>{baseName(selected.path)}</h3>
                <p className="path-text">{selected.path}</p>
                <dl>
                  <dt>Size</dt>
                  <dd>{formatBytes(selected.size)}</dd>
                  <dt>Share of folder</dt>
                  <dd>{formatPercent(selected.size, folderTotal)}</dd>
                  {selected.is_dir ? (
                    <>
                      <dt>Files inside</dt>
                      <dd>{formatNumber(selected.file_count)}</dd>
                    </>
                  ) : null}
                  <dt>Modified</dt>
                  <dd>{formatDate(selected.modified)}</dd>
                </dl>
                <div className="details-actions">
                  {selected.is_dir ? (
                    <button type="button" className="primary-button" onClick={() => onNavigate(selected.id)}>
                      <FolderOpen size={15} />
                      Open folder
                    </button>
                  ) : null}
                  <button type="button" className="ghost-button" onClick={() => revealItemInDir(selected.path)}>
                    Show in Explorer
                  </button>
                </div>
              </div>
            ) : (
              <div className="details-card muted">
                <p>Select a file or folder in the treemap or list to see its details here.</p>
              </div>
            )}
          </aside>
        </div>
      )}
    </div>
  );
}
