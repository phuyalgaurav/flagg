const fallback = "/account";
const internalOrigin = "https://flagg.invalid";
export const authReturnCookie = "flagg-auth-return";
export const authCallbackPath = "/auth/callback";

export function safeReturnPath(value: unknown): string {
  if (
    typeof value !== "string" ||
    value.length > 2048 ||
    !value.startsWith("/") ||
    value.startsWith("//") ||
    value.includes("\\") ||
    Array.from(value).some((character) => character.charCodeAt(0) < 32)
  ) {
    return fallback;
  }

  try {
    const url = new URL(value, internalOrigin);
    const isAccountPage = url.pathname === "/account";
    const isCheckoutPage =
      url.pathname === "/checkout" || url.pathname.startsWith("/checkout/");
    if (url.origin !== internalOrigin || (!isAccountPage && !isCheckoutPage)) {
      return fallback;
    }

    return url.pathname + url.search;
  } catch {
    return fallback;
  }
}
