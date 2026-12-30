import { useState } from "react";
import type { Game } from "../types";

/** Shows the title when a game has no cover or it fails to load. */
export function Cover({
  game,
  className,
  width = 480,
}: {
  game: Pick<Game, "title" | "cover">;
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
    <span
      aria-hidden
      className={`grid place-items-center overflow-hidden bg-elevated p-3 text-center text-sm font-semibold text-muted ${className}`}
    >
      {game.title}
    </span>
  );
}
