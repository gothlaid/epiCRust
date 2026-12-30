import { Download, LayoutGrid, Palette, Settings, Store } from "lucide-react";
import { useLibrary } from "../state/library";

export type Page = "library" | "downloads" | "store" | "appearance" | "settings";

const items = [
  { page: "library", label: "Библиотека", Icon: LayoutGrid },
  { page: "downloads", label: "Загрузки", Icon: Download },
  { page: "store", label: "Магазин", Icon: Store },
  { page: "appearance", label: "Внешний вид", Icon: Palette },
  { page: "settings", label: "Настройки", Icon: Settings },
] as const;

export function Sidebar({ page, onNavigate }: { page: Page; onNavigate(page: Page): void }) {
  const { downloads } = useLibrary();

  return (
    <nav aria-label="Разделы" className="ec-sidebar panel flex flex-col gap-1 border-r border-line p-3">
      <p className="px-3 pt-3 pb-5 text-xl font-bold">epiCRust</p>
      {items.map(({ page: target, label, Icon }) => (
        <button
          key={target}
          type="button"
          aria-current={page === target ? "page" : undefined}
          onClick={() => onNavigate(target)}
          className="flex items-center gap-3 rounded-control px-3 py-2 text-left text-sm font-medium text-muted transition-colors hover:text-fg aria-[current]:bg-elevated aria-[current]:text-fg"
        >
          <Icon size={18} aria-hidden />
          {label}
          {target === "downloads" && downloads.length > 0 && (
            <span className="ml-auto tabular-nums">{downloads.length}</span>
          )}
        </button>
      ))}
    </nav>
  );
}
