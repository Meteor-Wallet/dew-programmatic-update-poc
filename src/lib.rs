// Find NEAR documentation at https://docs.near.org
use near_sdk::borsh::BorshSerialize;
use near_sdk::serde_json::json;
use near_sdk::store::LazyOption;
use near_sdk::{
    env, near, AccountId, BorshStorageKey, Gas, NearToken, PanicOnDefault, Promise, PromiseOrValue,
};

// Define the contract structure
#[near(contract_state)]
#[derive(PanicOnDefault)] // The contract is required to be initialized with `#[init]` functions
pub struct Contract {
    users: Vec<AccountId>, // V1
    // users: near_sdk::store::IterableSet<AccountId>, // V2
    contract_wasm: LazyOption<Vec<u8>>,
    contract_code_hash: Option<String>,
}

// Comment out for V1, uncomment for V2
// #[derive(near_sdk::borsh::BorshDeserialize)]
// pub struct ContractV1 {
//     users: Vec<AccountId>,
//     contract_wasm: LazyOption<Vec<u8>>,
//     contract_code_hash: Option<String>,
// }

#[derive(BorshStorageKey, BorshSerialize)]
enum StorageKey {
    ContractWasm,
    // Comment out for V1, uncomment for V2
    // Users,
}

// Implement the contract functions
#[near]
impl Contract {
    // A function to mimic current dew architecture, for simple demonstration, always return true
    fn internal_is_owner(account_id: &AccountId) -> bool {
        let _ = account_id;
        true
    }

    pub fn register_user(&mut self, user: AccountId) {
        self.users.push(user); // V1

        // self.users.insert(user); // V2
    }

    pub fn get_users(&mut self) -> Vec<AccountId> {
        self.users.clone() // V1

        // self.users.iter().cloned().collect() // V2
    }

    pub fn upload_contract(&mut self) -> String {
        // Because uploading new contract code will cause the contract storage size to increase, we need to
        // only let owner to upload
        assert!(
            Self::internal_is_owner(&env::predecessor_account_id()),
            "Only the contract owner can upload new contract code"
        );

        // Ensure previous contract code is deleted before uploading new code
        assert!(
            self.contract_code_hash.is_none(),
            "Previous contract code is not deleted yet"
        );

        // store the code into contract_wasm
        let code = env::input().expect("Error: No input");
        self.contract_wasm.set(Some(code.clone()));

        // store the code hash into contract_code_hash
        let hash = bs58::encode(env::sha256(&code)).into_string();
        self.contract_code_hash = Some(hash.clone());

        hash
    }

    // For demonstration, it only demonstrate one user to pass vote
    // For real world use case, need multisig
    pub fn policy_proposal(&mut self, policy_id: String, args: String) -> PromiseOrValue<()> {
        assert!(
            Self::internal_is_owner(&env::predecessor_account_id()),
            "Only the contract owner can upload new contract code"
        );

        match policy_id.as_str() {
            "delete_uploaded_contract" => {
                let code_hash = args;

                assert!(
                    self.contract_code_hash.is_some(),
                    "No uploaded contract code to delete"
                );

                assert_eq!(
                    self.contract_code_hash.as_ref().unwrap(),
                    &code_hash,
                    "Uploaded contract code hash does not match"
                );

                // delete the uploaded contract code
                self.contract_wasm.set(None);
                self.contract_code_hash = None;

                PromiseOrValue::Value(())
            }
            "deploy_uploaded_contract" => {
                let code_hash = args;

                assert!(
                    self.contract_code_hash.is_some(),
                    "No uploaded contract code to deploy"
                );

                assert_eq!(
                    self.contract_code_hash.as_ref().unwrap(),
                    &code_hash,
                    "Uploaded contract code hash does not match"
                );

                let code = self.contract_wasm.get().clone().unwrap();

                // deploy the uploaded contract code
                let promise = Promise::new(env::current_account_id())
                    .deploy_contract(code)
                    .function_call(
                        "migrate".to_string(),
                        json!({}).to_string().into_bytes(),
                        NearToken::from_near(0),
                        Gas::from_tgas(20),
                    )
                    .as_return();

                PromiseOrValue::Promise(promise)
            }
            _ => panic!("Unsupported policy id"),
        }
    }

    #[init]
    pub fn new() -> Self {
        Self {
            users: Vec::new(), // V1
            // users: near_sdk::store::IterableSet::new(StorageKey::Users), // V2
            contract_wasm: LazyOption::new(StorageKey::ContractWasm, None),
            contract_code_hash: None,
        }
    }

    #[private]
    #[init(ignore_state)]
    pub fn migrate() -> Self {
        let old_contract: Contract = env::state_read().expect("read state failed"); // V1

        // let old_contract: ContractV1 = env::state_read().expect("read state failed"); // V2

        let mut new_contract: Contract = Contract {
            users: old_contract.users, // V1
            // users: near_sdk::store::IterableSet::new(StorageKey::Users), // V2
            contract_wasm: old_contract.contract_wasm,
            contract_code_hash: old_contract.contract_code_hash,
        };

        // Comment out for V1, uncomment for V2
        // old_contract.users.into_iter().for_each(|user| {
        //     new_contract.users.insert(user);
        // });

        new_contract.contract_wasm.set(None);
        new_contract.contract_code_hash = None;

        new_contract
    }
}
