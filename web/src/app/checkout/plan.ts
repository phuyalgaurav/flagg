export const paidPlan = {
  name: "Flagg Plus",
  amountMinor: 39_900,
  currency: "NPR",
  label: "NPR 399",
  days: 30,
} as const;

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
