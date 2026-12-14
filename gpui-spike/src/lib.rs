//! GPUI shell spike (gpui-migration.md step 0): a GPUI window over the
//! desktop plugin root. `host` and `model` are toolkit-free; `ui`,
//! `composer` and `island` are the GPUI side.
pub mod composer;
pub mod host;
pub mod island;
pub mod model;
pub mod timing;
pub mod ui;
