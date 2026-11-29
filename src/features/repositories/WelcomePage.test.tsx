import { render, screen, waitFor } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it } from "vitest";
import { WelcomePage } from "./WelcomePage";
import { AppShell } from "@/components/layout/AppShell";

describe("WelcomePage", () => {
  it("renders product branding and offline indicator", async () => {
    render(
      <MemoryRouter>
        <AppShell>
          <WelcomePage />
        </AppShell>
      </MemoryRouter>,
    );

    expect(screen.getByText("CodeAtlas")).toBeInTheDocument();
    expect(screen.getByText("Offline")).toBeInTheDocument();
    expect(
      screen.getByRole("heading", {
        name: /understand any codebase visually/i,
      }),
    ).toBeInTheDocument();

    await waitFor(() => {
      expect(screen.getByText(/CodeAtlas v0\.1\.0/i)).toBeInTheDocument();
    });
  });

  it("shows empty recent repositories state", () => {
    render(
      <MemoryRouter>
        <WelcomePage />
      </MemoryRouter>,
    );

    expect(
      screen.getByRole("heading", { name: /recent repositories/i }),
    ).toBeInTheDocument();
    expect(
      screen.getByText(/after Milestone 2 you will open a local folder/i),
    ).toBeInTheDocument();
  });
});
