import BN from "bn.js";
import * as web3 from "@solana/web3.js";
import * as anchor from "@coral-xyz/anchor";
import * as anchor from "@coral-xyz/anchor";
import * as web3 from "@solana/web3.js";
import type { EventQrValidator } from "../target/types/event_qr_validator";

// Configure the client to use the local cluster
anchor.setProvider(anchor.AnchorProvider.env());

const program = anchor.workspace.EventQrValidator as anchor.Program<EventQrValidator>;


const program = program;

async function main() {
  const eventId = new anchor.BN(Date.now());
  const price = new anchor.BN(web3.LAMPORTS_PER_SOL * 0.1);

  const [eventPda] = web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("event"),
      program.provider.publicKey.toBuffer(),
      eventId.toArrayLike(Buffer, "le", 8),
    ],
    program.programId
  );

  await program.methods
    .initializeEvent(eventId, price)
    .accounts({
      eventPda,
      authority: program.provider.publicKey,
      systemProgram: web3.SystemProgram.programId,
    })
    .rpc();

  console.log(eventPda.toBase58());

  const ticketId = "SECRET_QR_CODE_001";

  const [ticketLogPda] = web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("ticket"),
      eventPda.toBuffer(),
      Buffer.from(ticketId),
    ],
    program.programId
  );

  await program.methods
    .validateTicket(ticketId, eventId)
    .accounts({
      ticketLog: ticketLogPda,
      eventPda,
      authority: program.provider.publicKey,
      systemProgram: web3.SystemProgram.programId,
    })
    .rpc();

  console.log(ticketLogPda.toBase58());
}

main();