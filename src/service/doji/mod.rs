// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
//! Doji's ways of reaching a model: an API key the user saved in Settings ▸ AI, through
//! `service::llm` (the same providers and keys Pine Studio's assistant uses), or the user's own
//! Claude Code, run as a process.

pub mod claude;
pub mod model;
