import type { ReactNode } from "react";
import { Link, useLocation } from "react-router-dom";

type AppShellProps = {
  children: ReactNode;
};

export function AppShell({ children }: AppShellProps) {
  const location = useLocation();

  return (
    <div className="min-h-screen bg-background text-foreground">
      <header className="border-b border-border bg-surface">
        <div className="mx-auto flex h-14 max-w-6xl items-center justify-between px-6">
          <Link to="/" className="flex items-center gap-2 no-underline">
            <span
              aria-hidden
              className="inline-flex h-7 w-7 items-center justify-center rounded-md bg-primary text-sm font-bold text-white"
            >
              CA
            </span>
            <span className="text-base font-semibold tracking-tight text-foreground">
              CodeAtlas
            </span>
          </Link>
          <nav className="flex items-center gap-4 text-sm">
            <Link
              to="/"
              className={
                location.pathname === "/"
                  ? "font-medium text-foreground"
                  : "text-muted hover:text-foreground"
              }
            >
              Home
            </Link>
            <Link
              to="/settings"
              className={
                location.pathname.startsWith("/settings")
                  ? "font-medium text-foreground"
                  : "text-muted hover:text-foreground"
              }
            >
              Settings
            </Link>
            <span className="inline-flex items-center gap-1.5 rounded-md border border-border bg-elevated px-2 py-1 text-xs text-muted">
              <span
                aria-hidden
                className="h-1.5 w-1.5 rounded-full bg-success"
              />
              Offline
            </span>
          </nav>
        </div>
      </header>
      <main className="mx-auto max-w-6xl px-6 py-10">{children}</main>
    </div>
  );
}
