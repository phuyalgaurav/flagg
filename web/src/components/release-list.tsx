import { Monitor, Smartphone, TabletSmartphone } from "lucide-react";
import { platforms, type Platform } from "@/lib/games";
import { downloadFor } from "@/lib/server/releases";

const clients = [
  { id: "windows", Icon: Monitor },
  { id: "android", Icon: Smartphone },
  { id: "ios", Icon: TabletSmartphone },
] satisfies { id: Platform; Icon: typeof Monitor }[];

export function ReleaseList() {
  return (
    <ul className="release-list">
      {clients.map(({ id, Icon }) => {
        const release = downloadFor(id);
        const platform = platforms[id];
        return (
          <li className="release-row" id={id} key={id}>
            <Icon size={22} aria-hidden="true" />
            <div className="release-info">
              <h3>{platform.name}</h3>
              <p>{platform.description}</p>
            </div>
            {release ? (
              <a href={release.href} className="button button-secondary">Get Flagg for {platform.name}</a>
            ) : (
              <span className="release-status">Download unavailable</span>
            )}
          </li>
        );
      })}
    </ul>
  );
}
