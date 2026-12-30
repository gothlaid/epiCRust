import { useState } from "react";
import type { Game } from "../types";

/** Shows the title when a game has no cover or it fails to load. */
export function Cover({ game, className }: { game: Game; className: string }) {
  const [failed, setFailed] = useState<string | null>(null);

  return game.cover && game.cover !== failed ? (
    <img
      src={game.cover}
      alt=""
      loading="lazy"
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
