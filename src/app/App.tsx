import { SettingsModalProvider } from "../features/settings/SettingsModalContext";
import { PreferencesProvider } from "../shared/preferences/PreferencesProvider";
import { AppRouter } from "./router";
import "./styles/index.css";

export function App() {
  return (
    <PreferencesProvider>
      <SettingsModalProvider>
        <AppRouter />
      </SettingsModalProvider>
    </PreferencesProvider>
  );
}
