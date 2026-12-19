# Flagg mobile

The mobile product is built around a quick path from game selection to play and a free hour to try Flagg. This foundation shows regional network availability. Game optimization and mobile purchasing depend on separate native release qualification.

One React Native 0.88 project supplies the Android and iOS apps. The native projects use the application ID `app.flagg.mobile`. TypeScript handles the shared dashboard and reads the Go relay directory. A recent heartbeat indicates that an agent is reporting.

## Run locally

Use Node 24 and follow the bare React Native toolchain setup. This Android project requests platform 37, Build Tools 37.0.0, and NDK 27.1.12297006. iOS uses Xcode and CocoaPods. [React Native environment setup](https://reactnative.dev/docs/set-up-your-environment)

```sh
npm ci
npm start
```

In another terminal, run the platform command after starting an emulator or simulator.

```sh
npm run android
# Or, for iOS:
cd ios
bundle install
bundle exec pod install
cd ..
npm run ios
```

The debug app reads the locally running Go service at `10.0.2.2:8081` on the Android emulator and `127.0.0.1:8081` on the iOS simulator. Set `src/config.json` to a reachable development origin for a physical device or to the deployed HTTPS origin for releases. Release builds require HTTPS and distribution signing.

```sh
npm run lint
npm run typecheck
npm test -- --runInBand
```

The next native integration is Android `VpnService` with selected-package scope and an iOS `NEPacketTunnelProvider` extension with approved destination routes. Those targets will own permissions, keys, tunnel state and cleanup. The current dashboard exposes regional availability. Native account sign-in, store billing and VPN transport are pending.
