#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address};

#[contracttype]
#[derive(Clone)]
pub struct Usage {
    pub user: Address,
    pub total_kwh: u64,
    pub credits: u64,
}

#[contracttype]
pub enum UsageKey {
    Record(Address),
}

#[contract]
pub struct ChainEnergyMeter;

#[contractimpl]
impl ChainEnergyMeter {
    pub fn report_usage(env: Env, user: Address, kwh: u64) {
        let key = UsageKey::Record(user.clone());

        let mut rec: Usage = env.storage().instance().get(&key).unwrap_or(Usage {
            user: user.clone(),
            total_kwh: 0,
            credits: 0,
        });

        rec.total_kwh = rec.total_kwh.saturating_add(kwh);
        rec.credits = rec.credits.saturating_add(kwh);

        env.storage().instance().set(&key, &rec);
    }

    pub fn redeem_credits(env: Env, user: Address, credits: u64) -> u64 {
        let key = UsageKey::Record(user.clone());

        let mut rec: Usage = env.storage().instance().get(&key).expect("user not found");

        assert!(rec.credits >= credits, "not enough credits");

        rec.credits -= credits;

        env.storage().instance().set(&key, &rec);

        credits
    }

    pub fn view_usage(env: Env, user: Address) -> Usage {
        let key = UsageKey::Record(user.clone());

        env.storage().instance().get(&key).unwrap_or(Usage {
            user,
            total_kwh: 0,
            credits: 0,
        })
    }
}
