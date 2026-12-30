import { ExternalLink } from "lucide-react";
import { useEffect, useState } from "react";
import { backend } from "../backend";
import { Cover } from "../components/Cover";
import { TopBarSearch } from "../components/TopBar";
import { Button, PageTitle } from "../components/ui";
import { formatDay } from "../format";
import { useLibrary } from "../state/library";
import { errorText } from "../state/notifications";
import type { Giveaway, StoreHighlights, StorePage as Page } from "../types";

const sections: [string, Page][] = [
  ["Весь магазин", { kind: "home" }],
  ["Скидки", { kind: "sale" }],
  ["Новинки", { kind: "new" }],
  ["Бесплатные игры", { kind: "free_to_play" }],
];

export function StorePage() {
  const { openStore } = useLibrary();
  const [query, setQuery] = useState("");
  const [highlights, setHighlights] = useState<StoreHighlights | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);

  useEffect(() => {
    let current = true;
    backend.getStoreHighlights().then(
      (loaded) => current && setHighlights(loaded),
      (reason) => current && setError(errorText(reason)),
    );
    return () => {
      current = false;
    };
  }, [attempt]);

  const retry = () => {
    setError(null);
    setAttempt(attempt + 1);
  };

  return (
    <>
      <TopBarSearch
        label="Поиск в магазине Epic"
        placeholder="Найти в магазине и нажать Enter"
        value={query}
        onChange={setQuery}
        onSubmit={() => query.trim() && openStore({ kind: "search", text: query })}
      />
      <PageTitle>Магазин</PageTitle>
      <p className="mt-1 max-w-prose text-sm text-muted">
        Каталог Epic откроется в отдельном окне, там же можно купить игру. Войдите в нём в тот же
        аккаунт, и покупка появится в библиотеке, когда вы вернётесь.
      </p>
      <div className="mt-5 flex flex-wrap gap-2">
        {sections.map(([label, page], index) => (
          <Button
            key={label}
            variant={index === 0 ? "primary" : "secondary"}
            onClick={() => openStore(page)}
          >
            {label}
          </Button>
        ))}
        <Button onClick={() => openStore({ kind: "home" }, true)}>
          <ExternalLink size={16} aria-hidden />
          Открыть в браузере
        </Button>
      </div>

      {error ? (
        <div role="alert" className="mt-10 flex flex-col items-start gap-3 text-sm">
          <p className="select-text">{error}</p>
          <Button onClick={retry}>Повторить</Button>
        </div>
      ) : !highlights ? (
        <p role="status" className="py-16 text-center text-muted">
          Узнаём, что сейчас раздают…
        </p>
      ) : (
        <>
          <Giveaways title="Бесплатно сейчас" items={highlights.current} />
          <Giveaways title="Скоро бесплатно" items={highlights.upcoming} upcoming />
          {highlights.current.length + highlights.upcoming.length === 0 && (
            <p className="py-16 text-center text-muted">Сейчас Epic ничего не раздаёт.</p>
          )}
        </>
      )}
    </>
  );
}

function Giveaways({
  title,
  items,
  upcoming = false,
}: {
  title: string;
  items: Giveaway[];
  upcoming?: boolean;
}) {
  const { games, openStore } = useLibrary();
  if (items.length === 0) return null;

  // The feed has no other id in common with the library.
  const owned = new Set(games.map((game) => game.title.toLowerCase()));

  return (
    <section className="mt-9">
      <h2 className="mb-4 text-lg font-semibold">{title}</h2>
      <div className="ec-grid grid grid-cols-[repeat(auto-fill,minmax(10.5rem,1fr))] gap-4">
        {items.map((item) => (
          <button
            key={item.id}
            type="button"
            onClick={() =>
              openStore(item.path ? { kind: "product", path: item.path } : { kind: "giveaways" })
            }
            className="ec-card glass-flat relative flex flex-col rounded-panel p-2 text-left transition-transform duration-200 will-change-transform hover:scale-102 active:scale-98"
          >
            <Cover
              game={item}
              width={360}
              className="aspect-3/4 w-full rounded-card object-cover"
            />
            <span className="flex w-full flex-1 flex-col gap-1 px-2 pt-3 pb-2">
              <span className="line-clamp-2 text-sm font-semibold">{item.title}</span>
              <span className="text-xs text-muted">
                {upcoming ? `С ${formatDay(item.start)}` : `До ${formatDay(item.end)}`}
              </span>
              {owned.has(item.title.toLowerCase()) && (
                <span className="text-xs font-medium text-accent">Уже в библиотеке</span>
              )}
            </span>
          </button>
        ))}
      </div>
    </section>
  );
}
