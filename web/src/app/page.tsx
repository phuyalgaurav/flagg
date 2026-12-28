import Image from "next/image";
import { ArrowDown, ArrowUp, ArrowUpRight, FileArchive } from "lucide-react";
import { Terrain } from "./terrain";

export default function Home() {
  return (
    <div className="wrap" id="top">
      <header>
        <Image
          src="/brand/flagg-logo.svg"
          width={115}
          height={32}
          alt="Flagg"
          unoptimized
        />
        <nav>
          <a href="#story">Why we stopped</a>
          <a href="#source">
            Source code <ArrowDown size={16} />
          </a>
        </nav>
      </header>
      <main>
        <section className="hero">
          <div>
            <div className="tag">
              <span />
              Open source · Archived
            </div>
            <h1>
              A better route
              <br />
              to the <em>game.</em>
            </h1>
            <p>
              We built Flagg to lower ping for players in Nepal. Development has
              ended, and the routing code is now open source.
            </p>
            <a className="button" href="#source">
              Explore the code <ArrowDown size={19} />
            </a>
          </div>
          <figure>
            <Terrain />
          </figure>
        </section>
        <section id="story" className="split">
          <div>
            <div className="tag">Project notes</div>
            <h2>Why we stopped</h2>
          </div>
          <div className="story">
            <h3>When an extra hop could help</h3>
            <p>
              A player in Kathmandu might reach a game server in Singapore
              through a congested link. A relay on another network could skip
              that bottleneck. Flagg compared both paths to the same target,
              checking delay, jitter and packet loss. If the relay didn’t show a
              clear advantage, Flagg kept the direct route.
            </p>
            <h3>Running a relay network in Nepal</h3>
            <p>
              Nepal’s telecommunications law requires a licence to operate
              covered services. We couldn’t establish whether we could run
              Flagg’s relays under the Nepal Telecommunications Authority’s
              rules. That uncertainty made us reluctant to launch.
            </p>
            <a href="https://www.nta.gov.np/uploads/contents/Telecom%20Act%20Upto%20date%20Eng.pdf#page=6">
              Telecommunications Act, section 21 <ArrowUpRight size={16} />
            </a>
            <h3>A faster route wasn’t worth a ban</h3>
            <p>
              With a relay, the game server sees the relay’s IP address. That
              can look like proxy use. Rules vary by game, and we couldn’t rule
              out account restrictions or bans for players. We decided to stop
              development.
            </p>
            <a href="https://help.playlostark.com/hc/en-us/articles/37754330044827-Account-Restrictions">
              How Lost Ark treats VPN use <ArrowUpRight size={16} />
            </a>
          </div>
        </section>
        <section id="source" className="split">
          <div>
            <div className="tag">MIT license</div>
            <h2>Routing code</h2>
          </div>
          <div>
            <p>
              Download the Go packages and tests for path selection, relay
              health, traffic controls and session reporting. Start with{" "}
              <code>internal/games/choice.go</code> to see how Flagg picked a
              route.
            </p>
            <p>
              This archive contains the routing components only. It runs locally
              without a Flagg account or relay network.
            </p>
            <a className="button" href="/flagg-routing.zip" download>
              <FileArchive size={19} /> Download source (.zip)
            </a>
          </div>
        </section>
      </main>
      <footer>
        Flagg · Nepal{" "}
        <a href="#top">
          Back to top <ArrowUp size={16} />
        </a>
      </footer>
    </div>
  );
}
