import { describe, expect, it } from "vitest";
import { hasSupportedSourceExtension, isNonEmptyString } from "./validation";

describe("validation", () => {
  it("detects non-empty strings", () => {
    expect(isNonEmptyString("ok")).toBe(true);
    expect(isNonEmptyString("  ")).toBe(false);
  });

  it("detects supported source extensions", () => {
    expect(hasSupportedSourceExtension("App.tsx")).toBe(true);
    expect(hasSupportedSourceExtension("readme.md")).toBe(false);
  });
});
