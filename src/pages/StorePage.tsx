import { ArrowLeft, ArrowRight, ExternalLink, RefreshCw } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { backend } from "../backend";
import { TopBarSearch } from "../components/TopBar";
import { Button } from "../components/ui";
import { useLibrary } from "../state/library";
import { errorText, useNotify } from "../state/notifications";
import { useText } from "../state/settings";
import type { Bounds, StoreAction, StoreProgress, StorePage as Page } from "../types";

const sections = ["home", "giveaways", "sale", "new", "free_to_play"] as const;

const controls: [StoreAction, typeof ArrowLeft][] = [
  ["back", ArrowLeft],
  ["forward", ArrowRight],
  ["reload", RefreshCw],
];

/** The website stays open while the user is on another page. */
let lastProgress: StoreProgress | null = null;

/**
 * Epic's website is a separate view that lies on top of the interface, so it
 * has to be hidden while anything else should be visible in its place.
 */
export function StorePage({ covered }: { covered: boolean }) {
  const { refresh } = useLibrary();
  const t = useText();
  const notify = useNotify();
  const [query, setQuery] = useState("");
  const [progress, setProgress] = useState(lastProgress);
  const [error, setError] = useState<string | null>(null);
  const place = useStorePlace(!covered, setError);

  useEffect(
    () =>
      backend.onStoreProgress((next) => {
        lastProgress = next;
        setProgress(next);
      }),
    [],
  );

  // The user may have got a new game.
  const refreshLater = useRef(refresh);
  useEffect(() => {
    refreshLater.current = refresh;
  });
  useEffect(() => () => refreshLater.current(), []);

  const report = (action: Promise<void>) =>
    void action.catch((reason) => notify(errorText(reason)));
  const open = (page: Page) => report(backend.openStore(page, false));

  return (
    <div className="ec-store flex h-full flex-col gap-3">
      <h1 className="sr-only">{t.pages.store}</h1>
      <TopBarSearch
        label={t.searchStore}
        placeholder={t.searchStorePlaceholder}
        value={query}
        onChange={setQuery}
        onSubmit={() => query.trim() && open({ kind: "search", text: query })}
      />
      <div role="toolbar" aria-label={t.pages.store} className="flex flex-wrap items-center gap-2">
        {controls.map(([action, Icon]) => (
          <Button
            key={action}
            aria-label={t.storeControls[action]}
            title={t.storeControls[action]}
            className="px-3"
            onClick={() => report(backend.controlStore(action))}
          >
            <Icon
              size={16}
              aria-hidden
              className={action === "reload" && progress?.loading ? "animate-spin" : ""}
            />
          </Button>
        ))}
        {sections.map((kind) => (
          <Button key={kind} onClick={() => open({ kind })}>
            {t.storeSections[kind]}
          </Button>
        ))}
        {/* There is no address bar, so this tells whose page is open. */}
        <span className="ml-auto truncate text-xs text-muted">{progress?.host}</span>
        <Button
          aria-label={t.storeInBrowser}
          title={t.storeInBrowser}
          className="px-3"
          onClick={() => report(backend.openStore({ kind: "home" }, true))}
        >
          <ExternalLink size={16} aria-hidden />
        </Button>
      </div>
      <div
        ref={place}
        className="glass-flat relative grid min-h-0 flex-1 place-items-center rounded-inner p-6 text-center text-sm text-muted"
      >
        <p role="status">{error ?? t.openingStore}</p>
      </div>
    </div>
  );
}

/** Keeps the website exactly over the element with the returned ref. */
function useStorePlace(visible: boolean, onError: (message: string | null) => void) {
  const place = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const element = place.current;
    if (!element || !visible) return;
    const move = () => {
      const { x, y, width, height } = element.getBoundingClientRect();
      placeStore({ x, y, width, height }).then(
        () => onError(null),
        (reason) => onError(errorText(reason)),
      );
    };
    const observer = new ResizeObserver(move);
    observer.observe(element);
    return () => {
      observer.disconnect();
      placeStore(null).catch(() => {});
    };
  }, [visible, onError]);

  return place;
}

let wanted: Bounds | null = null;
let running: Promise<void> | null = null;

/**
 * Opening takes seconds, during which the user may resize the window or leave
 * the page. One request runs at a time and the last wish wins.
 */
function placeStore(bounds: Bounds | null): Promise<void> {
  wanted = bounds;
  running ??= (async () => {
    try {
      let done: Bounds | null | undefined;
      while (done !== wanted) {
        done = wanted;
        await (done ? backend.showStore(done) : backend.hideStore());
      }
    } finally {
      running = null;
    }
  })();
  return running;
}
