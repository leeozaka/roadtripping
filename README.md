# Roadtripping

Plan stops, share a shopping list and settle expenses with your group. [Try the web preview](docs/preview.html) or [walk through a sample weekend](docs/product.md).

The repository includes a runnable Astro and Rust demo, the product plan, and the Windows development setup. Use fictional data while the release checks are pending.

After a project skill changes, run `.\setup.ps1 -Activate` and open a fresh session.

## Start on Windows

From the project root, run the inventory and static checks.

```powershell
.\setup.ps1
node --test scripts/project.test.mjs
```

Review [setup instructions](docs/setup.md) and the [project tools](tooling/README.md). In a regular PowerShell terminal run `.\setup.ps1 -InitGit -Activate -Install`. Finish the MSVC and Docker Desktop setup, reopen the terminal, then run `.\setup.ps1 -StartDb`. The second command generates local credentials and tests a restricted PostgreSQL login. Open a new trusted session to discover the agents and skills.

## Reading order

| If you are deciding… | Start here |
|---|---|
| What belongs in the first release | [Product and acceptance scenarios](docs/product.md) · [Question book](docs/questions.md) |
| How the app should feel | [Responsive web design](docs/design.md) · [Review evidence](docs/research.md) |
| What to build first | [Implementation guide](docs/implementation.md) · [Windows setup](docs/setup.md) |
| How the backend and clients interact | [Architecture, API, cache and data model](docs/architecture.md) · [Security requirements](SECURITY.md) |
| How to verify a bill | [Accounting rules and examples](docs/money.md) · [Golden trip data](fixtures/money.json) |
| How to delegate work | [AGENTS.md](AGENTS.md) · [Operating guide](docs/agents.md) · [Role definitions](tooling/codex/agents/) |

The implementation guide defines the remaining release checks, including the restricted database role and the private trip walkthrough.

## Run the demo

Install Node.js 24, stable Rust and Docker Compose. From the repository root:

```sh
npm ci
npm run build
cargo build --locked --manifest-path backend/Cargo.toml
./scripts/run-demo.sh
```

Open the demo at http://localhost:3000. The web and API health checks are at `/health`. The Rust API listens on loopback, and Docker Compose publishes PostgreSQL on loopback port 54329. The demo uses a shared sample trip with no sign-in. Use sample data and run it locally or behind a private preview.

```sh
npm test
```

## What works

- Plan timed stops in their local time zones or save unscheduled ideas. Open an address in a navigation service and mark a stop for a return to the hotel.
- Preview a move for one stop or shift later stops on its original local day. After three matching moves, the demo offers to save the choice. The demo preference is shared with the sample trip pending per-account settings.
- Save reusable addresses and pins for a trip. Pick a saved hotel or home for stops that include a return.
- View scheduled pins across all days or filter to a day. Add Brazilian coordinates to new stops and open driving directions for the next stop. Daily distance covers bundled sample legs, with unknown legs called out.
- Add companions by name. Check items off the shared shopping list and record partial purchases in whole quantities. Record equal or custom bill shares in Brazilian reais. A short allocation leaves a visible open balance and creates debts only for assigned amounts. A traveler can claim part or all of the remaining amount later.
- Persist changes in PostgreSQL. Axum locks the sample trip while applying changes and calculates the itinerary and balances for the Astro server. The API logs database failures as structured warnings.

Repayments reserve the recorded amount while awaiting review. Confirmation reduces the assigned balance. The demo lets you simulate the recipient confirming, or the creator confirming for an unregistered companion.

The MVP uses sample routes and documents options for live routing. The development demo uses one PostgreSQL document for the sample trip.

## Brazil map and routing

The app renders a bundled [Natural Earth 1:50m country boundary](https://www.naturalearthdata.com/about/terms-of-use/) using MapLibre. The public-domain boundary was extracted from [world-atlas countries-50m](https://github.com/topojson/world-atlas). The map works without a tile server.

The Costa Verde fixture was generated with the [FOSSGIS OSRM driving service](https://routing.openstreetmap.de/) using [OpenStreetMap data](https://www.openstreetmap.org/copyright). The two example legs are about 269 km from São Paulo to central Paraty and 2.8 km from central Paraty to Jabaquara. The app serves the fixture locally and makes no live routing calls. Production routing would require a provider or a hosted OSRM Brazil extract, with separate hosting and map-data costs.

## Run with Keycloak

Create a Keycloak realm and a confidential OpenID Connect client with Standard Flow enabled, PKCE S256 required, and the `email` client scope available. Disable direct access grants and service accounts. Set the client's valid redirect URI to the exact application origin followed by `/auth/callback`. For invitations, Keycloak accounts need verified email addresses.

Set these environment variables for both processes, using a dedicated PostgreSQL database for the real workspace.

| Variable | Value |
| --- | --- |
| `KEYCLOAK_ISSUER` | Realm issuer, for example `https://identity.example.org/realms/roadtripping` |
| `KEYCLOAK_CLIENT_ID` | Confidential client's ID |
| `KEYCLOAK_CLIENT_SECRET` | Client secret from Keycloak |
| `ROADTRIPPING_PUBLIC_ORIGIN` | Exact browser origin, for example `https://trips.example.org` |
| `DATABASE_URL` | PostgreSQL connection string for the Rust API |

Run `backend/target/debug/roadtripping-api` and `npm start` in separate processes. For local development, set the issuer and public origin to HTTP URLs on `127.0.0.1` with their respective ports. The web server connects to the API at `http://127.0.0.1:4100` by default. For a reverse proxy, preserve the public request origin and run the API on the same host. Use a private, writable Astro session directory on the web host.

Signed-in travelers can create trips. The creator can invite by verified Keycloak email, and invited travelers accept from My trips. Invitations expire after seven days and appear in the app. Per-trip membership controls reads and writes. Repayment reviews use the signed-in traveler, and move preferences are private to each member of the trip. Sessions currently end when the Keycloak access token expires, or when a traveler signs out of Roadtripping.

## Account privacy

Creating or joining a trip records acceptance of the current privacy notice. Adding a companion requires confirmation that they agreed to share their display name and any optional age or photo, and the app records when permission was confirmed. The notice text is the MVP copy pending review.

Traveler profiles are visible to trip members. Members can edit their own profile, and the trip owner can edit companion profiles with their permission. The API converts uploaded JPEG and PNG photos to small JPEG thumbnails and discards the uploaded file and its metadata.

Account deletion immediately removes Roadtripping access and clears membership, age, photo, and scheduling preferences. Shared trips retain ledger references under numbered former-traveler labels, and ownership passes to the earliest remaining account holder. Trips with no remaining account holders are removed. Free-form trip content is shared data and can still contain names typed by travelers. Keycloak account deletion is managed by the identity administrator.

A Roadtripping subject tombstone expires after 30 days and is cleaned at API startup and hourly while it runs. Expired invitations are cleaned on the same schedule. Production backup rotation and restore procedures must respect the agreed maximum retention of one year from account deletion. These procedures depend on the VPS backup setup.

## VPS health monitoring

The public web `/health` checks the local API, PostgreSQL, and Keycloak discovery when sign-in is enabled. It returns a small status response and uses a bounded deadline. Run `npm run watch:health` as a separate service, ideally on a host that can still report when the application VPS is down.

| Watcher variable | Default or purpose |
| --- | --- |
| `ROADTRIPPING_HEALTH_URL` | `http://127.0.0.1:3000/health`. Use the public HTTPS health URL for an external watcher. |
| `ROADTRIPPING_WATCH_TARGET` | `local`. Set a distinct label, such as `production`. |
| `ROADTRIPPING_WATCH_STATE` | `.roadtripping-watcher.json`. Use a persistent, private path with one watcher per target. |
| `ROADTRIPPING_WATCH_INTERVAL_SECONDS` | 30 seconds |
| `ROADTRIPPING_WATCH_TIMEOUT_SECONDS` | 10 seconds |
| `ROADTRIPPING_WATCH_FAILURES` | 3 consecutive failures before warning |
| `ROADTRIPPING_WATCH_RECOVERIES` | 2 consecutive successes before reporting recovery |
| `OTEL_EXPORTER_OTLP_LOGS_ENDPOINT` | Optional OpenTelemetry collector URL ending in `/v1/logs`. Standard OTLP headers are supported. |
| `ROADTRIPPING_ALERTMANAGER_URL` | Optional trusted Alertmanager URL ending in `/api/v2/alerts`. |

Configure Alertmanager to route `alertname=RoadtrippingUnavailable` to the development team and enable resolved notifications for that receiver. The watcher refreshes active alerts and retries failed deliveries. It writes incident and recovery events to standard output and optionally exports them to OpenTelemetry. Its log records contain the configured target, event name, and message. Use a supervisor to restart the watcher itself. Investigate outages and recover services manually.

On an alert, check web and API response status, PostgreSQL readiness, and the configured Keycloak issuer. Check the app service logs for database or identity warnings. Confirm recovery from the external watcher after checking the restored service. Route alerts and retain operational logs according to the deployment team's settings.

## Trip view cache

The Rust API shares a bounded in-memory cache across requests within each process. A cached trip view is keyed by the trip revision and traveler, and reused for up to 15 seconds. Each request still checks Keycloak and current PostgreSQL membership before using the cache. The application sends private, no-store responses to browsers.

Trip updates advance the PostgreSQL revision in the same transaction, so the next request sees the update even when it is served by a different API process. A view is refreshed sooner when its next scheduled stop has passed. Photos, move previews, authentication, and invitations use their normal uncached paths.
