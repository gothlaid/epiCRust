import "@fontsource-variable/onest";
import "./styles.css";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { backend } from "./backend";
import { systemLanguage, texts } from "./i18n";
import { NotificationsProvider, errorText } from "./state/notifications";
import { LibraryProvider } from "./state/library";
import { SettingsProvider } from "./state/settings";
import { applyTheme } from "./theme/apply";
import { defaultTheme } from "./theme/presets";

applyTheme(defaultTheme, null);

const root = createRoot(document.getElementById("root")!);

backend
  .getSettings()
  .then((settings) =>
    root.render(
      <StrictMode>
        <NotificationsProvider>
          <SettingsProvider initial={settings}>
            <LibraryProvider>
              <App />
            </LibraryProvider>
          </SettingsProvider>
        </NotificationsProvider>
      </StrictMode>,
    ),
  )
  .catch((error) =>
    root.render(
      <p className="p-8">
        {texts[systemLanguage].settingsUnreadable} {errorText(error)}
      </p>,
    ),
  );
