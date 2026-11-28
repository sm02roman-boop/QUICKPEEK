import { describe, expect, it } from "vitest";

import { formatBytes } from "./format";
import { MAX_SCALE, MIN_SCALE, clampScale, fitScale } from "./zoom";

describe("formatBytes", () => {
  it("uses binary units with sensible precision", () => {
    expect(formatBytes(0)).toBe("0 bytes");
    expect(formatBytes(1)).toBe("1 byte");
    expect(formatBytes(1023)).toBe("1023 bytes");
    expect(formatBytes(1536)).toBe("1.50 KB");
    expect(formatBytes(25 * 1024 * 1024)).toBe("25.0 MB");
    expect(formatBytes(300 * 1024 ** 3)).toBe("300 GB");
    expect(formatBytes(5000 * 1024 ** 4)).toBe("5000 TB");
  });
});

describe("fitScale", () => {
  const box = { width: 800, height: 600 };

  it("shrinks large pictures and never enlarges small ones", () => {
    expect(fitScale(box, { width: 1600, height: 600 }, 0)).toBe(0.5);
    expect(fitScale(box, { width: 100, height: 100 }, 0)).toBe(1);
  });

  it("swaps the sides after a quarter turn, in either direction", () => {
    const wide = { width: 1200, height: 400 };
    expect(fitScale(box, wide, 1)).toBe(0.5);
    expect(fitScale(box, wide, -1)).toBe(0.5);
    expect(fitScale(box, wide, 2)).toBeCloseTo(800 / 1200);
  });

  it("copes with a box or picture that has no size yet", () => {
    expect(fitScale({ width: 0, height: 0 }, { width: 10, height: 10 }, 0)).toBe(1);
    expect(fitScale(box, { width: 0, height: 0 }, 0)).toBe(1);
  });
});

describe("clampScale", () => {
  it("keeps zoom within limits", () => {
    expect(clampScale(0)).toBe(MIN_SCALE);
    expect(clampScale(1000)).toBe(MAX_SCALE);
    expect(clampScale(2)).toBe(2);
  });
});
