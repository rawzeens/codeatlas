import { describe, expect, it } from "vitest";
import { basename } from "./paths";

describe("basename", () => {
  it("returns final path segment", () => {
    expect(basename("src/app/App.tsx")).toBe("App.tsx");
  });
});
