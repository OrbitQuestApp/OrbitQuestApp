# OrbitQuest

**Tap-to-earn loyalty for small merchants, with product vouchers issued and redeemed on Stellar.**

A customer taps a secure NFC tag at the counter. After a few purchases or visits they earn a voucher for a free product, such as a coffee. Each voucher is issued and redeemed through a Soroban smart contract. Customers sign in with their email and never need a wallet or XLM.

OrbitQuest is built by the Imanta Team in Santa Cruz de la Sierra, Bolivia, with the support of the Stellar Ambassador Chapter Bolivia.

---

## The problem

Independent cafés and similar small merchants in Santa Cruz (barbershops, ice-cream and juice shops, bakeries) run loyalty on **paper stamp cards**. The cards are:

- **easy to fake and easy to lose**, and
- **blind**: the owner has no data on who comes back or whether a promotion worked.

The loyalty apps on the market are built for chains and need POS integrations that these merchants don't have.

## How it works

1. **Tap.** The merchant puts an NFC tag (NTAG 424 DNA) on the counter. Each tap produces a one-time cryptographic signature, so a tap can't be copied or replayed from home.
2. **Earn.** Taps add progress toward the merchant's program, for example "Buy 5, get 1 free" or "Visit 3 times this month".
3. **Get a voucher.** When the program is complete, a voucher is created. A background job registers it on-chain in batches through the `oq_core` contract.
4. **Redeem.** The customer shows the voucher code at the counter and the cashier redeems it. The voucher is marked as used on-chain, so it can't be used twice.
5. **Own it (optional).** A customer who wants the voucher in their own Stellar wallet can claim it as an NFT (`oq_collectibles`, SEP-50).

### Why Stellar

- **Low, predictable fees** make it viable to issue and redeem each voucher on-chain, even for rewards worth one or two dollars.
- **A relayer account pays every fee**, so customers never need XLM or a wallet.
- **Auditable without exposing people.** Visits stay off-chain. On-chain there are only vouchers and, per merchant, a daily Merkle root of verified visits.

### Privacy by design

- Vouchers are tied to an **opaque holder ID per merchant**: `sha256(userId ‖ per-program salt)`. Nobody can link the same customer across merchants.
- Contract events never include the holder.
- Vouchers are issued **in hourly batches**, so the transaction time doesn't reveal when the customer earned it.
- Publishing a voucher to a personal wallet is always the customer's choice.

---

## Status

OrbitQuest runs end to end on **Stellar testnet**. The work to take it to a mainnet pilot with real merchants is planned as a 30-day sprint (see [Roadmap](#roadmap)).

| Area | Status |
|---|---|
| Soroban contracts (`oq_core`, `oq_collectibles`) | ✅ Implemented, 27 tests passing, deployed on testnet |
| Customer web app (PWA) | ✅ Missions, progress, rewards catalog, vouchers, passport |
| Email login (one-time code) | ✅ Live, via Resend |
| On-chain voucher issuance (batched, relayer-paid) | ✅ Working on testnet |
| Cashier mode (confirm purchase, redeem voucher on-chain) | 🔜 Sprint deliverable D2 |
| NFC tap verification (NTAG 424 DNA SUN/CMAC) | 🔜 Sprint deliverable D2 |
| Program templates for merchants | 🔜 Sprint deliverable D2 |
| Daily Merkle root of verified visits | 🔜 Contract ready; backend job pending |
| Security review and mainnet deployment | 🔜 Sprint deliverable D1 |

### Testnet deployment

| Contract | Address |
|---|---|
| `oq_core` | [`CBNY7V2CHQFQYZFUOVKFFHIOMQQJRSU6FZPHPLSXI6KZNGNQB2E3U3FE`](https://stellar.expert/explorer/testnet/contract/CBNY7V2CHQFQYZFUOVKFFHIOMQQJRSU6FZPHPLSXI6KZNGNQB2E3U3FE) |
| `oq_collectibles` ("OrbitQuest Vales", `OQ`) | [`CC2Q55GGDKE7FKMRX45H6H5TGUZFUYNDOPJSWB2VSLUTCCHJXZYJ5EFM`](https://stellar.expert/explorer/testnet/contract/CC2Q55GGDKE7FKMRX45H6H5TGUZFUYNDOPJSWB2VSLUTCCHJXZYJ5EFM) |

---

## Architecture

```
 Customer (PWA) ─┐
 Cashier mode  ──┼──► Next.js backend ──► Relayer ──► Soroban
 Merchant panel ─┘    + Postgres          (pays fees)  ├─ oq_core           programs, vouchers, daily roots
                      + NFC verification               └─ oq_collectibles   optional NFT (SEP-50)
                      + jobs (issuance, roots)
```

**Rule of thumb:** missions, visits and progress live off-chain. Only vouchers (issue, redeem, claim) and daily per-merchant roots go on-chain.

### Smart contracts

**`oq_core`**: the program and voucher registry.

| Function | Who can call it | What it does |
|---|---|---|
| `register_program` | admin | Registers a merchant or brand |
| `set_program_active` | admin or program owner | Pauses or resumes a program |
| `set_operator` | program owner | Adds or removes cashiers |
| `issue_vouchers` | relayer | Issues up to 50 vouchers in one transaction |
| `redeem` | relayer | Marks an active, unexpired voucher as redeemed |
| `claim_to_wallet` | relayer **and** the customer's wallet | Moves a voucher out of custody and mints it as an NFT |
| `commit_root` | relayer | Publishes the daily Merkle root of verified visits (once per program and day) |

**`oq_collectibles`**: an NFT collection (SEP-50) built on [OpenZeppelin Stellar Contracts](https://github.com/OpenZeppelin/stellar-contracts) (non-fungible + enumerable + burnable). Only `oq_core` can mint. A claimed voucher is redeemed by burning the NFT from the customer's wallet.

## Repository structure

```text
.
├── contracts/
│   ├── oq_core/            # Programs, vouchers, daily roots (Soroban, Rust)
│   └── oq_collectibles/    # Optional voucher NFTs (SEP-50, OpenZeppelin)
├── app/                    # Next.js PWA + API + Postgres (Drizzle)
├── claude.md               # Detailed build plan and design notes (Spanish)
├── AGENTS.md               # Build, test and deploy commands
└── LICENSE                 # MIT
```

## Getting started

### Contracts

Requires Rust 1.84+ with the `wasm32v1-none` target and the [Stellar CLI](https://developers.stellar.org/docs/tools/cli).

```sh
cargo test                 # unit tests for both contracts
stellar contract build     # builds the WASM files to target/wasm32v1-none/release/
```

Deployment order and commands are in [`AGENTS.md`](AGENTS.md).

### Web app

Requires Node 24 and a Postgres database.

```sh
cd app
npm install
cp .env.example .env       # fill in the values (see the comments in the file)
npm run db:migrate
npm run dev
```

Without `RESEND_API_KEY`, the login code is printed in the server console during development. Without `OQ_CORE_ID` and `RELAYER_SECRET_KEY`, vouchers stay pending and are not sent on-chain. More details in [`app/README.md`](app/README.md).

---

## Roadmap

### Next 30 days: mainnet pilot in Santa Cruz

| | Deliverable | Outcome |
|---|---|---|
| **D1** | Mainnet-ready contracts | Security checklist, abuse tests, external review by an independent Soroban developer, mainnet deployment, funded relayer with balance alerts |
| **D2** | Merchant tools | One-click program templates, a cashier mode that confirms each purchase in under 10 seconds, NFC tags installed in counter stands |
| **D3** | Live pilot | 18 days with at least 3 merchants (2+ cafés). Targets: 100 customers, 250 verified purchases, 50 vouchers redeemed on-chain, with a public metrics dashboard |
| **D4** | Report and case study | Retention, redemption rate, merchants' willingness to pay, owner interviews, and continuation commitments from at least 2 merchants |

### After the pilot

- Grow to 10 merchants in Santa Cruz.
- **Sponsored programs**: local suppliers (roasters, dairy and bakery distributors) pay per verified visit, with budgets that are auditable on-chain.

**Out of scope for now:** USDC or cash rewards, tradable tokens, POS integrations, native mobile apps, fiat on/off-ramps, KYC.

---

## Team

**Imanta Team**: Roberto Flores (full-stack) and Carolina Beckmann (product).
Supported by the Stellar Ambassador Chapter Bolivia.

**Contact:** Roberto Flores, [rbtofloresrosasrfr@gmail.com](mailto:rbtofloresrosasrfr@gmail.com)

## License

[MIT](LICENSE) © 2026 Imanta Team
