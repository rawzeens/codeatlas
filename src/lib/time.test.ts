import { describe, expect, it } from "vitest";
import { formatElapsedMs } from "./time";

describe("formatElapsedMs", () => {
  it("formats milliseconds as seconds", () => {
    expect(formatElapsedMs(1500)).toBe("1.5s");
  });
});
