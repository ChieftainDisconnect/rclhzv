// free signals: https://194-242-56-10.sslip.io/m/gh
//! DEXScreener candles. It publishes none on its free tier, so they come from GeckoTerminal,
//! which indexes the same pools.

use super::DexScreener;
use crate::error::ProviderError;
use crate::venue::candles::{CandleRequest, CandleSource};
use degenview_market_core::Kline;

impl CandleSource for DexScreener {
    fn fetch_candles(&self, request: &CandleRequest<'_>) -> Result<Vec<Kline>, ProviderError> {
        self.geckoterminal.fetch_candles(request)
    }
}
