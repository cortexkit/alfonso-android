//! A network that lets nobody out but over its proxy.
//!
//! The library finds the proxy in the variables of its process, so each case runs in a child: this same test program once more, with one test.
//! The proxy itself is here, in the parent.

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::TcpListener;
use std::process::Command;
use std::sync::mpsc::channel;
use std::thread;

use phone_core::phone_feature::Failure;
use phone_core::{AccountTrouble, Order, Report, WebNumber};

use crate::scene::*;

/// The word that the child has to hear about the proxy.
const TROUBLE: &str = "NET_TEST_PROXY_TROUBLE";
/// It's nobody's, so a phone that goes there by itself finds nothing.
const SERVICE: &str = "service.example";

/// Runs [`child`] with this proxy.
fn runs_with(proxy: &str, trouble: &str) {
    let mut child = Command::new(std::env::current_exe().unwrap());
    let child = child
        .args(["--exact", "proxy::child", "--nocapture"])
        .env(TROUBLE, trouble)
        .env("HTTPS_PROXY", proxy)
        .env_remove("NO_PROXY")
        .env_remove("no_proxy");
    let ran = child.output().unwrap();
    let said = [ran.stdout, ran.stderr].concat();
    let said = String::from_utf8_lossy(&said);
    assert!(
        ran.status.success() && said.contains("1 passed"),
        "{trouble}: {said}"
    );
}

#[test]
fn a_proxy_that_gives_no_connection_has_a_reason_of_its_own() {
    let table = [
        // It hangs up without a word.
        ("", "NoAnswer"),
        ("HTTP/1.1 403 Forbidden\r\n\r\n", "Refuses"),
        (
            "HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm=\"x\"\r\n\r\n",
            "WantsSignIn",
        ),
    ];
    for (says, trouble) in table {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (asked, was_asked) = channel();
        // It ends with the test program.
        thread::spawn(move || {
            for (nth, stream) in listener.incoming().enumerate() {
                let mut stream = stream.unwrap();
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let first = lines.next().unwrap().unwrap();
                while !lines.next().unwrap().unwrap().is_empty() {}
                let _ = asked.send(first);
                // First comes a question to the catalog. After it, the library says something from the second time on. Then the proxy lets
                // the phone through, and nobody is there.
                let says = match nth {
                    0..=2 => says,
                    _ => "HTTP/1.1 200 Connection established\r\n\r\n",
                };
                let _ = stream.write_all(says.as_bytes());
            }
        });
        runs_with(&format!("http://{address}"), trouble);
        let mut asked: Vec<String> = was_asked.try_iter().collect();
        assert_eq!(asked.remove(0), "CONNECT catalog.cortexkit.io:443 HTTP/1.1");
        let wants = format!("CONNECT {SERVICE}:443 HTTP/1.1");
        assert!(asked.len() >= 3, "{asked:?}");
        assert!(asked.iter().all(|line| *line == wants), "{asked:?}");
    }
}

/// Nobody can be asked for a way there, and the phone doesn't look for another one by itself.
#[test]
fn a_proxy_that_cant_be_used_has_one_too() {
    runs_with("socks4://127.0.0.1:9", "CannotBeUsed");
}

/// Does nothing in an ordinary run.
#[test]
fn child() {
    let Ok(expected) = std::env::var(TROUBLE) else {
        return;
    };
    let mut scene = Scene::real();
    scene
        .phone
        .has_its_service_at(&format!("https://{SERVICE}"));
    scene.starts_again();
    let web = WebNumber(1);
    scene.order(Order::Web {
        number: web,
        path: "/v1/anything".to_owned(),
        patience: LONG,
    });
    // It never goes around the proxy either.
    assert_eq!(scene.next(), Report::Web(web, Err(Failure::Lost)));
    scene.order(Order::Account(true));
    let Report::AccountTrouble(Some(AccountTrouble::Proxy(trouble))) = scene.next() else {
        panic!("the first thing to say is about the proxy");
    };
    assert_eq!(format!("{trouble:?}"), expected);
    if expected != "CannotBeUsed" {
        // It's over as soon as an attempt gets past the proxy, whatever becomes of that attempt.
        assert_eq!(scene.next(), Report::AccountTrouble(None));
    }
    let record = format!("{:?}", scene.record());
    assert!(record.contains("ProxyFault"), "{record}");
    assert!(record.contains("proxy_code"), "{record}");
    for secret in [SERVICE, "127.0.0.1"] {
        assert!(!record.contains(secret), "{record}");
    }
}
