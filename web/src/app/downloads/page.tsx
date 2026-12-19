import type { Metadata } from "next";
import Link from "next/link";
import { ReleaseList } from "@/components/release-list";

export const metadata: Metadata = {
  title: "Downloads",
  description: "Get Flagg for your device and try your first hour of optimized play free.",
  alternates: { canonical: "/downloads" },
};

export default function DownloadsPage() {
  return (
    <div className="container interior-page">
      <header className="page-heading">
        <h1>Get Flagg.</h1>
        <p>Your first hour of optimized play is free. Choose your device below to see whether the app is available.</p>
      </header>
      <ReleaseList />
      <Link href="/games" className="button button-secondary download-games-link">Check support for your game</Link>
    </div>
  );
}
