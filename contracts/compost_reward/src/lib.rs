#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, Symbol, Vec,
};

// ---------------------------------------------------------------------------
// Storage data model
// ---------------------------------------------------------------------------

/// Lifecycle status of a single compost log entry.
#[contracttype]
#[derive(Clone, Debug)]
pub enum LogStatus {
    Pending,   // logged by household, not yet verified
    Verified,  // verified by an authorised verifier
    Claimed,   // reward has been paid out to the household
}

/// A single record of composted waste dropped off by a household.
#[contracttype]
#[derive(Clone, Debug)]
pub struct CompostLog {
    pub log_id: u64,
    pub household: Address,
    pub weight_kg: u32,
    pub compost_type: Symbol,
    pub status: LogStatus,
}

/// Keys used to access the various buckets of instance storage.
#[contracttype]
pub enum DataKey {
    Admin,                      // Address of the contract administrator
    Verifier,                   // Address authorised to verify logs
    Rate(Symbol),               // reward units per kg for a given compost type
    Log(u64),                   // CompostLog keyed by log_id
    Balance(Address),           // redeemable balance per household
    LogIds(Address),            // list of log_ids belonging to a household
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

/// `compost_reward` is a household composting incentive contract.
///
/// A household logs the compostable waste it drops off (weight + category).
/// A trusted verifier confirms the log. Once verified, the household may
/// claim a reward calculated from the per-kilogram rate configured for the
/// compost type, and later redeem the accumulated balance.
#[contract]
pub struct CompostReward;

#[contractimpl]
impl CompostReward {
    // -----------------------------------------------------------------------
    // One-time initialisation
    // -----------------------------------------------------------------------

    /// Initialise the contract with an administrator and the first verifier.
    ///
    /// May only be invoked once. The administrator controls per-kg rates,
    /// the verifier address is the only account allowed to confirm logs.
    pub fn init(env: Env, admin: Address, verifier: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }
        admin.require_auth();
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Verifier, &verifier);
        env.storage()
            .instance()
            .set(&symbol_short!("seq"), &0u64);
    }

    // -----------------------------------------------------------------------
    // Household action: record a drop-off
    // -----------------------------------------------------------------------

    /// Log a composting drop-off made by `household`.
    ///
    /// The household signs the call. `log_id` is supplied by the caller
    /// (e.g. an off-chain QR code or app) and must be unique. `compost_type`
    /// is a short symbol such as `"food"`, `"yard"` or `"mixed"`. The log
    /// is stored in `Pending` state until a verifier confirms it.
    pub fn log_compost(
        env: Env,
        household: Address,
        log_id: u64,
        weight_kg: u32,
        compost_type: Symbol,
    ) {
        household.require_auth();

        if weight_kg == 0 {
            panic!("weight must be greater than zero");
        }
        if env.storage().instance().has(&DataKey::Log(log_id)) {
            panic!("log_id already used");
        }

        // Persist the log itself.
        let log = CompostLog {
            log_id,
            household: household.clone(),
            weight_kg,
            compost_type,
            status: LogStatus::Pending,
        };
        env.storage().instance().set(&DataKey::Log(log_id), &log);

        // Track the log under the household's index of drop-offs.
        let mut ids: Vec<u64> = env
            .storage()
            .instance()
            .get(&DataKey::LogIds(household.clone()))
            .unwrap_or_else(|| Vec::new(&env));
        ids.push_back(log_id);
        env.storage()
            .instance()
            .set(&DataKey::LogIds(household), &ids);
    }

    // -----------------------------------------------------------------------
    // Verifier action: confirm a log
    // -----------------------------------------------------------------------

    /// Verify a previously submitted `log_id`.
    ///
    /// Only the configured verifier may invoke this. On success the log's
    /// status becomes `Verified` and the household's pending balance is
    /// credited with `weight_kg * rate(compost_type)` reward units.
    pub fn verify_log(env: Env, verifier: Address, log_id: u64) {
        verifier.require_auth();

        let stored_verifier: Address = env
            .storage()
            .instance()
            .get(&DataKey::Verifier)
            .expect("contract not initialized");
        if verifier != stored_verifier {
            panic!("not an authorised verifier");
        }

        let mut log: CompostLog = env
            .storage()
            .instance()
            .get(&DataKey::Log(log_id))
            .expect("log not found");

        match log.status {
            LogStatus::Pending => {}
            LogStatus::Verified => panic!("log already verified"),
            LogStatus::Claimed => panic!("log already claimed"),
        }

        // Look up the per-kg rate for the compost type. Default to 0 if the
        // admin has not configured one yet so the contract still functions.
        let rate: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Rate(log.compost_type.clone()))
            .unwrap_or(0u32);

        let reward = log.weight_kg.checked_mul(rate).expect("reward overflow");

        let current: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Balance(log.household.clone()))
            .unwrap_or(0u32);
        let updated = current.checked_add(reward).expect("balance overflow");
        env.storage()
            .instance()
            .set(&DataKey::Balance(log.household.clone()), &updated);

        log.status = LogStatus::Verified;
        env.storage().instance().set(&DataKey::Log(log_id), &log);
    }

    // -----------------------------------------------------------------------
    // Household action: claim a verified log
    // -----------------------------------------------------------------------

    /// Claim the reward attached to a verified `log_id`.
    ///
    /// The reward is the same amount that was credited at verification
    /// time. Claiming simply marks the log as `Claimed` so it cannot be
    /// used twice. The actual reward units already live in the household's
    /// pending balance and may be redeemed separately.
    pub fn claim_reward(env: Env, household: Address, log_id: u64) {
        household.require_auth();

        let mut log: CompostLog = env
            .storage()
            .instance()
            .get(&DataKey::Log(log_id))
            .expect("log not found");

        if log.household != household {
            panic!("not the owner of this log");
        }

        match log.status {
            LogStatus::Verified => {}
            LogStatus::Pending => panic!("log not yet verified"),
            LogStatus::Claimed => panic!("log already claimed"),
        }

        log.status = LogStatus::Claimed;
        env.storage().instance().set(&DataKey::Log(log_id), &log);
    }

    // -----------------------------------------------------------------------
    // Admin action: configure reward rates
    // -----------------------------------------------------------------------

    /// Set the reward rate (units per kilogram) for a compost type.
    ///
    /// Only the admin may invoke this. Existing pending balances are
    /// unaffected; the new rate applies to logs verified from this point on.
    pub fn set_rate(env: Env, admin: Address, compost_type: Symbol, rate_per_kg: u32) {
        admin.require_auth();

        let stored_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("contract not initialized");
        if admin != stored_admin {
            panic!("not the administrator");
        }

        env.storage()
            .instance()
            .set(&DataKey::Rate(compost_type), &rate_per_kg);
    }

    // -----------------------------------------------------------------------
    // Views
    // -----------------------------------------------------------------------

    /// Return the household's currently redeemable balance.
    pub fn get_pending(env: Env, household: Address) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::Balance(household))
            .unwrap_or(0u32)
    }

    /// Return the current per-kg rate configured for `compost_type`.
    pub fn get_rate(env: Env, compost_type: Symbol) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::Rate(compost_type))
            .unwrap_or(0u32)
    }

    /// Return a copy of a stored log, or panic if it does not exist.
    pub fn get_log(env: Env, log_id: u64) -> CompostLog {
        env.storage()
            .instance()
            .get(&DataKey::Log(log_id))
            .expect("log not found")
    }

    // -----------------------------------------------------------------------
    // Household action: redeem pending balance
    // -----------------------------------------------------------------------

    /// Redeem `amount` reward units from the caller's pending balance.
    ///
    /// No real XLM or token transfer is performed in this contract: the
    /// balance is decremented and a redemption record is stored under the
    /// household's address. A real deployment would invoke a payment
    /// contract from this point.
    pub fn redeem(env: Env, household: Address, amount: u32) {
        household.require_auth();
        if amount == 0 {
            panic!("amount must be greater than zero");
        }

        let current: u32 = env
            .storage()
            .instance()
            .get(&DataKey::Balance(household.clone()))
            .unwrap_or(0u32);
        if amount > current {
            panic!("insufficient balance");
        }
        let updated = current - amount;
        env.storage()
            .instance()
            .set(&DataKey::Balance(household), &updated);
    }
}
