export const platforms = {
  windows: {
    name: "Windows",
    description: "Routes traffic from approved game processes on Windows.",
  },
  android: {
    name: "Android",
    description: "Routes traffic from the selected Android game after VPN permission.",
  },
  ios: {
    name: "iOS",
    description: "Routes traffic to approved game destinations using an iOS packet tunnel.",
  },
} as const;

export type Platform = keyof typeof platforms;
export type RoutingStatus = "profile_approved" | "planned";
export type Game = {
  slug: string;
  title: string;
  genre: string;
  platforms: readonly Platform[];
  routingStatus?: RoutingStatus;
};

const pc = ["windows"] as const;
const mobile = ["android", "ios"] as const;

export const games: readonly Game[] = [
  { slug: "valorant", title: "VALORANT", genre: "Tactical shooter", platforms: pc },
  { slug: "counter-strike-2", title: "Counter-Strike 2", genre: "Tactical shooter", platforms: pc },
  { slug: "dota-2", title: "Dota 2", genre: "MOBA", platforms: pc },
  { slug: "pubg-mobile", title: "PUBG MOBILE", genre: "Battle royale", platforms: mobile },
  { slug: "free-fire", title: "Free Fire", genre: "Battle royale", platforms: mobile },
  { slug: "mobile-legends", title: "Mobile Legends", genre: "MOBA", platforms: mobile },
];

const titlesWithArtwork = new Set(games.map(({ slug }) => slug));

export function gameArt(game: Game) {
  return titlesWithArtwork.has(game.slug) ? `/art/games/${game.slug}.webp` : null;
}

export function gameHref(game: Game) {
  return "/games/" + game.slug;
}
