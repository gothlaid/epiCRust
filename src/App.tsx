import { useState } from "react";
import { DownloadBar } from "./components/DownloadBar";
import { ProfileDialog } from "./components/ProfileDialog";
import { Sidebar, type Page } from "./components/Sidebar";
import { TopBar, TopBarSlot } from "./components/TopBar";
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
  const [profileOpen, setProfileOpen] = useState(false);
  const [slot, setSlot] = useState<HTMLElement | null>(null);
  const CurrentPage = pages[page];

  return (
    <TopBarSlot value={slot}>
      <div className="app-background" />
      {/* Fills the window, so content passes under the floating glass. */}
      <main key={page} className="ec-main h-dvh overflow-y-auto pt-20 pr-6 pb-24 pl-64">
        <CurrentPage />
      </main>
      <Sidebar page={page} onNavigate={setPage} />
      <TopBar slotRef={setSlot} onOpenProfile={() => setProfileOpen(true)} />
      <DownloadBar onOpen={() => setPage("downloads")} />
      {profileOpen && <ProfileDialog onClose={() => setProfileOpen(false)} />}
    </TopBarSlot>
  );
}
