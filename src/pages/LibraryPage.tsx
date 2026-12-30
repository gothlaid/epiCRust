import { RefreshCw } from "lucide-react";
import { useMemo, useState } from "react";
import { GameCard } from "../components/GameCard";
import { GamePanel } from "../components/GamePanel";
import { SignIn } from "../components/SignIn";
import { TopBarItem } from "../components/TopBar";
import { Button, PageTitle, Select } from "../components/ui";
import { useLibrary } from "../state/library";
import { useSettings } from "../state/settings";
import type { Game, LibraryFilter, LibrarySort } from "../types";

export const filterLabels: Record<LibraryFilter, string> = {
  all: "Все",
  installed: "Установленные",
};

export const sortLabels: Record<LibrarySort, string> = {
  title: "По названию",
  playtime: "По времени в игре",
};

const compare: Record<LibrarySort, (a: Game, b: Game) => number> = {
  title: (a, b) => a.title.localeCompare(b.title),
  playtime: (a, b) => (b.playtimeMinutes ?? 0) - (a.playtimeMinutes ?? 0),
};

export function LibraryPage() {
  const { account, games, refreshing, refresh, downloads } = useLibrary();
  const { preferences } = useSettings();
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
      .sort(compare[hasPlaytime ? sort : "title"]);
  }, [games, query, filter, sort, hasPlaytime]);

  const openGame = games.find((game) => game.id === openId);

  if (account === undefined) return <PageTitle>Библиотека</PageTitle>;
  if (account === null) return <SignIn />;

  return (
    <>
      <TopBarItem>
        <div className="glass relative h-11 w-full max-w-md rounded-full">
          <input
            type="search"
            aria-label="Поиск по названию"
            placeholder="Найти игру"
            value={query}
            onChange={(event) => setQuery(event.target.value)}
            className="size-full rounded-full px-5 text-sm"
          />
        </div>
      </TopBarItem>
      <div className="mb-6 flex flex-wrap items-center gap-3">
        <div className="mr-auto">
          <PageTitle>Библиотека</PageTitle>
        </div>
        <div
          role="group"
          aria-label="Фильтр"
          className="glass-flat relative flex rounded-control p-1 text-sm"
        >
          {(Object.keys(filterLabels) as LibraryFilter[]).map((key) => (
            <button
              key={key}
              type="button"
              aria-pressed={filter === key}
              onClick={() => setFilter(key)}
              className="rounded-control px-3 py-1.5 text-muted hover:text-fg aria-pressed:bg-accent aria-pressed:font-medium aria-pressed:text-on-accent"
            >
              {filterLabels[key]}
            </button>
          ))}
        </div>
        {hasPlaytime && (
          <Select label="Сортировка" value={sort} options={sortLabels} onChange={setSort} />
        )}
        <Button aria-label="Обновить библиотеку" disabled={refreshing} onClick={refresh}>
          <RefreshCw size={16} aria-hidden className={refreshing ? "animate-spin" : ""} />
        </Button>
      </div>

      <div className="ec-grid grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-4">
        {visible.map((game) => (
          <GameCard
            key={game.id}
            game={game}
            download={downloads.find((item) => item.gameId === game.id)}
            onOpen={() => setOpenId(game.id)}
          />
        ))}
      </div>
      {visible.length === 0 && (
        <p role="status" className="py-16 text-center text-muted">
          {games.length === 0 && refreshing
            ? "Загружаем ваши игры. В первый раз это может занять около минуты."
            : query.trim()
              ? `Ничего не нашлось по запросу «${query.trim()}»`
              : "Здесь пока нет игр"}
        </p>
      )}

      {openGame && <GamePanel game={openGame} onClose={() => setOpenId(null)} />}
    </>
  );
}
