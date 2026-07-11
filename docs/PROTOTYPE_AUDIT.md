# Prototype audit

Audit date: 2026-07-11
Imported baseline: `3b3495a0938d1148b315eca22a2779063c16cd36`
Preserved polish experiment: branch `codex/prototype-polish-wip`, commit `661958f`

## What is real

- A type-safe Expo/React Native application with responsive iOS, Android and web layouts.
- In-process navigation for home, discovery, call details, host setup, scheduled confirmation, a live-stage view and advertiser setup.
- Search and category filtering over fixtures.
- Native calendar permission/handoff and a web Google Calendar handoff.
- Deterministic local CPM arithmetic and seven-second sponsorship previews.
- Reproducible dependency install, TypeScript check, Expo Doctor and web export on the imported baseline.

## What is simulated

- Every user, host, call, participant count, speaker, sponsor and audience signal is fixture data.
- Starting, scheduling, joining and ending a call only changes local React state.
- The live waveform, mute state, hand raise, sponsor playback, share and report actions do not cross a network boundary.
- There is no microphone capture, WebRTC room, identity, authorization, persistence, presence, moderation queue, analytics ledger, billing or deployment configuration.
- “Verified,” listener counts and advertiser value are presentation claims, not trusted measurements.

The original README accurately says production still needs authentication, verified-host onboarding, real-time audio, persistence, moderation, billing, settlement, fraud controls and release configuration.

## Graphify evidence and limits

The initial graph contains 201 nodes and 344 edges across UI, navigation, fixture data, calendar integration and brand assets. Its highest-connectivity nodes are design tokens, Expo configuration and the display-oriented `Call` type. It found no import cycles and no external application boundary beyond calendar handoff.

The extraction health check reported 74 dangling-endpoint edges and one same-endpoint collapsed edge. The graph remains useful for orientation, but source and runtime evidence take precedence. The generated `graphify-out/` directory stays local and is not product source.

## Preservation decision

The unmodified import is now under `prototype/expo/`. A partial Expo polish pass—SDK changes, mocked reputation fields, ranking/CPM formulas, rating UI and an audio dependency not yet wired into the live screen—was preserved on `codex/prototype-polish-wip`. Its product ideas inform the production domain, but its hard-coded signals are not carried forward as production facts.
