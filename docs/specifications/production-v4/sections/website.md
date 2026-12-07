## Player outcome / Prove it in your first hour

Lead with Stay in the fight and the first free hour of optimized play. Help players find their game and see which apps they can install. The 29 November 2026 production revision, 5fd6aab, shipped this homepage order and the pricing, checkout and account copy described below.

## V01 / Product surfaces and service ownership

The Next.js site at flagg.dankey.tech explains the product, presents the game catalog and plans, and brings customers into sign-in, checkout and the account dashboard. Vercel hosts the website. Django owns authorization, order history, receipts, promo validation, payments and access status. Next.js reads catalog values from Django and forwards account and checkout requests through the website origin. [PlatformRepo]

Design the homepage, game library, pricing and help for anonymous visitors. Signed-in users can view access, receipts, orders and registered devices. Staff use the separate, permission-scoped Django admin for order and promo operations and match-destination evidence. The shared UI/UX specification governs layout, publisher artwork and release review.

## V02 / Homepage, library and truthful capability

The homepage opens with the game benefit and free hour. Use Get Flagg free when a release link exists and See app availability otherwise. Follow the hero with the game library, then explain what the connection check does and what activity records. End with a link to prepaid passes. The homepage reads the game catalog. Pricing reads the checkout catalog independently. Keep invented performance examples off the public homepage. The hero composition uses real character art from the named games in the UI/UX spec. Keep the headline and control real text, and keep the relationship between the art and selected game clear.

Cards use a stable game's own authentic key art and title. Use catalog IDs to map art, platform support and known game-server regions. Read routing availability through the backend. Public pages may display available locations or game support from its aggregate response. Keep relay identities, endpoints and operator status out of the site and its bundles. The authenticated client routing flow requests decisions from Go through the broker. Distinguish titles with active routing from listed titles under qualification. A franchise or character appearing in hero art does not imply routing availability. Avoid invented ping results, packet-loss guarantees, decorative counters and empty badges.

Support direct navigation to pricing and game information, clear fallbacks when game data is unavailable, and origin-safe app-download links when native builds qualify. Use preview environments with isolated provider and service configuration.

## V03 / Pricing, sign-in and purchase

Present the three NPR passes with exact periods of 7, 30 and 180 days and manual renewal. The selected plan survives Google sign-in, return, checkout cancellation and retry. Django returns the authoritative offer. The pricing page computes the saving for an equivalent number of monthly passes in the same currency and rounds down to a whole percent. At the listed prices, NPR 999 for 180 days saves 44 percent against six NPR 299 monthly passes. Promo entry shows confirmed discounts and final prices after server validation. Show a purchase action when a wallet is enabled, a promo action when promo redemption is available without a wallet, and an explicitly labelled test action in sandbox. Without either payment or promo availability, show the pass prices and the unavailable state.

Use browser Google sign-in and safe same-origin redirects. A real checkout presents distinct pending, verified, canceled, expired, refunded and error states. Provider handoff helps the user recognize the payment channel. Verified payment triggers account access through Django. The verified-order page links to app downloads and asks the player to sign in with the same account. Show the server's payment status with an explicit recheck if status is delayed. A callback, query parameter or return page is only a prompt for verification.

Windows opens pricing and account management in the system browser. The website owns the complete order and provider journey, including receipts and refunds. The desktop can recheck its authenticated access snapshot after the browser journey. Website order status and native access are separate server reads.

## V04 / Account dashboard and recovery

Show current access or expiry, the lifetime free balance when the routing authority can supply it, and the next valid action. Provide clear links to orders, receipts, registered devices and support. Use stable application time zone formatting, accessible status text and amounts matching the stored order. A locally estimated balance or fixture must carry source and freshness.

Device enrollment displays platform, account ownership and revocation state. Never display a stored credential digest. Only the enrollment response returns the device credential. Browser account actions require the session and CSRF checks. Keep payment and routing failures recoverable through the affected order or device rather than returning a customer to the homepage.

## V05 / Performance and release acceptance

Test public pages and account transitions at mobile and desktop widths, with keyboard, reduced motion, enlarged text and a slow network. Validate site and backend host behavior, cookie forwarding, CSRF, OAuth return, checkout amount and currency, payment return handling, and order/receipt access. Use accepted provider results to test live settlement and refunds. Sample UX screens may be checked separately.

Build responsive image variants and reserve their layout dimensions. Prioritize the lead hero visual, lazy-load below-fold art and preserve usable text and controls while assets load. Check content, keyboard focus and layout shift at target screen sizes. Release the image set together with its manifest and usage approvals.

CI builds and type-checks the website. Django migrations and tests run against PostgreSQL. For the 29 November release, the public domain served the updated homepage, pricing, game library, downloads, and monthly-pass sign-in after the production rollout. Platform readiness returned ready. For each release, verify the active Vercel revision, the expected copy on Django routes, and cookie and host routing. Local product workspace web examples and design preview states are reference artifacts. The website source is in the Flagg repository's web directory. [PlatformRepo]
