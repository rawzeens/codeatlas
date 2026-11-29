import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ScanProgressPanel } from "./ScanProgressPanel";

describe("ScanProgressPanel", () => {
  it("renders stage progress and handles cancel", async () => {
    const user = userEvent.setup();
    const onCancel = vi.fn();

    render(
      <ScanProgressPanel
        progress={{
          repositoryId: "repo-1",
          stage: "discoveringFiles",
          stageLabel: "Discovering files",
          percent: 42,
          processedFiles: 21,
          totalFiles: 50,
          currentPath: "src/app.ts",
          elapsedMs: 1500,
        }}
        onCancel={onCancel}
      />,
    );

    expect(screen.getByText("Discovering files")).toBeInTheDocument();
    expect(screen.getByText("42%")).toBeInTheDocument();
    expect(screen.getByText("src/app.ts")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: /cancel/i }));
    expect(onCancel).toHaveBeenCalledTimes(1);
  });
});
