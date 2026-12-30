import { RefreshCw } from "lucide-react";
import { useMemo, useState } from "react";
import { GameCard } from "../components/GameCard";
import { GamePanel } from "../components/GamePanel";
import { TopBarSearch } from "../components/TopBar";
import { Button, PageTitle, Select } from "../components/ui";
import { useLibrary } from "../state/library";
import { useSettings, useText } from "../state/settings";
import type { Game, LibraryFilter, LibrarySort } from "../types";

const filters: LibraryFilter[] = ["all", "installed"];

const compare: Record<LibrarySort, (a: Game, b: Game, language: string) => number> = {
  title: (a, b, language) => a.title.localeCompare(b.title, language),
  playtime: (a, b) => (b.playtimeMinutes ?? 0) - (a.playtimeMinutes ?? 0),
};

export function LibraryPage() {
  const { games, refreshing, refresh, downloads } = useLibrary();
  const { preferences } = useSettings();
  const { language } = preferences;
  const t = useText();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState(preferences.defaultFilter);
  const [sort, setSort] = useState(preferences.defaultSort);
  const [openId, setOpenId] = useState<string | null>(null);

  // Epic does not report play time, so there may be nothing to sort by.
  const hasPlaytime = games.some((game) => game.playtimeMinutes !== null);

  const visible = useMemo(() => {
    const text = query.trim().toLowerCase();
    return games
      .filter((game) => filter === "all" || game.status === "installed")
      .filter((game) => game.title.toLowerCase().includes(text))
      .sort((a, b) => compare[hasPlaytime ? sort : "title"](a, b, language));
  }, [games, query, filter, sort, hasPlaytime, language]);

  const openGame = games.find((game) => game.id === openId);

  return (
    <>
      <TopBarSearch
        label={t.searchLibrary}
        placeholder={t.searchLibraryPlaceholder}
        value={query}
        onChange={setQuery}
      />
      <div className="mb-6 flex flex-wrap items-center gap-3">
        <div className="mr-auto">
          <PageTitle>{t.pages.library}</PageTitle>
        </div>
        <div
          role="group"
          aria-label={t.filter}
          className="glass-flat relative flex rounded-control p-1 text-sm"
        >
          {filters.map((key) => (
            <button
              key={key}
              type="button"
              aria-pressed={filter === key}
              onClick={() => setFilter(key)}
              className="rounded-control px-3 py-1.5 text-muted hover:text-fg aria-pressed:bg-accent aria-pressed:font-medium aria-pressed:text-on-accent"
            >
              {t.filters[key]}
            </button>
          ))}
        </div>
        {hasPlaytime && (
          <Select<LibrarySort>
            label={t.sorting}
            value={sort}
            options={t.sorts}
            onChange={setSort}
          />
        )}
        <Button aria-label={t.refreshLibrary} disabled={refreshing} onClick={refresh}>
          <RefreshCw size={16} aria-hidden className={refreshing ? "animate-spin" : ""} />
        </Button>
      </div>

      <div className="ec-grid grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-4">
        {visible.map((game) => (
          <GameCard
            key={game.id}
            game={game}
            download={downloads.find((item) => item.gameId === game.id)}
            onOpen={setOpenId}
          />
        ))}
      </div>
      {visible.length === 0 && (
        <p role="status" className="py-16 text-center text-muted">
          {games.length === 0 && refreshing
            ? t.loadingGames
            : query.trim()
              ? t.nothingFound(query.trim())
              : t.noGames}
        </p>
      )}

      {openGame && <GamePanel game={openGame} onClose={() => setOpenId(null)} />}
    </>
  );
}
