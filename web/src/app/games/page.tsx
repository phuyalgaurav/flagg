import type { Metadata } from "next";
import Link from "next/link";
import { getGameCatalog } from "@/lib/game-catalog";
import { GameLibrary } from "@/components/game-library";

export const metadata: Metadata = {
  title: "Game library",
  description: "Browse Flagg’s game catalog and check Windows, Android, and iOS routing profile status.",
  alternates: { canonical: "/games" },
};

export default async function GamesPage() {
  const games = await getGameCatalog();
  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>Find your game.</h1>
        <p>Check each title’s platforms and routing profile before you install.</p>
      </header>
      <GameLibrary games={games} />
      <Link href="/pricing" className="button button-primary library-plans">Compare prepaid passes</Link>
    </div>
  );
}
