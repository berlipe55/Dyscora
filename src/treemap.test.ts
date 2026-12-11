import { describe, expect, it } from "vitest";
import { squarify } from "./treemap";

describe("squarify", () => {
  const bounds = { x: 0, y: 0, w: 800, h: 500 };

  it("covers the full bounds with proportional areas", () => {
    const items = [
      { value: 500, data: "a" },
      { value: 300, data: "b" },
      { value: 150, data: "c" },
      { value: 50, data: "d" },
    ];
    const placed = squarify(items, bounds);
    const totalArea = placed.reduce((acc, p) => acc + p.w * p.h, 0);
    expect(placed).toHaveLength(4);
    expect(totalArea).toBeCloseTo(bounds.w * bounds.h, 4);

    const byName = Object.fromEntries(placed.map((p) => [p.data, p]));
    expect((byName.a.w * byName.a.h) / (800 * 500)).toBeCloseTo(0.5, 4);
    expect((byName.d.w * byName.d.h) / (800 * 500)).toBeCloseTo(0.05, 4);
  });

  it("keeps every tile inside the bounds", () => {
    const items = Array.from({ length: 40 }, (_, i) => ({ value: (i + 1) * 13, data: i }));
    const placed = squarify(items, bounds);
    for (const p of placed) {
      expect(p.x).toBeGreaterThanOrEqual(-1e-6);
      expect(p.y).toBeGreaterThanOrEqual(-1e-6);
      expect(p.x + p.w).toBeLessThanOrEqual(bounds.w + 1e-6);
      expect(p.y + p.h).toBeLessThanOrEqual(bounds.h + 1e-6);
    }
  });

  it("ignores zero-sized items and empty bounds", () => {
    expect(squarify([{ value: 0, data: "zero" }], bounds)).toHaveLength(0);
    expect(squarify([{ value: 10, data: "x" }], { x: 0, y: 0, w: 0, h: 10 })).toHaveLength(0);
  });
});
