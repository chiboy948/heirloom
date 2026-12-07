//! Heirloom Will — a Soroban time-lock will contract.
//!
//! The owner names beneficiaries and their shares (in basis points) and
//! checks in regularly with `heartbeat`. If the owner goes quiet past the
//! check-in deadline, anyone may call `distribute`, which splits the
//! contract's token balance among the beneficiaries by share.
//!
//! Rules enforced on-chain:
//! - Only the owner can call `init`, `set_token`, `add_beneficiary`, and
//!   `heartbeat` (via `require_auth`).
//! - Shares are checked at distribution time: they must total exactly
//!   10_000 basis points (100%). Adding a beneficiary only checks that the
//!   single share is between 1 and 10_000 bps, so a will can be built up
//!   over several calls before it is complete.
//! - `distribute` only works once the check-in deadline has passed, and
//!   only once. Any remainder dust from integer division stays in the
//!   contract.
//!
//! Source only — this contract is NOT deployed anywhere, and no contract
//! address is claimed in this repo.

#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Env, Map,
};

const DAY_IN_SECONDS: u64 = 86_400;
const TOTAL_BPS: u32 = 10_000;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Owner,
    Token,
    CheckinPeriod,
    Deadline,
    Distributed,
    Beneficiaries,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum WillError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    AlreadyDistributed = 3,
    DeadlineNotReached = 4,
    InvalidShare = 5,
    SharesNotTotal = 6,
    TokenNotSet = 7,
    NoBeneficiaries = 8,
    InvalidPeriod = 9,
}

#[contract]
pub struct Will;

/// Emitted by `init`.
#[contractevent(topics = ["init"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WillInitialized {
    #[topic]
    pub owner: Address,
    pub checkin_period_days: u32,
}

/// Emitted by `set_token`.
#[contractevent(topics = ["set_token"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenSet {
    #[topic]
    pub owner: Address,
    pub token: Address,
}

/// Emitted by `add_beneficiary`.
#[contractevent(topics = ["beneficiary"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BeneficiaryAdded {
    #[topic]
    pub beneficiary: Address,
    pub share_bps: u32,
}

/// Emitted by `heartbeat`.
#[contractevent(topics = ["heartbeat"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Heartbeat {
    #[topic]
    pub owner: Address,
    pub deadline: u64,
}

/// Emitted by `distribute`.
#[contractevent(topics = ["distributed"])]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Distributed {
    pub total: i128,
}

fn get_owner(env: &Env) -> Result<Address, WillError> {
    env.storage()
        .instance()
        .get(&DataKey::Owner)
        .ok_or(WillError::NotInitialized)
}

fn is_distributed(env: &Env) -> bool {
    env.storage()
        .instance()
        .get(&DataKey::Distributed)
        .unwrap_or(false)
}

fn get_beneficiaries(env: &Env) -> Map<Address, u32> {
    env.storage()
        .instance()
        .get(&DataKey::Beneficiaries)
        .unwrap_or(Map::new(env))
}

#[contractimpl]
impl Will {
    /// Set the owner and the check-in period (in days). Can only be called
    /// once; the owner must authorize the call.
    pub fn init(env: Env, owner: Address, checkin_period_days: u32) -> Result<(), WillError> {
        if env.storage().instance().has(&DataKey::Owner) {
            return Err(WillError::AlreadyInitialized);
        }
        if checkin_period_days == 0 {
            return Err(WillError::InvalidPeriod);
        }
        owner.require_auth();
        let period = checkin_period_days as u64 * DAY_IN_SECONDS;
        let deadline = env.ledger().timestamp() + period;
        let storage = env.storage().instance();
        storage.set(&DataKey::Owner, &owner);
        storage.set(&DataKey::CheckinPeriod, &period);
        storage.set(&DataKey::Deadline, &deadline);
        storage.set(&DataKey::Distributed, &false);
        storage.set(&DataKey::Beneficiaries, &Map::<Address, u32>::new(&env));
        WillInitialized {
            owner,
            checkin_period_days,
        }
        .publish(&env);
        Ok(())
    }

    /// Record which token the will distributes. Owner only, and only
    /// before distribution. Call this after `init` and before funding the
    /// contract.
    pub fn set_token(env: Env, token: Address) -> Result<(), WillError> {
        let owner = get_owner(&env)?;
        owner.require_auth();
        if is_distributed(&env) {
            return Err(WillError::AlreadyDistributed);
        }
        env.storage().instance().set(&DataKey::Token, &token);
        TokenSet { owner, token }.publish(&env);
        Ok(())
    }

    /// Add (or update) a beneficiary and their share in basis points
    /// (1 bp = 0.01%; 10_000 bps = 100%). Owner only. The single share
    /// must be between 1 and 10_000 bps; the total across all beneficiaries
    /// is checked at distribution time and must be exactly 10_000 bps.
    pub fn add_beneficiary(
        env: Env,
        beneficiary: Address,
        share_bps: u32,
    ) -> Result<(), WillError> {
        let owner = get_owner(&env)?;
        owner.require_auth();
        if is_distributed(&env) {
            return Err(WillError::AlreadyDistributed);
        }
        if share_bps == 0 || share_bps > TOTAL_BPS {
            return Err(WillError::InvalidShare);
        }
        let mut beneficiaries = get_beneficiaries(&env);
        beneficiaries.set(beneficiary.clone(), share_bps);
        env.storage()
            .instance()
            .set(&DataKey::Beneficiaries, &beneficiaries);
        BeneficiaryAdded {
            beneficiary,
            share_bps,
        }
        .publish(&env);
        Ok(())
    }

    /// Owner check-in. Resets the deadline to now + the check-in period.
    /// Owner only, and only before distribution.
    pub fn heartbeat(env: Env) -> Result<(), WillError> {
        let owner = get_owner(&env)?;
        owner.require_auth();
        if is_distributed(&env) {
            return Err(WillError::AlreadyDistributed);
        }
        let period: u64 = env
            .storage()
            .instance()
            .get(&DataKey::CheckinPeriod)
            .ok_or(WillError::NotInitialized)?;
        let deadline = env.ledger().timestamp() + period;
        env.storage().instance().set(&DataKey::Deadline, &deadline);
        Heartbeat { owner, deadline }.publish(&env);
        Ok(())
    }

    /// Distribute the contract's token balance to the beneficiaries by
    /// share. Callable by anyone, but only after the check-in deadline has
    /// passed with no check-in, and only once. Shares must total exactly
    /// 10_000 bps. Each payout is `balance * share_bps / 10_000`; any
    /// remainder dust from integer division stays in the contract.
    pub fn distribute(env: Env) -> Result<(), WillError> {
        if is_distributed(&env) {
            return Err(WillError::AlreadyDistributed);
        }
        let deadline: u64 = env
            .storage()
            .instance()
            .get(&DataKey::Deadline)
            .ok_or(WillError::NotInitialized)?;
        if env.ledger().timestamp() < deadline {
            return Err(WillError::DeadlineNotReached);
        }
        let token_addr: Address = env
            .storage()
            .instance()
            .get(&DataKey::Token)
            .ok_or(WillError::TokenNotSet)?;
        let beneficiaries = get_beneficiaries(&env);
        if beneficiaries.is_empty() {
            return Err(WillError::NoBeneficiaries);
        }
        let mut total: u64 = 0;
        for (_, share) in beneficiaries.iter() {
            total += share as u64;
        }
        if total != TOTAL_BPS as u64 {
            return Err(WillError::SharesNotTotal);
        }
        let token_client = token::Client::new(&env, &token_addr);
        let contract_address = env.current_contract_address();
        let balance = token_client.balance(&contract_address);
        let mut distributed: i128 = 0;
        for (beneficiary, share) in beneficiaries.iter() {
            let amount = balance * share as i128 / TOTAL_BPS as i128;
            if amount > 0 {
                token_client.transfer(&contract_address, &beneficiary, &amount);
                distributed += amount;
            }
        }
        env.storage().instance().set(&DataKey::Distributed, &true);
        Distributed { total: distributed }.publish(&env);
        Ok(())
    }

    // -- Views --

    pub fn owner(env: Env) -> Result<Address, WillError> {
        get_owner(&env)
    }

    pub fn token(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Token)
    }

    /// Check-in period in seconds.
    pub fn checkin_period(env: Env) -> Result<u64, WillError> {
        env.storage()
            .instance()
            .get(&DataKey::CheckinPeriod)
            .ok_or(WillError::NotInitialized)
    }

    /// Ledger timestamp of the current check-in deadline.
    pub fn deadline(env: Env) -> Result<u64, WillError> {
        env.storage()
            .instance()
            .get(&DataKey::Deadline)
            .ok_or(WillError::NotInitialized)
    }

    pub fn distributed(env: Env) -> bool {
        is_distributed(&env)
    }

    pub fn beneficiaries(env: Env) -> Map<Address, u32> {
        get_beneficiaries(&env)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::testutils::{Address as _, Ledger, MockAuth, MockAuthInvoke};
    use soroban_sdk::{Env, IntoVal};

    fn setup(env: &Env, days: u32) -> (Address, WillClient<'_>, Address) {
        env.mock_all_auths();
        let contract_id = env.register(Will, ());
        let client = WillClient::new(env, &contract_id);
        let owner = Address::generate(env);
        client.init(&owner, &days);
        (contract_id, client, owner)
    }

    fn setup_token(env: &Env, admin: &Address) -> Address {
        env.register_stellar_asset_contract_v2(admin.clone())
            .address()
    }

    fn token_client<'a>(env: &'a Env, token_id: &'a Address) -> token::Client<'a> {
        token::Client::new(env, token_id)
    }

    #[test]
    fn init_sets_owner_and_period() {
        let env = Env::default();
        env.ledger().set_timestamp(1_000);
        let (_, client, owner) = setup(&env, 90);
        assert_eq!(client.owner(), owner);
        assert_eq!(client.checkin_period(), 90 * 86_400);
        assert_eq!(client.deadline(), 1_000 + 90 * 86_400);
        assert_eq!(client.distributed(), false);
        assert!(client.beneficiaries().is_empty());
    }

    #[test]
    fn init_twice_fails() {
        let env = Env::default();
        let (_, client, owner) = setup(&env, 90);
        assert_eq!(
            client.try_init(&owner, &30),
            Err(Ok(WillError::AlreadyInitialized))
        );
    }

    #[test]
    fn add_beneficiary_stores_share() {
        let env = Env::default();
        let (_, client, _) = setup(&env, 90);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        client.add_beneficiary(&alice, &6000);
        client.add_beneficiary(&bob, &4000);
        let beneficiaries = client.beneficiaries();
        assert_eq!(beneficiaries.get(alice), Some(6000));
        assert_eq!(beneficiaries.get(bob), Some(4000));
        assert_eq!(beneficiaries.len(), 2);
    }

    #[test]
    fn add_beneficiary_zero_share_fails() {
        let env = Env::default();
        let (_, client, _) = setup(&env, 90);
        let alice = Address::generate(&env);
        assert_eq!(
            client.try_add_beneficiary(&alice, &0),
            Err(Ok(WillError::InvalidShare))
        );
    }

    #[test]
    fn add_beneficiary_over_total_share_fails() {
        let env = Env::default();
        let (_, client, _) = setup(&env, 90);
        let alice = Address::generate(&env);
        assert_eq!(
            client.try_add_beneficiary(&alice, &10_001),
            Err(Ok(WillError::InvalidShare))
        );
    }

    #[test]
    fn non_owner_cannot_heartbeat() {
        let env = Env::default();
        let contract_id = env.register(Will, ());
        let client = WillClient::new(&env, &contract_id);
        let owner = Address::generate(&env);
        // Init with only the owner's auth mocked, so the next call has no
        // owner authorization at all and require_auth must fail.
        client
            .mock_auths(&[MockAuth {
                address: &owner,
                invoke: &MockAuthInvoke {
                    contract: &contract_id,
                    fn_name: "init",
                    args: soroban_sdk::vec![
                        &env,
                        owner.clone().into_val(&env),
                        90u32.into_val(&env)
                    ],
                    sub_invokes: &[],
                },
            }])
            .init(&owner, &90);
        assert!(client.try_heartbeat().is_err());
    }

    #[test]
    fn heartbeat_extends_deadline() {
        let env = Env::default();
        env.ledger().set_timestamp(1_000);
        let (_, client, _) = setup(&env, 90);
        assert_eq!(client.deadline(), 1_000 + 90 * 86_400);
        env.ledger().set_timestamp(2_000);
        client.heartbeat();
        assert_eq!(client.deadline(), 2_000 + 90 * 86_400);
    }

    #[test]
    fn distribute_before_deadline_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(1_000);
        let (contract_id, client, _) = setup(&env, 90);
        let admin = Address::generate(&env);
        let token_id = setup_token(&env, &admin);
        let token_client = token_client(&env, &token_id);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        client.set_token(&token_client.address);
        let alice = Address::generate(&env);
        client.add_beneficiary(&alice, &10_000);
        sac_client.mint(&contract_id, &1_000_000);
        assert_eq!(
            client.try_distribute(),
            Err(Ok(WillError::DeadlineNotReached))
        );
    }

    #[test]
    fn distribute_after_deadline_splits_correctly() {
        let env = Env::default();
        env.ledger().set_timestamp(1_000);
        let (contract_id, client, _) = setup(&env, 90);
        let admin = Address::generate(&env);
        let token_id = setup_token(&env, &admin);
        let token_client = token_client(&env, &token_id);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        client.set_token(&token_client.address);
        let alice = Address::generate(&env);
        let bob = Address::generate(&env);
        client.add_beneficiary(&alice, &6000);
        client.add_beneficiary(&bob, &4000);
        sac_client.mint(&contract_id, &1_000_000);
        assert_eq!(token_client.balance(&contract_id), 1_000_000);
        // Move past the deadline (1_000 + 90 * 86_400 = 7_777_000).
        env.ledger().set_timestamp(7_777_000);
        client.distribute();
        assert_eq!(token_client.balance(&alice), 600_000);
        assert_eq!(token_client.balance(&bob), 400_000);
        assert_eq!(token_client.balance(&contract_id), 0);
        assert_eq!(client.distributed(), true);
    }

    #[test]
    fn distribute_requires_shares_total_10000() {
        let env = Env::default();
        env.ledger().set_timestamp(1_000);
        let (contract_id, client, _) = setup(&env, 90);
        let admin = Address::generate(&env);
        let token_id = setup_token(&env, &admin);
        let token_client = token_client(&env, &token_id);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        client.set_token(&token_client.address);
        let alice = Address::generate(&env);
        client.add_beneficiary(&alice, &6000);
        sac_client.mint(&contract_id, &1_000_000);
        env.ledger().set_timestamp(7_777_000);
        assert_eq!(
            client.try_distribute(),
            Err(Ok(WillError::SharesNotTotal))
        );
    }

    #[test]
    fn distribute_twice_fails() {
        let env = Env::default();
        env.ledger().set_timestamp(1_000);
        let (contract_id, client, _) = setup(&env, 90);
        let admin = Address::generate(&env);
        let token_id = setup_token(&env, &admin);
        let token_client = token_client(&env, &token_id);
        let sac_client = token::StellarAssetClient::new(&env, &token_id);
        client.set_token(&token_client.address);
        let alice = Address::generate(&env);
        client.add_beneficiary(&alice, &10_000);
        sac_client.mint(&contract_id, &1_000_000);
        env.ledger().set_timestamp(7_777_000);
        client.distribute();
        assert_eq!(
            client.try_distribute(),
            Err(Ok(WillError::AlreadyDistributed))
        );
    }
}
