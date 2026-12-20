//! Runs the test stand-in for the aiku.kr gateway, to try `aiku` by hand:
//!
//! ```sh
//! cargo run --example mock_gateway -- 4010
//! AIKU_URL=http://127.0.0.1:4010 cargo run -- login --no-browser
//! ```
//!
//! The sign-in is approved after two polls. The data is made up.

#[path = "../tests/support/mod.rs"]
mod support;

fn main() {
    let port = std::env::args()
        .nth(1)
        .and_then(|p| p.parse().ok())
        .unwrap_or(4010);
    let mock = support::Mock::start(support::Options {
        port,
        ..Default::default()
    });
    eprintln!("mock gateway: {}", mock.url);
    mock.wait();
}
