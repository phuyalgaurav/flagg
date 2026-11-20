import { cache } from "react";
import { games, platforms, type Game, type Platform } from "./games";

const catalogUrl = "https://backend.flagg.dankey.tech/routing/v1/games";

function isPlatform(value: unknown): value is Platform {
  return typeof value === "string" && Object.hasOwn(platforms, value);
}

function parseGame(record: unknown): Game | null {
  if (typeof record !== "object" || record === null) return null;
  const { id, name, genre, platforms: supportedPlatforms, routingStatus } = record as Record<string, unknown>;
  if (
    typeof id !== "string" || !/^[a-z][a-z0-9-]{0,47}$/.test(id) ||
    typeof name !== "string" || !name.trim() || name.length > 100 ||
    typeof genre !== "string" || !genre.trim() || genre.length > 80 ||
    !Array.isArray(supportedPlatforms) || !supportedPlatforms.length || !supportedPlatforms.every(isPlatform) ||
    (routingStatus !== "profile_approved" && routingStatus !== "planned")
  ) return null;

  return {
    slug: id,
    title: name,
    genre,
    platforms: [...new Set(supportedPlatforms)],
    routingStatus,
  };
}

export const getGameCatalog = cache(async (): Promise<readonly Game[]> => {
  try {
    const response = await fetch(catalogUrl, {
      next: { revalidate: 120 },
      signal: AbortSignal.timeout(3500),
    });
    if (!response.ok) return games;
    const payload: unknown = await response.json();
    if (typeof payload !== "object" || payload === null || !("games" in payload) || !Array.isArray(payload.games)) {
      return games;
    }
    if (payload.games.length > 100) return games;
    const entries = new Map<string, Game>();
    for (const record of payload.games) {
      const game = parseGame(record);
      if (game) entries.set(game.slug, game);
    }
    if (!entries.size) return games;

    return [
      ...games.map((game) => entries.get(game.slug) ?? game),
      ...[...entries.values()].filter((game) => !games.some(({ slug }) => slug === game.slug)),
    ];
  } catch {
    return games;
  }
});
