# Flagg mobile

The mobile product is built around a quick path from game selection to play and a free hour to try Flagg. This foundation shows regional network availability. Game optimization and mobile purchasing depend on separate native release qualification.

One React Native 0.88 project supplies the Android and iOS apps. The native projects use the application ID `app.flagg.mobile`. TypeScript handles the shared dashboard and reads the Go relay directory. A recent heartbeat indicates that an agent is reporting.

## Preview on a phone

In **#flagg-dev**, use `/mobile start` to open a mobile coding thread and get one Expo Go QR code for iPhone and Android. Tap **Open on phone** if you are already using Discord on your phone. Send Codex prompts in the same thread to preview changes from its worktree. Run `/mobile status` to retrieve the QR again and `/mobile stop` to close the preview. The tunnel works across networks and expires after two hours. Anyone with its URL can connect while it is open.

For local testing, use Node 24 and run:

```sh
npm ci
npm start
```

To preview from another network directly from your computer, sign in with `npx expo login` and use `npm run preview`. BZ Bot uses the Expo account connected on the VPS.

The VPS preview uses the public Flagg relay directory. For a different development backend, set `EXPO_PUBLIC_FLAGG_ROUTING_ORIGIN` before Expo starts. With no override or configured origin, local debug uses the emulator endpoints. Treat `EXPO_PUBLIC_*` values as public. Release builds require an HTTPS relay directory.

## Install a development build

Use a development build when you change native code. Build with a local Android SDK or full Xcode installation using `npm run android` or `npm run ios`. For Expo Build, link the app to your Expo account with `eas init` and use the `development` profile from this directory.

```sh
eas build --profile development --platform android
eas build --profile development --platform ios
```

Physical iOS devices require signing and device registration. Once the build is installed, choose **Installed development build** in `/mobile start`. The native projects are checked in under `android/` and `ios/`.

```sh
npm run lint
npm run typecheck
npm test -- --runInBand
```

The next native integration is Android `VpnService` with selected-package scope and an iOS `NEPacketTunnelProvider` extension with approved destination routes. Those targets will own permissions, keys, tunnel state and cleanup. The current dashboard exposes regional availability. Native account sign-in, store billing and VPN transport are pending.
