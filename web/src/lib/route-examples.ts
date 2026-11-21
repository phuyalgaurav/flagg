export const apexRouteExample = {
  id: "apex",
  title: "Apex Legends",
  region: "Singapore",
  direct: 84,
  relay: 58,
} as const;

export const routeExamples = [
  apexRouteExample,
  { id: "destiny", title: "Destiny 2", region: "Singapore", direct: 80, relay: 52 },
  { id: "counter-strike", title: "Counter-Strike 2", region: "India", direct: 43, relay: 55 },
] as const;
