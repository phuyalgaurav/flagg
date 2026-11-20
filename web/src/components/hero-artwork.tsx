import Image from "next/image";

const artwork = [
  { portrait: "kelly", alt: "Kelly from Free Fire" },
  { portrait: "ahri", alt: "Ahri from League of Legends" },
  { portrait: "jett", alt: "Jett from VALORANT" },
  { portrait: "pubg", alt: "PUBG MOBILE battlegrounds fighter" },
  { portrait: "miya", alt: "Miya from Mobile Legends" },
] as const;

export function HeroArtwork() {
  return (
    <figure className="hero-lineup" aria-label="Publisher artwork from five games">
      {artwork.map(({ portrait, alt }) => (
        <div className={`lineup-panel lineup-${portrait}`} key={portrait}>
          <Image
            src={`/art/hero/${portrait}.webp`}
            alt={alt}
            fill
            sizes="(max-width: 600px) 21vw, (max-width: 900px) 18vw, 10vw"
            fetchPriority={portrait === "jett" ? "high" : "auto"}
            loading="eager"
          />
        </div>
      ))}
    </figure>
  );
}
