import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { notFound } from "next/navigation";
import { downloadFor } from "@/lib/server/releases";
import { getGameCatalog } from "@/lib/game-catalog";
import { gameArt, gameHref, games, platforms } from "@/lib/games";

type Props = { params: Promise<{ slug: string }> };

export function generateStaticParams() {
  return games.map(({ slug }) => ({ slug }));
}

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { slug } = await params;
  const game = (await getGameCatalog()).find((entry) => entry.slug === slug);
  return game ? {
    title: game.title,
    description: "Flagg routing profile and platform information for " + game.title + ".",
    alternates: { canonical: gameHref(game) },
  } : { title: "Game not found" };
}

export default async function GamePage({ params }: Props) {
  const { slug } = await params;
  const game = (await getGameCatalog()).find((entry) => entry.slug === slug);
  if (!game) notFound();
  const artwork = gameArt(game);

  return (
    <div className="container interior-page">
      <Link href="/games" className="back-link">Back to games</Link>
      <div className={artwork ? "game-detail" : "game-detail game-detail-text"}>
        {artwork ? (
          <div className="detail-art">
            <Image src={artwork} alt="" fill sizes="(max-width: 810px) 100vw, 55vw" />
          </div>
        ) : null}
        <div className="detail-copy">
          <p className="eyebrow">{game.genre}</p>
          <h1>{game.title}</h1>
          <p>{game.routingStatus === "profile_approved" ? "Routing profile approved. Check client availability." :
            game.routingStatus === "planned" ? "Routing profile in qualification." : "Check current release availability."}</p>
          <div className="profile-list">
            {game.platforms.map((id) => (
              <section key={id} className="profile-row">
                <h2>{platforms[id].name}</h2>
                <p>{downloadFor(id) ? "Flagg app available" : "Flagg app in development"}</p>
              </section>
            ))}
          </div>
          <div className="actions">
            <Link href="/downloads" className="button button-primary">Check release availability</Link>
            <Link href="/support#routing" className="button button-secondary">Routing help</Link>
          </div>
        </div>
      </div>
    </div>
  );
}
