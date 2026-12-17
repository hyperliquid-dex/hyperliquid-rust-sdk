use std::collections::HashMap;

use serde::Deserialize;

use alloy::primitives::Address;

use crate::{
    info::{
        AssetPosition, BorrowLendTokenState, FollowerState, Level, MarginSummary, PortfolioEntry,
        UserRoleData, VaultLeaderCommissionInfo, VaultRelationship,
    },
    DailyUserVlm, Delta, FeeSchedule, Leverage, OrderInfo, Referrer, ReferrerState,
    UserTokenBalance,
};

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UserStateResponse {
    pub asset_positions: Vec<AssetPosition>,
    pub cross_margin_summary: MarginSummary,
    pub margin_summary: MarginSummary,
    pub withdrawable: String,
}

#[derive(Deserialize, Debug)]
pub struct UserTokenBalanceResponse {
    pub balances: Vec<UserTokenBalance>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UserFeesResponse {
    pub active_referral_discount: String,
    pub daily_user_vlm: Vec<DailyUserVlm>,
    pub fee_schedule: FeeSchedule,
    pub user_add_rate: String,
    pub user_cross_rate: String,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct OpenOrdersResponse {
    pub coin: String,
    pub limit_px: String,
    pub oid: u64,
    pub side: String,
    pub sz: String,
    pub timestamp: u64,
    pub cloid: Option<String>,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UserFillsResponse {
    pub closed_pnl: String,
    pub coin: String,
    pub crossed: bool,
    pub dir: String,
    pub hash: String,
    pub oid: u64,
    pub px: String,
    pub side: String,
    pub start_position: String,
    pub sz: String,
    pub time: u64,
    pub fee: String,
    pub tid: u64,
    pub fee_token: String,
    pub twap_id: Option<u64>,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FundingHistoryResponse {
    pub coin: String,
    pub funding_rate: String,
    pub premium: String,
    pub time: u64,
}

#[derive(Deserialize, Debug)]
pub struct UserFundingResponse {
    pub time: u64,
    pub hash: String,
    pub delta: Delta,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct L2SnapshotResponse {
    pub coin: String,
    pub levels: Vec<Vec<Level>>,
    pub time: u64,
}

#[derive(serde::Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RecentTradesResponse {
    pub coin: String,
    pub side: String,
    pub px: String,
    pub sz: String,
    pub time: u64,
    pub hash: String,
}

#[derive(serde::Deserialize, Debug)]
pub struct CandlesSnapshotResponse {
    #[serde(rename = "t")]
    pub time_open: u64,
    #[serde(rename = "T")]
    pub time_close: u64,
    #[serde(rename = "s")]
    pub coin: String,
    #[serde(rename = "i")]
    pub candle_interval: String,
    #[serde(rename = "o")]
    pub open: String,
    #[serde(rename = "c")]
    pub close: String,
    #[serde(rename = "h")]
    pub high: String,
    #[serde(rename = "l")]
    pub low: String,
    #[serde(rename = "v")]
    pub vlm: String,
    #[serde(rename = "n")]
    pub num_trades: u64,
}

#[derive(Deserialize, Debug)]
pub struct OrderStatusResponse {
    pub status: String,
    /// `None` if the order is not found
    #[serde(default)]
    pub order: Option<OrderInfo>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ReferralResponse {
    pub referred_by: Option<Referrer>,
    pub cum_vlm: String,
    pub unclaimed_rewards: String,
    pub claimed_rewards: String,
    pub referrer_state: ReferrerState,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ActiveAssetDataResponse {
    pub user: Address,
    pub coin: String,
    pub leverage: Leverage,
    pub max_trade_szs: Vec<String>,
    pub available_to_trade: Vec<String>,
    pub mark_px: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FrontendOpenOrdersResponse {
    pub coin: String,
    pub limit_px: String,
    pub oid: u64,
    pub side: String,
    pub sz: String,
    pub timestamp: u64,
    pub cloid: Option<String>,
    pub order_type: String,
    pub orig_sz: String,
    pub trigger_px: Option<String>,
    pub is_position_tpsl: bool,
    pub reduce_only: bool,
    pub tif: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PortfolioResponse {
    pub day: Vec<PortfolioEntry>,
    pub week: Vec<PortfolioEntry>,
    pub month: Vec<PortfolioEntry>,
    pub all_time: Vec<PortfolioEntry>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UserRoleResponse {
    pub role: String,
    pub data: Option<UserRoleData>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UserRateLimitResponse {
    pub cum_vlm: String,
    pub n_requests_used: u64,
    pub n_requests_cap: u64,
    pub n_requests_surplus: i64,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SubAccountResponse {
    pub name: String,
    pub sub_account_user: Address,
    pub clearinghouse_state: UserStateResponse,
    pub spot_state: Option<UserTokenBalanceResponse>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VaultDetailsResponse {
    pub name: String,
    pub vault_address: Address,
    pub leader: Address,
    pub description: String,
    pub portfolio: Vec<(f64, f64)>,
    pub apr: f64,
    pub follower_state: Option<FollowerState>,
    pub leader_fraction: f64,
    pub leader_commission: Option<VaultLeaderCommissionInfo>,
    pub max_distributable: String,
    pub is_closed: bool,
    pub allow_deposits: bool,
    pub relationship: Option<VaultRelationship>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UserVaultEquityResponse {
    pub vault_address: Address,
    pub equity: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct MaxBuilderFeeResponse {
    pub max_fee: u64,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DelegationResponse {
    pub validator: Address,
    pub amount: String,
    pub locked_until_timestamp: Option<u64>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DelegatorSummaryResponse {
    pub delegated: String,
    pub undelegated: String,
    pub total_pending_withdrawal: String,
    pub n_pending_withdrawals: u32,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DelegatorHistoryEntry {
    pub time: u64,
    pub hash: String,
    pub delta: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DelegatorRewardsEntry {
    pub time: u64,
    pub source: String,
    pub total_amount: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BorrowLendUserStateResponse {
    pub token_to_state: HashMap<String, BorrowLendTokenState>,
    pub health: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BorrowLendReserveStateResponse {
    pub token: u32,
    pub borrow_rate: String,
    pub supply_rate: String,
    pub utilization: String,
    pub total_supplied: String,
    pub total_borrowed: String,
    pub oracle_px: String,
    pub ltv: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AlignedQuoteTokenInfoResponse {
    pub is_aligned: bool,
    pub first_aligned_time: Option<u64>,
    pub minted_supply: String,
    pub daily_amounts_owed: Vec<String>,
    pub predicted_rate: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PerpDex {
    pub name: String,
    pub full_name: String,
    pub deployer: Address,
    pub mark_oracle: String,
    pub fee_recipient: Option<Address>,
    pub streaming_perp_oi_cap: Option<String>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UserNonFundingLedgerUpdate {
    pub time: u64,
    pub hash: String,
    pub delta: LedgerUpdateDelta,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum LedgerUpdateDelta {
    Deposit(DepositDelta),
    Withdraw(WithdrawDelta),
    InternalTransfer(InternalTransferDelta),
    SubAccountTransfer(SubAccountTransferDelta),
    AccountClassTransfer(AccountClassTransferDelta),
    SpotTransfer(SpotTransferDelta),
    VaultCreate(VaultCreateDelta),
    VaultDistribution(VaultDistributionDelta),
    VaultDeposit(VaultDepositDelta),
    VaultWithdraw(VaultWithdrawDelta),
    RewardsClaimDelta(RewardsClaimDelta),
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DepositDelta {
    pub usdc: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct WithdrawDelta {
    pub usdc: String,
    pub nonce: u64,
    pub fee: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InternalTransferDelta {
    pub usdc: String,
    pub user: Address,
    pub destination: Address,
    pub fee: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SubAccountTransferDelta {
    pub usdc: String,
    pub user: Address,
    pub destination: Address,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AccountClassTransferDelta {
    pub usdc: String,
    pub to_perp: bool,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SpotTransferDelta {
    pub token: String,
    pub amount: String,
    pub usdc_value: String,
    pub user: Address,
    pub destination: Address,
    pub fee: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VaultCreateDelta {
    pub vault: Address,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VaultDistributionDelta {
    pub vault: Address,
    pub usdc: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VaultDepositDelta {
    pub vault: Address,
    pub usdc: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VaultWithdrawDelta {
    pub vault: Address,
    pub usdc: String,
    pub requested_usd: String,
    pub commission: String,
    pub closing_cost: String,
    pub basis: String,
    pub net_withdrawn_usd: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RewardsClaimDelta {
    pub amount: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PredictedFunding {
    pub coin: String,
    pub venue: String,
    pub predicted_funding: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PerpDeployAuctionStatusResponse {
    pub start_time: u64,
    pub duration: u64,
    pub start_gas: String,
    pub end_gas: String,
    pub current_gas: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PerpDexLimitsResponse {
    pub total_oi_cap: String,
    pub per_asset_oi_cap: String,
    pub max_transfer: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PerpDexStatusResponse {
    pub total_net_deposit: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AllPerpMetasResponse {
    pub dex: String,
    pub universe: Vec<crate::meta::AssetMeta>,
    pub asset_ctxs: Vec<crate::meta::AssetContext>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SpotDeployStateResponse {
    pub states: Vec<SpotDeployTokenState>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SpotDeployTokenState {
    pub token: u32,
    pub spec: SpotDeploySpec,
    pub genesis_balances: Vec<GenesisBalance>,
    pub gas_auction: Option<GasAuction>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SpotDeploySpec {
    pub name: String,
    pub sz_decimals: u8,
    pub wei_decimals: u8,
    pub max_supply: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GenesisBalance {
    pub user: Address,
    pub balance: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct GasAuction {
    pub start_time: u64,
    pub end_time: u64,
    pub start_gas: String,
    pub end_gas: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SpotPairDeployAuctionStatusResponse {
    pub start_time: u64,
    pub duration: u64,
    pub start_gas: String,
    pub end_gas: String,
    pub current_gas: String,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TokenDetailsResponse {
    pub name: String,
    pub token_id: String,
    pub index: u32,
    pub sz_decimals: u8,
    pub wei_decimals: u8,
    pub total_supply: String,
    pub circulating_supply: String,
    pub mark_px: String,
    pub mid_px: Option<String>,
    pub genesis_balances: Vec<GenesisBalance>,
    pub deployer: Address,
    pub deploy_time: u64,
    pub deploy_gas: String,
    pub seeded_usdc: String,
    pub full_name: Option<String>,
}
