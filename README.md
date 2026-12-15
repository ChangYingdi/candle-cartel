# Candle Cartel

Sixty seconds, one candle, one call. Call the direction and size of the
next candle; MagicBlock Ephemeral Rollups are designed to settle instantly and VRF to deal
the volatility card (pending devnet proof) that can flip your payout.

中文：六十秒、一根 K 线、一次判断。判断下一根 K 线的涨跌与幅度，
MagicBlock Ephemeral Rollup 即时结算，VRF 抽出的波动事件卡能翻转赔付。

## Play
Open `index.html` (any static host). 12 candles × 5s = one 60s round vs a
bot rival. Calls lock 1.5s in. Direction +40, size right +60 / wrong −30, wrong direction −50.
At 30s a volatility card lands: ×2 / ×1.5 / flip with the bot / ×0.5.
Keyboard: ↑/↓ direction, B big, S small. Best streak persists locally.

## Honest status first
Demo settles locally; ER/VRF on-chain proof pending (router timed out from build VM 2026-12-15). Program is an unbuilt sketch.

## MagicBlock stack (designed)
- **Ephemeral Rollup**: round account delegates from devnet base layer;
  calls and settlement execute on the ER through the Magic Router
  (`https://devnet-router.magicblock.app/`), zero-fee and instant.
- **VRF**: the volatility card is requested from MagicBlock VRF inside
  the Anchor program (`programs/candle-cartel`), fulfillment maps to
  one of four cards — verifiable, not server-trusted.
- Client wiring: `src/magicblock.ts`
  (`@magicblock-labs/ephemeral-rollups-sdk`, `ConnectionMagicRouter`).

## Honest status (2026-12-15)
The static demo settles locally with identical rules and probes the
devnet router live (badge in the header). From the build VM the router
timed out, so no on-chain result is claimed yet; the Anchor program is
a complete sketch pending `anchor build` + devnet deploy + wallet-signed
ER settlement capture for the demo video. Price feed is simulated and
labelled in the UI; test points only, no real-money wagering.

## Roadmap to submission (internal deadline 2026-12-20 18:00 CST)
1. anchor build/deploy devnet, delegate round account, capture ER tx.
2. VRF oracle queue wiring + card callback proof.
3. 3-minute demo video, build.magicblock.app submission fields.
