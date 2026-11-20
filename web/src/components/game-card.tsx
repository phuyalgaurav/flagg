import { ArrowUpRight } from "lucide-react";
import Image from "next/image";
import Link from "next/link";
import { gameArt, gameHref, platforms, type Game } from "@/lib/games";

export function GameCard({ game }: { game: Game }) {
  return (
    <article className="game-card">
      <Link href={gameHref(game)} className="game-card-link">
        <div className="game-card-art">
          <Image src={gameArt(game)} alt="" fill sizes="(max-width: 520px) 95vw, (max-width: 800px) 50vw, 33vw" />
        </div>
        <div className="game-card-caption">
          <div>
            <h3>{game.title}</h3>
            <p>{game.platforms.map((id) => platforms[id].name).join(" · ")}</p>
          </div>
          <ArrowUpRight size={18} aria-hidden="true" />
        </div>
      </Link>
    </article>
  );
}
