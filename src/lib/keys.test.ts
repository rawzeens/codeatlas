import { describe, expect, it } from "vitest";
import { isModK } from "./keys";

describe("isModK", () => {
  it("detects meta+k", () => {
    const event = new KeyboardEvent("keydown", { key: "k", metaKey: true });
    expect(isModK(event)).toBe(true);
  });
});
