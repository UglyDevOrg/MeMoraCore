import { HashRouter, Navigate, Route, Routes } from "react-router-dom";
import { AskPage } from "../features/ask/AskPage";
import { ApiSettingsPage } from "../features/settings/ApiSettingsPage";
import { TimelinePage } from "../features/timeline/TimelinePage";
import { AppShell } from "../shared/layout/AppShell";

export function AppRouter() {
  return (
    <HashRouter>
      <Routes>
        <Route element={<AppShell />}>
          <Route index element={<AskPage />} />
          <Route path="timeline" element={<TimelinePage />} />
          <Route path="settings/api" element={<ApiSettingsPage />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
    </HashRouter>
  );
}
