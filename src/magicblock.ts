// MagicBlock integration layer for Candle Cartel.
//
// Design (per MVP-KICKOFF-20261215.md):
//  - Player calls + settlement run on an Ephemeral Rollup via the Magic
//    Router (zero-fee, instant confirmation), delegating the round account
//    from Solana devnet base layer.
//  - The mid-round volatility card is dealt by MagicBlock VRF from inside
//    the Anchor program (#[vrf] request + #[vrf_callback] fulfillment),
//    so the card is verifiable on-chain rather than trusted to a server.
//
// Status 2026-12-15: endpoints verified from official docs/search; the
// devnet router was unreachable from the build VM (timeout), so the
// playable demo settles locally with identical rules and labels its
// fallback. Nothing in the demo claims an on-chain result it did not get.
import { ConnectionMagicRouter } from "@magicblock-labs/ephemeral-rollups-sdk";
import { Connection, PublicKey, Transaction } from "@solana/web3.js";

export const BASE_RPC = "https://rpc.magicblock.app/devnet";
export const ROUTER_RPC = "https://devnet-router.magicblock.app/";
export const ER_ASIA_RPC = "https://devnet-as.magicblock.app/";

export type Call = { dir: "up" | "down"; big: boolean };

export function routerConnection(): ConnectionMagicRouter {
  return new ConnectionMagicRouter(ROUTER_RPC);
}

export function baseConnection(): Connection {
  return new Connection(BASE_RPC, "confirmed");
}

/** Probe ER router health; returns null when unreachable (demo fallback). */
export async function probeRouter(timeoutMs = 4000): Promise<string | null> {
  const ctl = new AbortController();
  const t = setTimeout(() => ctl.abort(), timeoutMs);
  try {
    const r = await fetch(ROUTER_RPC, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "getHealth" }),
      signal: ctl.signal,
    });
    const j = (await r.json()) as { result?: string };
    return j.result ?? null;
  } catch {
    return null;
  } finally {
    clearTimeout(t);
  }
}

/**
 * Build the (unsigned) ER settlement transaction for one candle call.
 * The Anchor program instruction `settle_call(round, dir, big)` is sent
 * through the router so it executes on the ER holding the delegated
 * round account; the wallet signs, the router routes.
 */
export function buildSettleTx(
  programId: PublicKey,
  roundAccount: PublicKey,
  player: PublicKey,
  call: Call,
): Transaction {
  // Instruction data layout mirrors programs/candle-cartel: disc(8) + dir u8 + big u8.
  const data = Buffer.alloc(10);
  data.writeBigUInt64LE(0n, 0); // placeholder discriminator, replaced by Anchor IDL build
  data[8] = call.dir === "up" ? 1 : 0;
  data[9] = call.big ? 1 : 0;
  return new Transaction().add({
    programId,
    keys: [
      { pubkey: roundAccount, isSigner: false, isWritable: true },
      { pubkey: player, isSigner: true, isWritable: false },
    ],
    data,
  });
}
