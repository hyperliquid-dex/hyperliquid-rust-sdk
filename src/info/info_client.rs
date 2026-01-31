use std::collections::HashMap;

use alloy::primitives::Address;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc::UnboundedSender;

use crate::{
    info::{
        ActiveAssetDataResponse, AlignedQuoteTokenInfoResponse, AllPerpMetasResponse,
        BorrowLendReserveStateResponse, BorrowLendUserStateResponse, CandlesSnapshotResponse,
        DelegationResponse, DelegatorHistoryEntry, DelegatorRewardsEntry, DelegatorSummaryResponse,
        FrontendOpenOrdersResponse, FundingHistoryResponse, L2SnapshotResponse,
        MaxBuilderFeeResponse, OpenOrdersResponse, OrderInfo, PerpDeployAuctionStatusResponse,
        PerpDex, PerpDexLimitsResponse, PerpDexStatusResponse, PortfolioResponse, PredictedFunding,
        RecentTradesResponse, SpotDeployStateResponse, SpotPairDeployAuctionStatusResponse,
        SubAccountResponse, TokenDetailsResponse, UserFillsResponse, UserNonFundingLedgerUpdate,
        UserRateLimitResponse, UserRoleResponse, UserStateResponse, UserVaultEquityResponse,
        VaultDetailsResponse,
    },
    meta::{AssetContext, Meta, SpotMeta, SpotMetaAndAssetCtxs},
    prelude::*,
    req::HttpClient,
    ws::{Subscription, WsManager},
    BaseUrl, Error, Message, OrderStatusResponse, ReferralResponse, UserFeesResponse,
    UserFundingResponse, UserTokenBalanceResponse,
};

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CandleSnapshotRequest {
    coin: String,
    interval: String,
    start_time: u64,
    end_time: u64,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(tag = "type")]
#[serde(rename_all = "camelCase")]
pub enum InfoRequest {
    #[serde(rename = "clearinghouseState")]
    UserState {
        user: Address,
    },
    #[serde(rename = "batchClearinghouseStates")]
    UserStates {
        users: Vec<Address>,
    },
    #[serde(rename = "spotClearinghouseState")]
    UserTokenBalances {
        user: Address,
    },
    UserFees {
        user: Address,
    },
    OpenOrders {
        user: Address,
    },
    OrderStatus {
        user: Address,
        oid: u64,
    },
    Meta,
    MetaAndAssetCtxs,
    SpotMeta,
    SpotMetaAndAssetCtxs,
    AllMids,
    UserFills {
        user: Address,
    },
    #[serde(rename_all = "camelCase")]
    FundingHistory {
        coin: String,
        start_time: u64,
        end_time: Option<u64>,
    },
    #[serde(rename_all = "camelCase")]
    UserFunding {
        user: Address,
        start_time: u64,
        end_time: Option<u64>,
    },
    L2Book {
        coin: String,
    },
    RecentTrades {
        coin: String,
    },
    #[serde(rename_all = "camelCase")]
    CandleSnapshot {
        req: CandleSnapshotRequest,
    },
    Referral {
        user: Address,
    },
    HistoricalOrders {
        user: Address,
    },
    ActiveAssetData {
        user: Address,
        coin: String,
    },
    FrontendOpenOrders {
        user: Address,
    },
    #[serde(rename_all = "camelCase")]
    UserFillsByTime {
        user: Address,
        start_time: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        end_time: Option<u64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        aggregate_by_time: Option<bool>,
    },
    UserTwapSliceFills {
        user: Address,
    },
    Portfolio {
        user: Address,
    },
    UserRole {
        user: Address,
    },
    UserRateLimit {
        user: Address,
    },
    SubAccounts {
        user: Address,
    },
    #[serde(rename_all = "camelCase")]
    VaultDetails {
        vault_address: Address,
        #[serde(skip_serializing_if = "Option::is_none")]
        user: Option<Address>,
    },
    UserVaultEquities {
        user: Address,
    },
    MaxBuilderFee {
        user: Address,
        builder: Address,
    },
    Delegations {
        user: Address,
    },
    DelegatorSummary {
        user: Address,
    },
    DelegatorHistory {
        user: Address,
    },
    DelegatorRewards {
        user: Address,
    },
    BorrowLendUserState {
        user: Address,
    },
    BorrowLendReserveState {
        token: u32,
    },
    AllBorrowLendReserveStates,
    UserDexAbstraction {
        user: Address,
    },
    AlignedQuoteTokenInfo {
        token: u32,
    },
    PerpDexs,
    #[serde(rename_all = "camelCase")]
    UserNonFundingLedgerUpdates {
        user: Address,
        start_time: u64,
        #[serde(skip_serializing_if = "Option::is_none")]
        end_time: Option<u64>,
    },
    PredictedFundings,
    #[serde(rename_all = "camelCase")]
    PerpsAtOpenInterestCap {
        #[serde(skip_serializing_if = "Option::is_none")]
        dex: Option<String>,
    },
    PerpDeployAuctionStatus,
    #[serde(rename_all = "camelCase")]
    PerpDexLimits {
        dex: String,
    },
    #[serde(rename_all = "camelCase")]
    PerpDexStatus {
        #[serde(skip_serializing_if = "Option::is_none")]
        dex: Option<String>,
    },
    AllPerpMetas,
    SpotDeployState {
        user: Address,
    },
    SpotPairDeployAuctionStatus,
    #[serde(rename_all = "camelCase")]
    TokenDetails {
        token_id: String,
    },
}

#[derive(Debug)]
pub struct InfoClient {
    pub http_client: HttpClient,
    pub(crate) ws_manager: Option<WsManager>,
    reconnect: bool,
}

impl InfoClient {
    pub async fn new(client: Option<Client>, base_url: Option<BaseUrl>) -> Result<InfoClient> {
        Self::new_internal(client, base_url, false).await
    }

    pub async fn with_reconnect(
        client: Option<Client>,
        base_url: Option<BaseUrl>,
    ) -> Result<InfoClient> {
        Self::new_internal(client, base_url, true).await
    }

    async fn new_internal(
        client: Option<Client>,
        base_url: Option<BaseUrl>,
        reconnect: bool,
    ) -> Result<InfoClient> {
        let client = client.unwrap_or_default();
        let base_url = base_url.unwrap_or(BaseUrl::Mainnet).get_url();

        Ok(InfoClient {
            http_client: HttpClient { client, base_url },
            ws_manager: None,
            reconnect,
        })
    }

    pub async fn subscribe(
        &mut self,
        subscription: Subscription,
        sender_channel: UnboundedSender<Message>,
    ) -> Result<u32> {
        if self.ws_manager.is_none() {
            let ws_manager = WsManager::new(
                format!("ws{}/ws", &self.http_client.base_url[4..]),
                self.reconnect,
            )
            .await?;
            self.ws_manager = Some(ws_manager);
        }

        let identifier =
            serde_json::to_string(&subscription).map_err(|e| Error::JsonParse(e.to_string()))?;

        self.ws_manager
            .as_mut()
            .ok_or(Error::WsManagerNotFound)?
            .add_subscription(identifier, sender_channel)
            .await
    }

    pub async fn unsubscribe(&mut self, subscription_id: u32) -> Result<()> {
        if self.ws_manager.is_none() {
            let ws_manager = WsManager::new(
                format!("ws{}/ws", &self.http_client.base_url[4..]),
                self.reconnect,
            )
            .await?;
            self.ws_manager = Some(ws_manager);
        }

        self.ws_manager
            .as_mut()
            .ok_or(Error::WsManagerNotFound)?
            .remove_subscription(subscription_id)
            .await
    }

    async fn send_info_request<T: for<'a> Deserialize<'a>>(
        &self,
        info_request: InfoRequest,
    ) -> Result<T> {
        let data =
            serde_json::to_string(&info_request).map_err(|e| Error::JsonParse(e.to_string()))?;

        let return_data = self.http_client.post("/info", data).await?;
        serde_json::from_str(&return_data).map_err(|e| Error::JsonParse(e.to_string()))
    }

    pub async fn open_orders(&self, address: Address) -> Result<Vec<OpenOrdersResponse>> {
        let input = InfoRequest::OpenOrders { user: address };
        self.send_info_request(input).await
    }

    pub async fn user_state(&self, address: Address) -> Result<UserStateResponse> {
        let input = InfoRequest::UserState { user: address };
        self.send_info_request(input).await
    }

    pub async fn user_states(&self, addresses: Vec<Address>) -> Result<Vec<UserStateResponse>> {
        let input = InfoRequest::UserStates { users: addresses };
        self.send_info_request(input).await
    }

    pub async fn user_token_balances(&self, address: Address) -> Result<UserTokenBalanceResponse> {
        let input = InfoRequest::UserTokenBalances { user: address };
        self.send_info_request(input).await
    }

    pub async fn user_fees(&self, address: Address) -> Result<UserFeesResponse> {
        let input = InfoRequest::UserFees { user: address };
        self.send_info_request(input).await
    }

    pub async fn meta(&self) -> Result<Meta> {
        let input = InfoRequest::Meta;
        self.send_info_request(input).await
    }

    pub async fn meta_and_asset_contexts(&self) -> Result<(Meta, Vec<AssetContext>)> {
        let input = InfoRequest::MetaAndAssetCtxs;
        self.send_info_request(input).await
    }

    pub async fn spot_meta(&self) -> Result<SpotMeta> {
        let input = InfoRequest::SpotMeta;
        self.send_info_request(input).await
    }

    pub async fn spot_meta_and_asset_contexts(&self) -> Result<Vec<SpotMetaAndAssetCtxs>> {
        let input = InfoRequest::SpotMetaAndAssetCtxs;
        self.send_info_request(input).await
    }

    pub async fn all_mids(&self) -> Result<HashMap<String, String>> {
        let input = InfoRequest::AllMids;
        self.send_info_request(input).await
    }

    pub async fn user_fills(&self, address: Address) -> Result<Vec<UserFillsResponse>> {
        let input = InfoRequest::UserFills { user: address };
        self.send_info_request(input).await
    }

    pub async fn funding_history(
        &self,
        coin: String,
        start_time: u64,
        end_time: Option<u64>,
    ) -> Result<Vec<FundingHistoryResponse>> {
        let input = InfoRequest::FundingHistory {
            coin,
            start_time,
            end_time,
        };
        self.send_info_request(input).await
    }

    pub async fn user_funding_history(
        &self,
        user: Address,
        start_time: u64,
        end_time: Option<u64>,
    ) -> Result<Vec<UserFundingResponse>> {
        let input = InfoRequest::UserFunding {
            user,
            start_time,
            end_time,
        };
        self.send_info_request(input).await
    }

    pub async fn recent_trades(&self, coin: String) -> Result<Vec<RecentTradesResponse>> {
        let input = InfoRequest::RecentTrades { coin };
        self.send_info_request(input).await
    }

    pub async fn l2_snapshot(&self, coin: String) -> Result<L2SnapshotResponse> {
        let input = InfoRequest::L2Book { coin };
        self.send_info_request(input).await
    }

    pub async fn candles_snapshot(
        &self,
        coin: String,
        interval: String,
        start_time: u64,
        end_time: u64,
    ) -> Result<Vec<CandlesSnapshotResponse>> {
        let input = InfoRequest::CandleSnapshot {
            req: CandleSnapshotRequest {
                coin,
                interval,
                start_time,
                end_time,
            },
        };
        self.send_info_request(input).await
    }

    pub async fn query_order_by_oid(
        &self,
        address: Address,
        oid: u64,
    ) -> Result<OrderStatusResponse> {
        let input = InfoRequest::OrderStatus { user: address, oid };
        self.send_info_request(input).await
    }

    pub async fn query_referral_state(&self, address: Address) -> Result<ReferralResponse> {
        let input = InfoRequest::Referral { user: address };
        self.send_info_request(input).await
    }

    pub async fn historical_orders(&self, address: Address) -> Result<Vec<OrderInfo>> {
        let input = InfoRequest::HistoricalOrders { user: address };
        self.send_info_request(input).await
    }

    pub async fn active_asset_data(
        &self,
        user: Address,
        coin: String,
    ) -> Result<ActiveAssetDataResponse> {
        let input = InfoRequest::ActiveAssetData { user, coin };
        self.send_info_request(input).await
    }

    pub async fn frontend_open_orders(
        &self,
        address: Address,
    ) -> Result<Vec<FrontendOpenOrdersResponse>> {
        let input = InfoRequest::FrontendOpenOrders { user: address };
        self.send_info_request(input).await
    }

    pub async fn user_fills_by_time(
        &self,
        user: Address,
        start_time: u64,
        end_time: Option<u64>,
        aggregate_by_time: Option<bool>,
    ) -> Result<Vec<UserFillsResponse>> {
        let input = InfoRequest::UserFillsByTime {
            user,
            start_time,
            end_time,
            aggregate_by_time,
        };
        self.send_info_request(input).await
    }

    pub async fn user_twap_slice_fills(&self, address: Address) -> Result<Vec<UserFillsResponse>> {
        let input = InfoRequest::UserTwapSliceFills { user: address };
        self.send_info_request(input).await
    }

    pub async fn portfolio(&self, address: Address) -> Result<PortfolioResponse> {
        let input = InfoRequest::Portfolio { user: address };
        self.send_info_request(input).await
    }

    pub async fn user_role(&self, address: Address) -> Result<UserRoleResponse> {
        let input = InfoRequest::UserRole { user: address };
        self.send_info_request(input).await
    }

    pub async fn user_rate_limit(&self, address: Address) -> Result<UserRateLimitResponse> {
        let input = InfoRequest::UserRateLimit { user: address };
        self.send_info_request(input).await
    }

    pub async fn sub_accounts(&self, address: Address) -> Result<Vec<SubAccountResponse>> {
        let input = InfoRequest::SubAccounts { user: address };
        self.send_info_request(input).await
    }

    pub async fn vault_details(
        &self,
        vault_address: Address,
        user: Option<Address>,
    ) -> Result<VaultDetailsResponse> {
        let input = InfoRequest::VaultDetails {
            vault_address,
            user,
        };
        self.send_info_request(input).await
    }

    pub async fn user_vault_equities(
        &self,
        address: Address,
    ) -> Result<Vec<UserVaultEquityResponse>> {
        let input = InfoRequest::UserVaultEquities { user: address };
        self.send_info_request(input).await
    }

    pub async fn max_builder_fee(
        &self,
        user: Address,
        builder: Address,
    ) -> Result<MaxBuilderFeeResponse> {
        let input = InfoRequest::MaxBuilderFee { user, builder };
        self.send_info_request(input).await
    }

    pub async fn delegations(&self, address: Address) -> Result<Vec<DelegationResponse>> {
        let input = InfoRequest::Delegations { user: address };
        self.send_info_request(input).await
    }

    pub async fn delegator_summary(&self, address: Address) -> Result<DelegatorSummaryResponse> {
        let input = InfoRequest::DelegatorSummary { user: address };
        self.send_info_request(input).await
    }

    pub async fn delegator_history(&self, address: Address) -> Result<Vec<DelegatorHistoryEntry>> {
        let input = InfoRequest::DelegatorHistory { user: address };
        self.send_info_request(input).await
    }

    pub async fn delegator_rewards(&self, address: Address) -> Result<Vec<DelegatorRewardsEntry>> {
        let input = InfoRequest::DelegatorRewards { user: address };
        self.send_info_request(input).await
    }

    pub async fn borrow_lend_user_state(
        &self,
        address: Address,
    ) -> Result<BorrowLendUserStateResponse> {
        let input = InfoRequest::BorrowLendUserState { user: address };
        self.send_info_request(input).await
    }

    pub async fn borrow_lend_reserve_state(
        &self,
        token: u32,
    ) -> Result<BorrowLendReserveStateResponse> {
        let input = InfoRequest::BorrowLendReserveState { token };
        self.send_info_request(input).await
    }

    pub async fn all_borrow_lend_reserve_states(
        &self,
    ) -> Result<Vec<BorrowLendReserveStateResponse>> {
        let input = InfoRequest::AllBorrowLendReserveStates;
        self.send_info_request(input).await
    }

    pub async fn user_dex_abstraction(&self, address: Address) -> Result<bool> {
        let input = InfoRequest::UserDexAbstraction { user: address };
        self.send_info_request(input).await
    }

    pub async fn aligned_quote_token_info(
        &self,
        token: u32,
    ) -> Result<AlignedQuoteTokenInfoResponse> {
        let input = InfoRequest::AlignedQuoteTokenInfo { token };
        self.send_info_request(input).await
    }

    pub async fn perp_dexs(&self) -> Result<Vec<PerpDex>> {
        let input = InfoRequest::PerpDexs;
        self.send_info_request(input).await
    }

    pub async fn user_non_funding_ledger_updates(
        &self,
        user: Address,
        start_time: u64,
        end_time: Option<u64>,
    ) -> Result<Vec<UserNonFundingLedgerUpdate>> {
        let input = InfoRequest::UserNonFundingLedgerUpdates {
            user,
            start_time,
            end_time,
        };
        self.send_info_request(input).await
    }

    pub async fn predicted_fundings(&self) -> Result<Vec<PredictedFunding>> {
        let input = InfoRequest::PredictedFundings;
        self.send_info_request(input).await
    }

    pub async fn perps_at_open_interest_cap(&self, dex: Option<String>) -> Result<Vec<String>> {
        let input = InfoRequest::PerpsAtOpenInterestCap { dex };
        self.send_info_request(input).await
    }

    pub async fn perp_deploy_auction_status(&self) -> Result<PerpDeployAuctionStatusResponse> {
        let input = InfoRequest::PerpDeployAuctionStatus;
        self.send_info_request(input).await
    }

    pub async fn perp_dex_limits(&self, dex: String) -> Result<PerpDexLimitsResponse> {
        let input = InfoRequest::PerpDexLimits { dex };
        self.send_info_request(input).await
    }

    pub async fn perp_dex_status(&self, dex: Option<String>) -> Result<PerpDexStatusResponse> {
        let input = InfoRequest::PerpDexStatus { dex };
        self.send_info_request(input).await
    }

    pub async fn all_perp_metas(&self) -> Result<Vec<AllPerpMetasResponse>> {
        let input = InfoRequest::AllPerpMetas;
        self.send_info_request(input).await
    }

    pub async fn spot_deploy_state(&self, user: Address) -> Result<SpotDeployStateResponse> {
        let input = InfoRequest::SpotDeployState { user };
        self.send_info_request(input).await
    }

    pub async fn spot_pair_deploy_auction_status(
        &self,
    ) -> Result<SpotPairDeployAuctionStatusResponse> {
        let input = InfoRequest::SpotPairDeployAuctionStatus;
        self.send_info_request(input).await
    }

    pub async fn token_details(&self, token_id: String) -> Result<TokenDetailsResponse> {
        let input = InfoRequest::TokenDetails { token_id };
        self.send_info_request(input).await
    }
}
