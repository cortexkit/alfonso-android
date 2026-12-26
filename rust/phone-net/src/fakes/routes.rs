//! Where Google finds the app of each phone, as the account's service keeps it.
//!
//! The answers are those that the real service has recorded, see the samples in `fixtures`. A test sends their requests here, too.

use std::collections::HashMap;

use fed_core::identity::PublicKey;
use serde::Deserialize;

use super::account::{Refused, Said, read_body};
use super::service::FakeService;
use crate::computer::lock;

#[derive(Default)]
pub(super) struct Routes {
    /// By the key of the phone. Only Google's are here.
    all: HashMap<String, Route>,
    has_no_way_to_google: bool,
    /// The fingerprint of the key for alerts with which each phone has joined.
    keys: HashMap<String, String>,
}

struct Route {
    address: String,
    /// A wrong key was named for it once.
    is_shut: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct On {
    environment: String,
    platform_token: String,
    seal_key_fingerprint: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Off {
    environment: String,
}

impl Routes {
    /// The phone has joined with this key for alerts. An address that was shut is good again, once it's given anew.
    pub fn joins(&mut self, phone: &str, key: PublicKey) {
        self.keys.insert(phone.to_owned(), key.fingerprint());
        self.all.remove(phone);
    }

    /// Answers a request.
    pub fn takes(&mut self, method: &str, phone: &str, body: &[u8]) -> Result<Said, Refused> {
        let ok = || Ok((200, r#"{"ok":true}"#.to_owned()));
        if method == "DELETE" {
            let Off { environment } = read_body(body)?;
            if environment == "fcm" {
                self.all.remove(phone);
            }
            return ok();
        }
        let its: On = read_body(body)?;
        if its.environment != "fcm" || self.has_no_way_to_google {
            return Err((400, "bad_environment"));
        }
        let is_letter = |letter: u8| letter.is_ascii_alphanumeric() || b"_-".contains(&letter);
        let address = its.platform_token;
        if !(1..=256).contains(&address.len()) || !address.bytes().all(is_letter) {
            return Err((400, "bad_platform_token"));
        }
        let was_shut = self.all.get(phone).is_some_and(|route| route.is_shut);
        let is_wrong = self.keys.get(phone) != Some(&its.seal_key_fingerprint);
        let is_shut = was_shut || is_wrong;
        self.all
            .insert(phone.to_owned(), Route { address, is_shut });
        if is_shut {
            return Err((409, "key_mismatch"));
        }
        ok()
    }
}

impl FakeService {
    /// Where alerts for this phone go. `None` when it has no address, or one that is shut.
    pub fn route(&self, phone: PublicKey) -> Option<String> {
        let state = lock(&self.0.state);
        let route = state.routes.all.get(&phone.to_hex());
        route
            .filter(|its| !its.is_shut)
            .map(|its| its.address.clone())
    }

    /// It can't send anything over Google, or it can again.
    pub fn has_a_way_to_google(&self, has: bool) {
        lock(&self.0.state).routes.has_no_way_to_google = !has;
    }

    /// This phone has joined with the key for alerts that has this fingerprint.
    pub fn has_joined_with(&self, phone: PublicKey, fingerprint: &str) {
        let keys = &mut lock(&self.0.state).routes.keys;
        keys.insert(phone.to_hex(), fingerprint.to_owned());
    }

    /// Somebody has named a wrong key for this phone's address once, so nothing goes there.
    pub fn route_is_shut(&self, phone: PublicKey) {
        let route = Route {
            address: "an-older-one".to_owned(),
            is_shut: true,
        };
        lock(&self.0.state).routes.all.insert(phone.to_hex(), route);
    }
}
