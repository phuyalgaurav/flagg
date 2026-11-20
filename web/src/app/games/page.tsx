import type { Metadata } from "next";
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
        <h1>Game library</h1>
        <p>Find a planned profile and check its platform and routing scope.</p>
      </header>
      <GameLibrary />
    </div>
  );
}
