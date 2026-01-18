# Steps to test

1. Build the contract
2. Upload the contract and initialise it. Sample command:

```shell
near transaction construct-transaction stevekok.testnet test-180126-01.stevekok.testnet add-action create-account add-action transfer '5 NEAR' add-action deploy-contract use-file target/near/dew_programmatic_update_poc.wasm with-init-call new json-args {} prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' skip network-config testnet sign-with-keychain send
```

3. Register some user

```shell
near contract call-function as-transaction test-180126-01.stevekok.testnet register_user json-args '{"user":"alice.testnet"}' prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send

near contract call-function as-transaction test-180126-01.stevekok.testnet register_user json-args '{"user":"bob.testnet"}' prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```

4. Check to make sure user is registered.

```shell
near contract call-function as-transaction test-180126-01.stevekok.testnet get_users json-args {} prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```

5. Search the `lib.rs` for `V1` and comment / uncomment code according to instruction. Switch the lib.rs to V2.
6. Build the contract another time, write down the bs58 code hash on a paper.
7. Call the `upload_contract` method to submit the new contract. Sample command:

```shell
near contract call-function as-transaction test-180126-01.stevekok.testnet upload_contract file-args target/near/dew_programmatic_update_poc.wasm prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```

6. Make sure the returned value from function call of above step is same with the bs58 code hash written down on paper.
7. Call the `policy_proposal` method to stimulate a voting process. In real life it should be multisig. Sample command:

```shell
near contract call-function as-transaction test-180126-01.stevekok.testnet policy_proposal json-args '{"policy_id":"deploy_uploaded_contract","args":"nG9YaVmtGJWc2kt7gdZKPjuRUKxGpvUeDi5W5FHFvXd"}' prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```

8. Check to make sure registered user is not lost.

```shell
near contract call-function as-transaction test-180126-01.stevekok.testnet get_users json-args {} prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```

9. Register 2 more users

```shell
near contract call-function as-transaction test-180126-01.stevekok.testnet register_user json-args '{"user":"charlie.testnet"}' prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send

near contract call-function as-transaction test-180126-01.stevekok.testnet register_user json-args '{"user":"dave.testnet"}' prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```

10. Check again to make sure the registered users is funcioning properly

```shell
near contract call-function as-transaction test-180126-01.stevekok.testnet get_users json-args {} prepaid-gas '100.0 Tgas' attached-deposit '0 NEAR' sign-as stevekok.testnet network-config testnet sign-with-keychain send
```
