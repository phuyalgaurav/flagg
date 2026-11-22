// Generated from docs/product/contract.json; run node scripts/sync-contract.mjs.
const productContract = {
  "version": "4.1",
  "updated": "2026-11-19",
  "platforms": [
    "Windows",
    "Android",
    "iOS",
    "Web"
  ],
  "freeSeconds": 3600,
  "warningSeconds": 300,
  "maxDevices": 3,
  "maxOptimizedSessions": 1,
  "plans": [
    {
      "id": "weekly",
      "name": "Weekly pass",
      "amountMinor": 14900,
      "currency": "NPR",
      "label": "NPR 149",
      "days": 7
    },
    {
      "id": "monthly",
      "name": "Monthly pass",
      "amountMinor": 29900,
      "currency": "NPR",
      "label": "NPR 299",
      "days": 30
    },
    {
      "id": "half-year",
      "name": "180-day pass",
      "amountMinor": 99900,
      "currency": "NPR",
      "label": "NPR 999",
      "days": 180
    }
  ],
  "regions": [
    {
      "id": "sg",
      "node": "sg-01",
      "label": "Singapore"
    },
    {
      "id": "in",
      "node": "in-01",
      "label": "India"
    }
  ],
  "themes": [
    "Night Shift",
    "Midnight",
    "Ember",
    "Arcade",
    "Custom"
  ],
  "wallets": {
    "esewa": "merchant-qualified",
    "khalti": "merchant-qualified",
    "fonepay": "disabled-pending-merchant-contract"
  },
  "routing": {
    "windows": "process-scoped",
    "android": "selected-package",
    "ios": "approved-destinations",
    "web": "account-and-purchase-only"
  },
  "billing": "prepaid-manual-renewal",
  "routeMeasurement": "comparable-target-RTT; relay reachability is not in-game ping",
  "transport": "single regional WireGuard relay; reconnect required when relay egress changes",
  "defaults": {
    "routeState": "idle",
    "accessFixture": "paid-example",
    "regionPreference": "auto"
  }
};
