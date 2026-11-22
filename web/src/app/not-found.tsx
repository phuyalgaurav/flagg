import Link from "next/link";

export default function NotFound() {
  return (
    <div className="container reading-page">
      <header className="page-heading">
        <h1>Page unavailable</h1>
        <p>Browse the current Flagg site from the home page or game library.</p>
      </header>
      <div className="actions">
        <Link href="/" className="button button-primary">Flagg home</Link>
        <Link href="/games" className="button button-secondary">Game library</Link>
      </div>
    </div>
  );
}
