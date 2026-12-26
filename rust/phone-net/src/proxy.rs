//! The proxy of the network that the phone is in: the word about it for the client library, and the way of this crate's own requests over it.
//!
//! In a company's network, nobody may get out but over its proxy. The library connects by itself as this says, but `requests` and `web` have
//! clients of their own. They ask the library's rules for each new connection, so the exceptions are the same everywhere, and **nobody ever goes
//! around the proxy**.
//!
//! On Android nothing says which proxy a network has until the app does. "None" is a word, too, and before the first one no request goes out.
//! On a computer the library finds the proxy in the variables of the process, and what is said here changes nothing.

use cortexkit_fed_client::{ProvidedProxy, control::Fault, provide_proxy};
use cortexkit_tls::proxy;
use phone_core::{PhoneProxy, ProxyTrouble};
use reqwest::{ClientBuilder, Url};

use crate::account::AccountOrder;
use crate::computer::{Shared, lock};
use crate::record::{Line, ProxyLine};

/// Where a request goes that must not go out. The ending `.invalid` never belongs to anybody (RFC 6761).
const NOWHERE: &str = "http://no-such-proxy.invalid:80";

/// Whether anybody has said which proxy the network has. In the app it's always [`is_known`].
pub(crate) type IsKnown = fn() -> bool;

pub(crate) fn is_known() -> bool {
    proxy::setting_known()
}

/// Has the requests of this client go over the proxy, if there's one for their address. It's asked anew for each connection.
///
/// Whoever sends one looks at [`is_known`] first. Here it would be too late to fail at once.
pub(crate) fn over_it(client: ClientBuilder) -> ClientBuilder {
    client.proxy(reqwest::Proxy::custom(|url| {
        next_stop(is_known(), address_for(url))
    }))
}

fn address_for(url: &Url) -> Option<String> {
    proxy::for_target(url.scheme(), url.host_str()?, url.port_or_known_default()?)
        .map(|its| its.url())
}

/// A selected proxy that this HTTPS client can't address. No request should go around it.
pub(crate) fn unusable_for(url: &Url) -> bool {
    address_for(url).is_some_and(|address| {
        Url::parse(&address).is_err() || reqwest::Proxy::all(address.as_str()).is_err()
    })
}

/// What a fault that belongs to the proxy means, whether it came from control or sign-in.
pub(crate) fn trouble_for(fault: Fault) -> ProxyTrouble {
    match fault {
        Fault::ProxyUnreachable => ProxyTrouble::NoAnswer,
        Fault::ProxyRefused => ProxyTrouble::Refuses,
        Fault::ProxyWantsSignIn => ProxyTrouble::WantsSignIn,
        _ => ProxyTrouble::CannotBeUsed,
    }
}

/// Only the tunnel's own diagnostics identify the proxy. The outer connect error can also
/// come from the destination, including after a tunnel has already been established.
pub(crate) fn fault_of(error: &reqwest::Error) -> Option<Fault> {
    let mut source = std::error::Error::source(error);
    while let Some(error) = source {
        let fault = match error.to_string().as_str() {
            "tunnel error: proxy authorization required" => Some(Fault::ProxyWantsSignIn),
            "tunnel error: failed to create underlying connection"
            | "tunnel error: unexpected end of file" => Some(Fault::ProxyUnreachable),
            "tunnel error: proxy response headers too long" => Some(Fault::Other),
            // An unsuccessful tunnel also covers malformed responses. It does not expose a status.
            _ => None,
        };
        if fault.is_some() {
            return fault;
        }
        source = error.source();
    }
    None
}

/// The proxy to ask, or `None` for the way without one.
fn next_stop(is_known: bool, proxy: Option<String>) -> Option<String> {
    let Some(proxy) = proxy else {
        // "There is none" looks the same as "nobody has said it yet".
        return (!is_known).then(|| NOWHERE.to_owned());
    };
    // The client goes without a proxy when it can't read the address of the one that it gets.
    let can_be_read = Url::parse(&proxy).is_ok();
    Some(if can_be_read {
        proxy
    } else {
        NOWHERE.to_owned()
    })
}

impl Shared {
    /// The phone's network has this proxy, or none. Returns what is to be done about the connection to the account: one that was made before the
    /// proxy was another one has to be looked at, because nothing else would find out soon that it leads nowhere any more.
    pub fn has_a_proxy(&self, proxy: Option<PhoneProxy>) -> Option<AccountOrder> {
        let mut told = lock(&self.proxy);
        if told.as_ref() == Some(&proxy) {
            return None;
        }
        let setting = match &proxy {
            None => ProvidedProxy::None,
            Some(its) => ProvidedProxy::http(&*its.host, its.port, its.exceptions.join(",")),
        };
        // The text of the error names no proxy, but nothing in it helps either: only the host and the port can be wrong.
        let is_taken = provide_proxy(setting).is_ok();
        self.note(Line::Proxy(match (is_taken, &proxy) {
            (false, _) => ProxyLine::CannotBeUsed,
            (true, Some(_)) => ProxyLine::There,
            (true, None) => ProxyLine::None,
        }));
        let is_the_first = told.replace(proxy).is_none();
        (!is_the_first).then_some(AccountOrder::Check)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_connect_407_is_a_proxy_fault_before_enrollment() {
        use std::io::{BufRead as _, BufReader, Write as _};
        use std::net::TcpListener;

        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let proxy = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", proxy.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            let (mut socket, _) = proxy.accept().unwrap();
            let mut reader = BufReader::new(&mut socket);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            assert_eq!(line, "CONNECT account.example:443 HTTP/1.1\r\n");
            loop {
                line.clear();
                if reader.read_line(&mut line).unwrap() == 0 || line == "\r\n" {
                    break;
                }
            }
            socket.write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm=\"example\"\r\n\r\n").unwrap();
        });
        let client = reqwest::Client::builder()
            .proxy(reqwest::Proxy::all(address.as_str()).unwrap())
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap();
        let error = client
            .post("https://account.example")
            .send()
            .await
            .unwrap_err();
        assert_eq!(
            fault_of(&error).map(trouble_for),
            Some(ProxyTrouble::WantsSignIn)
        );
        server.join().unwrap();
    }

    #[test]
    fn nobody_gets_past_a_proxy_that_isnt_known_or_cant_be_read() {
        let proxy = || Some("http://proxy.example:8080".to_owned());
        assert_eq!(next_stop(true, None), None);
        assert_eq!(next_stop(true, proxy()), proxy());
        assert_eq!(next_stop(false, None).as_deref(), Some(NOWHERE));
        let unreadable = Some("http://xn--\u{fffd}:8080".to_owned());
        assert_eq!(next_stop(true, unreadable).as_deref(), Some(NOWHERE));
        assert!(Url::parse(NOWHERE).is_ok());
    }
}
