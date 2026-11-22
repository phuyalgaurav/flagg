import Image from "next/image";
import Link from "next/link";

export function Brand() {
  return (
    <Link href="/" className="wordmark" aria-label="Flagg home">
      <Image src="/brand/flagg-logo.svg" alt="" width={108} height={30} unoptimized />
    </Link>
  );
}
