# Flagg mobile


One React Native 0.88 project supplies the Android and iOS apps. The native projects use the application ID `app.flagg.mobile`. TypeScript handles the shared dashboard and reads the Go relay directory. A recent heartbeat indicates that an agent is reporting.

For local testing, use Node 24 and run:

```sh
npm ci
npm start
```

To preview from another network directly from your computer, sign in with `npx expo login` and use `npm run preview`.

For a development backend, set `EXPO_PUBLIC_FLAGG_ROUTING_ORIGIN` before Expo starts. With no override or configured origin, local debug uses the emulator endpoints. Treat `EXPO_PUBLIC_*` values as public. Release builds require an HTTPS relay directory.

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

The next native integration is Android `VpnService` with selected-package scope and an iOS `NEPacketTunnelProvider` extension with approved destination routes. Those targets will own permissions, keys, tunnel state and cleanup. The current dashboard exposes regional availability. Native sign-in and VPN transport were unfinished when I stopped development.
