import type { Metadata } from "next";
import Link from "next/link";
import { Monitor, Smartphone, TabletSmartphone } from "lucide-react";
import { platforms, type Platform } from "@/lib/games";
import { downloadFor } from "@/lib/server/releases";

export const metadata: Metadata = {
  title: "Downloads",
  description: "Check release availability for Flagg on Windows, Android, and iOS.",
  alternates: { canonical: "/downloads" },
};

const clients = [
  { id: "windows", Icon: Monitor, title: "Flagg for PC" },
  { id: "android", Icon: Smartphone, title: "Flagg for Android" },
  { id: "ios", Icon: TabletSmartphone, title: "Flagg for iPhone" },
] satisfies { id: Platform; Icon: typeof Monitor; title: string }[];

export default function DownloadsPage() {
  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>Get Flagg</h1>
        <p>Check release availability and see how routing works on your device.</p>
      </header>

      <div className="release-grid">
        {clients.map(({ id, Icon, title }) => {
          const release = downloadFor(id);
          return (
            <section className="panel release-card" aria-labelledby={id + "-release"} key={id}>
              <div className="release-top">
                <Icon size={30} aria-hidden="true" />
                <span className={release ? "state state-available" : "state"}>
                  {release ? "Available" : "In development"}
                </span>
              </div>
              <div>
                <h2 id={id + "-release"}>{title}</h2>
                <p>{platforms[id].description}</p>
              </div>
              {release ? (
                <a href={release.href} className="button button-primary">Get Flagg for {platforms[id].name}</a>
              ) : null}
            </section>
          );
        })}
      </div>
      <section className="pass-banner page-banner" aria-labelledby="download-next">
        <div>
          <h2 id="download-next">Check your game first</h2>
          <p>See the planned platform and routing scope for each title.</p>
        </div>
        <Link href="/games" className="button button-primary">Browse games</Link>
      </section>
    </div>
  );
}
