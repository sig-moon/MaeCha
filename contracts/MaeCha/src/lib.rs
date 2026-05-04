#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    token, Address, Env, Symbol,
};

// ---------------------------------------------------------------------------
// Storage key types
// ---------------------------------------------------------------------------

/// Top-level enum used as a storage key for each escrow job.
/// Each job is keyed by a unique job_id (u64).
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Job(u64),   // maps job_id → JobState
    JobCount,   // monotonic counter for auto-incrementing job IDs
}

// ---------------------------------------------------------------------------
// Job state
// ---------------------------------------------------------------------------

/// All possible states a job can be in.
#[contracttype]
#[derive(Clone, PartialEq, Debug)]
pub enum JobStatus {
    /// Client has deposited funds; waiting for freelancer to submit work.
    Funded,
    /// Freelancer has marked the work as submitted; waiting for client approval.
    WorkSubmitted,
    /// Client approved the work; funds have been released to the freelancer.
    Completed,
    /// Client raised a dispute before approving.
    Disputed,
    /// Client cancelled and reclaimed funds before the freelancer submitted.
    Cancelled,
}

/// Full state of a single escrow job stored on-chain.
#[contracttype]
#[derive(Clone)]
pub struct JobState {
    /// The client who created (and funded) the escrow.
    pub client: Address,
    /// The freelancer who will receive payment upon approval.
    pub freelancer: Address,
    /// The USDC (or any Stellar token) asset contract address.
    pub token: Address,
    /// Amount locked in escrow (in stroops/smallest unit).
    pub amount: i128,
    /// Current lifecycle status.
    pub status: JobStatus,
}

// ---------------------------------------------------------------------------
// Contract
// ---------------------------------------------------------------------------

#[contract]
pub struct MaeChaContract;

#[contractimpl]
impl MaeChaContract {
    // -----------------------------------------------------------------------
    // create_job
    // -----------------------------------------------------------------------
    /// Called by the CLIENT to create a new escrow job and lock funds.
    ///
    /// Flow:
    ///   1. Client calls this function, providing the freelancer address,
    ///      the token contract, and the amount to lock.
    ///   2. The function pulls `amount` tokens from the client's wallet
    ///      into this contract using token::Client::transfer_from.
    ///   3. A new JobState is stored with status = Funded.
    ///   4. Returns the new job_id so both parties can reference it.
    pub fn create_job(
        env: Env,
        client: Address,
        freelancer: Address,
        token: Address,
        amount: i128,
    ) -> u64 {
        // Require the client to sign this transaction.
        client.require_auth();

        // Validate amount is positive.
        if amount <= 0 {
            panic!("amount must be positive");
        }

        // Transfer USDC from the client's wallet into this contract.
        let token_client = token::Client::new(&env, &token);
        token_client.transfer(&client, &env.current_contract_address(), &amount);

        // Assign an auto-incrementing job ID.
        let job_id: u64 = env
            .storage()
            .instance()
            .get(&DataKey::JobCount)
            .unwrap_or(0u64)
            + 1;

        // Persist job state.
        let state = JobState {
            client,
            freelancer,
            token,
            amount,
            status: JobStatus::Funded,
        };
        env.storage()
            .persistent()
            .set(&DataKey::Job(job_id), &state);

        // Update job counter.
        env.storage()
            .instance()
            .set(&DataKey::JobCount, &job_id);

        job_id
    }

    // -----------------------------------------------------------------------
    // submit_work
    // -----------------------------------------------------------------------
    /// Called by the FREELANCER to signal that the deliverable is ready.
    ///
    /// Flow:
    ///   1. Freelancer calls this with their address and the job_id.
    ///   2. Contract verifies the caller is the registered freelancer.
    ///   3. Status transitions Funded → WorkSubmitted.
    ///   4. No funds move yet; the client must still approve.
    pub fn submit_work(env: Env, freelancer: Address, job_id: u64) {
        // Require the freelancer to sign.
        freelancer.require_auth();

        let key = DataKey::Job(job_id);
        let mut state: JobState = env
            .storage()
            .persistent()
            .get(&key)
            .expect("job not found");

        // Only the registered freelancer may submit.
        if state.freelancer != freelancer {
            panic!("caller is not the freelancer for this job");
        }

        // Job must be in Funded state.
        if state.status != JobStatus::Funded {
            panic!("job is not in Funded state");
        }

        state.status = JobStatus::WorkSubmitted;
        env.storage().persistent().set(&key, &state);
    }

    // -----------------------------------------------------------------------
    // approve_work
    // -----------------------------------------------------------------------
    /// Called by the CLIENT to approve the deliverable and release payment.
    ///
    /// Flow:
    ///   1. Client calls this with their address and the job_id.
    ///   2. Contract verifies the caller is the registered client.
    ///   3. Status must be WorkSubmitted.
    ///   4. Contract transfers the locked amount to the freelancer.
    ///   5. Status transitions WorkSubmitted → Completed.
    pub fn approve_work(env: Env, client: Address, job_id: u64) {
        client.require_auth();

        let key = DataKey::Job(job_id);
        let mut state: JobState = env
            .storage()
            .persistent()
            .get(&key)
            .expect("job not found");

        // Only the registered client may approve.
        if state.client != client {
            panic!("caller is not the client for this job");
        }

        // Work must have been submitted first.
        if state.status != JobStatus::WorkSubmitted {
            panic!("work has not been submitted yet");
        }

        // Release funds to the freelancer. ✅ Core MVP payment moment.
        let token_client = token::Client::new(&env, &state.token);
        token_client.transfer(
            &env.current_contract_address(),
            &state.freelancer,
            &state.amount,
        );

        state.status = JobStatus::Completed;
        env.storage().persistent().set(&key, &state);
    }

    // -----------------------------------------------------------------------
    // cancel_job
    // -----------------------------------------------------------------------
    /// Called by the CLIENT to cancel the job and reclaim funds.
    ///
    /// Only allowed when status is still Funded (before the freelancer submits).
    /// This protects freelancers: once work is submitted, the client cannot
    /// simply cancel to avoid payment.
    pub fn cancel_job(env: Env, client: Address, job_id: u64) {
        client.require_auth();

        let key = DataKey::Job(job_id);
        let mut state: JobState = env
            .storage()
            .persistent()
            .get(&key)
            .expect("job not found");

        if state.client != client {
            panic!("caller is not the client for this job");
        }

        // Can only cancel before freelancer submits.
        if state.status != JobStatus::Funded {
            panic!("cannot cancel after work has been submitted");
        }

        // Refund client.
        let token_client = token::Client::new(&env, &state.token);
        token_client.transfer(
            &env.current_contract_address(),
            &state.client,
            &state.amount,
        );

        state.status = JobStatus::Cancelled;
        env.storage().persistent().set(&key, &state);
    }

    // -----------------------------------------------------------------------
    // raise_dispute
    // -----------------------------------------------------------------------
    /// Called by the CLIENT to flag a dispute after work is submitted but
    /// before approving, e.g. the deliverable does not meet requirements.
    ///
    /// In this MVP, a dispute simply freezes the funds for manual resolution.
    /// A future version can route to an on-chain arbitration module.
    pub fn raise_dispute(env: Env, client: Address, job_id: u64) {
        client.require_auth();

        let key = DataKey::Job(job_id);
        let mut state: JobState = env
            .storage()
            .persistent()
            .get(&key)
            .expect("job not found");

        if state.client != client {
            panic!("caller is not the client for this job");
        }

        if state.status != JobStatus::WorkSubmitted {
            panic!("can only dispute after work has been submitted");
        }

        state.status = JobStatus::Disputed;
        env.storage().persistent().set(&key, &state);
    }

    // -----------------------------------------------------------------------
    // get_job
    // -----------------------------------------------------------------------
    /// Read-only view of a job's current state.
    /// Useful for frontends and off-chain monitoring.
    pub fn get_job(env: Env, job_id: u64) -> JobState {
        env.storage()
            .persistent()
            .get(&DataKey::Job(job_id))
            .expect("job not found")
    }
}