# Decisions and open questions

Updated 28 December 2026. The numbers match the original questions. See the [implementation guide](implementation.md) for acceptance tests.

## Decisions for the web release

| # | Topic | Decision |
|---|---|---|
| 1 | Sign-in | Use Keycloak. Rust checks which trips each account can access. |
| 2 | Visibility and invitations | Every member can see all trip details, including ages, addresses, receipts and balances. Only the trip creator (admin) can invite people. Defer a separate experience for children. |
| 3 | Companions | Add travelers who do not have a login. Members can record purchases for others. Show who paid and who entered the purchase. Link an account later without losing history. |
| 4 | Time zones | Support trips across time zones from the first migration. Give each event its own local time zone and use the trip’s time zone by default. |
| 5 | Return to hotel | Each event has a “Return to hotel” option, off by default. If enabled, the route goes through the chosen hotel after the event. By default it goes straight to the next stop. |
| 6 | Shopping | Use whole quantities. Include tax, tips and discounts in each line total. Record one payer per checkout. If two people pay, record two purchases. |
| 7 | Bills | Choose a separate bill or the shared trip balance. Move a separate bill into the trip balance at most once, while it has no repayments. Revisit this choice when planning native apps. |
| 10 | Release scope | Build an online web app for phones, tablets and desktops. Defer native apps and offline storage. |

## Follow-up decisions

| # | Topic | Decision |
|---|---|---|
| 1 | Language and currency | Launch in Brazil only. Use English and Brazilian reais in examples. Keep labels translatable. |
| 2 | Consent and retention | Use the standard consent flow. Remove deleted profiles from use immediately. Retain personal data for at most one year after account deletion. |
| 4 | Moving events | Preview moving just the selected event or shifting later timed events on its original local day. Leave subsequent days unchanged. After three consecutive choices of the same option, offer to save it as a personal default. Let users change or clear it in Settings. |
| 5 | Maps | Test MapLibre and OSRM on Brazilian driving routes and support manual pins. Budget for data, tiles and hosting. Choose open-source or free services. Use sample routes until we check coverage, costs, terms and privacy. |
| 8 | Shares | Offer equal splits and custom amounts per person. Save partial splits with an open balance and a warning in the paid bills list. Never distribute the remainder automatically. Use one currency per trip and calculate [net balances](money.md). |
| 9 | Repayments | The recipient confirms. The creator can record confirmation for a companion without a login. Keep outstanding balances visible on archived trips. |
| 11 | Operations | Host on a VPS. Enforce soft deletion in the Rust data model. Export logs through OpenTelemetry. A watcher uses telemetry and /health to alert the development team. The team investigates and handles recovery manually by default. |

## Details to settle

Set the consent wording for companions, the backup deletion schedule and the log retention period before launch.
