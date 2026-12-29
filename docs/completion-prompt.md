# Roadtripping app completion prompt

Use this as the product and delivery brief for completing Roadtripping. Build a private, responsive web app for groups organizing trips. Optimize for phone browsers first, then tablets and desktops. The app is online only and launches in Brazil. Use English interface text and Brazilian reais in examples, while keeping labels ready for translation.

## Product outcome

Help a group answer four questions quickly: where are we going next, how do we get there, what do we still need to buy, and who paid or owes money? A member should be able to open a trip, see the next event and directions, manage the shared plan and shopping, and understand every posted expense and repayment.

## People, access and trip setup

- Require sign-in. A signed-in person may access only trips where they are an active member. Each member can see all shared trip details, including ages, addresses, receipts and balances.
- Let a person create a trip with a name, date range, default time zone and one currency. The currency is fixed after the first financial posting.
- The creator is the trip admin and the only person allowed to invite. Other members can edit the plan and record purchases for themselves or others. Direct invite attempts by non-creators must be denied.
- Let members add travelers without accounts, with a name and optional photo and age. A companion record grants no app access. Link an account only through an explicit flow, never by matching names, and preserve that person's financial history when linked.
- Let the creator invite people and let invitees accept with the intended verified identity. Invitations expire, are single-use and can be revoked. Removing a member ends access immediately but preserves financial history.
- Support trip switching and archived trips. Outstanding balances remain visible after archiving.
- Photos are optional private still images. Reject oversized, malformed or mismatched uploads, strip metadata including GPS, and authorize every retrieval. Never expose photos or trip records to outsiders or former members.

## Shared places and event planning

- Keep saved Places, unscheduled Ideas and scheduled Events distinct. Save a named home, hotel or place missing from search with a typed address, a dropped pin, or both, plus private directions. Reuse one saved place in multiple events.
- Let members add, edit, move, reorder and cancel events. Preserve an event's ID as it moves between Ideas and a day. Moving an event back to Ideas clears scheduling fields and removes it from routes.
- Provide a date strip and calendar to switch days. On wider screens, show day columns when useful. Empty trips offer “Add the first stop” and “Save an idea.”
- Schedule an idea in two steps: choose a day, then choose its time or mark it any time. Show a Move menu for drag actions and provide equivalent keyboard-accessible controls.
- Event fields include title, place, primary category, secondary searchable tags, local date/time, duration, notes/directions as appropriate, and an optional “Return to hotel after this stop” setting. Categories begin with lodging, food, shopping, activity, transport and other. Pair category color with an icon and text label.
- Use the trip time zone by default, but let every event have its own local time zone. Preserve local labels and actual instants when trip defaults change. Group events by local start date and compare actual instants to determine chronology. Reject nonexistent daylight-saving times and ask which occurrence the person means when a clock hour repeats. A journey may cross zones.
- Order a day by start instant, then explicit position, then stable ID. Day-only items follow timed stops and are labeled as planned. Crossing a timed slot previews the proposed time before saving.
- When an event's time changes, preview both “Move only this event” and “Shift later events.” The shift moves only later timed events on the original local day by the same elapsed time, preserves durations and local zones, and leaves later days unchanged. Show any date changes before committing the move together. Keep asking each time until the person accepts a default. After three consecutive confirmed choices of one option, offer to save it as that person's default. Exclude cancellations and retries from the count; choosing the other option starts a new streak. Settings let each member choose either option or “Ask every time,” change it or reset it. The preference follows the member across devices.
- Show an ongoing event separately. At exactly its start instant, it becomes current. “Next” is the earliest upcoming timed, scheduled, unfinished event across the trip. Any-time events appear under “Any time.” If no timed event remains, offer the day list or Ideas. An event without a pin still appears.

## Today, map, route and navigation

- Provide primary navigation for Today, Plan, Map and Money. Keep trip name and travelers easy to reach. Today opens with the next stop, local time and directions, then the day's stops and items still to buy.
- The Trip map shows all scheduled stops and category icons, with a corresponding list of stops without pins. The Day map shows stops in plan order, route and distance. Next shows the upcoming event with directions and a pin or address to copy when available.
- Selecting overlapping markers opens a list of those stops. Selecting a marker opens its stop details. Every map has an accessible list alternative.
- Route in planned order. Never skip across an unplaced stop; show route gaps and which stops need pins. Count only known legs, flag incomplete totals, and retain the stop list with a retry option if routing fails. Support a large trip of 150 stops.
- “Return to hotel” is off by default. If enabled on a stop, route from that stop to the chosen hotel and then continue to the next stop. At the last stop, add a final hotel leg. Show the added legs in directions and daily kilometers when known, without creating a calendar event. If several hotels exist, ask which one. If none exists, offer to add one. Example: market to lunch is 5 km; with a hotel return between them (market to hotel 2 km, hotel to lunch 4 km), show 6 km. Turning it off restores 5 km.
- Offer the phone's navigation chooser where supported, plus links to Apple Maps, Google Maps and Waze and a copy-destination action. Make navigation handoff an explicit user action. If only a manual note exists, offer “Add pin.” Test installed and absent navigation apps.
- Do not send names, session data or private notes to map services. Use fixed, allowlisted HTTPS destinations, encode location data safely and never fetch a user-provided URL. Unplaced stops must remain usable without a map provider.

## Shopping and checkout

- Show one shared checklist to every signed-in trip member. Each item has a requested positive whole quantity and unit. Show requested, purchased and remaining quantities, actual spending and optional estimates separately. Support partial fulfillment by different shoppers and free items.
- A checkbox opens “Record purchase” with remaining quantity prefilled. Use a mixed checkbox state and text such as “2 of 3 bought” for partial completion. Record a free item at zero cost; it reduces remaining quantity but does not increase spending.
- A checkout can include multiple selected items. For each line record item ID/version, quantity bought now, actual line total in integer minor units and one or more beneficiaries. Choose one payer for the checkout, defaulting to the signed-in member, but allow a different payer. If two people pay, make two checkouts. Record the person who entered the purchase separately from the payer.
- Include tax, tips and discounts in each actual line total. Let the group select a separate bill or the shared trip balance. Also support an unrelated direct expense through the same payer, participants, split, preview, confirmation and history flow.
- Before posting, show a server-calculated review under “Paid by,” “Split between” and “Add to.” Show quantity, payer, participants and every person's share, including the payer if they are a beneficiary. Offer equal split and custom amounts. Confirm only the reviewed input.
- Custom shares may be short of the line total. Keep save available, show the open amount clearly, and do not assign it automatically. Reject shares above the line total and preserve entered values so the person can correct them. Reject negative amounts, unknown or duplicate participants, invalid currency precision and invalid quantities.
- Equal splits divide integer minor units. Sort beneficiaries by immutable person ID; assign any remainder one minor unit at a time to the first people in that order and show this order in preview. Require at least one beneficiary.
- If reviewed availability or amounts changed before confirmation, show a conflict and fresh preview. A network retry after timeout must return the original successful receipt without posting twice. Reusing a retry key with different input fails. Concurrent purchases of the last unit yield one success and one conflict. A failed line rolls back the whole checkout.
- Count a purchase or direct expense once in actual spending. Separate bills keep their own repayment suggestions. A separate bill can be moved into the trip balance at most once while it has no repayments; preserve the receipt and never duplicate the purchase.

## Bills, balances, repayments and corrections

- Credit the payer the full posted line amount and debit each beneficiary their assigned share. Net each person's entries, including a payer who also shares the expense. Every bill or trip balance sums to zero. Positive means the person should receive money; negative means they owe.
- For each posted line, retain the original allocation. Later membership changes never recalculate history. Keep separate bills separate until a member explicitly moves one.
- For a short custom split, retain the unassigned amount as an open debit on that bill and show a warning on the paid bills list and trip balance. Credit the payer in full, but make only assigned amounts available for repayment suggestions. No one owes the open remainder until someone explicitly assigns it. A later assignment transfers that debit to the chosen person under version check and retry protection, without increasing spending. Clear the warning only when the open amount reaches zero.
- Example: Ana pays R$ 50.00; Bia is assigned R$ 20.00 and Caio R$ 15.00. Show R$ 15.00 open. Ana's credit remains R$ 50.00; repayment suggestions cover only R$ 35.00. If Bia and Caio repay, the open warning remains.
- Show itemized receipt history, payer, purchase author and shares. A receipt links to the balances it affects. Let the person who entered a purchase or the creator correct it by recording a reason. Corrections use a linked explicit reversal that inverts exact shares and restores affected quantities. Do not rewrite posted history, allow a second reversal, or discard repayments already made. Post a replacement separately. A goods refund needs an explicit quantity adjustment.
- Provide repayment suggestions from assigned balances only. Subtract open amounts from payer credits before netting and omit unassigned debits. Sort debtors and creditors by descending absolute balance, then person ID; match the first debtor and creditor for the smaller outstanding amount and continue. Suggestions can net across receipts, so show the underlying receipts and explain the netting. A suggestion has no financial effect.
- A real repayment is recorded only after the recipient confirms it. A pending repayment does not change balances. The creator may confirm on behalf of a recipient without a linked account. Record who confirmed it. Reject stale or excessive transfers and recompute suggestions after confirmation. Repayments change balances, not trip spending.
- Use one currency per trip and integer minor units, never binary floating-point money. Reject overflow. Use stable rounding. Keep exact amounts and explain each cent from receipt through balance and transfer.
- Required worked case, with people sorted by ID Ana, Bia, Caio, Davi: request 3 waters; Ana buys 2 for 1001 centavos shared by Bia and Caio, leaving one bottle and balances Ana +1001, Bia −501, Caio −500, Davi 0; then Davi buys 1 for 500 shared by all, total spending 1501 and balances Ana +876, Bia −626, Caio −625, Davi +375; Bia pays Ana 626, leaving Ana +250, Caio −625, Davi +375; Caio pays Ana 250 and Davi 375, clearing balances. If the first receipt is separate, the trip balance remains zero.

## Collaboration and conflict handling

- Changes from another member should appear while the trip is open. On reconnect, load the latest server state. If a member edited an older version, explain what changed and keep their unsent form for review; do not silently overwrite it.
- Preserve an open checkout form in memory if connection is lost. Show “Connection lost. Check whether your purchase was saved.” Retry with the original request key and inspect the result before offering another post.
- Keep all writes scoped to a verified active trip member. Revocation blocks cached reads, downloads and live updates immediately. Avoid revealing whether an inaccessible record exists.

## Interface and accessibility

- Follow the phone-first visual guide: quiet paper background (#F4F7F9), white surfaces, dark ink (#102D36), teal route/action color (#00685B), amber next-stop signal (#FFB64C), slate secondary text (#49616C). Use system fonts, left-aligned text, right-aligned amounts, tabular figures for times and money, 16–20 px side margins, spacing in 8 px multiples and device safe areas.
- Type sizes: titles 32/36 px, section headings 20/25 px, rows 16/22 px, supporting text 14/19 px. Controls are at least 44 px high and text wraps. Keep the primary action reachable when the on-screen keyboard opens.
- On tablets and desktops, move navigation to the side when space allows while retaining labels and routes. Show the selected day beside a map or day columns beside Ideas where useful.
- Use labeled navigation, ordered headings, visible keyboard focus and reduced motion. Pair every color cue with text and an icon. Announce updates without moving focus. At 200% text size, content remains usable. Every drag operation has a menu alternative. Test keyboard-only use and a screen reader.

## Privacy, security and operations that affect the release

- Authenticate first and authorize every read and write, including IDs, photos, receipts, cached results, live updates, downloads and replayed requests. Deny by default. A companion alone is never access. Do not leak credentials, private account data, locations or photos.
- Use secure session handling, CSRF and origin checks for unsafe requests, strict allowed origins, TLS and production browser security headers. Render user-entered notes as text. Keep private responses out of shared caches and referrers.
- Bound upload sizes, pixels, formats and decode time; verify file type, decode and re-encode safe still images, strip EXIF and keep random private storage keys. Replace and delete old images safely.
- Do not store card or bank credentials and do not process payments. Rate-limit invites, sign-in, uploads, routing and writes; set request size, timeout and concurrency limits. Redact names, locations, ages, photos, amounts, identifiers and tokens from routine logs.
- Use fictional data until release checks pass. Personal data is removed from use after deletion; retain it no more than one year after account deletion. Before launch settle consent wording for companions, backup deletion schedule, log retention period, export process, minors policy and incident contacts. Keep only minimum accounting history required for remaining members within the retention limit.
- Backups and transport must be encrypted; rehearse restoration in isolation. Monitor health and alert the team on failure and recovery; manual recovery is the default. Never expose secrets in code, prompts, assets or logs.

## Scope boundaries

Do not add native apps, offline access, public feeds, public discovery, trending topics, stranger discovery, payment processing, reservations, live tracking or route optimization. Do not publish, invite, deploy or delete data without authorization. Do not add a separate child mode in this release.

## Delivery and completion gates

Complete and review the app in these outcome-based stages:

1. **Private trip:** sign-in, trip membership, roster, private photos, creator-only invites, companion linking and trip switching. Prove members can see shared details, non-creators cannot invite, and outsiders/former members cannot open trip records by URL.
2. **Plan:** Places, Ideas, day scheduling, event zones, ordering, moves, Today and live updates. Prove an unscheduled kiosk can be placed and scheduled, then returned to Ideas; verify cross-session refresh, conflicting edits and daylight-saving cases.
3. **Navigate:** trip/day/next maps, route gaps, optional hotel returns and directions. Prove mid-route and final hotel return, missing pin, provider outage, iOS and Android phone browsers, and 150 stops.
4. **Shop:** shared quantities, partial and free purchases, previews, direct expense, bill choice and atomic posting. Prove replay safety, timeout recovery, concurrent buyers and the two-of-three water example.
5. **Settle:** open shares, balances, separate and pooled bills, repayments, archive, correction and history. Match every machine-readable money case; test rounding, excluded payer, reversals and membership changes.
6. **Beta readiness:** complete the first-trip story with two independent signed-in sessions and one outsider. Repeat on a narrow phone, keyboard-only and dropped connection. Verify accessibility, performance, privacy, browser compatibility, backup restoration and alerts. Confirm the final balances and security release controls.

## Canonical first-trip walkthrough

Four friends plan a coastal weekend. Ana saves the hotel by address and a beach kiosk by pin. Bia adds lunch to Ideas while the group decides on a time. Caio moves lunch onto Saturday between the market and beach. Davi opens the map, sees lunch and opens the destination in a navigation app. Ana buys two of three water bottles for Bia and Caio; the third remains on the list. At checkout, Ana, Bia and Caio can explain every cent and Davi owes nothing. The walkthrough must work across two member sessions and an outsider session, with no data leakage.

## Source of truth

This prompt consolidates the product brief, security requirements, design guide, decisions, implementation acceptance examples and money rules. If a detail is unclear, preserve the confirmed decisions above, record the unresolved question, and do not silently invent a conflicting behavior.
