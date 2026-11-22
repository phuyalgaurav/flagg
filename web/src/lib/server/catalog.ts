import "server-only";
import contract from "@/lib/product-contract.json";
import { backend, platformHeaders } from "./platform";

type Plan = (typeof contract.plans)[number];
type Wallet = { id: string; label: string };
type PaymentMode = "sandbox" | "live" | "disabled";
const walletIds = new Set(["esewa", "khalti", "cellpay"]);

function isPlan(value: unknown): value is Plan {
  if (!value || typeof value !== "object") return false;
  const p = value as Partial<Plan>;
  return (
    typeof p.id === "string" && /^[a-z0-9-]{1,32}$/.test(p.id) &&
    typeof p.name === "string" && typeof p.label === "string" &&
    p.currency === "NPR" && Number.isSafeInteger(p.amountMinor) && Number(p.amountMinor) > 0 &&
    Number.isSafeInteger(p.days) && Number(p.days) > 0
  );
}

function isWallet(value: unknown): value is Wallet {
  if (!value || typeof value !== "object") return false;
  const wallet = value as Partial<Wallet>;
  return typeof wallet.id === "string" && walletIds.has(wallet.id) && typeof wallet.label === "string";
}

export async function checkoutCatalog(): Promise<{ plans: Plan[]; wallets: Wallet[]; paymentMode: PaymentMode; promoAvailable: boolean }> {
  try {
    const response = await fetch(new URL("/platform/api/v1/catalog/", backend), {
      headers: await platformHeaders(),
      redirect: "error",
      cache: "no-store",
      signal: AbortSignal.timeout(2500),
    });
    if (!response.ok) throw new Error("Catalog unavailable");
    const data = await response.json() as { plans?: unknown; wallets?: unknown; paymentMode?: unknown; promoAvailable?: unknown };
    if (!Array.isArray(data.plans) || !data.plans.length || !data.plans.every(isPlan) ||
        !Array.isArray(data.wallets) || !data.wallets.every(isWallet)) {
      throw new Error("Invalid catalog response");
    }
    const paymentMode = data.paymentMode === "live" || data.paymentMode === "disabled"
      ? data.paymentMode : "sandbox";
    return { plans: data.plans, wallets: data.wallets, paymentMode, promoAvailable: data.promoAvailable === true };
  } catch {
    return { plans: contract.plans, wallets: [], paymentMode: "disabled", promoAvailable: false };
  }
}
