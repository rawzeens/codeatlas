import { describe, expect, it } from "vitest";
import { formatCount, formatRelativePath } from "./formatting";

describe("formatting", () => {
  it("formats counts", () => {
    expect(formatCount(1932)).toBe("1,932");
  });

  it("normalizes path separators", () => {
    expect(formatRelativePath("src\\app\\App.tsx")).toBe("src/app/App.tsx");
  });
});
