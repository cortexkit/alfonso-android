//! What only the test world has: an account service that takes any address and any code, and computers that accept every phone.
//!
//! **None of it may be in an app for people.** The path of this folder stands in what a panic in it would say, and
//! `scripts/check-app.py` looks for it.

mod account;
mod entrance;

pub(crate) use entrance::Entrance;
