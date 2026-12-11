export interface TreemapItem<T> {
  value: number;
  data: T;
}

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface PlacedItem<T> extends Rect {
  data: T;
  value: number;
}

interface Scaled<T> {
  area: number;
  item: TreemapItem<T>;
}

function worstRatio(row: number[], side: number): number {
  const sum = row.reduce((acc, value) => acc + value, 0);
  const max = Math.max(...row);
  const min = Math.min(...row);
  const side2 = side * side;
  return Math.max((side2 * max) / (sum * sum), (sum * sum) / (side2 * min));
}

export function squarify<T>(items: TreemapItem<T>[], bounds: Rect): PlacedItem<T>[] {
  const positive = items.filter((item) => item.value > 0).sort((a, b) => b.value - a.value);
  const total = positive.reduce((acc, item) => acc + item.value, 0);
  if (total <= 0 || bounds.w <= 0 || bounds.h <= 0) return [];

  const areaScale = (bounds.w * bounds.h) / total;
  let queue: Scaled<T>[] = positive.map((item) => ({ area: item.value * areaScale, item }));
  const placed: PlacedItem<T>[] = [];
  let rect: Rect = { ...bounds };

  while (queue.length > 0) {
    const side = Math.min(rect.w, rect.h);
    const row: Scaled<T>[] = [queue[0]];
    let index = 1;
    while (
      index < queue.length &&
      worstRatio(
        [...row.map((r) => r.area), queue[index].area],
        side,
      ) <= worstRatio(row.map((r) => r.area), side)
    ) {
      row.push(queue[index]);
      index += 1;
    }

    const rowArea = row.reduce((acc, r) => acc + r.area, 0);

    if (rect.w >= rect.h) {
      const columnWidth = rowArea / rect.h;
      let cursor = rect.y;
      for (const entry of row) {
        const height = entry.area / columnWidth;
        placed.push({
          x: rect.x,
          y: cursor,
          w: columnWidth,
          h: height,
          data: entry.item.data,
          value: entry.item.value,
        });
        cursor += height;
      }
      rect = { x: rect.x + columnWidth, y: rect.y, w: rect.w - columnWidth, h: rect.h };
    } else {
      const rowHeight = rowArea / rect.w;
      let cursor = rect.x;
      for (const entry of row) {
        const width = entry.area / rowHeight;
        placed.push({
          x: cursor,
          y: rect.y,
          w: width,
          h: rowHeight,
          data: entry.item.data,
          value: entry.item.value,
        });
        cursor += width;
      }
      rect = { x: rect.x, y: rect.y + rowHeight, w: rect.w, h: rect.h - rowHeight };
    }

    queue = queue.slice(row.length);
  }

  return placed;
}
