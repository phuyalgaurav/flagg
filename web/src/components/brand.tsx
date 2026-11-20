import Link from "next/link";

export function Brand() {
  return (
    <Link href="/" className="wordmark" aria-label="Flagg home">
      <svg viewBox="0 0 30 30" width="30" height="30" aria-hidden="true">
        <rect width="30" height="30" rx="8" fill="var(--accent)" />
        <path d="M10 23V8h11l-3 4 3 4H10" fill="none" stroke="var(--accent-ink)" strokeWidth="1.8" strokeLinejoin="round" strokeLinecap="round" />
      </svg>
      Flagg
    </Link>
  );
}
