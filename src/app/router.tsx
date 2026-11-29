import { Navigate, Route, Routes } from "react-router-dom";
import { WelcomePage } from "@/features/repositories/WelcomePage";
import { SettingsPage } from "@/features/settings/SettingsPage";
import { OverviewPage } from "@/features/overview/OverviewPage";
import { GraphPage } from "@/features/graph/GraphPage";

export function AppRouter() {
  return (
    <Routes>
      <Route path="/" element={<WelcomePage />} />
      <Route path="/settings" element={<SettingsPage />} />
      <Route path="/repositories/:repositoryId" element={<OverviewPage />} />
      <Route
        path="/repositories/:repositoryId/graph"
        element={<GraphPage />}
      />
      <Route path="*" element={<Navigate to="/" replace />} />
    </Routes>
  );
}
