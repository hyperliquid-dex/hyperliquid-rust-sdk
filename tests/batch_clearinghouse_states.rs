//! Integration test: user_states() calls the server's batchClearinghouseStates endpoint.
//!
//! This is a single POST to /info with type "batchClearinghouseStates" and a "users" array.
//! It is NOT a client-side wrapper that calls clearinghouseState N times.
//!
//! Run with: HYPERLIQUID_TEST_LIVE=1 cargo test test_batch_clearinghouse_states_live --test batch_clearinghouse_states -- --ignored

use alloy::primitives::Address;
use hyperliquid_rust_sdk::{BaseUrl, InfoClient};

#[tokio::test]
#[ignore = "hits live API; run with HYPERLIQUID_TEST_LIVE=1 cargo test --test batch_clearinghouse_states -- --ignored"]
async fn test_batch_clearinghouse_states_live() {
    if std::env::var("HYPERLIQUID_TEST_LIVE").ok().as_deref() != Some("1") {
        eprintln!("Skipping live test (set HYPERLIQUID_TEST_LIVE=1 to run)");
        return;
    }
    let client = InfoClient::new(None, Some(BaseUrl::Mainnet))
        .await
        .expect("InfoClient::new");
    let addrs: Vec<Address> = vec![
        "0x31ca8395cf837de08b24da3f660e77761dfb974b"
            .parse()
            .unwrap(),
        "0x2ba553d9f990a3b66b03b2dc0d030dfc1c061036"
            .parse()
            .unwrap(),
    ];
    let states = client
        .user_states(addrs.clone())
        .await
        .expect("user_states (batch endpoint)");
    assert_eq!(
        states.len(),
        addrs.len(),
        "batch endpoint returns one clearinghouse state per user in request order"
    );
    for (i, state) in states.iter().enumerate() {
        let account_value = state
            .margin_summary
            .account_value
            .parse::<f64>()
            .expect("account_value should parse as f64");
        assert!(
            account_value >= 0.0,
            "user {} has valid margin_summary",
            i
        );
    }
}
