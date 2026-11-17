import { NextResponse } from "next/server";
import { getSiteOrigin } from "@/lib/supabase/config";
import { getVerifiedUser } from "@/lib/supabase/server";
import {
  checkoutReturnPath,
  getOwnedOrder,
  readCheckoutForm,
  verifyOrder,
} from "@/app/checkout/orders-server";
import { uuid } from "@/app/checkout/plan";

export const runtime = "nodejs";

export async function POST(request: Request) {
  const site = getSiteOrigin();
  if (!site || request.headers.get("origin") !== site.origin) {
    return NextResponse.json({ error: "Unexpected checkout origin." }, { status: 403 });
  }

  const form = await readCheckoutForm(request);
  const id = form?.get("order") ?? "";
  if (!uuid.test(id)) return NextResponse.redirect(new URL("/checkout?state=retry", site), 303);

  const user = await getVerifiedUser();
  const returnPath = checkoutReturnPath(id);
  if (!user) {
    const query = new URLSearchParams({ next: returnPath });
    return NextResponse.redirect(new URL("/auth/sign-in?" + query, site), 303);
  }

  const returnUrl = new URL(returnPath, site);
  try {
    const order = await getOwnedOrder(id, user.id);
    if (order && (order.status === "pending" || order.status === "paid") &&
        !(Date.now() - Date.parse(order.last_checked_at) < 5000)) {
      await verifyOrder(order);
    }
  } catch {
    returnUrl.searchParams.set("state", "retry");
  }
  return NextResponse.redirect(returnUrl, 303);
}
