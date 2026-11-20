import "server-only";
import { type Verification } from "./plan";

const sandboxApi = "https://dev.khalti.com/api/v2/epayment/";
const sandboxPaymentOrigin = "https://test-pay.khalti.com";
const referencePattern = /^[A-Za-z0-9_-]{8,128}$/;

export function getKhaltiKey() {
  const key = process.env.KHALTI_SANDBOX_SECRET_KEY?.trim();
  return key && /^[A-Za-z0-9_-]{12,256}$/.test(key) ? key : null;
}

async function requestKhalti(path: "initiate/" | "lookup/", payload: object) {
  const key = getKhaltiKey();
  if (!key) throw new Error("Khalti sandbox is not configured.");

  const response = await fetch(sandboxApi + path, {
    method: "POST",
    headers: { Authorization: "Key " + key, "Content-Type": "application/json" },
    body: JSON.stringify(payload),
    signal: AbortSignal.timeout(8_000),
    cache: "no-store",
    redirect: "error",
  });
  if (!response.ok && !(path === "lookup/" && response.status === 400)) {
    throw new Error("Khalti did not accept the request.");
  }

  const data: unknown = await response.json();
  if (!data || typeof data !== "object" || Array.isArray(data)) {
    throw new Error("Unexpected Khalti response.");
  }
  return data as Record<string, unknown>;
}

export function khaltiPaymentUrl(raw: string, reference: string) {
  const url = new URL(raw);
  if (url.origin !== sandboxPaymentOrigin || url.pathname !== "/" || url.hash ||
      url.username || url.password || url.searchParams.get("pidx") !== reference) {
    throw new Error("Unexpected Khalti hosted checkout URL.");
  }
  return url;
}

export async function initiateKhalti(input: {
  orderId: string;
  amountMinor: number;
  purchaseName: string;
  returnUrl: string;
  siteUrl: string;
}) {
  const data = await requestKhalti("initiate/", {
    purchase_order_id: input.orderId,
    purchase_order_name: input.purchaseName,
    amount: input.amountMinor,
    return_url: input.returnUrl,
    website_url: input.siteUrl,
  });
  const reference = data.pidx;
  if (typeof reference !== "string" || !referencePattern.test(reference) ||
      typeof data.payment_url !== "string") {
    throw new Error("Missing Khalti checkout details.");
  }
  return { reference, url: khaltiPaymentUrl(data.payment_url, reference) };
}

export async function verifyKhalti(reference: string, amountMinor: number): Promise<Verification> {
  if (!referencePattern.test(reference)) throw new Error("Unexpected stored Khalti reference.");

  const result = await requestKhalti("lookup/", { pidx: reference });
  if (result.pidx !== reference || result.total_amount !== amountMinor) {
    throw new Error("Khalti order or amount does not match.");
  }

  if (result.status === "Partially Refunded") return { status: "pending" };
  if (result.status === "Refunded" && result.refunded === true) return { status: "refunded" };
  if (result.status === "User canceled") return { status: "canceled" };
  if (result.status === "Expired") return { status: "expired" };
  if (result.status === "Pending" || result.status === "Initiated") return { status: "pending" };
  if (result.status === "Completed" && result.refunded === false &&
      typeof result.transaction_id === "string" && referencePattern.test(result.transaction_id)) {
    return { status: "paid", transactionId: result.transaction_id };
  }

  throw new Error("Khalti reported an unrecognized payment state.");
}
