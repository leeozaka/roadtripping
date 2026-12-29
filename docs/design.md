# Roadtripping web design

Put the next stop, its time and directions within reach on a phone. The first release runs in a browser and adapts to phones, tablets and desktops. Explore the plan, directions and receipts for a fixed sample trip in the [design preview](preview.html).

## Navigation

Put Today, Plan, Map and Money in the [tab bar](https://developer.apple.com/design/human-interface-guidelines/tab-bars). Put actions on the screens where people use them. Place the trip name and travelers at the top so members can open the roster or switch trips. Show invitations only to the trip creator. Members sign in through Keycloak and can see all trip details.

| Tab | First thing visible | Path to detail |
|---|---|---|
| Today | Next stop, local time and directions | See what's happening now, the day's stops and what still needs buying. |
| Plan | Date strip and selected day | Switch between Day, Ideas and Places. Add a stop, schedule an idea or reuse a saved place. Offer a date picker and a Move menu. |
| Map | Map with a compact legend | Switch between Trip, Day and Next. Select a marker to see the stop, or browse the same stops in a list. |
| Money | Shared shopping list and total spent | Record a partial purchase, check who pays what, review receipts and see who owes whom. |

## Visual system

| Token | Value | Purpose |
|---|---|---|
| Paper | #F4F7F9 | Quiet background for grouped rows |
| Surface | #FFFFFF | Sheets and navigation |
| Ink | #102D36 | Titles, body, focused controls |
| Route | #00685B | Primary actions and active route |
| Signal | #FFB64C | Next stop halo with dark icon |
| Slate | #49616C | Secondary labels |

Use the system font. Set font size and line height to 32/36 px for titles, 20/25 px for section headings, 16/22 px for rows and 14/19 px for supporting text. Use tabular figures for times and amounts. Align text left and amounts right. Use 16–20 px side margins, space elements in multiples of 8 px and respect the device's safe area. Keep controls at least 44 px tall and let text wrap.

Use Apple Calendar and Reminders as references for the day and shopping list. Borrow the quick destination check from Waze, the distinct map icons from open-world games and the itemized review from iFood. Draw original icons.

Connect the stops with a line on Today and across the route on Map. Use an amber ring and a text label to mark the next stop. Pair original category icons with stop names. Keep the destination sheet focused on the place and directions. List the items and each person's share in the purchase review.

## Interaction details

- In the Move preview, show old and new times for “Move only this event” and “Shift later events”. After three matching choices, offer “Save as default” or “Keep asking”. Settings → Calendar lets each person choose either option or “Ask every time”.
- In Money, offer “Split equally” and “Custom amounts”. If the shares fall short, keep Save available. Show “R$ 15,00 still open” with a warning icon in the paid bills list and the trip balance. Link the warning to the receipt so members can assign the remainder later. If shares exceed the total, show the excess and ask for a correction.

- Show event times in each event's local time zone. Add the zone beside the time when a plan crosses time zones, and show the zone in the event editor.
- In the event editor, offer "Return to hotel after this stop". Leave it off by default so the route continues directly to the next stop. When selected, show the hotel between this stop and the next one, or at the end if this is the last stop. Include the added legs in the route distance when their distances are available.
- Start an empty trip with "Add the first stop" and "Save an idea". If the route has gaps, show which stops need pins. If the connection drops during checkout, show "Connection lost. Check whether your purchase was saved." Keep the open form in memory and retry with the original request key.
- Put the quantity, payer and participants on separate lines. Show each person's share before confirming, including the payer's share if they are part of the split. Use the server's preview for the review and confirmation button. Link each saved receipt to the balances it affects.
- Use labeled navigation, ordered headings, visible keyboard focus and reduced motion. Provide a list for every map and a menu for every drag action. Pair color with text and icons. Announce updates without moving focus. Test with a screen reader and at 200% text size.
- On tablets and desktops, move navigation to the side when space permits. Keep the same routes and labels. Place the selected day next to the map or show day columns next to Ideas. Keep the main action reachable when the on-screen keyboard opens.
