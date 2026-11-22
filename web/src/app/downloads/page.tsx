import type { Metadata } from "next";
import Link from "next/link";
import { ReleaseList } from "@/components/release-list";

export const metadata: Metadata = {
  title: "Downloads",
  description: "Check release availability for Flagg on Windows, Android, and iOS.",
  alternates: { canonical: "/downloads" },
};

export default function DownloadsPage() {
  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>Get Flagg.</h1>
        <p>Check release availability and see how routing works on your device.</p>
      </header>
      <ReleaseList />
      <Link href="/games" className="button button-secondary download-games-link">Browse the game library</Link>
    </div>
  );
}
