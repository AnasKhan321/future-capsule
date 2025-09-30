import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SmartContract } from "../target/types/smart_contract";
import { BN } from "bn.js";

describe("smart-contract", () => {
  // Configure the client to use the local cluster.
  let provider = anchor.AnchorProvider.env()
  anchor.setProvider(provider);

  const program = anchor.workspace.smartContract as Program<SmartContract>;
  const keypair = anchor.web3.Keypair.generate();
  const reciever = anchor.web3.Keypair.generate();
  const reciver_2 = anchor.web3.Keypair.generate();

  const [Account, bump] = anchor.web3.PublicKey.findProgramAddressSync([Buffer.from("Capsule"), keypair.publicKey.toBuffer()], program.programId)

  it("Deposit Amount !", async () => {
    console.log(keypair.publicKey)
    console.log(Account)

    const transactions = await provider.connection.requestAirdrop(keypair.publicKey, 2 * 1_000_000_000)
    await provider.connection.confirmTransaction(transactions)
    let timeout = Math.floor(new Date('2025.08.10').getTime() / 1000)

    let data = await program.methods.depositCall(new anchor.BN(1 * 1_000_000_000), new anchor.BN(timeout)).accounts({
      signer: keypair.publicKey,
      deposit_account: Account,
      receiver: reciever.publicKey

    }).signers([keypair]).rpc();
    let account_balance = await program.provider.connection.getAccountInfo(Account);

  });

  it("Withdraw Amount !", async () => {

    let data = await program.methods.withdrawCall(new anchor.BN(0.5 * 1_000_000_000)).accounts({
      receiver: keypair.publicKey,
      deposit_account: Account,

    }).signers([keypair]).rpc();

    let account_balance = await program.provider.connection.getAccountInfo(Account)
  })


  it("change reciver ", async () => {


    await program.methods.changeOwnerCall().accounts({
      owner: keypair.publicKey,
      newReciver: reciver_2.publicKey,
      deposit_account: Account
    }).rpc();
  })


  it("TimeoutWithdrawal-Negative", async () => {

    try {

      let data = await program.methods.timeoutwithrdrawalsCall().accounts({
        reciver: reciever.publicKey,
        owner: keypair.publicKey,
        deposit_account: Account
      }).rpc();

      let account_balance = await program.provider.connection.getAccountInfo(reciever.publicKey);
    } catch (error) {
      console.log(error)
    }


  })

  it("TimeoutWithdrawal", async () => {
    let data = await program.methods.timeoutwithrdrawalsCall().accounts({
      reciver: reciver_2.publicKey,
      owner: keypair.publicKey,
      deposit_account: Account
    }).rpc();
    await provider.connection.confirmTransaction(data);
    let account_balance = await program.provider.connection.getAccountInfo(reciever.publicKey);

  })

});
