//! Something that the work loop sends to a given address in the web, once.
//!
//! **Whoever has the address can do what it allows.** So it's used for this one request and nowhere else: a redirect isn't followed, no
//! proxy gets it, and neither the record nor an error says anything of it. The driver doesn't know what it's for. It gets a number, an
//! address and a body, and gives back the body of a good answer or nothing.

use std::sync::{Arc, OnceLock};
use std::time::Duration;

use phone_core::{PostNumber, Report};
use phone_devices::Private;
use reqwest::header::CONTENT_TYPE;
use reqwest::{Client, Response, Url, redirect};

use crate::computer::Shared;
use crate::record::Line;

/// One request with its whole answer takes no longer.
const PATIENCE: Duration = Duration::from_secs(15);
/// A longer answer is given up.
const LONGEST: usize = 65_536;

/// The way to any address.
#[derive(Default)]
pub(crate) struct Posts {
    /// Made for the first request. Most runs of the app have none.
    client: OnceLock<Option<Client>>,
}

impl Posts {
    fn client(&self) -> Option<&Client> {
        let make = || {
            Client::builder()
                .redirect(redirect::Policy::none())
                .no_proxy()
                // With HTTP/2, and on a connection that has carried something before, the library sends a request again by itself when
                // the server closes at the wrong moment.
                .http1_only()
                .pool_max_idle_per_host(0)
                .timeout(PATIENCE)
                .build()
                .ok()
        };
        self.client.get_or_init(make).as_ref()
    }

    /// The code of the answer, if there was one, and its body if it's a good one.
    async fn send(&self, address: &str, body: Vec<u8>) -> (Option<u16>, Option<Vec<u8>>) {
        let (Some(client), Some(address)) = (self.client(), read(address)) else {
            return (None, None);
        };
        let request = client
            .post(address)
            .header(CONTENT_TYPE, "application/json");
        // The text of an error quotes the address, so nothing of it goes on.
        let Ok(answer) = request.body(body).send().await else {
            return (None, None);
        };
        let status = answer.status();
        let body = if status.is_success() {
            whole(answer).await
        } else {
            None
        };
        (Some(status.as_u16()), body)
    }
}

async fn whole(mut answer: Response) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    while let Some(part) = answer.chunk().await.ok()? {
        if part.len() > LONGEST - body.len() {
            return None;
        }
        body.extend_from_slice(&part);
    }
    Some(body)
}

/// The address, if the request would go to exactly the host and the path that stand in the text. Reading an address can change it: some
/// signs mean something else than they look like, and dots and backslashes can lead elsewhere.
fn read(text: &str) -> Option<Url> {
    fn parts(address: &str) -> Option<(&str, &str)> {
        let (_, rest) = address.split_once("://")?;
        Some(rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len())))
    }
    if !text.bytes().all(|byte| byte.is_ascii_graphic()) {
        return None;
    }
    let address = Url::parse(text).ok()?;
    let ((host, path), (its_host, its_path)) = (parts(text)?, parts(address.as_str())?);
    // A port that is the usual one anyway isn't kept.
    let host = host.strip_suffix(":443").unwrap_or(host);
    let is_there = host.eq_ignore_ascii_case(its_host)
        && (its_path == path || its_path.strip_prefix('/') == Some(path));
    let is_plain = address.username().is_empty()
        && address.password().is_none()
        && address.fragment().is_none();
    (is_safe(&address) && is_there && is_plain).then_some(address)
}

fn is_safe(address: &Url) -> bool {
    // The pretend host of the tests has no certificate. It's on this machine, and the app has no such host in it.
    let is_pretended = cfg!(feature = "fakes") && address.host_str() == Some("127.0.0.1");
    address.scheme() == "https" || is_pretended
}

/// Sends the body to the address, and tells the work loop once how that has ended.
pub(crate) fn begin(
    shared: &Arc<Shared>,
    number: PostNumber,
    Private(address): Private<String>,
    Private(body): Private<Vec<u8>>,
) {
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let (status, body) = its.posts.send(&address, body).await;
        its.note(Line::Posted(status));
        its.outlet.tell(Report::Posted(number, body.map(Private)));
    });
}

#[cfg(test)]
mod tests {
    use super::read;

    #[test]
    fn an_address_leads_where_it_says_or_nowhere() {
        for address in [
            "https://voices.example/connect?pass=a%2Fb",
            "https://voices.example:8443/connect/",
            "https://VOICES.example:443/connect",
            "https://voices.example",
            "https://voices.example?pass=a",
            "https://[2001:db8::1]/connect",
        ] {
            assert!(read(address).is_some(), "{address}");
        }
        for address in [
            "http://voices.example/connect",
            "ftp://voices.example/connect",
            "voices.example/connect",
            "https:///connect",
            "https:voices.example/connect",
            "https://voices.example\\@other.example/connect",
            "https://somebody@voices.example/connect",
            "https://voices.example/connect#part",
            "https://voices.example/a/../connect",
            "https://voices.example/con nect",
            "https://voices.example/con\nnect",
            "https://v\u{f6}ices.example/connect",
            " https://voices.example/connect",
            "https://voices.example:/connect",
            "",
        ] {
            assert!(read(address).is_none(), "{address:?}");
        }
    }
}
