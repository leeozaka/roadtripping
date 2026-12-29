# System design

Start with one modular Rust service, one Astro SSR site and one PostgreSQL database. Serve web and API from the same origin. Route /api/v1/* to Rust and pages to Astro. The first release supports web browsers only. Keep dependencies out of the build until their first use.

## Sign-in and access

Use [Keycloak’s OpenID Connect authorization code flow](https://www.keycloak.org/securing-apps/oidc-layers) with PKCE. Rust handles the callback and keeps tokens on the server. Identify accounts by issuer and subject. A successful sign-in grants no trip access by itself. Rust checks membership in PostgreSQL and compares the account ID with the trip creator before issuing invitations. Every member can read the entire trip.

## Time zones and routes

Store a default IANA zone on the trip. Copy it to a new event unless the user selects another. Store the start zone and, for journeys, the arrival zone separately from the start and end instants. [PostgreSQL timestamps with time zone](https://www.postgresql.org/docs/17/datatype-datetime.html) preserve the instant but lose the original zone name. Changing the trip default must leave existing events unchanged.

Rust derives the local calendar day from the start zone. Day-only items keep their local date and zone without an invented midnight. Sort timed events by instant. Use the same comparison for Next across all dates, even if an arrival looks earlier on the clock. Refresh Today at the relevant local midnight or event boundary.

For a timed reschedule, Rust previews and applies the selected option. The two options move only the selected event or shift it and subsequent events by the same elapsed time. The shift applies only to later timed events on the original local day. Apply the move and any shifts in one transaction, preserving each event's time zones. After three consecutive uses of the same option, offer to save it as the user's default. Store the choice on the server and let the user change it in settings.

An optional `return_hotel_place_id` on the event points to a saved place in the same trip. Null means continue to the next stop. Insert the hotel after the marked stop, then request directions or calculate kilometers. Skip consecutive identical destinations. If the last event requests a return, end at the hotel. Show the return as a route leg, never as a duplicate event. Use the expanded stop order for the route cache key. A change to the hotel pin or return setting invalidates the route and navigation links. Use open-source or free map and routing services for driving.

## One request

1. Astro forwards the user's session to a fixed internal Rust origin and requests one view for the screen. Forward only required headers. Never accept an arbitrary upstream URL. Render the returned fields in order, including display strings, icons, disabled reasons, next links and action descriptors.
2. The browser handles taps, native form controls, transient focus, map camera and submitting forms. Dates, list searches, map modes, category filters and dragging send intent to Rust. No business sorting, filtering, totals, routing, local persistence, IndexedDB, service worker data cache or optimistic financial state. A secure session cookie is the only required persistent client credential.
3. Rust authenticates, checks current membership and policy, validates input, loads a consistent view and formats it. A list contains only authorized rows. Include raw IDs, currency, dates and amounts alongside display labels. Expose geometry and ordered markers. MapLibre draws what it receives. Proxy licensed tiles through Rust if required by the client boundary and provider terms.
4. A write posts directly to Rust. Use the same Rust command for JSON requests and form posts. On success return a fresh representation or a 303 to a server-selected local page. Read the committed state after redirect. Never forward an unvalidated redirect. Preserve submitted values and show field errors on rejection.

## API sketch

All trip routes below follow `/api/v1/trips/{tripId}`. Use opaque IDs. These routes are proposals until the generated OpenAPI schema is committed.

| Method and path | Behavior |
|---|---|
| POST /api/v1/trips | Create trip, creator membership and linked person atomically. Outside trip prefix. |
| GET /today | Current event, next action, today rows, pending shopping summary and next refresh time. |
| GET /people, POST /people, POST /invites | Return people, create companion or let only the creator issue an invitation. Link only after authenticated acceptance. |
| POST /people/{id}/photo | Validate, normalize and attach an authorized image. |
| GET /places?q=, POST /places, PATCH /places/{id} | Search, add a manual location or update it. Return affected stops before a shared pin change. |
| GET /plan?day=, GET /ideas, POST /events, PATCH /events/{id} | Return ordered display rows. A move supplies a destination date or null and an optional neighbor ID. A timed reschedule supplies the selected move or shift option. Rust validates ordering and assigns position. |
| GET /map?mode=trip, day or next | Require day for day mode. Return marker glyph IDs, unplaced rows, leg status, server-summed km and permitted destination URLs. |
| GET /shopping, POST /shopping, PATCH /shopping/{id} | Shared requested, fulfilled and remaining quantities, optional estimated amount, actual totals and version. |
| POST /purchases/preview, POST /purchases | Validate and preview equal or custom beneficiary shares, then confirm the same input against locked versions. |
| POST /expenses, POST /bills/{id}/move, POST /entries/{id}/reverse | Direct expense, scoped transfer of a bill, audited correction. |
| GET /balances?scope=, POST /settlements | Return itemized balances and payment suggestions, including outstanding balances on archived trips. The recipient confirms a transfer. The creator can confirm for an unlinked recipient. |
| GET /changes | Authorized server-sent revision events for open screens. Use a reconnect refresh or bounded polling fallback. |

Example response fragment for a partial shopping line, with strings supplied by Rust.

```json
{
  "revision": 42,
  "id": "water",
  "version": 3,
  "title": "Water",
  "quantityLabel": "2 of 3 bought",
  "state": "partial",
  "lineTotal": { "minor": "1001", "currency": "BRL", "label": "R$ 10,01" },
  "action": { "label": "Buy remaining bottle", "quantity": 1 }
}
```

For changes require expected row version or ETag and a unique command key. Rust can issue a fresh hidden key per form outside the cached view. Return 401 for missing session, 404 for hidden resources, 403 for disallowed actions inside a visible trip, 409 for stale application versions or different payload on replay, 412 for failed If-Match, 422 for invalid fields and 429 for throttling. Use a stable problem code, localized explanation, per-field errors and opaque request ID. The UI must never parse an error message for logic.

## Cross-cutting cache and invalidation

Use Tower middleware on an allowlist of safe, expensive GET views. This cuts repeated database work and provider traffic. With the thin-client rule each fresh screen still contacts Rust. Coalesce concurrent fills with [Moka try_get_with](https://docs.rs/moka/latest/moka/future/struct.Cache.html), bound by memory weight and a short expiry. Start with a single process. No shared browser or CDN cache for private content.

1. Authenticate and read active membership, role and current trip revision from the primary database **before every lookup**. Restrict parameters, normalize them in Rust and key by schema version, trip, revision, account, permission scope, view, parameters, locale and zone. Never key on raw session tokens.
2. Cache only successful authorized view data. Add CSRF, request IDs and one-time form material after lookup. Skip authentication, invitations, photos, private links, ledger balances, checkouts, live streams, errors, mutations and clock-sensitive Today or Next. Start with 30 seconds for stable plan lists. Cache routing results separately only where permitted, keyed by trip, ordered coordinates, mode and provider version.
3. On a cache miss, read the view and revision from a consistent snapshot. For writes, lock the trip row, check membership again and claim the unique replay key in one transaction. Lock affected rows in ID order, validate and apply the write, then increment `trips.revision` exactly once. Commit before publishing. A rolled-back operation sends nothing. Replays do not bump the revision. Keep outbound network calls outside write transactions.
4. After commit, evict old local entries and notify interested sessions of the new revision. A late fill under the previous generation cannot serve new reads. Recheck access and revision before returning a delayed fill. Retry against the new version or return a retryable error. Never depend on notification delivery for correctness.
5. With more processes, use PostgreSQL LISTEN/NOTIFY for quick eviction and UI refresh. Keep the primary revision check. Reconnects fetch current data. Rust supplies a refresh deadline at the next time boundary. Coalesce refreshes and avoid overwriting an open draft. Reauthorize live connections on changes and disconnect revoked members.

| Commit | At minimum refresh |
|---|---|
| Person, invite, membership or permissions | Entire trip, visible actions, open streams and affected account trip lists |
| Place, event, time zone or tag | Plan, calendar, Ideas, map, next event and changed routes |
| Shopping, direct expense, reversal or settlement | List, totals, receipts, balances and Today |
| Session revocation | Reject before cache. Clear account streams and revoke session. |

For the MVP, each new trip revision invalidates all cached views for that trip. Keep account trip lists uncached. Measure hits, misses, coalesced work, stale retries, latency and memory with bounded labels. Test two users, two trips, two roles, revocation on a warm cache, dropped notifications, rollback, late fills and a midnight transition.

## PostgreSQL model

Use UUID primary keys. Records belonging to a trip carry trip_id and use composite foreign keys to a unique (trip_id, id) on parents. Never trust an ID by itself. Each mutable resource has a version.

| Group | Relations and constraints |
|---|---|
| Identity | accounts, sessions, trips, members, people, invitations. Unique trip/account membership and at most one linked person per account per trip. Keep the creator account ID on the trip. |
| Places | places holds label, optional address, notes and nullable coordinate pair with range checks. Require an address or pin. Store provider reference only when licensed. Archive referenced places. |
| Planning | events with nullable local day, start and end instants, IANA zone IDs, optional return hotel, position, status and primary category. event_tags supports extra tags. Enforce no times when unscheduled, valid intervals and same-trip place. Index trip/day/start/position and Ideas separately. |
| Shopping | shopping_items and purchase_lines link requested quantity to posted fulfillment. Lock items before checking remaining. Prevent lowering requested quantity below committed purchases. |
| Money | bills with settlement scope, entries with payer, actor, amount, kind and unique reversal reference, line allocations and settlements with sender, receiver and amount. Check positive transfers and distinct parties. Validate cross-row sums in the transaction. Custom beneficiary amounts may add up to less than the bill total. Reject amounts that exceed the total. Record the remainder as an unassigned debit on the bill to balance the full payer credit. Leave it open on a general bill and warn if the bill is marked paid. Exclude unassigned amounts from suggested transfers until someone assigns them. Equal shares use the standard rounding rule. Restrict updates and deletes to preserve postings. |
| Reliability | command_results unique by trip, actor, command and key, with payload fingerprint and stable result reference. Re-check current access on replay. audit_events tracks actor, action, target and revision without sensitive payloads. |

Use forward migrations and explicit grants to rt_app. Add indexes for foreign keys and real read patterns. Profile actual plans against seeded data before denormalizing. PostgreSQL constraints complement Rust domain checks. See [expense rules](money.md) and [security](../SECURITY.md).
