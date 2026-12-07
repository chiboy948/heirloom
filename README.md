# Heirloom

A will for your crypto on Stellar. Name who inherits what, pick how often you check in, and if you ever go quiet past your own deadline, a Soroban time-lock contract shares everything out exactly as you wrote it.

## About

Heirloom is a will builder for people who hold crypto and want a plan for it. The site walks you through naming beneficiaries, setting each person's share, and choosing a check-in rhythm — then shows, in plain words and on a dated timeline, who gets what and when. Behind it sits a real Soroban contract, `heirloom-will`: it stores the beneficiaries and their shares, watches for your heartbeat check-in, and only releases the funds if the deadline passes without one. The contract is in this repo as source code; it has not been deployed, so there is no contract address yet.

<img src="frontend/assets/logo.svg" alt="Heirloom logo" width="200">

Built by Heirloom.

## What it does

- Will builder: add beneficiaries (name, Stellar address, share %) with live validation that the shares add up to exactly 100%
- Check-in picker (30 / 90 / 180 / 365 days) and an approximate estate value in XLM or USDC
- Plain-language summary of the will: each beneficiary's amount, worked out from your estimate and their share, plus a dated timeline from your last check-in through the grace period to distribution — and a demo "check in" button that resets the countdown
- Four-step how-it-works walkthrough with inline SVG icons
- Real XLM and USDC Stellar Asset Contract addresses (testnet and mainnet), each linked to Stellar Expert, so you can verify what the page quotes — the will contract itself has no address yet because it is not deployed
- FAQ covering late check-ins, changing beneficiaries, lost wallets, and whether Heirloom replaces a legal will

The builder is a planning tool: it does not create a legal will, deploy a contract, or move any funds.

## Layout

- `frontend/` — the website: `index.html`, `css/style.css`, `js/main.js`, `assets/logo.svg`
- `contracts/` — the Soroban time-lock will contract (`heirloom-will`, soroban-sdk 30.0.0)
- `.env.example` — public config template; copy it to `.env` and never commit the real one
- `README.md` — this file

## Deploy

The site is a static site — no build step, no server. The files that get published live in `frontend/`, so point your host at that folder:

- **GitHub Pages:** the branch picker only offers the repo root or `/docs`, so use the Static HTML workflow instead — Pages → Build and deployment → GitHub Actions → Static HTML — and set the workflow's upload path to `frontend/`. The site then lives at `https://silver257-web.github.io/heirloom/`.
- **Vercel:** import the repo at [vercel.com/new](https://vercel.com/new) and set the Root Directory to `frontend/`. No framework preset or build command needed.
- **Netlify:** set the Publish directory to `frontend/`, or drag the `frontend/` folder onto [app.netlify.com/drop](https://app.netlify.com/drop).

## Run it locally

```bash
git clone https://github.com/silver257-web/heirloom.git
cd heirloom/frontend
python3 -m http.server 8000
```

Then open http://localhost:8000 in your browser.

## Contracts (Rust)

The time-lock will contract lives in `contracts/` (crate `heirloom-will`, soroban-sdk 30.0.0). The owner calls `init` with a check-in period in days, names beneficiaries and their shares in basis points with `add_beneficiary`, and checks in with `heartbeat`, which resets the deadline. If the owner goes quiet past the deadline, anyone can call `distribute`, which splits the contract's token balance among the beneficiaries by share. Shares must total exactly 10,000 basis points (100%) at distribution time.

The contract is included as source only and is NOT yet deployed — there is no contract address anywhere in this repo.

```bash
cd contracts
cargo test    # unit tests (soroban-sdk testutils)
cargo check
stellar contract build    # WASM build (wasm32v1-none)
```

## Environment

```bash
cp .env.example .env
```

Fill in the values in `.env` (network, Horizon and Soroban RPC URLs, and `CONTRACT_ID` once the contract is deployed). `.env` is gitignored and must never be committed.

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
