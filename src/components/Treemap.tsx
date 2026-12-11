import { useLayoutEffect, useMemo, useRef, useState } from "react";
import type { NodeView } from "../types";
import { squarify } from "../treemap";
import { categoryColor, formatBytes } from "../format";

const MAX_TILES = 160;
const WIDTH_FALLBACK = 800;
const HEIGHT = 380;

interface Tile {
  key: string;
  node: NodeView | null;
  label: string;
  size: number;
}

function buildTiles(items: NodeView[]): Tile[] {
  const visible = items.filter((item) => item.size > 0);
  const head: Tile[] = visible.slice(0, MAX_TILES).map((node) => ({
    key: String(node.id),
    node,
    label: node.name,
    size: node.size,
  }));
  const rest = visible.slice(MAX_TILES);
  if (rest.length > 0) {
    head.push({
      key: "rest",
      node: null,
      label: `${rest.length} more items`,
      size: rest.reduce((acc, node) => acc + node.size, 0),
    });
  }
  return head;
}

export function Treemap({
  items,
  onActivate,
  onSelect,
  selectedId,
}: {
  items: NodeView[];
  onActivate: (node: NodeView) => void;
  onSelect: (node: NodeView) => void;
  selectedId: number | null;
}) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(WIDTH_FALLBACK);
  const [hovered, setHovered] = useState<string | null>(null);

  useLayoutEffect(() => {
    const element = containerRef.current;
    if (!element) return;
    setWidth(element.clientWidth || WIDTH_FALLBACK);
    const observer = new ResizeObserver((entries) => {
      const next = entries[0]?.contentRect.width;
      if (next) setWidth(next);
    });
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const placed = useMemo(() => {
    const tiles = buildTiles(items);
    return squarify(
      tiles.map((tile) => ({ value: tile.size, data: tile })),
      { x: 0, y: 0, w: width, h: HEIGHT },
    );
  }, [items, width]);

  if (placed.length === 0) {
    return <p className="muted">Nothing with size to show here.</p>;
  }

  return (
    <div className="treemap" ref={containerRef} style={{ height: HEIGHT }}>
      {placed.map((tile) => {
        const node = tile.data.node;
        const isSelected = node !== null && node.id === selectedId;
        const color = node ? categoryColor(node.category) : "#475569";
        const showLabel = tile.w > 64 && tile.h > 34;
        return (
          <button
            key={tile.data.key}
            type="button"
            className={`tile ${node?.is_dir ? "tile-folder" : ""} ${isSelected ? "tile-selected" : ""}`}
            style={{
              left: tile.x,
              top: tile.y,
              width: Math.max(tile.w - 2, 1),
              height: Math.max(tile.h - 2, 1),
              background: color,
              opacity: hovered === null || hovered === tile.data.key ? 1 : 0.78,
            }}
            title={`${node?.path ?? tile.data.label}\n${formatBytes(tile.data.size)}`}
            onMouseEnter={() => setHovered(tile.data.key)}
            onMouseLeave={() => setHovered(null)}
            onClick={() => {
              if (!node) return;
              if (node.is_dir) {
                onActivate(node);
              } else {
                onSelect(node);
              }
            }}
            disabled={node === null}
          >
            {showLabel ? (
              <span className="tile-label">
                <span className="tile-name">{tile.data.label}</span>
                <span className="tile-size">{formatBytes(tile.data.size)}</span>
              </span>
            ) : null}
          </button>
        );
      })}
    </div>
  );
}
