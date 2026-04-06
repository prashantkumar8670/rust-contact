#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Env};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DataKey {
    Landlord,
    Tenant,
    RentAmount,
    Token,
    IsActive,
}

#[contract]
pub struct RentalAgreement;

#[contractimpl]
impl RentalAgreement {
    /// Initializes the rental agreement. Can only be called once.
    pub fn initialize(
        env: Env,
        landlord: Address,
        tenant: Address,
        token: Address,
        rent_amount: i128,
    ) {
        // Prevent re-initialization
        assert!(
            !env.storage().instance().has(&DataKey::Landlord),
            "Contract is already initialized"
        );

        env.storage().instance().set(&DataKey::Landlord, &landlord);
        env.storage().instance().set(&DataKey::Tenant, &tenant);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::RentAmount, &rent_amount);
        env.storage().instance().set(&DataKey::IsActive, &true);
    }

    /// Allows the tenant to pay rent to the landlord.
    pub fn pay_rent(env: Env) {
        let is_active: bool = env.storage().instance().get(&DataKey::IsActive).unwrap();
        assert!(is_active, "Rental agreement is terminated");

        let tenant: Address = env.storage().instance().get(&DataKey::Tenant).unwrap();
        let landlord: Address = env.storage().instance().get(&DataKey::Landlord).unwrap();
        let token_addr: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let rent_amount: i128 = env.storage().instance().get(&DataKey::RentAmount).unwrap();

        // Ensure the tenant has signed/authorized this transaction
        tenant.require_auth();

        // Execute the token transfer from tenant to landlord
        let token_client = token::Client::new(&env, &token_addr);
        token_client.transfer(&tenant, &landlord, &rent_amount);
    }

    /// Allows the landlord to terminate the agreement.
    pub fn terminate(env: Env, caller: Address) {
        let landlord: Address = env.storage().instance().get(&DataKey::Landlord).unwrap();
        
        // Ensure the caller is the landlord
        caller.require_auth();
        assert!(caller == landlord, "Only the landlord can terminate this agreement");
        
        env.storage().instance().set(&DataKey::IsActive, &false);
    }
}

