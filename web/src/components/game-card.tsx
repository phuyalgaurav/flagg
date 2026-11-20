import { ArrowUpRight } from "lucide-react";
import Image from "next/image";
import Link from "next/link";
import { gameArt, gameHref, platforms, type Game } from "@/lib/games";

export function GameCard({ game }: { game: Game }) {
  const artwork = gameArt(game);

  return (
    <article className={artwork ? "game-card game-card-illustrated" : "game-card"}>
      <Link href={gameHref(game)} className="game-card-link">
        {artwork ? (
          <div className="game-card-art">
            <Image src={artwork} alt="" fill sizes="(max-width: 520px) 95vw, (max-width: 800px) 50vw, 33vw" />
          </div>
        ) : null}
        <div className="game-card-caption">
          <div>
            <h3>{game.title}</h3>
            <p>{game.platforms.map((id) => platforms[id].name).join(" · ")}</p>
            <span className={game.routingStatus === "profile_approved" ? "game-status game-status-approved" : "game-status"}>
              {game.routingStatus === "profile_approved" ? "Relay profile approved" :
                game.routingStatus === "planned" ? "Planned routing profile" : "Profile status unavailable"}
            </span>
          </div>
          <ArrowUpRight size={18} aria-hidden="true" />
        </div>
      </Link>
    </article>
  );
}
