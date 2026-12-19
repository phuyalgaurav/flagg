import type { Metadata } from "next";
import Link from "next/link";
import { getGameCatalog } from "@/lib/game-catalog";
import { GameLibrary } from "@/components/game-library";

export const metadata: Metadata = {
  title: "Game library",
  description: "Find your game in the Flagg library and check support for your device.",
  alternates: { canonical: "/games" },
};

export default async function GamesPage() {
  const games = await getGameCatalog();
  return (
    <div className="container interior-page">
      <header className="page-heading library-heading">
        <h1>Find your game.</h1>
        <p>Search for the title you queue for and check its Flagg support.</p>
      </header>
      <GameLibrary games={games} />
      <Link href="/downloads" className="button button-secondary library-download">See app availability</Link>
    </div>
  );
}
