# What we learned from other trip planners

Reviewed public store reviews and product pages on 28 December 2026. Use these examples to decide what to test. Storefronts and versions differ, so the examples cannot tell us how common a problem is or whether it persists.

| Product and evidence | What people value | Friction to design around | Decision for Roadtripping |
|---|---|---|---|
| Wanderlog · [product](https://wanderlog.com/blog/2024/10/14/is-there-a-free-trip-planner/) · [US reviews](https://apps.apple.com/us/app/wanderlog-travel-planner/id1476732439?see-all=reviews) · [Croatia reviews](https://apps.apple.com/hr/app/wanderlog-travel-planner/id1476732439?platform=iphone&see-all=reviews) | Seeing the shared itinerary, map and distances together, and planning on a larger screen | Reviewers report slow trips with many stops, a cramped map and trouble reusing places | Give Map its own tab, let trips reuse saved places, keep pin data small and test 150 stops before loading optional photos |
| Roadtrippers · [iPad reviews](https://apps.apple.com/us/app/roadtrippers-trip-planner/id944060491?platform=ipad&see-all=reviews) | Finding and inserting stops along a route | One reviewer wanted more route choices and the ability to combine categories. They entered addresses by hand to fill gaps. | Preserve manual pins and order. Keep a visible route mode and test adding a stop without a provider match |
| AnyList · [US reviews](https://apps.apple.com/us/app/anylist-grocery-shopping-list/id522167641?see-all=reviews) | Multi-device sync, shared shopping, categories and a running price total | We want to test whether a checkmark is clear enough when several people each buy part of the requested quantity. | Show how much each shopper bought. Test two shoppers on different phones and a stale checkout |
| Splitwise · [features](https://apps.apple.com/us/app/splitwise/id458023433) · [reviews](https://apps.apple.com/us/app/splitwise/id458023433?see-all=reviews) | Group expense tracking and knowing who owes whom | Reviewers mention delays or entry limits and difficulty including relatives without sign-up | Allow travelers without accounts, let shoppers enter receipts back to back and keep a clear history of repayments |
| tricount · [product](https://apps.apple.com/sg/app/tricount-split-settle-bills/id349866256) · [Canada reviews](https://apps.apple.com/ca/app/tricount-split-settle-bills/id349866256?platform=iphone&see-all=reviews) · [Philippines reviews](https://apps.apple.com/ph/app/tricount-split-settle-bills/id349866256?platform=iphone&see-all=reviews) | Flexible sharing among friends on trips | A reviewer disputes the math. The review alone cannot establish whether the calculation was wrong. | Show how receipts explain each share, rounding cent and redirected repayment. Verify the amounts with the ledger fixture. |

## What to test first

Wanderlog comes closest to the planner we have in mind. Test whether a shopper can record a partial purchase and split it among selected travelers before leaving the checkout line. Use original visuals and code.

## Validate with a small traveling group

1. Hand one phone to the organizer and another to a shopper. Ask them to add a kiosk that search cannot find, schedule it and open directions. Record how long it takes, any missed taps and whether the map hides an essential stop.
2. Give two people a list with three bottles. One buys two while the other has the list open. Check whether both can tell how many bottles remain and whether either accidentally buys three more.
3. Ask a payer who owes nothing on their own purchase to explain the reimbursement from the receipt. Ask someone outside the split to verify they owe nothing. Investigate any explanation that requires a calculator.
4. Repeat after a dropped connection. Check whether the shopper can tell if the purchase went through. Prevent duplicate purchases and show how to recover before adding more features.
