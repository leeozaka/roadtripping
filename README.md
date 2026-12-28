# Roadtripping

A Brazil-first web app for planning road trips and sharing expenses. The development demo opens a sample trip along the Costa Verde.

## Run the demo

Install Node.js 24, stable Rust and Docker Compose. From the repository root:

```sh
npm ci
npm run build
cargo build --locked --manifest-path backend/Cargo.toml
./scripts/run-demo.sh
```

Open [the demo](http://localhost:3000). The web and API health checks are at `/health`. The Rust API listens on loopback, and Docker Compose publishes PostgreSQL on loopback port 54329. The demo uses a shared sample trip with no sign-in. Use sample data and run it locally or behind a private preview.

```sh
npm test
```

## What works

- Plan timed stops in their local time zones or save unscheduled ideas. Open an address in a navigation service and mark a stop for a return to the hotel.
- Preview a move for one stop or shift later stops on its original local day. After three matching moves, the demo offers to save the choice. The demo preference is shared with the sample trip pending per-account settings.
- View scheduled pins across all days or filter to a day. Add Brazilian coordinates to new stops and open driving directions for the next stop. Daily distance covers bundled sample legs, with unknown legs called out.
- Add companions by name. Track whole shopping quantities and check out partial purchases. Record equal or custom bill shares in Brazilian reais. A short allocation leaves a visible open balance and creates debts only for assigned amounts.
- Persist changes in PostgreSQL. Axum locks the sample trip while applying changes and calculates the itinerary and balances for the Astro server. The API logs database failures as structured warnings.

Repayments reserve the recorded amount while awaiting review. Confirmation reduces the assigned balance. The demo lets you simulate the recipient confirming, or the creator confirming for an unregistered companion.

The next release milestones include Keycloak and per-trip access, account consent and deletion, persistent places and live routing, authenticated repayment review, shared-cache invalidation, and OpenTelemetry alert delivery. The development demo uses one PostgreSQL document for the sample trip.

## Brazil map and routing

The app renders a bundled [Natural Earth 1:50m country boundary](https://www.naturalearthdata.com/about/terms-of-use/) using MapLibre. The public-domain boundary was extracted from [world-atlas countries-50m](https://github.com/topojson/world-atlas). The map works without a tile server.

The Costa Verde fixture was generated with the [FOSSGIS OSRM driving service](https://routing.openstreetmap.de/) using [OpenStreetMap data](https://www.openstreetmap.org/copyright). The two example legs are about 269 km from São Paulo to central Paraty and 2.8 km from central Paraty to Jabaquara. The app serves the fixture locally and makes no live routing calls. Production routing would require a provider or a hosted OSRM Brazil extract, with separate hosting and map-data costs.
