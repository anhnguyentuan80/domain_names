#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, String};

#[contract]
pub struct DomainNames;

#[contractimpl]
impl DomainNames {
    /// Initialize the contract with an admin address
    pub fn init(env: Env, admin: Address) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
        env.storage().instance().set(&"admin", &admin);
    }

    /// Admin registers a new domain
    pub fn register_domain(env: Env, admin: Address, domain_hash: u64, owner: Address, name: String) {
        // Require admin auth
        admin.require_auth();

        // Verify admin is the contract admin
        let stored_admin: Address = env.storage().instance().get(&"admin").unwrap();
        if admin != stored_admin {
            panic!("Not authorized: not admin");
        }

        // Check if domain already exists
        let registered: Map<u64, bool> = env
            .storage()
            .instance()
            .get(&"registered")
            .unwrap_or(Map::new(&env));

        if registered.get(domain_hash).unwrap_or(false) {
            panic!("Domain already registered");
        }

        // Store domain name
        let mut names: Map<u64, String> = env
            .storage()
            .instance()
            .get(&"names")
            .unwrap_or(Map::new(&env));
        names.set(domain_hash, name);
        env.storage().instance().set(&"names", &names);

        // Store domain owner
        let mut owners: Map<u64, Address> = env
            .storage()
            .instance()
            .get(&"owners")
            .unwrap_or(Map::new(&env));
        owners.set(domain_hash, owner);
        env.storage().instance().set(&"owners", &owners);

        // Mark as registered
        let mut registered = registered;
        registered.set(domain_hash, true);
        env.storage().instance().set(&"registered", &registered);
    }

    /// Transfer domain ownership to a new owner
    pub fn transfer_domain(env: Env, domain_hash: u64, new_owner: Address) {
        let owners: Map<u64, Address> = env
            .storage()
            .instance()
            .get(&"owners")
            .unwrap_or(Map::new(&env));

        let current_owner = owners.get(domain_hash).unwrap_or_else(|| {
            panic!("Domain not found");
        });

        // Require auth from current owner
        current_owner.require_auth();

        // Update the domain owner
        let mut owners = owners;
        owners.set(domain_hash, new_owner);
        env.storage().instance().set(&"owners", &owners);
    }

    /// Resolve domain to get the owner address
    pub fn resolve_domain(env: Env, domain_hash: u64) -> Address {
        let owners: Map<u64, Address> = env
            .storage()
            .instance()
            .get(&"owners")
            .unwrap_or(Map::new(&env));

        owners.get(domain_hash).unwrap_or_else(|| {
            panic!("Domain not found")
        })
    }

    /// Get full domain info: returns (name, owner, registered)
    pub fn get_domain_info(env: Env, domain_hash: u64) -> (String, Address, bool) {
        let names: Map<u64, String> = env
            .storage()
            .instance()
            .get(&"names")
            .unwrap_or(Map::new(&env));

        let owners: Map<u64, Address> = env
            .storage()
            .instance()
            .get(&"owners")
            .unwrap_or(Map::new(&env));

        let registered: Map<u64, bool> = env
            .storage()
            .instance()
            .get(&"registered")
            .unwrap_or(Map::new(&env));

        let is_registered = registered.get(domain_hash).unwrap_or(false);

        let name = names.get(domain_hash).unwrap_or(String::from_str(&env, ""));
        let owner = owners.get(domain_hash).unwrap_or_else(|| {
            // Panic for unregistered domains
            panic!("Domain not registered")
        });

        (name, owner, is_registered)
    }
}
