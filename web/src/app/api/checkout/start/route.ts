import { NextResponse } from "next/server";
import { getSiteOrigin } from "@/lib/supabase/config";
import { getVerifiedUser } from "@/lib/supabase/server";
import { initiateKhalti, khaltiPaymentUrl } from "@/app/checkout/khalti-server";
import { isEnabledProvider, getPaidPlan, uuid } from "@/app/checkout/plan";
import {
  checkoutAvailability,
  checkoutDatabase,
  checkoutProviderReturnPath,
  checkoutReturnPath,
  getOwnedOrder,
  readCheckoutForm,
  type OwnedOrder,
} from "@/app/checkout/orders-server";

export const runtime = "nodejs";

export async function POST(request: Request) {
  const site = getSiteOrigin();
  const database = checkoutDatabase();
  if (!site || !database) {
    return NextResponse.json({ error: "Test checkout is unavailable." }, { status: 503 });
  }
  if (request.headers.get("origin") !== site.origin) {
    return NextResponse.json({ error: "Unexpected checkout origin." }, { status: 403 });
  }

  const form = await readCheckoutForm(request);
  const provider = form?.get("provider") ?? "";
  const paidPlan = getPaidPlan(form?.get("plan"));
  if (!paidPlan) return NextResponse.redirect(new URL("/pricing", site), 303);
  const retryPath = (state: string) => `/checkout?plan=${paidPlan.id}&state=${state}`;
  const user = await getVerifiedUser();
  if (!user) return NextResponse.redirect(new URL(`/auth/sign-in?next=${encodeURIComponent(`/checkout?plan=${paidPlan.id}`)}`, site), 303);
  const id = form?.get("attempt") ?? "";
  if (!isEnabledProvider(provider) || !uuid.test(id)) {
    return NextResponse.redirect(new URL(retryPath("retry"), site), 303);
  }
  if (!checkoutAvailability()[provider]) {
    return NextResponse.redirect(new URL(retryPath("unavailable"), site), 303);
  }

  const resume = (order: OwnedOrder) => {
    if (order.plan_id === paidPlan.id && order.provider === provider && order.status === "pending") {
      if (provider === "esewa" && order.provider_reference === id) {
        return NextResponse.redirect(new URL("/checkout/esewa/" + id, site), 303);
      }
      if (provider === "khalti" && order.provider_reference && order.provider_checkout_url) {
        return NextResponse.redirect(
          khaltiPaymentUrl(order.provider_checkout_url, order.provider_reference),
          303,
        );
      }
    }
    return NextResponse.redirect(new URL(checkoutReturnPath(id), site), 303);
  };

  try {
    const reservation = await database.rpc("reserve_flagg_test_checkout_v41", {
      p_id: id,
      p_user_id: user.id,
      p_provider: provider,
      p_plan_id: paidPlan.id,
    });
    if (reservation.error?.code === "P0001") {
      return NextResponse.redirect(new URL(retryPath("limit"), site), 303);
    }
    if (reservation.error) throw new Error("Unable to reserve the test order.");

    if (reservation.data === false || provider === "esewa") {
      const order = await getOwnedOrder(id, user.id);
      if (order) return resume(order);
      throw new Error("Test order is unavailable.");
    }

    const result = await initiateKhalti({
      orderId: id,
      amountMinor: paidPlan.amountMinor,
      purchaseName: `${paidPlan.name} / ${paidPlan.days} days`,
      returnUrl: new URL(checkoutProviderReturnPath(provider, id), site).href,
      siteUrl: site.href,
    });
    const { error } = await database
      .from("checkout_orders")
      .update({ provider_reference: result.reference, provider_checkout_url: result.url.href })
      .eq("id", id)
      .eq("user_id", user.id)
      .is("provider_reference", null)
      .select("id")
      .single();
    if (error) throw new Error("Unable to store the Khalti session.");
    return NextResponse.redirect(result.url, 303);
  } catch {
    return NextResponse.redirect(new URL(retryPath("retry"), site), 303);
  }
}
