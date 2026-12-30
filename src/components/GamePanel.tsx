import { Fragment } from "react";
import { useText } from "../state/settings";
import type { Game } from "../types";
import { Cover } from "./Cover";
import { DlcList } from "./DlcList";
import { GameActions } from "./GameActions";
import { Modal } from "./Modal";

export function GamePanel({ game, onClose }: { game: Game; onClose(): void }) {
  const t = useText();
  const details: [string, string][] = [];
  if (game.genres.length > 0) details.push([t.genres, game.genres.join(", ")]);
  if (game.sizeMb !== null) details.push([t.sizeLabel, t.size(game.sizeMb)]);
  if (game.playtimeMinutes !== null) {
    details.push([t.playtimeLabel, t.playtime(game.playtimeMinutes)]);
  }

  if (game.installPath) details.push([t.folder, game.installPath]);

  return (
    <Modal side labelledBy="game-title" className="ec-game-panel" onClose={onClose}>
      <Cover game={game} width={720} className="h-72 w-full object-cover" />
      <div className="flex flex-col gap-5 p-6">
        <div>
          <h2 id="game-title" className="text-xl font-bold">
            {game.title}
          </h2>
          <p className="mt-1 text-sm text-muted">{game.developer}</p>
        </div>

        <GameActions game={game} />
        {game.dlcs.length > 0 && <DlcList game={game} />}

        {game.description && (
          <p className="text-sm leading-relaxed select-text">{game.description}</p>
        )}

        {details.length > 0 && (
          <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 border-t border-line pt-5 text-sm">
            {details.map(([label, value]) => (
              <Fragment key={label}>
                <dt className="text-muted">{label}</dt>
                <dd className="break-all select-text">{value}</dd>
              </Fragment>
            ))}
          </dl>
        )}
      </div>
    </Modal>
  );
}
