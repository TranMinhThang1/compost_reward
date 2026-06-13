# compost_reward

## Project Title
compost_reward

## Project Description
compost_reward is a Soroban-based incentive dApp that encourages households to divert organic waste from landfill by issuing on-chain rewards for verified composting activity. A household records each drop-off (weight and compost category) at a participating site, a trusted verifier confirms the entry on-chain, and the household accumulates reward units proportional to the mass of waste composted. The accumulated balance can later be redeemed by the household, providing a transparent, auditable, and tamper-resistant trail of community-level sustainability contributions on the Stellar network.

## Project Vision
The long-term vision of compost_reward is to become a foundational public-goods primitive for cities and municipalities seeking to track, incentivize, and report on household composting behaviour. By anchoring every kilogram of composted waste to an immutable on-chain record, the project aims to make community composting programmes auditable in real time, unlock ESG-style reporting for local governments, and eventually serve as a settlement layer for tokenized carbon or biodiversity credits that reward circular-economy behaviour at the household level.

## Key Features
- **Household drop-off logging** — every composting event is signed by the household's Stellar account and recorded with weight and compost type, creating a unique, non-replayable log entry.
- **Verifier-gated confirmation** — only an authorised verifier address can promote a log from `Pending` to `Verified`, preventing fraudulent reward claims while keeping the process fully on-chain.
- **Configurable per-kilogram rates** — the contract administrator can set, update, or extend reward rates per compost category (e.g. food, yard, mixed) to reflect local policy or seasonal campaigns.
- **Transparent redeemable balances** — households can query their pending reward balance at any time and redeem it without relying on a trusted intermediary.
- **On-chain audit trail** — every state transition (log, verify, claim, redeem, rate change) is stored in contract storage and can be inspected by anyone for transparency and reporting.

## Contract

- **Network:** Stellar Testnet (Public)
- **Scope:** environment dApp — see `contracts/compost_reward/src/lib.rs` for the full compost_reward business logic.
- **Functions exposed:** see `Key Features` above and the `pub fn` list in `lib.rs`.
- **Contract ID:** `<to be deployed on Stellar Testnet>`
- **Explorer template:** `https://stellar.expert/explorer/testnet/contract/<CONTRACT_ID>>`
- **Screenshot of deployed contract on Stellar Expert:**
  `_(Screenshot of the contract page on Stellar Expert will appear here after deploy.)_`


## Future Scope
- **Token-based payouts:** integrate with a Stellar asset contract (or native XLM) so that `redeem` triggers an actual on-chain transfer of reward tokens to the household.
- **Multi-verifier governance:** replace the single-verifier model with a quorum-based verifier set (e.g. 2-of-3 municipal nodes) for stronger trust assumptions.
- **Mobile companion app:** a lightweight mobile client that scans a QR-coded drop-off receipt and calls `log_compost` on behalf of the signed-in household.
- **Carbon-credit bridging:** convert accumulated verified kilograms into tradable carbon-offset or compost-impact tokens via a separate bridge contract.
- **Time-weighted rewards and decay:** introduce bonus multipliers during awareness campaigns, plus optional balance decay to encourage frequent redemption and active participation.
- **Cross-city federation:** standardize the data model so multiple municipalities can deploy their own `compost_reward` instances and aggregate statistics into a public dashboard for city-wide sustainability reporting.

## Profile

- **Name:** <!-- Fill github name -->
- **Project:** `compost_reward` (environment)
- **Built with:** Soroban SDK 25, Rust, Stellar Testnet
