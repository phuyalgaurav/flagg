import Image from "next/image";

const portraits = [
  { id: "ahri", name: "Ahri from League of Legends" },
  { id: "jett", name: "Jett from VALORANT" },
  { id: "pubg", name: "PUBG MOBILE battlegrounds fighter" },
  { id: "miya", name: "Miya from Mobile Legends" },
] as const;

export function HeroArtwork() {
  return (
    <figure className="launch-art" aria-label="Artwork from five games">
      <div className="launch-portraits">
        {portraits.map(({ id, name }) => (
          <div className={`launch-portrait launch-${id}`} key={id}>
            <Image
              src={`/art/hero/${id}.webp`}
              alt={name}
              fill
              sizes="(max-width: 720px) 32vw, 23vw"
              fetchPriority={id === "jett" ? "high" : "auto"}
              loading="eager"
            />
          </div>
        ))}
      </div>
      <div className="launch-kelly">
        <Image
          src="/art/hero/kelly.webp"
          alt="Kelly from Free Fire"
          fill
          sizes="(max-width: 720px) 39vw, 21vw"
          loading="eager"
        />
      </div>
    </figure>
  );
}
