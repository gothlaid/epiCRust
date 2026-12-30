import { useMemo, useState } from "react";
import { GameCard } from "../components/GameCard";
import { GamePanel } from "../components/GamePanel";
import { TopBarItem } from "../components/TopBar";
import { PageTitle, Select } from "../components/ui";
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
  playtime: (a, b) => b.playtimeMinutes - a.playtimeMinutes,
};

export function LibraryPage() {
  const { games, downloads } = useLibrary();
  const { preferences } = useSettings();
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState(preferences.defaultFilter);
  const [sort, setSort] = useState(preferences.defaultSort);
  const [openId, setOpenId] = useState<string | null>(null);

  const visible = useMemo(() => {
    const text = query.trim().toLowerCase();
    return (games ?? [])
      .filter((game) => filter === "all" || game.status === "installed")
      .filter((game) => game.title.toLowerCase().includes(text))
      .sort(compare[sort]);
  }, [games, query, filter, sort]);

  const openGame = games?.find((game) => game.id === openId);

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
        <Select label="Сортировка" value={sort} options={sortLabels} onChange={setSort} />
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
      {games && visible.length === 0 && (
        <p className="py-16 text-center text-muted">
          {query.trim() ? `Ничего не нашлось по запросу «${query.trim()}»` : "Здесь пока нет игр"}
        </p>
      )}

      {openGame && <GamePanel game={openGame} onClose={() => setOpenId(null)} />}
    </>
  );
}
