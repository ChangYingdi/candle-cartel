// Candle Cartel — Anchor program sketch for Solana Blitz v11.
// Round account is delegated to an Ephemeral Rollup for zero-fee,
// instant call settlement; the volatility card is dealt by MagicBlock
// VRF (request + authenticated callback). Test points only, no real
// money, simulated price feed is attested by the round authority for
// the MVP and labelled as simulated in the UI.
use anchor_lang::prelude::*;
use ephemeral_rollups_sdk::anchor::{commit, delegate, ephemeral};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_rollups_sdk::ephem::MagicIntentBundleBuilder;
use ephemeral_rollups_sdk::vrf::{create_request_randomness_ix, Randomness};

declare_id!("Cand1eCarte11111111111111111111111111111111");

#[ephemeral]
#[program]
pub mod candle_cartel {
    use super::*;

    pub fn init_round(ctx: Context<InitRound>, seed_price: u64) -> Result<()> {
        require!(seed_price > 0, CartelError::RoundOver);
        let r = &mut ctx.accounts.round;
        r.authority = ctx.accounts.authority.key();
        r.price = seed_price;
        r.candle_open = seed_price;
        r.candle_index = 0;
        r.player_points = 1000;
        r.bot_points = 1000;
        r.card_multiplier_bps = 10_000;
        r.card_flip = false;
        Ok(())
    }

    #[delegate]
    pub fn delegate_round(ctx: Context<DelegateRound>) -> Result<()> {
        ctx.accounts.delegate_round(
            &ctx.accounts.authority,
            &[b"round", ctx.accounts.authority.key().as_ref()],
            DelegateConfig::default(),
        )?;
        Ok(())
    }

    /// Record a player's call for the current candle (runs on the ER).
    pub fn place_call(ctx: Context<PlaceCall>, dir_up: bool, big: bool) -> Result<()> {
        let r = &mut ctx.accounts.round;
        require!(r.candle_index < 12, CartelError::RoundOver);
        r.pending_dir_up = dir_up;
        r.pending_big = big;
        r.has_call = true;
        Ok(())
    }

    /// Settle the closed candle against the attested simulated close.
    pub fn settle_candle(ctx: Context<PlaceCall>, close_price: u64, bot_dir_up: bool, bot_big: bool) -> Result<()> {
        let r = &mut ctx.accounts.round;
        require!(r.candle_index < 12 && close_price > 0, CartelError::RoundOver);
        require_keys_eq!(ctx.accounts.player.key(), r.authority, CartelError::RoundOver);
        let move_bps = ((close_price as i128 - r.candle_open as i128) * 10_000
            / r.candle_open as i128) as i64;
        let dir_up = move_bps >= 0;
        let big = move_bps.abs() >= 35; // 0.35%
        let score = |d: bool, b: bool, has: bool| -> i64 {
            if !has { 0 } else if d == dir_up { 40 + if b == big { 60 } else { 0 } } else { -50 }
        };
        let mut mine = score(r.pending_dir_up, r.pending_big, r.has_call);
        let mut bots = score(bot_dir_up, bot_big, true);
        if r.card_flip {
            std::mem::swap(&mut mine, &mut bots);
            r.card_flip = false;
        }
        mine = mine * r.card_multiplier_bps as i64 / 10_000;
        bots = bots * r.card_multiplier_bps as i64 / 10_000;
        r.card_multiplier_bps = 10_000;
        r.player_points += mine;
        r.bot_points += bots;
        r.price = close_price;
        r.candle_open = close_price;
        r.candle_index += 1;
        r.has_call = false;
        Ok(())
    }

    /// Ask MagicBlock VRF to deal the mid-round volatility card.
    pub fn deal_card(ctx: Context<DealCard>, client_seed: u8) -> Result<()> {
        let ix = create_request_randomness_ix(
            &ctx.accounts.authority.key(),
            &ctx.accounts.oracle_queue.key(),
            client_seed,
        );
        anchor_lang::solana_program::program::invoke_signed(
            &ix,
            &ctx.accounts.to_account_infos(),
            &[],
        )?;
        Ok(())
    }

    /// VRF fulfillment: authenticated by the SDK callback macro in the
    /// full build; maps randomness to one of four cards.
    pub fn card_callback(ctx: Context<CardCallback>, randomness: [u8; 32]) -> Result<()> {
        let r = &mut ctx.accounts.round;
        r.card_multiplier_bps = 10_000; r.card_flip = false;
        match randomness[0] % 4 {
            0 => r.card_multiplier_bps = 20_000, // whale splash x2
            1 => r.card_multiplier_bps = 15_000, // liquidation cascade x1.5
            2 => r.card_flip = true,             // headline whiplash
            _ => r.card_multiplier_bps = 5_000,  // dead market x0.5
        }
        Ok(())
    }

    #[commit]
    pub fn commit_round(ctx: Context<CommitRound>) -> Result<()> {
        MagicIntentBundleBuilder::new(
            ctx.accounts.round.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit_and_undelegate(&[ctx.accounts.round.to_account_info()])
        .build_and_invoke()?;
        Ok(())
    }
}

#[account]
pub struct Round {
    pub authority: Pubkey,
    pub price: u64,
    pub candle_open: u64,
    pub candle_index: u8,
    pub player_points: i64,
    pub bot_points: i64,
    pub pending_dir_up: bool,
    pub pending_big: bool,
    pub has_call: bool,
    pub card_multiplier_bps: u32,
    pub card_flip: bool,
}

#[derive(Accounts)]
pub struct InitRound<'info> {
    #[account(init, payer = authority, space = 8 + 32 + 8 * 4 + 1 + 8 * 2 + 3 + 4 + 1,
              seeds = [b"round", authority.key().as_ref()], bump)]
    pub round: Account<'info, Round>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct DelegateRound<'info> {
    #[account(mut, seeds = [b"round", authority.key().as_ref()], bump)]
    pub round: Account<'info, Round>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct PlaceCall<'info> {
    #[account(mut)]
    pub round: Account<'info, Round>,
    pub player: Signer<'info>,
}

#[derive(Accounts)]
pub struct DealCard<'info> {
    #[account(mut)]
    pub round: Account<'info, Round>,
    pub authority: Signer<'info>,
    /// CHECK: MagicBlock VRF oracle queue account for the ER region.
    pub oracle_queue: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CardCallback<'info> {
    #[account(mut)]
    pub round: Account<'info, Round>,
    /// CHECK: VRF program identity, authenticated by SDK callback macro.
    pub vrf_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CommitRound<'info> {
    #[account(mut)]
    pub round: Account<'info, Round>,
    pub authority: Signer<'info>,
    /// CHECK: MagicBlock context account.
    pub magic_context: UncheckedAccount<'info>,
    /// CHECK: MagicBlock program.
    pub magic_program: UncheckedAccount<'info>,
}

#[error_code]
pub enum CartelError {
    #[msg("round is over")]
    RoundOver,
}
