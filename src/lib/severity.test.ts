import { describe, expect, it } from "vitest";
import { severityLabel } from "./severity";

describe("severityLabel", () => {
  it("uppercases severity", () => {
    expect(severityLabel("warning")).toBe("WARNING");
  });
});
