import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { notFound } from "next/navigation";
import { gameHref, games, platforms } from "@/lib/games";

type Props = { params: Promise<{ slug: string }> };

export function generateStaticParams() {
  return games.map(({ slug }) => ({ slug }));
}

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { slug } = await params;
  const game = games.find((entry) => entry.slug === slug);
  return game ? {
    title: game.title,
    description: "Planned Flagg routing compatibility for " + game.title + ".",
    alternates: { canonical: gameHref(game) },
  } : { title: "Game not found" };
}

export default async function GamePage({ params }: Props) {
  const { slug } = await params;
  const game = games.find((entry) => entry.slug === slug);
  if (!game) notFound();

  return (
    <div className="container interior-page">
      <Link href="/games" className="back-link">Back to games</Link>
      <div className="game-detail">
        <div className={"detail-art tone-" + game.tone}>
          <Image src={"/art/" + game.art + ".webp"} alt="" fill sizes="(max-width: 810px) 100vw, 55vw" />
        </div>
        <div className="detail-copy">
          <p className="eyebrow">{game.genre}</p>
          <h1>{game.title}</h1>
          <p>Planned routing profile</p>
          <div className="profile-list">
            {game.platforms.map((id) => (
              <section key={id} className="profile-row">
                <h2>{platforms[id].name}</h2>
                <p>{platforms[id].description}</p>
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
