use crate::errors::ErrorCode;
use crate::state::{DigestConfig, VerifierAccount};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(config_digest: [u8; 32])]
pub struct CloseConfigContext<'info> {
    // Closing while the legacy fallback is enabled would let reports for the digest verify against the
    // legacy configs again, undoing a deactivation, so configs can only be closed once it is disabled
    #[account(
        seeds = [b"verifier"],
        bump,
        constraint = verifier_account.load()?.legacy_fallback_disabled != 0 @ ErrorCode::LegacyFallbackEnabled
    )]
    pub verifier_account: AccountLoader<'info, VerifierAccount>,
    // Rent is refunded to the owner
    #[account(mut, close = owner, seeds = [config_digest.as_ref()], bump = config_account.bump)]
    pub config_account: Account<'info, DigestConfig>,
    #[account(mut, address = verifier_account.load()?.verifier_account_config.owner @ ErrorCode::Unauthorized)]
    pub owner: Signer<'info>,
}
