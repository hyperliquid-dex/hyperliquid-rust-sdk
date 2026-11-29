use std::time::Duration;

use alloy::signers::local::PrivateKeySigner;
use hyperliquid_rust_sdk::{
    BaseUrl, BuilderInfo, ExchangeClient, ExchangeResponseStatus, MarketCloseParams,
    MarketOrderParams,
};
use serde_json::{json, Value};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    net::TcpListener,
    time::timeout,
};

// Serve one request and return its JSON body for the caller to inspect.
async fn reply(listener: &TcpListener, path: &str, response: Value) -> Value {
    let (socket, _) = listener.accept().await.unwrap();
    let mut stream = BufReader::new(socket);
    let mut line = String::new();
    stream.read_line(&mut line).await.unwrap();
    assert_eq!(line.trim_end(), format!("POST {path} HTTP/1.1"));
    let mut length = None;
    loop {
        line.clear();
        assert_ne!(stream.read_line(&mut line).await.unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        if let Some((key, value)) = line.split_once(':') {
            if key.eq_ignore_ascii_case("content-length") {
                length = Some(value.trim().parse::<usize>().unwrap());
            }
        }
    }
    let mut body = vec![0; length.unwrap()];
    stream.read_exact(&mut body).await.unwrap();
    let response = response.to_string();
    let reply = format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}",
        response.len()
    );
    stream.get_mut().write_all(reply.as_bytes()).await.unwrap();
    serde_json::from_slice(&body).unwrap()
}

async fn local_node(listener: TcpListener) {
    let meta = json!({"universe": [{"name": "ETH", "szDecimals": 3, "maxLeverage": 20}]});
    let mids = json!({"ETH": "1000"});
    let margin = json!({"accountValue": "100", "totalMarginUsed": "5", "totalNtlPos": "1000", "totalRawUsd": "100"});
    let state = json!({"assetPositions": [{"type": "oneWay", "position": {
        "coin": "ETH", "szi": "2", "leverage": {"type": "cross", "value": 2},
        "marginUsed": "5", "positionValue": "2000", "returnOnEquity": "0", "unrealizedPnl": "0",
        "maxLeverage": 20, "cumFunding": {"allTime": "0", "sinceOpen": "0", "sinceChange": "0"}
    }}], "marginSummary": margin, "crossMarginSummary": margin, "withdrawable": "95"});
    let ok = json!({"status": "ok", "response": {"type": "order"}});

    // Initial metadata, followed by the queries for each of the three orders.
    for (kind, response) in [
        ("meta", meta.clone()),
        ("spotMeta", json!({"tokens": [], "universe": []})),
    ] {
        assert_eq!(reply(&listener, "/info", response).await["type"], kind);
    }
    for (queries, price, reduce_only) in [
        (
            vec![("meta", meta.clone()), ("allMids", mids.clone())],
            "1050",
            false,
        ),
        (vec![("meta", meta.clone())], "2100", false),
        (
            vec![
                ("clearinghouseState", state),
                ("meta", meta),
                ("allMids", mids),
            ],
            "950",
            true,
        ),
    ] {
        for (kind, response) in queries {
            assert_eq!(reply(&listener, "/info", response).await["type"], kind);
        }
        let payload = reply(&listener, "/exchange", ok.clone()).await;
        let order = &payload["action"]["orders"][0];
        assert_eq!(order["p"], price);
        assert_eq!(order["r"], reduce_only);
    }
}

#[tokio::test]
async fn market_orders_query_the_configured_local_node() {
    let listener = TcpListener::bind(("127.0.0.1", 3001)).await.unwrap();
    let orders = async {
        let client = ExchangeClient::new(
            None,
            PrivateKeySigner::random(),
            Some(BaseUrl::Localhost),
            None,
            None,
        )
        .await
        .unwrap();
        let params = MarketOrderParams {
            asset: "ETH",
            is_buy: true,
            sz: 1.0,
            px: None,
            slippage: None,
            cloid: None,
            wallet: None,
        };
        assert!(matches!(
            client
                .market_open(MarketOrderParams { ..params })
                .await
                .unwrap(),
            ExchangeResponseStatus::Ok(_)
        ));
        let builder = BuilderInfo {
            builder: client.wallet.address().to_string(),
            fee: 1,
        };
        assert!(matches!(
            client
                .market_open_with_builder(
                    MarketOrderParams {
                        px: Some(2000.0),
                        ..params
                    },
                    builder
                )
                .await
                .unwrap(),
            ExchangeResponseStatus::Ok(_)
        ));
        let close = MarketCloseParams {
            asset: "ETH",
            sz: None,
            px: None,
            slippage: None,
            cloid: None,
            wallet: None,
        };
        assert!(matches!(
            client.market_close(close).await.unwrap(),
            ExchangeResponseStatus::Ok(_)
        ));
    };
    timeout(Duration::from_secs(10), async {
        tokio::join!(local_node(listener), orders)
    })
    .await
    .expect("local node did not receive the expected requests");
}
