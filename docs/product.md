# What should we do next?

Open the trip to see where you’re going next, how to get there and what you still need to buy. At dinner, check who paid and what each person owes.

## The first trip

Four friends plan a coastal weekend. Ana saves the hotel by address and a beach kiosk by pin. Bia adds lunch to Ideas while the group decides on a time. Caio moves it onto Saturday, between the market and the beach. Davi opens the map, sees a lunch icon and opens the destination in a navigation app. Ana buys two of the three bottles of water on the list, both for Bia and Caio. The third stays on the list. At checkout Ana, Bia and Caio can explain every cent, and Davi owes nothing.

## What ships in the web MVP

Launch in Brazil only.

| Capability | Acceptance example |
|---|---|
| Private trip and people | Sign in with Keycloak. Create a trip with dates, a default time zone and a currency. Add travelers by name, with an optional photo and age. Linking an account preserves that person’s bills. |
| Shared places | Save a named home, hotel or place missing from search. Accept a typed address, dropped pin, or both, plus private directions. A saved place can be used by multiple events. |
| Day planner | Switch days using a date strip or calendar. On wider displays show day columns. Add, edit, move, reorder or cancel an event. Keep the same event ID when moving it between days and Ideas. Offer a menu for every drag action. |
| Ideas | Save activities without a date and schedule them in two steps. Moving an event back to Ideas clears its scheduling fields and removes it from routes. Keep saved places and ideas separate. |
| Map | Trip shows all scheduled stops with icons and lists any stops without pins. Day shows stops in plan order, the route and distance. Next shows the upcoming event with directions and a pin or address to copy when available. |
| Shopping | Every signed-in trip editor sees a common checklist. Show requested, purchased and remaining quantities, actual spend and optional estimates separately. Partial purchases from different shoppers add up. |
| Expenses | Record one shopping checkout with multiple lines or an unrelated expense. Choose payer and participants independently. Keep any unassigned amount open on the bill and flag it in the paid bills list. Preview shares, post once, inspect history, reverse mistakes and see who pays whom. Keep separate bills separate until explicitly moved. |
| Sharing | A second phone receives changes while the trip is open. On reconnect, load the latest trip data from the server. If someone edited an older version, explain the conflict and keep their unsent form for review. |

The trip creator is the admin. Only the creator can invite people. Every member can see all shared trip details, including ages, addresses, receipts and balances. Members can edit the plan and record purchases for themselves or someone else. Show who paid and who entered each purchase. The person who entered a purchase or the creator can correct it by recording a reason.

A companion can owe money or receive a repayment without having a login. Adding a name does not grant access. Link an account explicitly, never by matching names. Removing access preserves financial history. The web release has no separate child mode.

## Calendar and navigation rules

When someone moves lunch from 12:30 to 13:00, preview both options. “Move only this event” leaves the beach visit at 15:00. “Shift later events” moves it to 15:30. Shift only later timed events on the original local day by the same elapsed time. Leave the following days alone. Preserve durations and local zones. Show any date changes before saving the whole move together.

After the same person chooses one option three times in a row, offer to save it. Count confirmed choices once, excluding cancellations and retries. Choosing the other option starts a new streak. Keep asking each time until the person accepts a default. Allow a one-time override and a reset in Settings.

- Use each stop’s local time zone. Start with the trip default and allow a different zone for each event. A journey can start and end in different zones. Group events by their local start date. Compare actual instants to find what happens next. Ask which occurrence the traveler means when clocks repeat an hour. Reject times that do not exist.
- Within a day, order by start instant, then explicit position and stable ID. Position breaks ties and orders the untimed section. Moving across timed slots previews the new time before saving. Day-only items follow timed stops in the route. Label their order as planned.
- Next is the earliest upcoming timed, scheduled, unfinished event across the trip. Show an ongoing event separately. At exactly the start instant the event becomes current. Day-only items appear under “Any time”. If nothing timed remains, offer the day list or Ideas. A missing pin never causes the next event to disappear.
- Use the stop's primary category for its marker. Start with lodging, food, shopping, activity, transport and other. Let people search secondary tags. Pair each color with an icon and label. Open a list of stops when someone selects overlapping markers.
- “Return to hotel” is off by default. After the market, the group normally goes straight to lunch. Turn it on for the market and the route goes to the chosen hotel, then to lunch. At the last stop, it adds a final leg to the hotel. Show the return in directions and the day’s kilometers without adding a calendar event.
- If the group has several hotels, ask which one to use. If none is available, offer to add one. Count only known legs, flag incomplete totals and never skip across an unplaced stop. If routing fails, keep the stop list and offer a retry.
- Offer the phone's navigation chooser where supported, links to Apple Maps, Google Maps and Waze, and a way to copy the destination. If the stop has only a manual note, offer "Add pin". Test with and without the navigation apps installed.

## Boundaries and launch checks

This release runs in a browser and requires a connection. Save native apps and offline access for a later release. Public feeds, trending topics, stranger discovery, payment processing, reservations, live tracking and route optimization are out of scope. See [open questions](questions.md).

Walk the first trip with two independent signed-in sessions and one outsider. Repeat on a narrow phone, with keyboard alone and under a dropped connection. Verify a 150-stop trip, a manually placed kiosk, simultaneous purchases, a retry after timeout and a revoked invitation. Finish with [the expected balances](money.md).
