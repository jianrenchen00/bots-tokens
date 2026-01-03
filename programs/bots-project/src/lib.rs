use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer, MintTo};
use anchor_spl::associated_token::AssociatedToken;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod bots_project {
    use super::*;

    // 1. 初始化代幣與金庫 (真實鑄幣)
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        // 鑄造 10 億枚 $BOTS 給管理員 (注意小數點精度，假設 9 位)
        let amount = 1_000_000_000 * 1_000_000_000; 
        
        // 呼叫 SPL MintTo 指令
        let cpi_accounts = MintTo {
            mint: ctx.accounts.mint.to_account_info(),
            to: ctx.accounts.admin_token_account.to_account_info(),
            authority: ctx.accounts.admin.to_account_info(),
        };
        let cpi_program = ctx.accounts.token_program.to_account_info();
        let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);
        token::mint_to(cpi_ctx, amount)?;

        msg!("✅ 1 Billion $BOTS Minted to Admin Wallet!");
        Ok(())
    }

    // 2. 真實質押 (錢包 -> 金庫)
    pub fn stake(ctx: Context<Stake>, amount: u64, lock_seconds: i64) -> Result<()> {
        let user_account = &mut ctx.accounts.user_staking_state;
        let clock = Clock::get()?;

        // 記錄狀態
        user_account.amount = amount;
        user_account.start_time = clock.unix_timestamp;
        user_account.unlock_time = clock.unix_timestamp + lock_seconds;
        user_account.owner = *ctx.accounts.user.key;

        // --- 執行真實轉帳 (User -> Vault) ---
        let cpi_accounts = Transfer {
            from: ctx.accounts.user_token_account.to_account_info(),
            to: ctx.accounts.vault_token_account.to_account_info(),
            authority: ctx.accounts.user.to_account_info(),
        };
        let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
        token::transfer(cpi_ctx, amount)?;

        msg!("✅ Staked {} real $BOTS into Vault.", amount);
        Ok(())
    }

    // 3. 真實提款 (金庫 -> 錢包)
    pub fn withdraw(ctx: Context<Withdraw>) -> Result<()> {
        let user_account = &ctx.accounts.user_staking_state;
        let clock = Clock::get()?;

        // 驗證鎖定期
        if clock.unix_timestamp < user_account.unlock_time {
            return err!(ErrorCode::LockNotExpired);
        }

        // --- 執行真實轉帳 (Vault -> User) ---
        // 需要 Vault 的簽名 (Seeds)
        let bump = ctx.bumps.vault_token_account;
        let seeds = &[b"vault".as_ref(), &[bump]];
        let signer = &[&seeds[..]];

        let cpi_accounts = Transfer {
            from: ctx.accounts.vault_token_account.to_account_info(),
            to: ctx.accounts.user_token_account.to_account_info(),
            authority: ctx.accounts.vault_token_account.to_account_info(), // Vault 是權限方
        };
        let cpi_ctx = CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts,
            signer
        );
        token::transfer(cpi_ctx, user_account.amount)?;

        msg!("✅ Withdrawn {} $BOTS to wallet.", user_account.amount);
        Ok(())
    }
}

// --- Data Structures ---

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    
    // 創建代幣 Mint (這是幣的身份證)
    #[account(init, payer = admin, seeds = [b"mint"], bump, mint::decimals = 9, mint::authority = admin)]
    pub mint: Account<'info, Mint>,

    // 管理員的代幣帳戶 (接收 10 億枚)
    #[account(init_if_needed, payer = admin, associated_token::mint = mint, associated_token::authority = admin)]
    pub admin_token_account: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct Stake<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    // 用戶的代幣帳戶 (錢從這裡扣)
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,

    // 項目金庫 (錢存到這裡) - PDA 託管
    #[account(init_if_needed, payer = user, seeds = [b"vault"], bump, token::mint = mint, token::authority = vault_token_account)]
    pub vault_token_account: Account<'info, TokenAccount>,
    
    #[account(mut, seeds = [b"mint"], bump)]
    pub mint: Account<'info, Mint>,

    // 記錄質押狀態
    #[account(init, payer = user, space = 8 + 64)]
    pub user_staking_state: Account<'info, UserStakingState>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub rent: Sysvar<'info, Rent>,
}

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    
    #[account(mut)]
    pub user_token_account: Account<'info, TokenAccount>,

    #[account(mut, seeds = [b"vault"], bump)]
    pub vault_token_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub user_staking_state: Account<'info, UserStakingState>,

    pub token_program: Program<'info, Token>,
}

#[account]
pub struct UserStakingState {
    pub amount: u64,
    pub start_time: i64,
    pub unlock_time: i64,
    pub owner: Pubkey,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Tokens are still locked.")] LockNotExpired,
}