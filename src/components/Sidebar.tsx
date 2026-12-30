import { Download, LayoutGrid, Palette, Settings, Store } from "lucide-react";
import { isMac } from "../platform";
import { Logo } from "./Logo";
import { useLibrary } from "../state/library";
import { useText } from "../state/settings";

export type Page = "library" | "downloads" | "store" | "appearance" | "settings";

const items = [
  { page: "library", Icon: LayoutGrid },
  { page: "downloads", Icon: Download },
  { page: "store", Icon: Store },
  { page: "appearance", Icon: Palette },
  { page: "settings", Icon: Settings },
] as const;

export function Sidebar({ page, onNavigate }: { page: Page; onNavigate(page: Page): void }) {
  const { downloads } = useLibrary();
  const t = useText();

  return (
    <nav
      aria-label={t.sections}
      data-tauri-drag-region
      className={`ec-sidebar glass fixed top-3 bottom-3 left-3 flex w-52 flex-col gap-1 rounded-panel p-3 ${isMac ? "pt-9" : ""}`}
    >
      <p
        data-tauri-drag-region
        className="flex items-center gap-2.5 px-2 pt-2 pb-4 text-xl font-bold"
      >
        <Logo className="pointer-events-none size-9" />
        epiCRust
      </p>
      {items.map(({ page: target, Icon }) => (
        <button
          key={target}
          type="button"
          aria-current={page === target ? "page" : undefined}
          onClick={() => onNavigate(target)}
          className="flex items-center gap-3 rounded-control px-3 py-2.5 text-left text-sm font-medium text-muted transition-colors hover:text-fg aria-[current]:bg-accent aria-[current]:text-on-accent"
        >
          <Icon size={18} aria-hidden />
          {t.pages[target]}
          {target === "downloads" && downloads.length > 0 && (
            <span className="ml-auto tabular-nums">{downloads.length}</span>
          )}
        </button>
      ))}
    </nav>
  );
}
