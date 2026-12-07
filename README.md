# Heirloom

A will for your crypto on the Stellar blockchain: name your beneficiaries, set their shares, check in now and then — and a Soroban time-lock contract distributes your assets if you ever go quiet.

## About

This repo is the Heirloom website — a calm, plain-language home for crypto estate planning on Stellar. It explains the time-lock will mechanism (beneficiaries and shares stored in a Soroban contract, a heartbeat check-in, and distribution after the deadline), and includes an interactive will builder that computes who gets what and when, from the details you enter.

<img src="assets/logo.svg" alt="Heirloom logo" width="200">

Built by Heirloom.

## What it does

- Interactive will builder: add beneficiaries (name + Stellar address + share %), with live validation that shares total exactly 100%
- Check-in period picker (30 / 90 / 180 / 365 days) and an approximate estate value in XLM or USDC
- Plain-language will summary: who gets what (amounts computed from your estimate and shares), a dated timeline from last check-in through the grace period to distribution, and a demo "check in" button that resets the countdown
- How-it-works walkthrough in four steps, with inline SVG icons
- Real Stellar Asset Contract addresses for XLM and USDC (testnet and mainnet), each linked to Stellar Expert for verification — the will time-lock contract itself is presented as a mechanism only, with no invented address
- FAQ covering late check-ins, changing beneficiaries, lost wallets, and whether Heirloom replaces a legal will

The builder is a planning tool: it does not create a legal will, deploy a contract, or move any funds.

## Deploy

This site is a multi-file static site — no build step, no server.

### GitHub Pages (free)

1. On GitHub, open this repo → **Settings** → **Pages**.
2. Under **Build and deployment**, set **Source** to **Deploy from a branch**.
3. Choose branch **main** and folder **/ (root)**, then **Save**.
4. After a minute or two, the site is live at `https://silver257-web.github.io/heirloom/`.

### Vercel (free)

Import this repo at [vercel.com/new](https://vercel.com/new) — no framework preset or build command needed. Vercel gives it a live URL automatically.

### Netlify (free)

Drag the repo folder onto [app.netlify.com/drop](https://app.netlify.com/drop), or import the repo — no build command needed.

## Run it locally

```bash
git clone https://github.com/silver257-web/heirloom.git
cd heirloom
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Contracts (Rust)

The Soroban time-lock will contract lives in `contracts/` (crate
`heirloom-will`, soroban-sdk 30.0.0). The owner calls `init` with a
check-in period in days, names beneficiaries and their shares in basis
points with `add_beneficiary`, and checks in with `heartbeat`, which
resets the deadline. If the owner goes quiet past the deadline, anyone
can call `distribute`, which splits the contract's token balance among
the beneficiaries by share. Shares must total exactly 10_000 basis
points (100%) at distribution time. The contract is included as source
only and is NOT yet deployed — there is no contract address anywhere in
this repo.

```bash
cd contracts
cargo test    # unit tests (soroban-sdk testutils)
cargo check
cargo build --target wasm32-unknown-unknown --release
```

## Environment

```bash
cp .env.example .env
```

Fill in the values in `.env` (network, Horizon and Soroban RPC URLs, and
`CONTRACT_ID` once the contract is deployed). `.env` is gitignored and
must never be committed.

## Part of the Stellar Soroban set

- Soroban Playground
- Soroban Starter Studio
- Stellar App Directory
- Stellar Payments Demo
- Heirloom (this repo)
- Stub
- Stronghold
- Raincover
- Encore
- Mutual
