# Implementation guide

The application directories below are planned.

## First working session

1. Complete [setup](setup.md). Check the database login and agent roles. Review [confirmed decisions and open questions](questions.md) before collecting personal data.
2. From the root, run `cargo new apps/api --bin --vcs none` and `npm create astro@latest -- apps/web --template minimal --no-git`. Select npm and TypeScript. In apps/web run `npx astro add node`, set output to server and use standalone mode. Review [Astro on Node](https://docs.astro.build/en/guides/integrations-guide/node/). Commit lockfiles. Keep secrets outside the web root.
3. In apps/api add Axum, Tokio, Serde, SQLx and tracing with only the needed features. Add a `/health` liveness route that exposes no internal details and a readiness route that checks PostgreSQL. Start with runtime SQLx queries and embedded migrations run by a separate owner command. Never ship owner credentials to the web or API processes.
4. Start Rust on loopback port 8080 and Astro on 4321. Configure the local same-origin /api proxy and a fixed server-side Rust base URL. Render a Rust-supplied status label in Astro. Stop the DB and verify readiness fails with 503 while liveness still works. Restart and verify recovery.
5. Add CI for formatting, checks, migration from empty DB and a smoke test. Store reviewed API schema under contracts and generate web types from it. Reject unreviewed contract drift.

## Delivery sequence

| Milestone | Build through Rust, database and UI | Prove before moving on |
|---|---|---|
| 0 · Foundation | Steps above, request ID, redacted errors, versioned routes, app role | From a clean environment, verify liveness and readiness with PostgreSQL running and stopped. |
| 1 · First private trip | Keycloak sign-in, membership, people, photos, creator-only invitations, linked companions and trip switching | Members see all trip data. A member’s direct invite request fails with 403. Outsiders and former members cannot open a receipt or photo by URL. |
| 2 · Plan a day | Saved places, Ideas, event time zones, day ordering, Today and cache invalidation | Schedule and unschedule the kiosk. Verify a second browser refreshes. Test conflicting moves, daylight saving changes and late cache fills. |
| 3 · Navigate | Trip map, daily route, optional hotel returns, next event and directions | Test a mid-route return, final return, missing pin and provider outage. Check phone browsers on iOS and Android. Profile 150 stops. |
| 4 · Shop together | Requested quantities, paid and free partial fulfillment, per-line preview, direct bill, atomic posting | Test a replay, a lost response and two buyers racing to buy the same item. Confirm two waters for Bia and Caio credit Ana and leave one outstanding. |
| 5 · Settle | Separate and pooled bills, itemized balances, confirmed repayments, correction and history | Match every step in [money cases](../fixtures/money.json). Test reversals, rounding, an excluded payer and membership changes. |
| 6 · Beta | Accessibility, performance, privacy review, backup restoration, alerts and browser compatibility | Complete the [first-trip walkthrough](product.md) with fictional data, check monitoring and recovery on the VPS, and pass the [release controls](../SECURITY.md). |

## Acceptance examples

Launch in Brazil only. Use English interface text and Brazilian reais (BRL) in the examples.

- **Rescheduling.** Preview both moving the selected event alone and shifting subsequent events. The shift applies the same elapsed time only to later timed events on the original local day. Choose the same option three times in a row and verify that only that user receives the offer to set a default. Save it, change it in settings and verify the setting on a second device.
- **Beneficiary shares.** On a R$ 100.00 bill, assign custom shares of R$ 60.00 and R$ 25.00. Verify that the payer receives a R$ 100.00 credit and that the unassigned R$ 15.00 stays open on the general bill, with a warning if the bill is marked paid. Verify that suggested transfers omit the unassigned amount and that no share changes automatically. Reject custom shares totaling more than R$ 100.00 and preserve the entered values for correction. Also test an equal split.
- **Repayments and archiving.** Have the recipient confirm a repayment. Verify that the creator can confirm for a recipient without a linked account. Archive the trip with an outstanding balance and verify that it stays visible.

- **Time zones.** A stop at 10:00 in UTC−03:00 precedes one at 09:30 in UTC−04:00 on the same day. Rust should order them at 13:00 and 13:30 UTC. Verify that changing the trip default preserves both instants and local labels. Also test an overnight journey, a skipped local hour and a repeated hour.
- **Hotel return.** Use a test route where the market is 5 km from lunch, the hotel is 2 km from the market and lunch is 4 km from the hotel. Turning on the market’s return changes the route from 5 km to 6 km. Directions should point to the hotel first. Turning it off restores 5 km. No extra event appears in the calendar.

## Libraries to evaluate

These are candidates. Check maintenance, advisories, license, MSRV, feature flags and version compatibility with existing lockfiles before adding each one. Prefer an existing dependency that fits. Avoid a bespoke ORM, authentication stack, route engine or generic repository framework.

| Need | Start with | Project-specific work |
|---|---|---|
| HTTP and cross-cutting behavior | [Axum and Tower](https://docs.rs/axum/latest/axum/middleware/), tower-http, Tokio, tracing | Authorization order, cache keys, limits and error policy |
| Request schemas and clients | [Serde](https://serde.rs/), [garde](https://docs.rs/garde/latest/garde/), [utoipa-axum](https://docs.rs/utoipa-axum/), [openapi-typescript](https://openapi-ts.dev/) | Rust owns validation and cross-field checks. Generate TS types without a parallel Zod rule set. |
| SQL and migrations | [SQLx](https://github.com/launchbadge/sqlx) with PostgreSQL, UUID, time and migration support | Schema constraints, lock order, explicit grants and transaction boundaries |
| Identity | [Keycloak](https://www.keycloak.org/securing-apps/oidc-layers), [openidconnect](https://docs.rs/openidconnect/), [tower-sessions](https://docs.rs/tower-sessions/) with compatible Postgres store | Member linking, callback validation, invite policy and session revocation |
| Time and formatting | [chrono-tz](https://docs.rs/chrono-tz/), [ICU4X](https://icu4x.unicode.org/) where needed | Local day, ambiguous time and trip currency rules |
| Expensive reads | [Moka](https://docs.rs/moka/latest/moka/future/struct.Cache.html), PostgreSQL revision and notifications | [Generation checks](architecture.md) and post-commit invalidation |
| Map and directions | [MapLibre GL JS](https://maplibre.org/maplibre-gl-js/docs/), licensed tiles, [OSRM route service](https://project-osrm.org/docs/v26.6.1/http.html) via reqwest | Use open-source or free map and routing services for driving. Follow planned stop order and convert provider meters once after summing. Choose a supported provider or self-host. Keep production traffic off demo servers. |
| Handoff | [Apple Maps](https://developer.apple.com/documentation/mapkit/unified-map-urls), [Google Maps](https://developers.google.com/maps/documentation/urls/get-started), [Waze](https://developers.google.com/waze/deeplinks) | Generate safe URLs in Rust, test regional and installed-app behavior |
| Media and testing | [image](https://docs.rs/image/), [proptest](https://proptest-rs.github.io/proptest/), [Playwright](https://playwright.dev/) | Limit decoding, strip metadata, prove accounting properties and verify multi-session flows |

Keep the logic that links a purchase to the remaining shopping quantity and the people who owe money in Rust. Integer arithmetic and transaction tests are small enough to audit. Re-evaluate existing libraries before introducing weighted splits or currency conversion.

## Checks once the respective targets exist

- API in apps/api — `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --all-targets`. Use a separate disposable database for integration tests. Migrate both an empty schema and the preceding release. Confirm app grants and rollback behavior.
- Web in apps/web — `npm ci`, `npx astro check` with local check dependencies, `npm run build`, `npx playwright test`. Exercise 320 px, 390 px and tablet widths, enlarged text, keyboard, slow network, reload and back navigation.
- Cross-area — generate OpenAPI and typed client, fail on unexpected diff. Trace one receipt from stock update to settlement. Measure cold and warm requests, provider calls per day and stale reads after a committed mutation. Require zero cross-trip cache hits and no double posting.
- Release — scan lockfiles and secrets, verify migration and restore on disposable infrastructure, verify that the `/health` watcher alerts the development team during an outage and after manual recovery, rehearse session revocation, roll back the binary without dropping user data and test old-client compatibility.
