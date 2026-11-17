import { NextResponse, type NextRequest } from "next/server";
import { getSiteOrigin } from "@/lib/supabase/config";
import { getVerifiedUser } from "@/lib/supabase/server";
import { checkoutReturnPath, getOwnedOrder, verifyOrder } from "@/app/checkout/orders-server";
import { isEnabledProvider, uuid } from "@/app/checkout/plan";

export const runtime = "nodejs";

export async function GET(
  request: NextRequest,
  context: { params: Promise<{ provider: string; order: string }> },
) {
  const site = getSiteOrigin();
  const { provider, order: id } = await context.params;
  if (!site || !isEnabledProvider(provider) || !uuid.test(id)) {
    return NextResponse.json({ error: "Invalid checkout return." }, { status: 400 });
  }

  // Strip provider fields (including payer phone numbers sent by some
  // gateways) before the browser reaches the Flagg status page.
  const response = NextResponse.redirect(new URL(checkoutReturnPath(id), site), 303);
  response.headers.set("Cache-Control", "no-store");
  response.headers.set("Referrer-Policy", "no-referrer");

  try {
    const user = await getVerifiedUser();
    if (!user) return response;
    const order = await getOwnedOrder(id, user.id);
    if (!order || order.provider !== provider || !order.provider_reference) return response;
    if (provider === "khalti" && request.nextUrl.searchParams.get("pidx") !== order.provider_reference) {
      return response;
    }
    const callbackData = provider === "esewa"
      ? request.nextUrl.searchParams.get("data") ?? undefined
      : undefined;
    if (callbackData && callbackData.length > 8192) return response;
    await verifyOrder(order, callbackData);
  } catch {
    // Reconciliation and the owner's Check status action also verify directly.
  }

  return response;
}
