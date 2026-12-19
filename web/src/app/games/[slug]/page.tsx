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
    description: "Find Flagg support and app availability for " + game.title + ".",
    alternates: { canonical: gameHref(game) },
  } : { title: "Game not found" };
}

export default async function GamePage({ params }: Props) {
  const { slug } = await params;
  const game = (await getGameCatalog()).find((entry) => entry.slug === slug);
  if (!game) notFound();
  const artwork = gameArt(game);
  const supported = game.routingStatus === "profile_approved";
  const appAvailable = game.platforms.some(downloadFor);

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
          <p>{supported ? "Run a connection check in Flagg before you queue. Your first hour of optimized play is free." :
            game.routingStatus === "planned" ? "Flagg support for this game is planned." : "Support for this title could not be confirmed right now."}</p>
          <div className="profile-list">
            {game.platforms.map((id) => (
              <section key={id} className="profile-row">
                <h2>{platforms[id].name}</h2>
                <p>{downloadFor(id) ? <Link href={"/downloads#" + id}>See the Flagg app</Link> : "Flagg download unavailable"}</p>
              </section>
            ))}
          </div>
          <div className="actions">
            {supported ? (
              <Link href="/downloads" className="button button-primary">{appAvailable ? "Get Flagg free" : "See app availability"}</Link>
            ) : (
              <Link href="/games" className="button button-primary">Browse other games</Link>
            )}
            <Link href="/support#routing" className="text-link">Connection help</Link>
          </div>
        </div>
      </div>
    </div>
  );
}
