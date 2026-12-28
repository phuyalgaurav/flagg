import Link from "next/link";

export default function NotFound() {
  return (
    <main className="wrap missing">
      <h1>Page retired.</h1>
      <Link href="/">Visit the Flagg archive →</Link>
    </main>
  );
}
