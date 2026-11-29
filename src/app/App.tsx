import { BrowserRouter } from "react-router-dom";
import { Providers } from "@/app/providers";
import { AppRouter } from "@/app/router";
import { AppShell } from "@/components/layout/AppShell";

export default function App() {
  return (
    <Providers>
      <BrowserRouter>
        <AppShell>
          <AppRouter />
        </AppShell>
      </BrowserRouter>
    </Providers>
  );
}
