#[cfg(test)]
mod tests {
    use soroban_sdk::{
        testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation},
        token, Address, Env, IntoVal,
    };

    use crate::{JobStatus, MaeChaContract, MaeChaContractClient};

    // -----------------------------------------------------------------------
    // Helper: spin up a fresh environment, deploy the contract, and mint
    // USDC-like tokens to the client so tests start with funded wallets.
    // -----------------------------------------------------------------------
    fn setup() -> (Env, MaeChaContractClient<'static>, Address, Address, Address, i128) {
        let env = Env::default();
        env.mock_all_auths(); // auto-satisfy all require_auth checks

        // Deploy the MaeCha escrow contract.
        let contract_id = env.register_contract(None, MaeChaContract);
        let client = MaeChaContractClient::new(&env, &contract_id);

        // Create two user identities.
        let alice = Address::generate(&env); // client (payer)
        let bob = Address::generate(&env);   // freelancer (payee)

        // Deploy a minimal SAC-compatible token (acts as USDC in tests).
        let token_admin = Address::generate(&env);
        let token_contract_id = env.register_stellar_asset_contract_v2(token_admin.clone());
        let token_address = token_contract_id.address();

        // Mint 100 USDC to Alice so she can fund escrow jobs.
        let token_admin_client =
            token::StellarAssetClient::new(&env, &token_address);
        token_admin_client.mint(&alice, &100_i128);

        let amount: i128 = 20; // the escrow amount used in most tests

        (env, client, alice, bob, token_address, amount)
    }

    // -----------------------------------------------------------------------
    // Test 1 – Happy Path
    // Full MVP flow: create → submit → approve → payment released
    // -----------------------------------------------------------------------
    #[test]
    fn test_happy_path_full_flow() {
        let (env, client, alice, bob, token_address, amount) = setup();

        let token_client = token::Client::new(&env, &token_address);

        // Balances before escrow.
        let alice_before = token_client.balance(&alice);
        let bob_before = token_client.balance(&bob);

        // Step 1: Alice creates a job and deposits 20 USDC into escrow.
        let job_id = client.create_job(&alice, &bob, &token_address, &amount);

        // Funds should leave Alice's wallet.
        assert_eq!(token_client.balance(&alice), alice_before - amount);

        // Step 2: Bob submits the completed work.
        client.submit_work(&bob, &job_id);

        // Step 3: Alice approves; funds instantly go to Bob.
        client.approve_work(&alice, &job_id);

        // Bob receives exactly the escrowed amount.
        assert_eq!(token_client.balance(&bob), bob_before + amount);

        // Job should be marked Completed.
        let state = client.get_job(&job_id);
        assert_eq!(state.status, JobStatus::Completed);
    }

    // -----------------------------------------------------------------------
    // Test 2 – Edge Case: unauthorized caller cannot approve a job
    // A third party (mallory) must NOT be able to approve and drain funds.
    // -----------------------------------------------------------------------
    #[test]
    #[should_panic(expected = "caller is not the client for this job")]
    fn test_unauthorized_approval_panics() {
        let (env, client, alice, bob, token_address, amount) = setup();

        // Create and submit the job legitimately.
        let job_id = client.create_job(&alice, &bob, &token_address, &amount);
        client.submit_work(&bob, &job_id);

        // A random address tries to approve and steal the payment.
        let mallory = Address::generate(&env);
        client.approve_work(&mallory, &job_id);
        // ↑ Must panic with the message above.
    }

    // -----------------------------------------------------------------------
    // Test 3 – State Verification
    // Storage reflects the correct JobStatus at each lifecycle stage.
    // -----------------------------------------------------------------------
    #[test]
    fn test_state_transitions_are_persisted() {
        let (_env, client, alice, bob, token_address, amount) = setup();

        // After create_job → status must be Funded.
        let job_id = client.create_job(&alice, &bob, &token_address, &amount);
        assert_eq!(client.get_job(&job_id).status, JobStatus::Funded);

        // After submit_work → status must be WorkSubmitted.
        client.submit_work(&bob, &job_id);
        assert_eq!(client.get_job(&job_id).status, JobStatus::WorkSubmitted);

        // After approve_work → status must be Completed.
        client.approve_work(&alice, &job_id);
        assert_eq!(client.get_job(&job_id).status, JobStatus::Completed);
    }

    // -----------------------------------------------------------------------
    // Test 4 – Cancel Job
    // Client can cancel and get a refund BEFORE the freelancer submits.
    // -----------------------------------------------------------------------
    #[test]
    fn test_client_can_cancel_before_submission() {
        let (_env, client, alice, bob, token_address, amount) = setup();

        let token_client = token::Client::new(&_env, &token_address);
        let alice_before = token_client.balance(&alice);

        // Fund the escrow.
        let job_id = client.create_job(&alice, &bob, &token_address, &amount);
        assert_eq!(token_client.balance(&alice), alice_before - amount);

        // Alice cancels before Bob submits → she gets her USDC back.
        client.cancel_job(&alice, &job_id);
        assert_eq!(token_client.balance(&alice), alice_before);
        assert_eq!(client.get_job(&job_id).status, JobStatus::Cancelled);
    }

    // -----------------------------------------------------------------------
    // Test 5 – Dispute Flow
    // Client can raise a dispute after work is submitted, freezing the funds.
    // -----------------------------------------------------------------------
    #[test]
    fn test_dispute_freezes_funds() {
        let (_env, client, alice, bob, token_address, amount) = setup();

        let token_client = token::Client::new(&_env, &token_address);
        let contract_id = client.address.clone();

        // Create job and let Bob submit work.
        let job_id = client.create_job(&alice, &bob, &token_address, &amount);
        client.submit_work(&bob, &job_id);

        // Alice is unhappy and raises a dispute.
        client.raise_dispute(&alice, &job_id);

        // Status must be Disputed.
        assert_eq!(client.get_job(&job_id).status, JobStatus::Disputed);

        // Funds remain locked inside the contract (not with Bob).
        assert_eq!(token_client.balance(&bob), 0_i128);
        assert_eq!(token_client.balance(&contract_id), amount);
    }
}