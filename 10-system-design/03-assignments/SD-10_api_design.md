# SD-10 · A public booking API for car parks

**Lesson:** [10 — API design](../01-fundamentals/10_api_design.md) · ~60 min · Level: Core · updated: 2026-12-26 · [how to use the assignments](assignments.md)

**Prompt.** A parking operator runs **600 car parks with 250,000 spaces**. Until now only its own app could book. Now 30 partners (airlines, map apps, event organisers) should sell parking through a **public API**. Expected load: **40,000 bookings per day** and 100 availability searches per booking. The largest partner will soon have **2 million bookings** in its history.

What the business needs:
- A partner searches for free spaces near a point for a time range, sees a price, and books for a licence plate.
- Between search and payment the space is **held for 10 minutes**.
- A driver must never pay twice, even if the partner's connection breaks during the booking.
- Registering the plate at the barrier takes **5 to 60 seconds**, because old car parks answer slowly.
- Partners want to know when a booking is changed, cancelled or used, without asking all the time.
- Once a month each partner downloads all its bookings.

There is an internal version 1, already used by two partners. It returns `{"id": 5521, "price": 12.5, "status": "ok"}`, and errors come as `200 OK` with `{"error": "failed"}`.

**Deliver:**
- the resources, the endpoints and the states of a booking;
- one complete example: the request and response that create a booking, plus two different errors;
- how a repeated booking request is made harmless, including the moment in which the first request is still running;
- pagination for the booking list and for the monthly download;
- how the slow barrier registration appears in the API;
- the webhook: content, signature, retries, what the partner must do;
- the plan for moving the two old partners to version 2;
- five security rules that you would check in a review.

**Rubric — a strong answer:**

- [ ] Uses nouns for resources, and models the hold or booking as a resource with clear states instead of verbs in URLs.
- [ ] Sends money as an integer in the smallest unit plus a currency, times with a zone, IDs as opaque strings.
- [ ] Defines one error format with a stable machine-readable code, and says for each error whether a retry makes sense.
- [ ] Idempotency key: scope, storage, lifetime, same key with other content, first request still in progress.
- [ ] Uses cursor pagination with a unique sort order, and explains with numbers why offsets fail for 2 million rows.
- [ ] Doesn't block the request for 60 seconds; the client can poll or gets a webhook.
- [ ] Webhooks are signed with a timestamp, retried, possibly duplicated and out of order; the partner can reconcile through the API.
- [ ] Changes version 1 without breaking anybody, measures who still uses it, and announces a shutdown date.
- [ ] Checks on **every** request that the booking belongs to the calling partner; treats the licence plate as personal data.

**Hints**

<details><summary>Hint 1</summary>

Draw the states of a booking first: held, confirmed, active, completed, cancelled, expired. Then ask which request or event causes each transition. The endpoints follow almost by themselves.
</details>

<details><summary>Hint 2</summary>

The partner sends "book", the connection breaks, and no answer arrives. The partner cannot know whether the booking exists. What must it send so that you recognise the second attempt, and what do you answer?
</details>

<details><summary>Hint 3</summary>

`price: 12.5` has two problems: a decimal number for money and no currency. You can't change the field without breaking two partners. What can you *add* today?
</details>

**Reference outline**

<details><summary>Reference outline (open after your attempt)</summary>

1. **Load.** 40,000 per day ≈ 0.4 bookings/s; 100 searches each ≈ 40/s on average and 120/s at peak. One small service is enough. The work is in correctness and in the contract.
2. **Endpoints.**

   | Request | Meaning |
   |---|---|
   | `GET /v2/availability?lat=…&lng=…&from=…&to=…` | free car parks with a price; cacheable for some seconds |
   | `POST /v2/bookings` | creates a booking in state `held`, with `expires_at` in 10 minutes |
   | `POST /v2/bookings/{id}/confirmation` | pays and confirms |
   | `GET /v2/bookings/{id}` | state |
   | `GET /v2/bookings?status=…&limit=100&cursor=…` | list |
   | `POST /v2/bookings/{id}/cancellation` | cancels, with the refund amount in the answer |
   | `POST /v2/exports` | starts the monthly file |

3. **Example.** `POST /v2/bookings` with an `Idempotency-Key` header → `201`, `Location`, and `{"id": "bkg_8Qx", "status": "held", "price": {"amount": 1250, "currency": "EUR"}, "from": "2027-01-04T06:00:00Z", "expires_at": …}`. Errors in the problem-details format: `409` with code `no_space_left` (don't retry, search again), `503` with `Retry-After` (retry with the same key).
4. **Repeated requests.** Table `idempotency_keys` with the unique key `(partner_id, key)`, a hash of the request, the status and the stored response, kept for at least 24 hours. New key: do the work, store the response. Known and finished: return the stored response. Known and still running: `409`. Known with another hash: `422`. The key goes on to the payment provider, so the card is charged once too.
5. **Lists.** `ORDER BY created_at DESC, id DESC` with an index on `(partner_id, created_at, id)` and a cursor. With offsets, the last page of 2 million rows makes the database walk over 2 million index entries to return 100. For the monthly download: `POST /v2/exports` → `202`, a job, later a file with a signed link that expires.
6. **Slow barrier.** Confirming returns `202` (or `200` with `access_status: "pending"`). A queue worker registers the plate and sets `access_status: "ready"`. The partner polls every few seconds or waits for the webhook. If registration fails for good, the driver gets a QR code or a refund. The API must say which.
7. **Webhook.** `booking.updated` with event ID, time, booking ID and state version. HMAC signature over ID, timestamp and raw body. The partner stores the event, answers `2xx` within seconds and works later. Retries with growing pauses over about three days. Duplicates are recognised by event ID, late events by version. `GET /v2/events?after=…` closes gaps.
8. **Version 1.** First *add* `amount_minor` and `currency` to the old answer; that breaks nobody. Correct error codes are a breaking change, so they come only in `/v2`. Log the version per partner, send `Deprecation` and `Sunset` headers, talk to the two partners, and switch off only when their traffic is zero.
9. **Security.** Check the owner of every booking ID; keys per partner with limited rights and rotation; no plates in URLs or logs, and deletion after the legal period; limits per partner ([lesson 11](../01-fundamentals/11_rate_limiting.md)); reject unknown fields such as `price` in the request instead of accepting them silently.

Main trade-offs to mention: hold plus confirmation (two requests, fair to users) against one-step booking; full data in webhooks (convenient) against only the ID (less personal data in transit); path version (visible, simple) against dated versions per partner (finer, more work).
</details>

**More practice:**

- [Stripe API reference](https://docs.stripe.com/api) — read idempotency, pagination and errors as an example of a mature public API.
- [Google API Improvement Proposals — AIP-151, long-running operations](https://google.aip.dev/151) — compare with your answer for the slow barrier.
- [Standard Webhooks specification](https://github.com/standard-webhooks/standard-webhooks/blob/main/spec/standard-webhooks.md) — check your webhook against it, point by point.
