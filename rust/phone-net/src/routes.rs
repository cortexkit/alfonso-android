//! Tells the account's service where Google finds this app, so that alerts reach the phone, or that it isn't to be found.
//!
//! The service keeps the address together with a fingerprint of the phone's key for alerts. When that isn't the key with which the
//! phone has joined, it refuses with `key_mismatch`, and **from then on it sends nothing to this address, and refuses the right key,
//! too.** Only an address that was taken off and given anew counts again. So after the first such refusal both are done here once, with
//! the key that the phone holds at that moment. A second refusal is a word for the person: the phone doesn't have the key any more
//! with which it has joined, and only joining again with a new one helps.
//!
//! The token is the phone's own, as for the lists of new devices. When the service refuses it, nobody asks for a new one here: the
//! connection to the account does that, and the next occasion finds the new one.

use std::sync::Arc;

use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::enrollment::PushSealProvider as _;
use phone_core::{NotTaken, PushAddress, Report, RouteEnd};
use phone_store::Zeroizing;
use reqwest::{Method, Url};
use serde::{Deserialize, Serialize};

use crate::computer::Shared;
use crate::record::Line;
use crate::requests::is_safe;

const PATH: &str = "/v1/push/route";
/// With this code the service says that it takes no calls from an app this old, whatever else is in the answer.
const TOO_OLD: u16 = 426;
/// The service's name for Google.
const GOOGLE: &str = "fcm";

/// What the service has said to one call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Said {
    Done,
    /// The phone has joined with another key, or has named a wrong one for this address before.
    OtherKey,
    NotTaken(NotTaken),
    NoAnswer,
}

#[derive(Serialize)]
struct Body<'a> {
    environment: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    platform_token: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seal_key_fingerprint: Option<String>,
}

/// An answer. What isn't there or has another form counts as not said.
#[derive(Default, Deserialize)]
#[serde(default)]
struct Reply {
    ok: bool,
    error: Option<String>,
}

/// Tells the service this address, or that there is none. One report says how it has ended.
pub(crate) fn begin(shared: &Arc<Shared>, address: Option<PushAddress>) {
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let said = match &address {
            Some(address) => its.gives(address).await,
            None => its.calls(Method::DELETE, None).await,
        };
        its.outlet.tell(Report::Routed(match said {
            Said::Done => RouteEnd::Done,
            Said::OtherKey => RouteEnd::OtherKey,
            Said::NotTaken(why) => RouteEnd::NotTaken(why),
            Said::NoAnswer => RouteEnd::NoAnswer,
        }));
    });
}

impl Shared {
    async fn gives(&self, address: &PushAddress) -> Said {
        let first = self.calls(Method::POST, Some(address)).await;
        if first != Said::OtherKey {
            return first;
        }
        match self.calls(Method::DELETE, None).await {
            Said::Done => self.calls(Method::POST, Some(address)).await,
            other => other,
        }
    }

    /// One call. The token and the key are read just before it, so that they are those that count now.
    async fn calls(&self, method: Method, address: Option<&PushAddress>) -> Said {
        let read = self.with_store(|store| {
            store.account_pin()?;
            Ok::<_, cortexkit_fed_client::StoreError>((
                Zeroizing::new(store.renewal_token()?),
                store.active()?,
            ))
        });
        let Some(Ok((token, key))) = read.await else {
            return self.has_said(&method, None, Said::NoAnswer);
        };
        let fingerprint = match (address, key) {
            (Some(_), None) => {
                return self.has_said(&method, None, Said::NotTaken(NotTaken::NoKey));
            }
            (Some(_), Some(key)) => Some(key.fingerprint()),
            (None, _) => None,
        };
        let body = Body {
            environment: GOOGLE,
            platform_token: address.map(|address| address.0.as_str()),
            seal_key_fingerprint: fingerprint,
        };
        match self.asks(&method, &token, &body).await {
            Some((status, reply)) => {
                self.was_answered(status == TOO_OLD);
                self.has_said(&method, Some(status), meaning(status, &reply))
            }
            None => self.has_said(&method, None, Said::NoAnswer),
        }
    }

    async fn asks(&self, method: &Method, token: &str, body: &Body<'_>) -> Option<(u16, Reply)> {
        let address = service(&self.service.control_url, PATH)?;
        let body = serde_json::to_vec(body).ok()?;
        self.requests
            .call(method, address, token, body)
            .await
            .map(|(status, text)| {
                let reply = serde_json::from_str(text.expose()).unwrap_or_default();
                (status, reply)
            })
    }

    fn has_said(&self, method: &Method, status: Option<u16>, said: Said) -> Said {
        let what = if *method == Method::DELETE {
            "off"
        } else {
            "on"
        };
        self.note(Line::Route(what, status));
        said
    }
}

/// The address of this path at the service that also has the connection to the account. The phone's token goes there, so it has to be a safe one.
pub(crate) fn service(control: &str, path: &str) -> Option<Url> {
    let mut address = Url::parse(control).ok()?;
    let scheme = match address.scheme() {
        "wss" | "https" => "https",
        "ws" | "http" => "http",
        _ => return None,
    };
    address.set_scheme(scheme).ok()?;
    address.set_path(path);
    address.set_query(None);
    address.set_fragment(None);
    let has_a_name = !address.username().is_empty() || address.password().is_some();
    (!has_a_name && is_safe(&address)).then_some(address)
}

fn meaning(status: u16, reply: &Reply) -> Said {
    let code = reply.error.as_deref().unwrap_or_default();
    match (status, code) {
        // The updated app tells the address anew. Until then the person has heard why.
        (TOO_OLD, _) => Said::NoAnswer,
        (200, "") if reply.ok => Said::Done,
        (_, "key_mismatch") => Said::OtherKey,
        (_, "bad_environment") => Said::NotTaken(NotTaken::NoWayToGoogle),
        (_, "bad_platform_token") => Said::NotTaken(NotTaken::NotAnAddress),
        // The token is just being renewed, or the service has too much to do. Both pass.
        (401 | 408 | 429 | 500.., _) => Said::NoAnswer,
        _ => Said::NotTaken(NotTaken::Other(status)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn means(status: u16, body: &str) -> Said {
        meaning(status, &serde_json::from_str(body).unwrap_or_default())
    }

    #[test]
    fn each_answer_has_its_meaning() {
        let not_taken = |why| Said::NotTaken(why);
        for (status, body, said) in [
            (200, r#"{"ok":true}"#, Said::Done),
            (
                400,
                r#"{"error":"bad_environment"}"#,
                not_taken(NotTaken::NoWayToGoogle),
            ),
            (
                400,
                r#"{"error":"bad_platform_token"}"#,
                not_taken(NotTaken::NotAnAddress),
            ),
            (409, r#"{"error":"key_mismatch"}"#, Said::OtherKey),
            (401, r#"{"error":"device_token_expired"}"#, Said::NoAnswer),
            (429, "", Said::NoAnswer),
            (426, r#"{"error":"client_too_old"}"#, Said::NoAnswer),
            (503, "<html>", Said::NoAnswer),
            (
                404,
                r#"{"error":"not_found"}"#,
                not_taken(NotTaken::Other(404)),
            ),
            (200, "<html>", not_taken(NotTaken::Other(200))),
        ] {
            assert_eq!(means(status, body), said, "{status} {body}");
        }
    }

    #[test]
    fn the_token_goes_only_to_a_safe_address() {
        let to = |control: &str| service(control, PATH).map(String::from);
        let is = |address: &str| Some(address.to_owned());
        assert_eq!(
            to("wss://rdv.example.test/v1/ws?a=b"),
            is("https://rdv.example.test/v1/push/route")
        );
        assert_eq!(
            to("ws://127.0.0.1:4711/v1/ws"),
            is("http://127.0.0.1:4711/v1/push/route")
        );
        for address in [
            "ws://rdv.example.test/v1/ws",
            "wss://a:b@rdv.example.test/v1/ws",
            "file:///v1",
            "",
        ] {
            assert_eq!(to(address), None, "{address}");
        }
    }
}
