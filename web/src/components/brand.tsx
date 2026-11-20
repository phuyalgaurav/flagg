import Link from "next/link";
import { Flag } from "lucide-react";

export function Brand() {
  return (
    <Link href="/" className="wordmark" aria-label="Flagg home">
      <span className="wordmark-icon"><Flag size={19} fill="currentColor" strokeWidth={1.75} aria-hidden="true" /></span>
      Flagg
    </Link>
  );
}
