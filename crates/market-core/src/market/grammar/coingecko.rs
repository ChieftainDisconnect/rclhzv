// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
//! CoinGecko's ids are coin slugs (`bitcoin`), filed and requested in lower case.

use super::SymbolGrammar;

pub struct Grammar;

impl SymbolGrammar for Grammar {
    fn id(&self, symbol: &str) -> String {
        symbol.to_lowercase()
    }
}
