import type { Metadata } from "next";
import Link from "next/link";
import { GameLibrary } from "@/components/game-library";

export const metadata: Metadata = {
  title: "Game library",
  description: "Browse Flagg’s planned Windows, Android, and iOS game profiles.",
  alternates: { canonical: "/games" },
};

export default function GamesPage() {
  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>Find your game.</h1>
        <p>Check planned platform support before you install.</p>
      </header>
      <GameLibrary />
      <Link href="/pricing" className="button button-primary library-plans">Compare prepaid passes</Link>
    </div>
  );
}
