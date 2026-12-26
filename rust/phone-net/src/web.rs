//! Questions to the public catalog of packages in the web, for the pages that the work loop doesn't know.
//!
//! **Nobody there may find out who asks.** A request is a plain GET without anything that belongs to the phone, the person or the account,
//! and each makes a connection of its own, so two of them can't be joined to one phone by that either. There is one host, and it
//! stands here: whoever asks names only a path.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use phone_core::phone_feature::{Failure, Fetched};
use phone_core::{Millis, Report, WebNumber};
use reqwest::{Client, Url, redirect};
use tokio_util::sync::CancellationToken;

use crate::computer::{Shared, deadline, lock};
use crate::proxy::{self, IsKnown};
use crate::record::Line;

const CATALOG: &str = "https://catalog.cortexkit.io";
/// A longer answer is given up. No page of the list is nearly as long, and none of the pictures.
const LONGEST: usize = 1024 * 1024;

/// The questions that are under way.
pub(crate) type Asked = HashMap<WebNumber, CancellationToken>;

/// The way to the catalog.
pub(crate) struct Catalog {
    base: Url,
    /// Made with the first question. Most runs of the app have none.
    client: OnceLock<Option<Client>>,
    /// Until then a question ends as it does without a network, and nothing goes out.
    is_proxy_known: IsKnown,
}

impl Catalog {
    pub fn new() -> Self {
        Self::at(CATALOG)
    }

    fn at(address: &str) -> Self {
        Self {
            base: Url::parse(address).expect("it's an address"),
            client: OnceLock::new(),
            is_proxy_known: proxy::is_known,
        }
    }

    /// `None` when nothing may be asked now.
    fn client(&self) -> Option<&Client> {
        if !(self.is_proxy_known)() {
            return None;
        }
        let make = || {
            proxy::over_it(Client::builder())
                // Another address could be anybody's.
                .redirect(redirect::Policy::none())
                .pool_max_idle_per_host(0)
                .build()
                .ok()
        };
        self.client.get_or_init(make).as_ref()
    }

    /// The address of this path. `None` when it would lead anywhere else.
    fn address(&self, path: &str) -> Option<Url> {
        let address = self.base.join(path).ok()?;
        let is_there = address.origin() == self.base.origin() && address.username().is_empty();
        (path.starts_with('/') && is_there).then_some(address)
    }

    /// The answer, whatever it is. `None` when there is none, or when it's too long.
    async fn ask(&self, path: &str) -> Option<Fetched> {
        let request = self.client()?.get(self.address(path)?);
        let mut response = request.send().await.ok()?;
        let mut body = Vec::new();
        while let Some(part) = response.chunk().await.ok()? {
            if part.len() > LONGEST - body.len() {
                return None;
            }
            body.extend_from_slice(&part);
        }
        Some(Fetched {
            status: response.status().as_u16(),
            body,
        })
    }

    async fn ask_for(&self, path: &str, time: Duration) -> Result<Fetched, Failure> {
        match tokio::time::timeout(time, self.ask(path)).await {
            Ok(answer) => answer.ok_or(Failure::Lost),
            Err(_) => Err(Failure::TooSlow),
        }
    }
}

/// Asks, and tells the end once, unless the question is given up.
pub(crate) fn begin(shared: &Arc<Shared>, number: WebNumber, path: String, patience: Millis) {
    let given_up = CancellationToken::new();
    lock(&shared.asked).insert(number, given_up.clone());
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let time = Duration::from_millis(deadline(patience));
        let answer = its.catalog.ask_for(&path, time);
        let end = tokio::select! {
            biased;
            () = given_up.cancelled() => return,
            end = answer => end,
        };
        lock(&its.asked).remove(&number);
        its.note(Line::Catalog(end.as_ref().ok().map(|end| end.status)));
        its.outlet.tell(Report::Web(number, end));
    });
}

pub(crate) fn forget(shared: &Shared, number: WebNumber) {
    if let Some(given_up) = lock(&shared.asked).remove(&number) {
        given_up.cancel();
    }
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
    use tokio::net::TcpListener;

    use super::*;

    /// A host that gives this answer to whoever comes, and says what it was asked. `None` when it never answers.
    async fn asks(answer: Option<Vec<u8>>, path: &str) -> (Result<Fetched, Failure>, String) {
        let host = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let address = host.local_addr().expect("it has one");
        let serves = tokio::spawn(async move {
            let (mut stream, _) = host.accept().await.expect("somebody comes");
            let mut asked = Vec::new();
            while !asked.ends_with(b"\r\n\r\n") {
                asked.push(stream.read_u8().await.expect("a whole question"));
            }
            match answer {
                // The phone may stop listening in the middle.
                Some(answer) => {
                    let _ = stream.write_all(&answer).await;
                }
                None => std::future::pending().await,
            }
            String::from_utf8(asked).expect("it's text")
        });
        let catalog = Catalog::at(&format!("http://{address}"));
        let end = catalog.ask_for(path, Duration::from_millis(300)).await;
        let asked = match end {
            Err(Failure::TooSlow) => String::new(),
            _ => serves.await.expect("it has served"),
        };
        (end, asked)
    }

    fn answer(status: &str, headers: &str, body: &[u8]) -> Option<Vec<u8>> {
        let length = body.len();
        let head = format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n{headers}\r\n");
        Some([head.as_bytes(), body].concat())
    }

    fn runs(test: impl Future<Output = ()>) {
        let mut runtime = tokio::runtime::Builder::new_current_thread();
        let runtime = runtime.enable_all().build().expect("a runtime");
        crate::driver::has_a_provider();
        runtime.block_on(test);
    }

    #[test]
    fn a_question_says_nothing_about_who_asks() {
        runs(async {
            let answer = answer("200 OK", "", b"a list");
            let (end, asked) = asks(answer, "/v1/browse?limit=50").await;
            let body = b"a list".to_vec();
            assert_eq!(end, Ok(Fetched { status: 200, body }));
            let mut lines = asked.lines();
            assert_eq!(lines.next(), Some("GET /v1/browse?limit=50 HTTP/1.1"));
            let names: Vec<_> = lines.filter_map(|line| line.split_once(':')).collect();
            let mut names: Vec<_> = names.iter().map(|(name, _)| name.to_lowercase()).collect();
            names.sort();
            assert_eq!(names, ["accept", "host"]);
        });
    }

    #[test]
    fn a_redirect_and_a_refusal_come_as_they_are() {
        runs(async {
            let elsewhere = "Location: https://example.com/\r\nSet-Cookie: a=b\r\n";
            let (end, _) = asks(answer("302 Found", elsewhere, b""), "/").await;
            assert_eq!(end.map(|end| end.status), Ok(302));
            let (end, _) = asks(answer("404 Not Found", "", b"{}"), "/").await;
            assert_eq!(end.map(|end| end.status), Ok(404));
        });
    }

    #[test]
    fn what_is_too_long_or_too_late_is_no_answer() {
        runs(async {
            let (end, _) = asks(answer("200 OK", "", &vec![b'a'; LONGEST]), "/").await;
            assert_eq!(end.map(|end| end.body.len()), Ok(LONGEST));
            let (end, _) = asks(answer("200 OK", "", &vec![b'a'; LONGEST + 1]), "/").await;
            assert_eq!(end, Err(Failure::Lost));
            let (end, _) = asks(None, "/").await;
            assert_eq!(end, Err(Failure::TooSlow));
        });
    }

    /// Only a phone waits for that word, so the test plays one that hasn't said it.
    #[test]
    fn nothing_is_asked_before_the_phone_has_said_which_proxy_there_is() {
        runs(async {
            let host = TcpListener::bind("127.0.0.1:0").await.expect("a port");
            let address = host.local_addr().expect("it has one");
            let mut catalog = Catalog::at(&format!("http://{address}"));
            catalog.is_proxy_known = || false;
            let end = catalog.ask_for("/", Duration::from_secs(5)).await;
            assert_eq!(end, Err(Failure::Lost));
            let nobody = tokio::time::timeout(Duration::from_millis(50), host.accept());
            assert!(nobody.await.is_err(), "somebody came");
        });
    }

    #[test]
    fn no_path_leads_to_another_host() {
        let catalog = Catalog::new();
        let address = |path| catalog.address(path).map(String::from);
        let its = "https://catalog.cortexkit.io/v1/a?b=c";
        assert_eq!(address("/v1/a?b=c").as_deref(), Some(its));
        for path in [
            "//example.com/",
            "/\\example.com/",
            "https://example.com/",
            "v1",
            "",
        ] {
            assert_eq!(address(path), None, "{path}");
        }
    }
}
