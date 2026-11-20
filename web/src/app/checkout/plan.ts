import contract from "@/lib/product-contract.json";

export const paidPlans = contract.plans;
export function getPaidPlan(id: unknown) {
  return typeof id === "string" ? paidPlans.find((plan) => plan.id === id) : undefined;
}
export function formatAmount(amountMinor: number) {
  return `NPR ${amountMinor / 100}`;
}

export const uuid = /^[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i;

export type EnabledProvider = "esewa" | "khalti";
export type Provider = EnabledProvider | "fonepay";
export const providerNames: Record<Provider, string> = {
  esewa: "eSewa",
  khalti: "Khalti",
  fonepay: "Fonepay",
};

export function isEnabledProvider(input: string): input is EnabledProvider {
  return input === "esewa" || input === "khalti";
}

export type Verification =
  | { status: "paid"; transactionId: string }
  | { status: "pending" | "refunded" | "canceled" | "expired" };
