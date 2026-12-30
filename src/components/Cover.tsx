import { useState, type CSSProperties } from "react";
import type { Game } from "../types";
import { Logo } from "./Logo";

/** Always the same number for the same game, from 0 up to `count`. */
function pick(id: string, count: number) {
  let hash = 0;
  for (const char of id) hash = (hash * 31 + char.charCodeAt(0)) >>> 0;
  return hash % count;
}

/** Drawn in the colours of the theme; the id makes covers side by side differ. */
function BlankCover({ game, className }: { game: Pick<Game, "id" | "title">; className: string }) {
  const style = {
    "--cover-tint": `${10 + pick(game.id, 5) * 7}%`,
    "--cover-turn": `${pick(game.id, 7) * 9 - 27}deg`,
    "--cover-x": `${pick(game.id, 3) * 30 - 30}%`,
  } as CSSProperties;

  return (
    <span aria-hidden style={style} className={`blank-cover ${className}`}>
      <Logo />
      <span className="blank-cover-title">{game.title}</span>
    </span>
  );
}

/** Epic has no pictures for some items, and a picture may fail to load. */
export function Cover({
  game,
  className,
  width = 480,
}: {
  game: Pick<Game, "id" | "title" | "cover">;
  className: string;
  /** Pixels to ask Epic for; the height follows from the 3:4 shape. */
  width?: number;
}) {
  const [failed, setFailed] = useState<string | null>(null);

  return game.cover && game.cover !== failed ? (
    <img
      src={
        game.cover.startsWith("https:")
          ? `${game.cover}?w=${width}&h=${(width / 3) * 4}&resize=1`
          : game.cover
      }
      alt=""
      loading="lazy"
      decoding="async"
      draggable={false}
      onError={() => setFailed(game.cover)}
      className={className}
    />
  ) : (
    <BlankCover game={game} className={className} />
  );
}
