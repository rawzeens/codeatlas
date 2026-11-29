import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it } from "vitest";
import { SettingsPage } from "./SettingsPage";
import { Providers } from "@/app/providers";

describe("SettingsPage", () => {
  it("toggles theme modes", async () => {
    const user = userEvent.setup();

    render(
      <Providers>
        <MemoryRouter>
          <SettingsPage />
        </MemoryRouter>
      </Providers>,
    );

    expect(screen.getByText(/does not upload your source code/i)).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Dark" }));
    expect(screen.getByRole("button", { name: "Dark" })).toHaveAttribute(
      "aria-pressed",
      "true",
    );
    expect(document.documentElement.classList.contains("dark")).toBe(true);

    await user.click(screen.getByRole("button", { name: "Light" }));
    expect(document.documentElement.classList.contains("dark")).toBe(false);
  });
});
