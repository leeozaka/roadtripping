# Shopping, bills and settlement

The shopping list shows what the group still needs. A purchase reduces that quantity. The bill shows who paid and who owes a share. When someone pays another traveler back outside the app, record a repayment. Repayments change balances without increasing trip spending.

## Checkout contract

1. Add a positive whole quantity and a unit, such as 3 bottles of water. A checkbox opens "Record purchase" with the remaining quantity prefilled. For partial purchases, use a mixed checkbox state and show "2 of 3 bought". Record free items at zero cost. Count only actual spending in the total.
2. Select one or more lines. Send each item's ID and version, the quantity bought now, the actual line total in minor units and the participant IDs. The payer defaults to the signed-in person and can differ from the participants on any line. Submit a separate checkout for a second payer. Record who submitted the checkout separately from who paid.
3. Rust checks membership, item versions, remaining quantities, amounts and currency. Reject duplicate items or duplicate participants on a line. Show the preview under “Paid by”, “Split between” and “Add to”. Choose “Separate bill” or “Trip balance”. A direct expense follows the same steps without shopping items.
4. Confirm with a unique idempotency key, the original versions and the reviewed input. Recompute while holding the locks. If any reviewed amount or availability changed, return a conflict and a fresh preview. On success, save the lines, shares, audit record, trip revision and replay response in one transaction. A free line reduces the remaining quantity without adding to the bill.
5. Count each purchase or direct expense once in total spending. A separate bill shows its own repayment suggestions. Until someone records a repayment, you can move that bill into the trip balance once. Keep the receipt, record the move and refresh both balances. Never duplicate the purchase.

## Accounting rules

Each line supports an equal split or custom amounts. For a custom split, enter each known share. Leave the rest open. Rust rejects negative amounts, duplicate or unknown people, excess decimal places and totals above the line cost. A shortfall never blocks saving.

For example, if Ana pays R$ 10,01 and Bia chooses R$ 7,00, Caio can enter R$ 3,01. Ana receives R$ 10,01 and Davi owes nothing. If Caio enters R$ 3,00, the preview shows R$ 0,01 still unassigned. A reversal restores the exact original shares.

### When part of a paid bill is still open

Ana pays R$ 50,00 at the market. Bia takes R$ 20,00 and Caio takes R$ 15,00. Save the receipt and count R$ 50,00 in spending once. Show “R$ 15,00 still open” beside the paid receipt and on the general bill. Nobody owes that last R$ 15,00 until someone explicitly takes a share.

Credit Ana the full R$ 50,00. Record the remaining R$ 15,00 as an unassigned debit on this bill. Only R$ 35,00 is available for repayment suggestions. Even if Bia and Caio pay their shares today, the warning stays. A later assignment transfers the corresponding debit to a person without increasing spending. Record it separately under a version check and retry key. Clear the warning at zero. Keep separate bills in their own scope.

### Repayments and balances

The recipient confirms each repayment. If the recipient has no login, the trip creator can confirm on their behalf. Record who confirmed it. A pending payment leaves balances unchanged. Archiving a trip keeps unpaid balances visible.

Use one ISO currency per trip, fixed on first posting. Store signed BIGINT minor units, use checked arithmetic and reject overflow. Parse localized strings in Rust using currency scale. Serialize exact minor amounts as decimal strings plus ready-to-render labels. Avoid binary floats. For equal splits sort beneficiaries by immutable person ID, divide by count, and give one extra minor unit to the first remainder recipients. Confirm this order in the preview. Require at least one beneficiary for equal splits.

For each posted line, credit the payer the full amount and debit each beneficiary their share. Net each person's entries, including those of a payer who shares the cost. For a confirmed repayment, credit the sender and debit the receiver. Every entry sums to zero within its bill or trip balance. A positive balance shows what someone should receive. A negative balance shows what they owe. Spend excludes repayments. Keep the original allocation so membership changes cannot recalculate history.

Before netting for repayment suggestions, subtract each open amount from the corresponding payer credit and omit the unassigned debit. Then sort debtors and creditors by descending absolute balance, then person ID. Match the first pair for the smaller outstanding amount, advance exhausted sides and repeat. These suggestions cover the assigned amounts. It may redirect a payment across receipts. Show the underlying receipts and explain the netting. A suggestion alone has no financial effect. Require confirmation of a real transfer, reject stale or excess transfers, and recompute remaining suggestions.

## Worked example in Brazilian reais

IDs in ascending order are A Ana, B Bia, C Caio, D Davi. All amounts below are centavos. See [machine-readable cases](../fixtures/money.json).

| Action | Ana | Bia | Caio | Davi | Actual spend |
|---|---:|---:|---:|---:|---:|
| Request 3 waters | 0 | 0 | 0 | 0 | 0 |
| Ana buys 2 for 1001 total, only Bia and Caio share | +1001 | −501 | −500 | 0 | 1001 |
| Davi buys 1 for 500, all four share | +876 | −626 | −625 | +375 | 1501 |
| Bia pays Ana 626 | +250 | 0 | −625 | +375 | 1501 |
| Caio pays Ana 250 and Davi 375 | 0 | 0 | 0 | 0 | 1501 |

After the first receipt, one bottle remains on the list. Ana is owed the full R$ 10,01. Bia owes R$ 5,01 and Caio R$ 5,00. Davi's balance is zero. If the group keeps this as a separate bill, only that bill shows these balances. The trip balance stays zero.

## Corrections and race tests

- Retrying the same request after a network timeout returns the committed receipt. Reusing a key with changed input fails. Two different buyers racing for one remaining bottle yield one commit and one conflict. A failed line rolls back the entire checkout.
- Undo is an explicit reversal linked to the original. Invert the exact shares, restore affected quantities, invalidate views and post any replacement separately. Prevent a second reversal. If repayments already occurred, preserve them and show the resulting credit or debt. A refund for returned goods needs a documented quantity adjustment.
- In Rust tests, check that balances including unassigned debits sum to zero after every step and that assigned shares plus the open amount equal the line total. Verify that duplicate active reversals fail, remaining quantities never go below zero, ties resolve consistently and proposed transfers clear only assigned balances. Cover single beneficiaries, payer-only purchases, a one-cent split among four people and the largest supported amount.
