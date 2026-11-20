import "server-only";
import { createClient } from "@supabase/supabase-js";
import { getSiteOrigin, getSupabaseConfig } from "@/lib/supabase/config";
import { getEsewaConfig, verifyEsewaOrder } from "@/lib/payments/esewa";
import { getKhaltiKey, verifyKhalti } from "./khalti-server";
import { isEnabledProvider, type EnabledProvider, type Provider, type Verification } from "./plan";

type OrderStatus = Verification["status"];

export type OwnedOrder = {
  id: string;
  user_id: string;
  provider: Provider;
  provider_reference: string | null;
  provider_checkout_url: string | null;
  amount_minor: number;
  plan_id: string;
  duration_seconds: number;
  currency: "NPR";
  status: OrderStatus;
  last_checked_at: string;
};

export function checkoutDatabase() {
  const config = getSupabaseConfig();
  const secret = process.env.SUPABASE_SECRET_KEY;
  if (!config || !secret || secret.startsWith("sb_publishable_")) return null;
  return createClient(config.url, secret, {
    auth: { autoRefreshToken: false, persistSession: false },
  });
}

export function checkoutAvailability(): Record<Provider, boolean> {
  const databaseReady = Boolean(checkoutDatabase() && getSiteOrigin());
  return {
    esewa: databaseReady && Boolean(getEsewaConfig()),
    khalti: databaseReady && Boolean(getKhaltiKey()),
    fonepay: false,
  };
}

export function checkoutReturnPath(order: string) {
  return "/checkout/return?" + new URLSearchParams({ order });
}

export function checkoutProviderReturnPath(provider: EnabledProvider, order: string) {
  return "/api/checkout/provider-return/" + provider + "/" + order;
}

export async function getOwnedOrder(id: string, userId: string) {
  const database = checkoutDatabase();
  if (!database) return null;
  const { data, error } = await database
    .from("checkout_orders")
    .select("id,user_id,provider,provider_reference,provider_checkout_url,amount_minor,plan_id,duration_seconds,currency,status,last_checked_at")
    .eq("id", id)
    .eq("user_id", userId)
    .maybeSingle<OwnedOrder>();

  if (error) throw new Error("Unable to read the test order.");
  return data;
}

export async function verifyOrder(order: OwnedOrder, callbackData?: string) {
  const database = checkoutDatabase();
  if (!database || !order.provider_reference || !isEnabledProvider(order.provider)) return;

  const result: Verification = order.provider === "esewa"
    ? await verifyEsewaOrder({ orderId: order.id, amountMinor: order.amount_minor, callbackData })
    : await verifyKhalti(order.provider_reference, order.amount_minor);

  const { error } = await database.rpc("apply_flagg_test_checkout_verification", {
    p_order_id: order.id,
    p_status: result.status,
    p_transaction_id: result.status === "paid" ? result.transactionId : null,
  });
  if (error) throw new Error("Unable to record the verified test order.");
}

export async function readCheckoutForm(request: Request) {
  if (!request.headers.get("content-type")?.startsWith("application/x-www-form-urlencoded")) {
    return null;
  }
  const reader = request.body?.getReader();
  if (!reader) return null;
  const chunks: Buffer[] = [];
  let length = 0;

  try {
    for (;;) {
      const next = await reader.read();
      if (next.done) {
        return new URLSearchParams(Buffer.concat(chunks, length).toString("utf8"));
      }
      length += next.value.byteLength;
      if (length > 1024) {
        await reader.cancel();
        return null;
      }
      chunks.push(Buffer.from(next.value));
    }
  } finally {
    reader.releaseLock();
  }
}
