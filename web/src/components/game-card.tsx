import Image from "next/image";
import Link from "next/link";
import { gameHref, platforms, type Game } from "@/lib/games";

export function GameCard({ game }: { game: Game }) {
  return (
    <article className="game-card">
      <Link href={gameHref(game)} className="game-card-link">
        <div className={"game-card-art tone-" + game.tone}>
          <Image src={"/art/" + game.art + ".webp"} alt="" fill sizes="(max-width: 620px) 100vw, (max-width: 950px) 50vw, 33vw" />
          <span className="game-genre">{game.genre}</span>
        </div>
        <div className="game-card-caption">
          <h3>{game.title}</h3>
          <p>{game.platforms.map((id) => platforms[id].name).join(" · ")}</p>
        </div>
      </Link>
    </article>
  );
}
