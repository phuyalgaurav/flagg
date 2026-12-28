import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Flagg — Open-source game routing archive",
  description:
    "Why I stopped building Flagg, how a relay could improve a game connection, and the source code I’m sharing.",
};

export default function Layout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
