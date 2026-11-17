import "server-only";
import { createHmac, timingSafeEqual } from "node:crypto";

const formEndpoint = "https://rc-epay.esewa.com.np/api/epay/main/v2/form";
const statusEndpoint = "https://uat.esewa.com.np/api/epay/transaction/status/";
const requestFields = "total_amount,transaction_uuid,product_code";
const responseFields = "transaction_code,status,total_amount,transaction_uuid,product_code,signed_field_names";

type EsewaOrder = { orderId: string; amountMinor: number };
type EsewaVerification =
  | { status: "paid"; transactionId: string }
  | { status: "pending" | "canceled" | "refunded" };

export function getEsewaConfig() {
  const productCode = process.env.ESEWA_UAT_PRODUCT_CODE?.trim();
  const secret = process.env.ESEWA_UAT_SECRET_KEY;
  if (!productCode || !/^[A-Za-z0-9_-]{1,80}$/.test(productCode) || !secret) {
    return null;
  }
  return { productCode, secret };
}

function formatAmount(minor: number): string {
  if (!Number.isSafeInteger(minor) || minor <= 0 || minor > 100_000_000) {
    throw new Error("Invalid order amount");
  }
  const rupees = Math.floor(minor / 100);
  const paisa = minor % 100;
  return paisa ? `${rupees}.${String(paisa).padStart(2, "0")}` : String(rupees);
}

function readAmount(value: unknown): number | null {
  if (typeof value !== "string" && typeof value !== "number") return null;
  const text = String(value);
  if (!/^(?:\d{1,7}|\d{1,3}(?:,\d{3}){1,2})(?:\.\d{1,2})?$/.test(text)) return null;
  const [rupees, paisa = ""] = text.replace(/,/g, "").split(".");
  return Number(rupees) * 100 + Number(paisa.padEnd(2, "0"));
}

function sign(fields: Record<string, string>, keys: string, secret: string) {
  const message = keys.split(",").map((key) => `${key}=${fields[key]}`).join(",");
  return createHmac("sha256", secret).update(message).digest("base64");
}

function assertOrder(input: EsewaOrder) {
  if (!/^[A-Za-z0-9-]{1,64}$/.test(input.orderId)) throw new Error("Invalid payment reference");
  return formatAmount(input.amountMinor);
}

export function makeEsewaCheckout(input: EsewaOrder & { successUrl: string; failureUrl: string }) {
  const config = getEsewaConfig();
  if (!config) throw new Error("eSewa test checkout is unavailable");
  const amount = assertOrder(input);
  const fields = {
    amount,
    tax_amount: "0",
    total_amount: amount,
    transaction_uuid: input.orderId,
    product_code: config.productCode,
    product_service_charge: "0",
    product_delivery_charge: "0",
    success_url: input.successUrl,
    failure_url: input.failureUrl,
    signed_field_names: requestFields,
  };
  return {
    action: formEndpoint,
    fields: { ...fields, signature: sign(fields, requestFields, config.secret) },
  };
}

function validateCallback(
  encoded: string,
  order: EsewaOrder,
  config: NonNullable<ReturnType<typeof getEsewaConfig>>,
) {
  if (!encoded || encoded.length > 4096 || !/^[A-Za-z0-9+/]+={0,2}$/.test(encoded)) {
    throw new Error("Invalid eSewa return");
  }
  const parsed: unknown = JSON.parse(Buffer.from(encoded, "base64").toString("utf8"));
  if (!parsed || typeof parsed !== "object" || Array.isArray(parsed)) {
    throw new Error("Invalid eSewa return");
  }
  const fields: Record<string, string> = {};
  const record = parsed as Record<string, unknown>;
  for (const key of [...responseFields.split(","), "signature"]) {
    const value = record[key];
    if (typeof value !== "string" || value.length > 256) throw new Error("Invalid eSewa return");
    fields[key] = value;
  }
  if (
    fields.signed_field_names !== responseFields ||
    fields.transaction_uuid !== order.orderId ||
    fields.product_code !== config.productCode ||
    fields.status !== "COMPLETE" ||
    readAmount(fields.total_amount) !== order.amountMinor ||
    !/^[A-Za-z0-9_-]{1,128}$/.test(fields.transaction_code) ||
    !/^[A-Za-z0-9+/]{43}=$/.test(fields.signature)
  ) {
    throw new Error("eSewa return did not match the order");
  }
  const actual = Buffer.from(fields.signature, "base64");
  const expected = Buffer.from(sign(fields, responseFields, config.secret), "base64");
  if (actual.length !== expected.length || !timingSafeEqual(actual, expected)) {
    throw new Error("Invalid eSewa signature");
  }
  return fields.transaction_code;
}

export async function verifyEsewaOrder(
  input: EsewaOrder & { callbackData?: string },
): Promise<EsewaVerification> {
  const config = getEsewaConfig();
  if (!config) throw new Error("eSewa test checkout is unavailable");
  const amount = assertOrder(input);
  const callbackRef = input.callbackData === undefined
    ? undefined
    : validateCallback(input.callbackData, input, config);
  const query = new URLSearchParams({
    product_code: config.productCode,
    total_amount: amount,
    transaction_uuid: input.orderId,
  });
  const response = await fetch(`${statusEndpoint}?${query}`, {
    cache: "no-store",
    redirect: "error",
    signal: AbortSignal.timeout(8_000),
    headers: { Accept: "application/json" },
  });
  if (!response.ok) throw new Error("eSewa status check did not complete");
  const payload: unknown = await response.json();
  if (!payload || typeof payload !== "object" || Array.isArray(payload)) {
    throw new Error("Invalid eSewa status response");
  }
  const record = payload as Record<string, unknown>;
  if (
    record.product_code !== config.productCode ||
    record.transaction_uuid !== input.orderId ||
    readAmount(record.total_amount) !== input.amountMinor
  ) {
    throw new Error("eSewa verification did not match the order");
  }
  switch (record.status) {
    case "COMPLETE": {
      const ref = record.ref_id;
      if (typeof ref !== "string" || !/^[A-Za-z0-9_-]{1,128}$/.test(ref) || (callbackRef && callbackRef !== ref)) {
        throw new Error("Invalid eSewa transaction reference");
      }
      return { status: "paid", transactionId: ref };
    }
    case "FULL_REFUND":
      return { status: "refunded" };
    case "CANCELED":
      return { status: "canceled" };
    case "NOT_FOUND":
    case "PENDING":
    case "AMBIGUOUS":
    case "PARTIAL_REFUND":
      return { status: "pending" };
    default:
      throw new Error("Unknown eSewa payment status");
  }
}
