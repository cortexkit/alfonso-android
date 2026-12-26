//! The vault of a computer in the random world, and the cards that wait for it, by the rules that their owners have given.

use std::collections::{BTreeMap, BTreeSet};

use phone_changes::{Answer, Card, Millis};
use serde_json::{Value, json};

use crate::support::{DAY, SECOND};

/// By its own clock, a vault takes an envelope for so long, and the one kind remembers its answer for so long.
const FRESH: Millis = 120 * SECOND;

/// The vault of one computer.
#[derive(Debug, Default)]
pub struct Vault {
    /// It remembers what it has said to an envelope until the requests end. The other kind forgets it after two minutes.
    pub remembers: bool,
    /// It has the phone's keys.
    pub knows_the_phone: bool,
    /// It refuses every call with this before it looks at the envelope.
    pub trouble: Option<(&'static str, &'static str)>,
    pub requests: BTreeMap<String, Request>,
    /// What it has said to an envelope, and until when it says that again.
    replies: BTreeMap<String, (Millis, Value)>,
}

#[derive(Debug)]
pub struct Request {
    pub ends: Millis,
    /// It refuses this one whatever happens.
    pub refuses: Option<&'static str>,
    /// The envelope that has counted, or whatever else has.
    pub decided_by: Option<String>,
    pub is_granted: bool,
}

/// A card as its computer has it.
#[derive(Debug)]
pub struct Filed {
    pub ends: Millis,
    /// The parameters of the answer that has counted, or a word for whatever else has happened.
    pub answer: Option<String>,
    /// The approvals refuse the yes to it, although it waits.
    pub takes_no_yes: bool,
}

/// An envelope as this world has it: when it was made, and its requests.
pub fn envelope(number: u64, issued: Millis, requests: &[String], is_bad: bool) -> String {
    json!({"number": number, "issued": issued, "items": requests, "bad": is_bad}).to_string()
}

fn error(code: &str, class: &str) -> Value {
    json!({"error": {"code": code, "class": class}})
}

impl Vault {
    /// The requests that this envelope has got a permission for.
    pub fn granted_by(&self, envelope: &str) -> BTreeSet<String> {
        let requests = self.requests.iter();
        let granted =
            requests.filter(|(_, it)| it.is_granted && it.decided_by.as_deref() == Some(envelope));
        granted.map(|(id, _)| id.clone()).collect()
    }

    /// `secret.approve` or `access.approve`.
    pub fn approve(&mut self, is_access: bool, params: &Value, now: Millis) -> Value {
        if let Some((code, class)) = self.trouble {
            return error(code, class);
        }
        if !self.knows_the_phone {
            return error("phone_not_registered", "permanent");
        }
        let text = params["envelope_b64url"].as_str().expect("an envelope");
        assert_eq!(params["signature_b64url"], format!("signed {text}"));
        let envelope: Value = serde_json::from_str(text).expect("it's JSON");
        if envelope["bad"] == true {
            return error("approval_invalid", "permanent");
        }
        let issued = envelope["issued"].as_i64().expect("a time");
        let items = envelope["items"].as_array().expect("a list").iter();
        let items: Vec<String> = items.map(|id| id.as_str().expect("an id").into()).collect();
        if let Some((until, reply)) = self.replies.get(text)
            && now < *until
        {
            return reply.clone();
        }
        let is_fresh = (now - issued).abs() <= FRESH;
        let ends = items.iter().map(|id| self.requests[id].ends).max();
        let ends = ends.expect("it has a request");
        let reply = if is_access {
            if !is_fresh {
                return error("approval_invalid", "permanent");
            }
            let request = self.requests.get_mut(&items[0]).expect("it was filed");
            if request.decided_by.is_some() {
                return error("already_decided", "permanent");
            }
            if now >= request.ends {
                return error("expired", "permanent");
            }
            request.decided_by = Some(text.to_owned());
            if let Some(code) = request.refuses {
                error(code, "permanent")
            } else {
                request.is_granted = true;
                json!({"state": "approved", "request_id": items[0],
                    "result": {"grant_created": true}})
            }
        } else {
            let mut results = Vec::new();
            for id in &items {
                let request = self.requests.get_mut(id).expect("it was filed");
                let is_live = request.decided_by.is_none() && now < request.ends;
                let refused = match request.refuses {
                    _ if !is_live || !is_fresh => Some("approval_invalid"),
                    refuses => refuses,
                };
                results.push(match refused {
                    Some(code) => json!({"request_id": id, "outcome": "refused", "code": code}),
                    None => {
                        request.decided_by = Some(text.to_owned());
                        request.is_granted = true;
                        json!({"request_id": id, "outcome": "granted"})
                    }
                });
            }
            json!({ "results": results })
        };
        if is_fresh {
            // Desktop access requests are kept with their reply for a day after they end, by both kinds.
            let until = match (is_access, self.remembers) {
                (true, _) => ends + DAY,
                (false, true) => ends,
                (false, false) => issued + FRESH,
            };
            self.replies.insert(text.to_owned(), (until, reply.clone()));
        }
        reply
    }
}

impl Filed {
    /// Nobody waits for an answer any more.
    pub fn is_over(&self, now: Millis) -> bool {
        self.answer.is_some() || now >= self.ends
    }

    /// `consent.answer`.
    pub fn answer(&mut self, params: &str, now: Millis) -> Answer {
        let refuse = |code: &str| Answer::Refused {
            code: code.to_owned(),
            detail: None,
            message: None,
        };
        let body = match &self.answer {
            _ if now >= self.ends => return refuse("elicitation_expired"),
            Some(answer) if answer == params => json!({"ok": true, "alreadyAnswered": true}),
            Some(_) => json!({"ok": false, "code": "conflict"}),
            None if self.takes_no_yes => return refuse("elicitation_invalid_choice"),
            None => {
                self.answer = Some(params.to_owned());
                json!({"ok": true, "alreadyAnswered": false})
            }
        };
        Answer::Body(json!({ "result": body }).to_string().into_bytes())
    }
}

/// The key of a card among those of its computer.
pub fn key_of(card: &Card) -> String {
    format!("{}/{}", card.id, card.round)
}
