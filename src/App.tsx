import { useState } from "react";
import { DownloadBar } from "./components/DownloadBar";
import { Sidebar, type Page } from "./components/Sidebar";
import { AppearancePage } from "./pages/AppearancePage";
import { DownloadsPage } from "./pages/DownloadsPage";
import { LibraryPage } from "./pages/LibraryPage";
import { SettingsPage } from "./pages/SettingsPage";
import { StorePage } from "./pages/StorePage";

const pages: Record<Page, () => React.JSX.Element> = {
  library: LibraryPage,
  downloads: DownloadsPage,
  store: StorePage,
  appearance: AppearancePage,
  settings: SettingsPage,
};

export function App() {
  const [page, setPage] = useState<Page>("library");
  const CurrentPage = pages[page];

  return (
    <>
      <div className="app-background" />
      <div className="grid h-dvh grid-cols-[13.5rem_minmax(0,1fr)] grid-rows-[minmax(0,1fr)_auto]">
        <Sidebar page={page} onNavigate={setPage} />
        <main key={page} className="hl-main overflow-y-auto px-8 py-7">
          <CurrentPage />
        </main>
        <DownloadBar onOpen={() => setPage("downloads")} />
      </div>
    </>
  );
}
