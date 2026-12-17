use std::sync::atomic::{AtomicU64, Ordering};

use chrono::prelude::Utc;
use lazy_static::lazy_static;
use log::info;
use uuid::Uuid;

use crate::consts::*;

fn now_timestamp_ms() -> u64 {
    let now = Utc::now();
    now.timestamp_millis() as u64
}

pub(crate) fn next_nonce() -> u64 {
    let nonce = CUR_NONCE.fetch_add(1, Ordering::Relaxed);
    let now_ms = now_timestamp_ms();
    if nonce > now_ms + 1000 {
        info!("nonce progressed too far ahead {nonce} {now_ms}");
    }
    // more than 300 seconds behind
    if nonce + 300000 < now_ms {
        CUR_NONCE.fetch_max(now_ms + 1, Ordering::Relaxed);
        return now_ms;
    }
    nonce
}

pub(crate) const WIRE_DECIMALS: u8 = 8;

pub(crate) fn float_to_string_for_hashing(x: f64) -> String {
    let mut x = format!("{:.*}", WIRE_DECIMALS.into(), x);
    while x.ends_with('0') {
        x.pop();
    }
    if x.ends_with('.') {
        x.pop();
    }
    if x == "-0" {
        "0".to_string()
    } else {
        x
    }
}

pub(crate) fn uuid_to_hex_string(uuid: Uuid) -> String {
    let hex_string = uuid
        .as_bytes()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<String>>()
        .join("");
    format!("0x{hex_string}")
}

pub fn truncate_float(float: f64, decimals: u32, round_up: bool) -> f64 {
    let pow10 = 10i64.pow(decimals) as f64;
    let sign = float.signum();
    let mut abs_truncated = (float.abs() * pow10) as u64;
    if round_up {
        abs_truncated += 1;
    }
    sign * abs_truncated as f64 / pow10
}

pub fn bps_diff(x: f64, y: f64) -> u16 {
    if x.abs() < EPSILON {
        INF_BPS
    } else {
        (((y - x).abs() / (x)) * 10_000.0) as u16
    }
}

#[derive(Copy, Clone)]
pub enum BaseUrl {
    Localhost,
    Testnet,
    Mainnet,
}

impl BaseUrl {
    pub(crate) fn get_url(&self) -> String {
        match self {
            BaseUrl::Localhost => LOCAL_API_URL.to_string(),
            BaseUrl::Mainnet => MAINNET_API_URL.to_string(),
            BaseUrl::Testnet => TESTNET_API_URL.to_string(),
        }
    }
}

lazy_static! {
    static ref CUR_NONCE: AtomicU64 = AtomicU64::new(now_timestamp_ms());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_to_string_for_hashing_test() {
        assert_eq!(float_to_string_for_hashing(0.), "0".to_string());
        assert_eq!(float_to_string_for_hashing(-0.), "0".to_string());
        assert_eq!(float_to_string_for_hashing(-0.0000), "0".to_string());
        assert_eq!(
            float_to_string_for_hashing(0.00076000),
            "0.00076".to_string()
        );
        assert_eq!(
            float_to_string_for_hashing(0.00000001),
            "0.00000001".to_string()
        );
        assert_eq!(
            float_to_string_for_hashing(0.12345678),
            "0.12345678".to_string()
        );
        assert_eq!(
            float_to_string_for_hashing(87654321.12345678),
            "87654321.12345678".to_string()
        );
        assert_eq!(
            float_to_string_for_hashing(987654321.00000000),
            "987654321".to_string()
        );
        assert_eq!(
            float_to_string_for_hashing(87654321.1234),
            "87654321.1234".to_string()
        );
        assert_eq!(float_to_string_for_hashing(0.000760), "0.00076".to_string());
        assert_eq!(float_to_string_for_hashing(0.00076), "0.00076".to_string());
        assert_eq!(
            float_to_string_for_hashing(987654321.0),
            "987654321".to_string()
        );
        assert_eq!(
            float_to_string_for_hashing(987654321.),
            "987654321".to_string()
        );
    }

    #[test]
    fn truncate_float_negative_values() {
        // Regression: negatives previously cast to u64 and became 0.0
        assert_eq!(truncate_float(-123.456, 2, false), -123.45);
        assert_eq!(truncate_float(-99.999, 2, false), -99.99);
        assert_eq!(truncate_float(-0.001, 4, false), -0.001);
        assert_eq!(truncate_float(-0.00000001, 8, false), -0.00000001);
        // decimals = 0
        assert_eq!(truncate_float(-5.9, 0, false), -5.0);
    }

    #[test]
    fn truncate_float_positive_unchanged() {
        // Positive path must be byte-identical to the original implementation
        assert_eq!(truncate_float(123.456, 2, false), 123.45);
        assert_eq!(truncate_float(99.999, 2, false), 99.99);
        assert_eq!(truncate_float(0.00000001, 8, false), 0.00000001);
        assert_eq!(truncate_float(0.0, 2, false), 0.0);
    }

    #[test]
    fn truncate_float_round_up_both_signs() {
        // round_up grows magnitude (away from zero) for both signs
        assert_eq!(truncate_float(123.456, 2, true), 123.46);
        assert_eq!(truncate_float(-123.456, 2, true), -123.46);
        assert_eq!(truncate_float(-5.9, 0, true), -6.0);
    }

    #[test]
    fn truncate_float_zero_edges() {
        // 0.0 and -0.0 both compare equal to 0.0
        assert_eq!(truncate_float(0.0, 2, false), 0.0);
        assert_eq!(truncate_float(-0.0, 2, false), 0.0);
    }

    #[test]
    fn truncate_float_nan_propagates() {
        // NaN input yields NaN (previous impl silently returned 0.0)
        assert!(truncate_float(f64::NAN, 2, false).is_nan());
    }

    #[test]
    fn truncate_float_antisymmetry_property() {
        // Invariant: truncate(-x) == -truncate(x) for finite x, across
        // many magnitudes, decimals, and the round_up flag.
        for xi in 1..=2000u32 {
            let x = f64::from(xi) * 0.0137;
            for d in 0..=8u32 {
                for round_up in [false, true] {
                    let neg = truncate_float(-x, d, round_up);
                    let pos = -truncate_float(x, d, round_up);
                    assert!(
                        (neg - pos).abs() < 1e-12,
                        "antisymmetry broke: x={x} d={d} round_up={round_up} neg={neg} pos={pos}"
                    );
                }
            }
        }
    }
}
