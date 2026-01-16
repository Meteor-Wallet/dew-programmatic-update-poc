# Steps to test

1. Build the contract
2. Upload the contract and initialise it. Sample command:

```shell
near transaction construct-transaction stevekok.testnet test-160126-01.stevekok.testnet add-action create-account add-action transfer '5 NEAR' add-action deploy-contract use-file target/near/dew_programmatic_update_poc.wasm with-init-call new json-args {} prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' skip network-config testnet sign-with-keychain send
```

3. Uncomment this block of code.

```rust
// pub fn proof_of_upgraded(&self) -> String {
//     "Contract Upgraded Successfully".to_string()
// }
```

4. Build the contract another time, write down the bs58 code hash on a paper.
5. Call the `upload_contract` method to submit the new contract. Sample command:

```shell
near contract call-function as-transaction test-160126-01.testnet upload_contract file-args target/near/dew_programmatic_update_poc.wasm prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```

6. Make sure the returned value from function call of above step is same with the bs58 code hash written down on paper.
7. Call the `policy_proposal` method to stimulate a voting process. In real life it should be multisig. Sample command:

```shell
near contract call-function as-transaction test-160126-01.stevekok.testnet policy_proposal json-args '{"policy_id":"deploy_uploaded_contract","args":"6xNLJW75kvWjg8aBas5VYmb9mxEFF4kM1o5LAqxXQLDE"}' prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```
