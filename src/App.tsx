import { useState } from "react";
import { DownloadBar } from "./components/DownloadBar";
import { ProfileDialog } from "./components/ProfileDialog";
import { Sidebar, type Page } from "./components/Sidebar";
import { TitleBar, TopBar, TopBarSlot } from "./components/TopBar";
import { AppearancePage } from "./pages/AppearancePage";
import { DownloadsPage } from "./pages/DownloadsPage";
import { LibraryPage } from "./pages/LibraryPage";
import { SettingsPage } from "./pages/SettingsPage";
import { SignInPage } from "./pages/SignInPage";
import { StorePage } from "./pages/StorePage";
import { useLibrary } from "./state/library";

const pages: Record<Exclude<Page, "store">, () => React.JSX.Element> = {
  library: LibraryPage,
  downloads: DownloadsPage,
  appearance: AppearancePage,
  settings: SettingsPage,
};

export function App() {
  const { account } = useLibrary();

  return (
    <>
      <div className="app-background" />
      {account ? (
        <Launcher />
      ) : (
        <>
          {/* Nothing while loading, so the sign-in screen does not flash. */}
          {account === null && <SignInPage />}
          <TitleBar />
        </>
      )}
    </>
  );
}

function Launcher() {
  const [page, setPage] = useState<Page>("library");
  const [profileOpen, setProfileOpen] = useState(false);
  const [slot, setSlot] = useState<HTMLElement | null>(null);
  const CurrentPage = page === "store" ? null : pages[page];

  return (
    <TopBarSlot value={slot}>
      {/* Fills the window, so content passes under the floating glass. */}
      <main key={page} className="ec-main h-dvh overflow-y-auto pt-20 pr-6 pb-24 pl-64">
        {CurrentPage ? <CurrentPage /> : <StorePage covered={profileOpen} />}
      </main>
      <Sidebar page={page} onNavigate={setPage} />
      <TopBar slotRef={setSlot} onOpenProfile={() => setProfileOpen(true)} />
      <DownloadBar onOpen={() => setPage("downloads")} />
      {profileOpen && <ProfileDialog onClose={() => setProfileOpen(false)} />}
    </TopBarSlot>
  );
}
