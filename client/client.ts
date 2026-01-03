import * as anchor from "@coral-xyz/anchor";
import type { BotsProject } from "../target/types/bots_project";

// Configure the client to use the local cluster
anchor.setProvider(anchor.AnchorProvider.env());

const program = anchor.workspace.BotsProject as anchor.Program<BotsProject>;

console.log("我的私鑰:", Array.from(program.provider.wallet.payer.secretKey));