import type { MetadataRoute } from "next";
import { getGameCatalog } from "@/lib/game-catalog";
import { gameHref } from "@/lib/games";
import { navigation, publicOrigin } from "@/lib/site";

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const games = await getGameCatalog();
  return ["/", ...navigation.map(({ href }) => href), ...games.map(gameHref), "/privacy"]
    .map((path) => ({ url: publicOrigin + path }));
}
