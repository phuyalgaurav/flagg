"use client";

import { useState } from "react";
import { Search } from "lucide-react";
import { gameArt, platforms, type Game, type Platform } from "@/lib/games";
import { GameCard } from "./game-card";

const platformOptions = Object.keys(platforms) as Platform[];

export function GameLibrary({ games }: { games: readonly Game[] }) {
  const [search, setSearch] = useState("");
  const [platform, setPlatform] = useState<Platform | "all">("all");
  const [approvedOnly, setApprovedOnly] = useState(false);
  const query = search.trim().toLowerCase();
  const filtered = games.filter((game) =>
    (!approvedOnly || game.routingStatus === "profile_approved") &&
    (platform === "all" || game.platforms.includes(platform)) &&
    (game.title.toLowerCase().includes(query) || game.genre.toLowerCase().includes(query)),
  );

  const illustrated = filtered.filter(gameArt);
  const additional = filtered.filter((game) => !gameArt(game));

  function reset() {
    setSearch("");
    setPlatform("all");
    setApprovedOnly(false);
  }

  return (
    <section className="game-library" aria-label="Game library">
      <div className="filter-bar">
        <div className="filter-options" role="group" aria-label="Filter by platform">
          <button type="button" aria-pressed={platform === "all"} onClick={() => setPlatform("all")}>All games</button>
          {platformOptions.map((id) => (
            <button key={id} type="button" aria-pressed={platform === id} onClick={() => setPlatform(id)}>
              {platforms[id].name}
            </button>
          ))}
        </div>
        <label className="game-search">
          <Search size={18} aria-hidden="true" />
          <span className="sr-only">Search games</span>
          <input type="search" autoComplete="off" placeholder="Search games" value={search} onChange={(event) => setSearch(event.target.value)} />
        </label>
      </div>
      <div className="library-results-bar">
        <p className="library-count" role="status">{filtered.length} {filtered.length === 1 ? "game" : "games"} found</p>
        <label className="library-status-filter">
          <input type="checkbox" checked={approvedOnly} onChange={(event) => setApprovedOnly(event.target.checked)} />
          Approved relay profiles only
        </label>
      </div>
      {filtered.length ? (
        <>
          {illustrated.length > 0 && (
            <div className="game-grid illustrated-games">{illustrated.map((game) => <GameCard game={game} key={game.slug} />)}</div>
          )}
          {additional.length > 0 && (
            <div className="game-grid additional-games">{additional.map((game) => <GameCard game={game} key={game.slug} />)}</div>
          )}
        </>
      ) : (
        <div className="panel empty-state">
          <h2>No games found</h2>
          <p>Try a different title or clear the filters.</p>
          <button type="button" className="button button-secondary" onClick={reset}>Clear filters</button>
        </div>
      )}
    </section>
  );
}
