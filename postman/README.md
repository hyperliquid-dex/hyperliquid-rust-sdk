# Postman: Hyperliquid Info (batchClearinghouseStates)

Import the collection and run the **batchClearinghouseStates** request to confirm the server returns an array of clearinghouse states.

## Import

1. Open Postman → **Import** → **File** or **Raw text**.
2. Either:
   - Select `Hyperliquid-Info-Batch-Clearinghouse.postman_collection.json`, or
   - Paste one of the cURL examples below and choose **Import** (Postman will create a request from it).

## cURL (copy-paste into Postman “Import → Raw text”)

Use **compact JSON** (no newlines in `-d`) to avoid shell/encoding issues.

**Mainnet – batch (multiple users):**
```bash
curl -X POST 'https://api.hyperliquid.xyz/info' -H 'Content-Type: application/json' -d '{"type":"batchClearinghouseStates","users":["0x31ca8395cf837de08b24da3f660e77761dfb974b","0x2ba553d9f990a3b66b03b2dc0d030dfc1c061036"]}'
```

**Mainnet – single user (clearinghouseState):** use this first to confirm the API returns data for one address.
```bash
curl -X POST 'https://api.hyperliquid.xyz/info' -H 'Content-Type: application/json' -d '{"type":"clearinghouseState","user":"0xc64cc00b46101bd40aa1c3121195e85c0b0918d8"}'
```

**Testnet – batch:**
```bash
curl -X POST 'https://api.hyperliquid-testnet.xyz/info' -H 'Content-Type: application/json' -d '{"type":"batchClearinghouseStates","users":["0xc64cc00b46101bd40aa1c3121195e85c0b0918d8"]}'
```

### If you get `null`

- **Single-line body:** Use the compact `-d '{"type":...}'` form above; multiline `-d` can break in some shells.
- **Compare with single-user:** Run the `clearinghouseState` curl; if that returns an object and batch returns `null`, the batch endpoint may behave differently for those addresses or your environment.
- **Addresses:** Use lowercase `0x` + 40 hex chars (42 total). The two addresses in the examples are known from docs; you can try your own wallet address.

## Expected response (batch)

JSON **array** of objects; each object has the same shape as a single `clearinghouseState` response, e.g.:

- `assetPositions`
- `marginSummary` (e.g. `accountValue`, `totalMarginUsed`, `totalNtlPos`, `totalRawUsd`)
- `crossMarginSummary`
- `withdrawable`
- `time` (optional, from API)

One element per address in the `users` array, in the same order.
