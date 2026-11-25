## V01 / Product surfaces and service ownership

The Next.js site at flagg.dankey.tech explains the product, presents the game catalog and plans, and brings customers into sign-in, checkout and the account dashboard. Vercel hosts the website. Django owns authorization, order history, receipts, promo validation, payments and access status. Next.js reads catalog values from Django and forwards account and checkout requests through the website origin. [PlatformRepo]

Design the homepage, game library, pricing and help for anonymous visitors. Signed-in users can view access, receipts, orders and registered devices. Staff use the separate, permission-scoped Django admin for order and promo operations and match-destination evidence. The shared UI/UX specification governs layout, publisher artwork and release review.

## V02 / Homepage, library and truthful capability

The homepage leads with one clear Flagg promise, a direct primary action and a compact route comparison that labels sample data. The hero composition uses real character art from the named games in the UI/UX spec. Keep the headline and control real text, and keep the relationship between the art and selected game clear.

Cards use a stable game's own authentic key art and title. Use catalog IDs to map art, platform support and known game-server regions. Distinguish titles with active routing from listed titles under qualification. A franchise or character appearing in hero art does not imply routing availability. Avoid invented ping results, packet-loss guarantees, decorative counters and empty badges.

Support direct navigation to pricing and game information, clear fallbacks when game data is unavailable, and origin-safe app-download links when native builds qualify. Use preview environments with isolated provider and service configuration.

## V03 / Pricing, sign-in and purchase

Present the three NPR passes with exact periods of 7, 30 and 180 days and manual renewal. The selected plan survives Google sign-in, return, checkout cancellation and retry. Django returns the authoritative offer. Promo entry shows confirmed savings and final price after server validation. Controls reflect the merchant methods available in that environment. On 20 November the live catalog exposed no wallet methods.

Use browser Google sign-in and safe same-origin redirects. A real checkout presents distinct pending, verified, canceled, expired, refunded and error states. Provider handoff helps the user recognize the payment channel. Verified payment triggers account access through Django. Show the server's payment status with an explicit recheck if status is delayed. A callback, query parameter or return page is only a prompt for verification.

Windows opens pricing and account management in the system browser. The website owns the complete order and provider journey, including receipts and refunds. The desktop can recheck its authenticated access snapshot after the browser journey. Website order status and native access are separate server reads.

## V04 / Account dashboard and recovery

Show current access or expiry, the lifetime free balance when the routing authority can supply it, and the next valid action. Provide clear links to orders, receipts, registered devices and support. Use stable application time zone formatting, accessible status text and amounts matching the stored order. A locally estimated balance or fixture must carry source and freshness.

Device enrollment displays platform, account ownership and revocation state. Never display a stored credential digest. Only the enrollment response returns the device credential. Browser account actions require the session and CSRF checks. Keep payment and routing failures recoverable through the affected order or device rather than returning a customer to the homepage.

## V05 / Performance and release acceptance

Test public pages and account transitions at mobile and desktop widths, with keyboard, reduced motion, enlarged text and a slow network. Validate site and backend host behavior, cookie forwarding, CSRF, OAuth return, checkout amount and currency, payment return handling, and order/receipt access. Use accepted provider results to test live settlement and refunds. Sample UX screens may be checked separately.

Build responsive image variants and reserve their layout dimensions. Prioritize the lead hero visual, lazy-load below-fold art and preserve usable text and controls while assets load. Check content, keyboard focus and layout shift at target screen sizes. Release the image set together with its manifest and usage approvals.

CI builds and type-checks the website. Django migrations and tests run against PostgreSQL. Production verifies the active Vercel and backend revisions and cookie/host routing. Local product workspace web examples and design preview states are reference artifacts. The website source is in the Flagg repository's web directory. [PlatformRepo]
