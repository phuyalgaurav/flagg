import { timingSafeEqual } from "node:crypto";
import { NextResponse } from "next/server";
import {
  checkoutAvailability,
  checkoutDatabase,
  verifyOrder,
  type OwnedOrder,
} from "@/app/checkout/orders-server";

export const runtime = "nodejs";

export async function POST(request: Request) {
  const secret = process.env.CHECKOUT_RECONCILE_SECRET;
  const database = checkoutDatabase();
  if (!database || !secret || secret.length < 32) {
    return NextResponse.json({ error: "Reconciliation is unavailable." }, { status: 503 });
  }
  const expected = Buffer.from("Bearer " + secret);
  const provided = Buffer.from(request.headers.get("authorization") ?? "");
  if (expected.length !== provided.length || !timingSafeEqual(expected, provided)) {
    return NextResponse.json({ error: "Unauthorized." }, { status: 401 });
  }

  const providers = Object.entries(checkoutAvailability())
    .filter(([, enabled]) => enabled)
    .map(([provider]) => provider);
  if (providers.length === 0) return NextResponse.json({ checked: 0, unavailable: 0 });

  const cutoff = new Date(Date.now() - 60_000).toISOString();
  const { data, error } = await database
    .from("checkout_orders")
    .select("id,user_id,provider,provider_reference,provider_checkout_url,amount_minor,currency,status,last_checked_at")
    .in("provider", providers)
    .in("status", ["pending", "paid"])
    .not("provider_reference", "is", null)
    .lt("last_checked_at", cutoff)
    .order("last_checked_at")
    .order("created_at")
    .limit(12)
    .overrideTypes<OwnedOrder[]>();
  if (error) return NextResponse.json({ error: "Unable to load test orders." }, { status: 503 });

  const results = await Promise.allSettled(data.map(async (order) => {
    try {
      await verifyOrder(order);
    } catch (error) {
      // Give other outstanding orders a turn if a provider is unavailable.
      await database.from("checkout_orders")
        .update({ last_checked_at: new Date().toISOString() })
        .eq("id", order.id)
        .lt("last_checked_at", cutoff);
      throw error;
    }
  }));

  return NextResponse.json({
    checked: results.length,
    unavailable: results.filter((result) => result.status === "rejected").length,
  });
}
