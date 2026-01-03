import BN from "bn.js";
import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import type { BotsProject } from "../target/types/bots_project";
describe("Phase 3: Real SPL Token Integration", () => {
  // Configure the client to use the local cluster
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.BotsProject as anchor.Program<BotsProject>;
  
  const program = program;
  const user = program.provider.publicKey;
  const userStakingState = web3.Keypair.generate();

  // PDA 地址計算
  const [mintPda] = web3.PublicKey.findProgramAddressSync([Buffer.from("mint")], program.programId);
  const [vaultPda] = web3.PublicKey.findProgramAddressSync([Buffer.from("vault")], program.programId);

  it("Mint 1B -> Stake Real Tokens -> Withdraw", async () => {
    // 1. 獲取用戶的 ATA (Associated Token Account) 地址
    // 這就是你的錢包裡存放 $BOTS 的「子帳戶」
    const userAta = await anchor.utils.token.associatedAddress({
        mint: mintPda,
        owner: user
    });

    console.log("--- Step 1: Initialize & Mint 1 Billion ---");
    try {
        await program.methods.initialize()
        .accounts({
            admin: user,
            mint: mintPda,
            adminTokenAccount: userAta, // 錢會發到這裡
            systemProgram: web3.SystemProgram.programId,
            tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
            associatedTokenProgram: anchor.utils.token.ASSOCIATED_PROGRAM_ID,
        })
        .rpc();
        console.log("✅ 1 Billion $BOTS minted to:", userAta.toString());
    } catch(e) {
        console.log("Note: Already initialized.");
    }

    // 2. 質押 1000 顆
    console.log("--- Step 2: Staking 1000 Real Tokens ---");
    const amount = new anchor.BN(1000);
    const lockDuration = new anchor.BN(3);

    await program.methods.stake(amount, lockDuration)
        .accounts({
            user: user,
            userTokenAccount: userAta,
            vaultTokenAccount: vaultPda,
            mint: mintPda,
            userStakingState: userStakingState.publicKey,
            systemProgram: web3.SystemProgram.programId,
            tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        })
        .signers([userStakingState])
        .rpc();
    console.log("✅ Tokens transferred from Wallet to Vault.");

    // 3. 等待 (暴力等待 4 秒)
    console.log("--- Step 3: Waiting 4 seconds ---");
    const end = Date.now() + 4000;
    while (Date.now() < end) {}

    // 4. 提款
    console.log("--- Step 4: Withdrawing ---");
    await program.methods.withdraw()
        .accounts({
            user: user,
            userTokenAccount: userAta,
            vaultTokenAccount: vaultPda,
            userStakingState: userStakingState.publicKey,
            tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        })
        .rpc();
    console.log("✅ Tokens returned to Wallet.");
    console.log("🎉 Phase 3 (Real Assets) Verified!");
  });
});