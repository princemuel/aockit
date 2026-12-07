//! The small traits that isolate `aoc` from the outside world.
//!
//! [`clock::Clock`] (what time is it),
//! [`http::Http`] (communicates with the site)
//! [`sleeper::Sleeper`] (wait).
pub mod clock;
pub mod http;
pub mod sleeper;
