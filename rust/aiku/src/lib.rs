//! `aiku`, AIKU's command-line tool. It signs in to aiku.kr (OAuth device flow), reads
//! the operations the gateway offers (`GET /api/ops`) and runs them
//! (`POST /api/ops/{name}`). See the gateway contract in aiku-page.

pub mod api;
pub mod auth;
pub mod bigtext;
pub mod catalog;
pub mod cli;
pub mod colors;
pub mod credentials;
pub mod error;
pub mod logo;
pub mod paths;
pub mod render;
pub mod schema;
pub mod session;
pub mod term;
pub mod tui;
pub mod upload;
