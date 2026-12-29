# Roadtripping security

These requirements apply to the planned web app. Use fictional data until the release checks pass.

## Reporting

Report privately to the project owner through an existing trusted channel, or the repository's private vulnerability reporting feature if enabled. No public security mailbox has been designated. Include the affected version, impact and a minimal reproduction using fictional data. Omit credentials, private locations and photos. If a credential is exposed, revoke it promptly, invalidate affected sessions and review relevant access logs. Verify a fix with a regression test before disclosing details.

## Who can see a trip?

[Keycloak](https://www.keycloak.org/securing-apps/oidc-layers) authenticates the user. Rust checks membership in PostgreSQL on every request. All members can read every shared trip detail. Only the trip creator can issue invitations. Test that a member can open another traveler’s receipt but gets 403 when posting directly to the invite endpoint. A companion record alone grants no access. Never expose credentials or private account data to other members.

## Trust boundaries and controls

| Risk | Required control | Release evidence |
|---|---|---|
| Guessing someone else's trip, photo or receipt ID | Authenticate first. Authorize every request, including cache hits, streams, downloads and replays. Deny by default. Scope SQL and foreign keys by trip. | An outsider cannot tell whether a record exists. Revoking access blocks cached reads and live updates. |
| Stolen invitation or session | Use a maintained OIDC client with authorization code and PKCE, issuer, audience, state and nonce checks. Use opaque, rotated server sessions with Secure, HttpOnly, SameSite cookies in production. Hash random, expiring, single-use invitation tokens. For an addressed invitation, require the recipient to accept it using the intended verified identity. | Reuse, expiry, revoked user, account mismatch, logout and session fixation tests. GET never consumes an invite. |
| Browser abuse | Same origin by default, strict allowed origins, CSRF token and origin verification on unsafe browser requests. TLS, HSTS in production, restrictive CSP, frame protection, no sniffing, strict referrer policy and private no-store responses. Escape rendered notes. | Forged writes fail. User-entered markup renders as text. No private page, token or destination leaks through referrers or shared caches. |
| Upload abuse | Limit bytes, pixels, formats and decode time. Verify actual file type, decode then re-encode safe still images, strip EXIF including GPS and discard originals. Store images under random private keys. Authorize each retrieval and delete the previous image on replacement. | Oversized, mismatched and malformed images fail. A downloaded test photo has no embedded coordinates. |
| Financial errors | Validate integer minor units, currency, payer, participants, scope and versions in Rust. Use transactions, locks, replay protection, immutable shares and linked reversals. No storage of card or bank credentials. | Race tests, balanced entries, stable rounding and full receipt-to-transfer explanation. |
| External map services | Fixed allowlisted HTTPS endpoints. Encode coordinates and addresses. Never fetch user-supplied URLs. Minimize location sharing, bound retries and review data retention and attribution terms. | Unplaced stops work without a provider. No session, names or private notes reach map services. Explicit user action before navigation handoff. |

## Operations

- Isolate the local Docker database on loopback. The initialization owner is privileged. Only the restricted app role serves traffic. Host production on a VPS. Use separate credentials for migrations and runtime. Encrypt transport and backups, and rehearse restoration into an isolated database.
- Keep secrets out of Git, prompts, static assets and build logs. Use a secret manager for deployment. Redact tokens, payloads, location query strings, ages, images, amounts and user identifiers from routine logs. Send redacted logs through OpenTelemetry. Audit critical changes using restricted opaque identifiers. Have a watcher check `/health` and alert the development team on failures and recovery. Use manual recovery by default. Set a log retention period before launch.
- Rate-limit invite, login, upload, routing and write paths. Set request size, timeout and concurrency bounds. Use parameterized queries and allowlisted sort keys. Limit exposure of age and exact home addresses to legitimate trip members.
- Use a standard consent flow. The consent details for launch in Brazil are open. Apply soft deletes in the backend and remove deleted records from ordinary reads. Keep data retained after account deletion for at most one year. The backup purge procedure is open. Define the export process, minors policy and incident contacts before launch. Reconcile deletion with the minimum accounting history needed by remaining members within that retention limit.
- Commit application lockfiles. Review crate and npm provenance, licenses, transitive footprint, advisories and maintenance. Run dependency and secret scans in CI. Review any changes to skills and agent definitions as executable instructions. Keep agent permissions in the parent session.

## Reference checks

Use the OWASP [authorization](https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html), [session management](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html), [CSRF](https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html) and [file upload](https://cheatsheetseries.owasp.org/cheatsheets/File_Upload_Cheat_Sheet.html) checklists. Revisit the threat model before adding native token storage, offline sync, payments or public sharing.
