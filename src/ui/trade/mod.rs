// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! The trading screens every venue shares: the order sheet and the pieces it is made of. They are
//! drawn from `crate::trading` only, so a venue added there appears here with no change.

pub mod connect_list;
pub mod fields;
pub mod figures;
pub mod notice;
pub mod order_sheet;
pub mod panel_header;
pub mod stats_strip;
pub mod tables;
pub mod venue_pill;

#[cfg(test)]
pub(crate) mod pseudo_text;
#[cfg(test)]
mod sheet_gallery;
