#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Session {
    pub id: u64,
    pub tutor: Address,
    pub student: Address,
    pub amount: u128,
    pub approved: bool,
}

#[contracttype]
pub enum SessionKey {
    Count,
    Record(u64),
}

#[contracttype]
pub enum BalanceKey {
    Bal(Address),
}

#[contract]
pub struct TokenTutorAcademy;

#[contractimpl]
impl TokenTutorAcademy {
    // schedule a paid session; student funds tracked in escrow representation
    pub fn schedule_session(env: Env, tutor: Address, student: Address, amount: u128) -> u64 {
        assert!(amount > 0, "amount must be positive");
        let mut count: u64 = env.storage().instance().get(&SessionKey::Count).unwrap_or(0);
        count = count.saturating_add(1);
        env.storage().instance().set(&SessionKey::Count, &count);

        let s = Session { id: count, tutor: tutor.clone(), student: student.clone(), amount, approved: false };
        env.storage().instance().set(&SessionKey::Record(count), &s);

        // track student's escrow for simplicity
        let stu_key = BalanceKey::Bal(student.clone());
        let cur: u128 = env.storage().instance().get(&stu_key).unwrap_or(0u128);
        env.storage().instance().set(&stu_key, &(cur.saturating_add(amount)));

        count
    }

    // tutor marks session delivered; student approves to release payment to tutor
    pub fn approve_session(env: Env, session_id: u64, caller: Address) {
        let mut s: Session = env.storage().instance().get(&SessionKey::Record(session_id)).expect("session not found");
        assert!(!s.approved, "already approved");
        assert!(caller == s.student, "only student may approve");

        s.approved = true;
        env.storage().instance().set(&SessionKey::Record(session_id), &s);

        // move funds from student escrow to tutor balance
        let stu_key = BalanceKey::Bal(s.student.clone());
        let stu_bal: u128 = env.storage().instance().get(&stu_key).unwrap_or(0u128);
        let new_stu = stu_bal.checked_sub(s.amount).expect("insufficient student escrow");
        env.storage().instance().set(&stu_key, &new_stu);

        let tut_key = BalanceKey::Bal(s.tutor.clone());
        let tut_bal: u128 = env.storage().instance().get(&tut_key).unwrap_or(0u128);
        env.storage().instance().set(&tut_key, &(tut_bal.saturating_add(s.amount)));
    }

    // withdraw internal balance
    pub fn withdraw(env: Env, who: Address) -> u128 {
        let key = BalanceKey::Bal(who);
        let cur: u128 = env.storage().instance().get(&key).unwrap_or(0u128);
        env.storage().instance().set(&key, &0u128);
        cur
    }

    // view session
    pub fn view_session(env: Env, id: u64) -> Session {
        env.storage().instance().get(&SessionKey::Record(id)).expect("session not found")
    }
}
