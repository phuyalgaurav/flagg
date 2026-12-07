## Player outcome / Make the next action obvious

Use game artwork and a short benefit-led headline to bring players into the free hour. The game selection, connection check and play controls should read like one journey. On the website, place game discovery ahead of the prepaid offer. Pricing keeps the free hour visible ahead of the paid cards and shows the catalog-derived long-pass saving. The dashboard earns the next session by showing the work confirmed by the product and how much play time remains.

## U01 / Design source and engineering handoff

Use Flagg Product Design in Figma for approved layouts, responsive behavior, components and interaction flows. Record the exact frames and revision used in implementation. For Windows, use the repository's Windows Figma screen index and implementation guide to identify the reference frames and release requirements. Document deliberate platform adaptations in the handoff. Preserve the typography, grid, hierarchy, components, intent and progression of the approved design. Use native permission and authentication controls for the owning platform. Native store controls apply only to eligible mobile builds. [Design] [WindowsDesign]

The shared library covers game cover and hero assets, primary and secondary actions, balance, relay preference, game-server region, route comparison, live session, provider status, errors and recovery. Reuse Flagg's approved brand kit and mark on the website, native app icons, login, account screens, Figma components and social exports.

### Native layout and navigation
Use the same content grid throughout each client. Align Home, Games, Activity and Account to a 20-point inset on phones. The Windows reference uses a 32-unit authoring inset at a 1440-unit canvas width, about 27 pixels at 1200 by 800, and a 24-pixel inset in the 960 by 680 examples. Use the shared 8, 12, 20 and 24 spacing values for related details, rows and section groups. Allow game titles, localized copy and larger text to wrap within that grid. Keep graph labels and table rows legible and use scrolling for content that exceeds the viewport.

Use artwork for game identity and page headers. Group ordinary settings, account details, recent events and comparisons on the page canvas with aligned columns and dividers. Reserve filled surfaces for interactive controls, selected states and notices. Empty states use the same heading and content grid as populated views.

Home, Games, Activity and Account form the signed-in navigation. Highlight the owning section on details and subpages. Permission and route controls belong to Games. Session and route-check reports belong to Activity. Account owns access and devices. Windows Account opens the website for pricing, checkout and receipts, then refreshes native routing access from the server. Returning from a detail restores its parent context. Signed-out screens use the platform shell and sign-in actions. After authentication, load the account's plan, limits and history before replacing the first-run state. Preserve that account snapshot across tabs and clear it on sign-out. A fresh account shows the available lifetime allowance and empty history. A returning account resumes its verified pass and history.

## U02 / Real imagery is a release requirement

Use real game imagery wherever a surface depicts a game or character. Source artwork from the publisher's media kit, verified official game pages or store listings, licensed campaign art, or permitted screenshots captured in the actual game. Use real game covers in game cards and pickers, and use publisher art or real gameplay screenshots on game details, marketing pages, website visuals, native clients and Figma. Generated character art and generic gaming stock are ineligible for these placements.

The homepage hero combines authentic source art for Jett from VALORANT, Ahri from League of Legends, Kelly from Free Fire, an official PUBG MOBILE character or gameplay asset, and Miya from Mobile Legends. Preserve each game's visual identity. Cropping, masking, transparent cutouts, color grading, shadows and compositing are acceptable where the asset terms allow. Keep the Flagg headline, free-hour offer and primary action legible over the composition. Crop deliberately for desktop, tablet and phone. [WebArt]

When approved art is unavailable, display the title and a neutral Flagg surface in that placement. Artwork and support status are independent. A real cover or hero image carries no implication that the game has a public route. Give each game, edition and mobile variant its own asset mapping.

## U03 / Asset evidence and delivery

For each image, maintain the game ID, publisher, exact source reference, original asset or capture reference, permitted use, required attribution, credits, source date, edited derivative, crop focal point, and web or native output path. Track legal or publisher approval for commercial placement where required. Verify identity and allowed use before publication.

Keep the approved original in the asset library and publish optimized derivatives. Use responsive sizes and modern formats where supported, including WebP or AVIF on web with an appropriate fallback. Preserve transparent edges where needed and check images at real card sizes. Give informative images useful alt text. Use empty alt text for decorative hero layers with adjacent equivalent content. Match asset IDs and crops between Figma and implementation. Spot-check the actual build on slow connections and with images unavailable.

## U04 / Routing and account states

Use Checking connection while measurement runs, Flagg is ready for a qualified result and Playing with Flagg after forwarding and local validation. When the usual connection stays in place, use Connection checked and explain that setup and checking consumed no free time. Keep start, reconnect and unavailable states distinct. Preserve the game and game-server region across measurement, permission, reconnect and session history. Offer Automatic first under Relay location. Show only backend-provided location labels and availability. Never show individual servers or assume a location from the game server. An unavailable saved location gets a refresh or change action and direct play remains available. Automatic or a newly selected location applies to the next attempt.

Use Connected for a confirmed direct or relayed session. Show Playing with Flagg only when forwarding is confirmed, and show the actual path and telemetry source in session details. A graceful drain can leave the current session connected. A lost relay shows recovery or confirmed direct status from the native adapter. Label RTT by source and show units and sample freshness. Real in-game telemetry can be called in-game ping. Probe data retains its probe label. Use shape and text as well as color for loss, outages and warnings. Keep measured results separate from sample values shown in design previews.

After sign-in, Home shows the current plan and remaining access, a 7-day or 30-day paired probe trend, recent sessions and account limits. Keep Home, Games, Activity and Account reachable on each platform. Use authentic key art for recent game rows. Open the associated report from each row. The Player Analytics specification defines matching, daily gaps, accessible chart alternatives and first-run, offline and expired-pass states.

Use shared copy for free time, paid expiry and access changes. The owning checkout surface shows pending payment verification. Windows shows Checking access while reading entitlement. New sessions automatically use shared approved destinations when available. End users need no endpoint setup for a previously reviewed profile. Show direct or temporarily unavailable when a profile cannot start. A future diagnostic contribution must clearly disclose the captured metadata and use affirmative opt-in.

## U05 / Responsive, accessible and acceptance criteria

Validate Windows keyboard and screen-reader navigation, scalable layout and contrast. Validate iOS and Android safe areas, text scaling, screen-reader labels and reachability. Validate web at mobile, tablet and desktop widths with visible focus, reduced motion and stable image loading. Offer safe return paths from permissions, login, checkout and interruptions. Keep native and web visual hierarchy aligned with the approved flows.

Before release review representative hero, library, detail, route results and account states against Figma with screenshots. Review checkout on the website and in eligible mobile stores. Review the browser handoff and access refresh in Windows. Confirm each game image's source, crop, placement, rights and expected alt treatment. Verify that the approved artwork is served and that image fallbacks preserve legibility. Verify that an unchanged app discovers new location options and handles removed ones through the backend. Include loading, stale options, a failing selected location and a manual reconnect. Validate motion settings, focus order, actual text, state transitions and payment or routing status labels. Use real-device and deployed-browser evidence where the launch surface is live.
