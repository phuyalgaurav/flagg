import type { MetadataRoute } from "next";
import { gameHref, games } from "@/lib/games";
import { navigation, publicOrigin } from "@/lib/site";

export default function sitemap(): MetadataRoute.Sitemap {
  return ["/", ...navigation.map(({ href }) => href), ...games.map(gameHref), "/privacy"]
    .map((path) => ({ url: publicOrigin + path }));
}
