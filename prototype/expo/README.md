# GupHup Live

GupHup Live is a cross-platform live-call marketplace built around three actions:

- Join a Call
- Start a Call
- Advertise on a Call

This first product build includes responsive iPhone, iPad, Android and Windows-web interfaces; live-call discovery; host setup and scheduling; opt-in calendar handoff; an advertiser bidding flow; a simulated live-call stage; and the seven-second-every-seven-minutes sponsorship experience.

## Run locally

Use Node.js 22.13 or newer.

```bash
npm install
npm run web
```

For iOS and Android calendar integration, create an Expo development build because Expo Calendar is not supported in Expo Go for SDK 57.

```bash
npx expo run:ios
npx expo run:android
```

## Quality checks

```bash
npm run typecheck
npm run build:web
```

## Current scope

The app currently uses realistic in-memory sample calls. Production work still requires authentication, verified-host onboarding, a real-time audio provider, backend persistence, moderation services, advertiser billing, auction settlement, fraud controls and store-compliant release configuration.
