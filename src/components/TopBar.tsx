import { isTauri } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Minus, Square, X } from "lucide-react";
import { createContext, use, type ReactNode } from "react";
import { createPortal } from "react-dom";
import { isMac } from "../platform";
import { useSettings, useText } from "../state/settings";
import { Avatar } from "./Avatar";

// macOS draws its own buttons.
const showWindowControls = isTauri() && !isMac;

export const TopBarSlot = createContext<HTMLElement | null>(null);

/** Lets the user move and close the window while there is no top bar. */
export function TitleBar() {
  return (
    <header
      data-tauri-drag-region
      className="fixed inset-x-0 top-0 z-10 flex h-19 items-center justify-end px-4"
    >
      {showWindowControls && <WindowControls />}
    </header>
  );
}

/** Puts a page's own controls into the top bar. */
export function TopBarItem({ children }: { children: ReactNode }) {
  const slot = use(TopBarSlot);
  return slot && createPortal(children, slot);
}

export function TopBar({
  slotRef,
  onOpenProfile,
}: {
  slotRef(element: HTMLElement | null): void;
  onOpenProfile(): void;
}) {
  const { profile } = useSettings();
  const t = useText();

  return (
    <header
      data-tauri-drag-region
      className="fixed top-0 right-2.5 left-60 z-10 flex h-19 items-center gap-3 pr-1.5 pl-4"
    >
      <div className="scroll-edge" />
      <div ref={slotRef} data-tauri-drag-region className="flex min-w-0 flex-1" />
      <button
        type="button"
        onClick={onOpenProfile}
        aria-label={t.profileOf(profile.name)}
        className="ec-profile glass relative flex h-11 items-center gap-2.5 rounded-full pr-4 pl-1.5 text-sm font-medium"
      >
        <Avatar profile={profile} className="size-8 text-sm" />
        <span className="max-w-28 truncate">{profile.name}</span>
      </button>
      {showWindowControls && <WindowControls />}
    </header>
  );
}

function WindowControls() {
  const window = getCurrentWindow();
  const t = useText();
  const controls = [
    { label: t.minimize, Icon: Minus, run: () => window.minimize() },
    { label: t.maximize, Icon: Square, run: () => window.toggleMaximize() },
    { label: t.closeWindow, Icon: X, run: () => window.close() },
  ];

  return (
    <div className="glass relative flex h-11 items-center rounded-full px-1">
      {controls.map(({ label, Icon, run }) => (
        <button
          key={label}
          type="button"
          aria-label={label}
          onClick={() => void run()}
          className="grid size-9 place-items-center rounded-full text-muted transition-colors hover:bg-elevated hover:text-fg"
        >
          <Icon size={Icon === Square ? 13 : 16} aria-hidden />
        </button>
      ))}
    </div>
  );
}

/** A search field in the top bar. `onSubmit` is called on Enter. */
export function TopBarSearch({
  label,
  placeholder,
  value,
  onChange,
  onSubmit,
}: {
  label: string;
  placeholder: string;
  value: string;
  onChange(value: string): void;
  onSubmit?(): void;
}) {
  return (
    <TopBarItem>
      <form
        role="search"
        className="glass relative h-11 w-full max-w-md rounded-full"
        onSubmit={(event) => {
          event.preventDefault();
          onSubmit?.();
        }}
      >
        <input
          type="search"
          aria-label={label}
          placeholder={placeholder}
          value={value}
          onChange={(event) => onChange(event.target.value)}
          className="size-full rounded-full px-5 text-sm"
        />
      </form>
    </TopBarItem>
  );
}
