//! New devices, removals and links of the account: the calls of the library's `ApprovalClient`, and the way of a signature from
//! Android's prompt into them.
//!
//! **A signature gets to these calls in one place only,** [`Approvals::give`], and only the work loop's order leads there. The
//! library asks for it with a future, waits for it as long as the account's question lives, and sends nothing without it.
//!
//! **Nothing of the library's cards and outcomes goes into the record.** Their `Debug` text has the 12 digits of a device that
//! wants to join, and whoever reads them could let that device in without having seen it. The words for the record are made
//! here, from the kind of the end alone.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use async_trait::async_trait;
use cortexkit_fed_client::CredentialStore as _;
use cortexkit_fed_client::approvals::{
    ApprovalClient, ApprovalError, ApprovalSigner, CardNow, Outcome, P256PublicKey, SignerError,
};
use fed_core::profile::RendezvousConfig;
use phone_core::Report;
use phone_devices::{CallId, Event, Private, ReadId, ToAnswer};
use phone_store::Zeroizing;
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use crate::account::end_for;
use crate::computer::{Keys, Shared, lock};
use crate::record::{DevicesLine, Line};
use crate::signatures::small_and_right;

type Signed = Result<Vec<u8>, SignerError>;

/// What the calls about new devices share.
#[derive(Default)]
pub(crate) struct Approvals {
    /// The way to the account's service, made with the first call. There's one for the account.
    client: OnceLock<Result<ApprovalClient, ApprovalError>>,
    /// The calls under way that need a signature.
    calls: Mutex<HashMap<CallId, Call>>,
    /// The token that the service has refused last. The renewal has to know which one it was: the connection to the service
    /// may have a newer one by now.
    refused: Mutex<Option<Zeroizing<String>>>,
}

/// A call under way that needs a signature.
#[derive(Default)]
struct Call {
    /// The rules have dropped it. Nothing is said about it any more.
    dropped: CancellationToken,
    /// The library waits for the signature.
    asks: Option<oneshot::Sender<Signed>>,
}

impl Approvals {
    /// Hands over the end of Android's prompt. When the call doesn't wait for one, it's thrown away.
    pub fn give(&self, call: CallId, end: Signed) {
        let asks = (lock(&self.calls).get_mut(&call)).and_then(|call| call.asks.take());
        if let Some(asks) = asks {
            let _ = asks.send(end);
        }
    }

    /// Drops a call. Its task hears it before it does anything else.
    pub fn abandon(&self, call: CallId) {
        if let Some(call) = lock(&self.calls).remove(&call) {
            call.dropped.cancel();
        }
    }

    pub fn client(
        &self,
        service: &RendezvousConfig,
        keys: &Keys,
    ) -> Result<&ApprovalClient, ApprovalError> {
        let make = || ApprovalClient::new(service, keys.pair.public());
        self.client.get_or_init(make).as_ref().map_err(Clone::clone)
    }
}

/// What a call begins with.
struct Way<'a> {
    client: &'a ApprovalClient,
    keys: &'a Keys,
    token: Zeroizing<String>,
}

impl Shared {
    /// The phone's token for the service, as it's now.
    pub async fn token(&self) -> Result<Zeroizing<String>, ApprovalError> {
        let read = self.with_store(|store| match store.account_pin() {
            Ok(Some(_)) => store.renewal_token().map(Some),
            Ok(None) => Ok(None),
            Err(error) => Err(error),
        });
        match read.await {
            Some(Ok(Some(token))) => Ok(Zeroizing::new(token)),
            Some(Ok(None)) => Err(ApprovalError::WrongCredential),
            // The storage has failed, for which the library has no word. This one says what is right: try again.
            Some(Err(_)) | None => {
                self.note(Line::Devices(DevicesLine::NoToken));
                Err(ApprovalError::Transport)
            }
        }
    }

    /// The way to the service, with that token.
    async fn way(&self) -> Result<Way<'_>, ApprovalError> {
        let token = self.token().await?;
        // Whoever has a token has keys. If they can't be read, the driver ends, and nobody needs an answer.
        let keys = self.keys().await.ok_or(ApprovalError::DeviceKey)?;
        let client = self.approvals.client(&self.service, keys)?;
        Ok(Way {
            client,
            keys,
            token,
        })
    }

    /// Takes in what the end of a call says about the service itself.
    fn hears(&self, error: Option<&ApprovalError>) {
        match error {
            Some(ApprovalError::AppTooOld) => self.was_answered(true),
            None
            | Some(
                ApprovalError::RenewToken | ApprovalError::Terminal(_) | ApprovalError::Refused(_),
            ) => self.was_answered(false),
            // Nobody has answered, or nobody was asked.
            Some(_) => {}
        }
    }

    /// Keeps the token of a call that was refused for it.
    pub fn note_refusal(&self, token: Zeroizing<String>) {
        *lock(&self.approvals.refused) = Some(token);
    }
}

/// Reads once what waits, and how it stands with the deletion of the account. Both are asked at the same time.
pub(crate) fn read(shared: &Arc<Shared>, number: ReadId) {
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let end = async {
            let Way { client, token, .. } = its.way().await?;
            let end = client.list(&token).await;
            if let Err(ApprovalError::RenewToken) = end {
                its.note_refusal(token);
            }
            end
        };
        let (end, deletion) = tokio::join!(end, its.reads_deletion());
        its.hears(end.as_ref().err());
        its.note(Line::Devices(match &end {
            Ok(pending) => DevicesLine::Listed {
                cards: pending.cards.len(),
                unreadable: pending.unreadable.len(),
            },
            Err(error) => DevicesLine::NotDone("list", word_for(error)),
        }));
        let event = Event::Read(number, Private(end), Box::new(deletion));
        its.outlet.tell(Report::Devices(event));
    });
}

/// Has the token renewed by the same part of the library that does it for the connection to the service. Two of them could each
/// get a new token, and the service takes only the last one. It lets one check wait for the other, and when the first has
/// brought a newer token than the refused one, the second asks nobody.
pub(crate) fn renew(shared: &Arc<Shared>) {
    let its = shared.clone();
    shared.tasks.spawn(async move {
        let Some(keys) = its.keys().await else {
            return;
        };
        let refused = lock(&its.approvals.refused).clone();
        let renewed = match refused {
            Some(token) => {
                let check = keys.renewal.check_for_approval_after_rejection(&token);
                check.await
            }
            None => keys.renewal.check_for_approval().await,
        };
        its.note(Line::Devices(match &renewed {
            Ok(()) => DevicesLine::Done("renew"),
            Err(refusal) => DevicesLine::NotDone("renew", refusal.code.to_owned()),
        }));
        // Only the renewal knows whether the phone was removed. The connection may be closed, and then nobody else says it.
        let reason = keys.renewal.terminal_reason();
        if let Some(end) = reason.as_ref().and_then(end_for) {
            its.account_over(end);
        }
        let event = Event::Renewed(renewed.is_ok());
        its.outlet.tell(Report::Devices(event));
    });
}

/// Registers the approval key.
pub(crate) fn register(shared: &Arc<Shared>, call: CallId, key: P256PublicKey) {
    let its = shared.clone();
    begin(shared, call, async move {
        let end = async {
            let Way {
                client,
                keys,
                token,
            } = its.way().await?;
            let signer = Signer {
                shared: &its,
                call,
                key: &key,
            };
            let end = (client.register_key(&token, &*keys.pair, &key, &signer)).await;
            if let Err(ApprovalError::RenewToken) = end {
                its.note_refusal(token);
            }
            end
        };
        let end = end.await;
        its.hears(end.as_ref().err());
        its.note(Line::Devices(match &end {
            Ok(_) => DevicesLine::Done("register"),
            Err(error) => DevicesLine::NotDone("register", word_for(error)),
        }));
        Event::Registered(call, end.map(Box::new))
    });
}

/// Answers a card.
pub(crate) fn answer(shared: &Arc<Shared>, answer: ToAnswer) {
    let its = shared.clone();
    let ToAnswer {
        call,
        registration,
        card: Private(card),
        answer,
    } = answer;
    begin(shared, call, async move {
        let end = async {
            let key = (registration.validate()).map_err(|_| ApprovalError::InvalidRegistration)?;
            let Way { client, token, .. } = its.way().await?;
            let signer = Signer {
                shared: &its,
                call,
                key: &key,
            };
            let decided = client.decide(&token, &registration, &card, answer, &signer);
            let end = decided.await;
            if wants_a_new_token(&end) {
                its.note_refusal(token);
            }
            end
        };
        let end = end.await;
        its.hears(error_in(&end));
        its.note(Line::Devices(match &end {
            Ok(outcome) => DevicesLine::Answered(words_for(outcome)),
            Err(error) => DevicesLine::NotDone("answer", word_for(error)),
        }));
        Event::Answered(call, Private(Box::new(end)))
    });
}

/// Starts a call that needs a signature. It's told once how it has ended, unless it's dropped before.
fn begin(shared: &Arc<Shared>, number: CallId, call: impl Future<Output = Event> + Send + 'static) {
    let dropped = CancellationToken::new();
    let known = Call {
        dropped: dropped.clone(),
        asks: None,
    };
    // Before the task begins, so that an order to drop it finds it at once.
    lock(&shared.approvals.calls).insert(number, known);
    let its = shared.clone();
    shared.tasks.spawn(async move {
        tokio::select! {
            biased;
            () = dropped.cancelled() => its.note(Line::Devices(DevicesLine::Dropped)),
            event = call => {
                lock(&its.approvals.calls).remove(&number);
                its.outlet.tell(Report::Devices(event));
            }
        }
    });
}

/// Asks Android for the signature of one call, by way of the work loop.
struct Signer<'a> {
    shared: &'a Shared,
    call: CallId,
    /// The public half of the key that has to sign.
    key: &'a P256PublicKey,
}

#[async_trait]
impl ApprovalSigner for Signer<'_> {
    async fn sign(&self, message: &[u8]) -> Signed {
        let (give, given) = oneshot::channel();
        match lock(&self.shared.approvals.calls).get_mut(&self.call) {
            Some(call) => call.asks = Some(give),
            // It was dropped a moment ago, and its task ends as soon as it runs again.
            None => return Err(SignerError::Cancelled),
        }
        let mut question = Question {
            shared: self.shared,
            call: self.call,
            is_open: true,
        };
        self.shared.outlet.tell(Report::SignatureWanted {
            call: self.call,
            message: Private(message.to_vec()),
        });
        let end = given.await;
        question.is_open = false;
        let signature = end.unwrap_or(Err(SignerError::Cancelled))?;
        // A wrong one would only be refused, by the library or by the service. Here it doesn't get as far.
        small_and_right(&signature, message, self.key).ok_or(SignerError::Failed)
    }
}

/// A question for a signature that has no answer yet.
///
/// The library drops it when the account's question has run out. The prompt has to be closed then, because a signature would lead
/// to nothing any more.
struct Question<'a> {
    shared: &'a Shared,
    call: CallId,
    is_open: bool,
}

impl Drop for Question<'_> {
    fn drop(&mut self) {
        if !self.is_open {
            return;
        }
        // A call that isn't there any more was dropped by the rules, which know it.
        if let Some(call) = lock(&self.shared.approvals.calls).get_mut(&self.call) {
            call.asks = None;
            let event = Event::SigningOver(self.call);
            self.shared.outlet.tell(Report::Devices(event));
        }
    }
}

/// Whether the service has refused the token somewhere on the way of an answer.
fn wants_a_new_token(end: &Result<Outcome, ApprovalError>) -> bool {
    let is_it = |error: &ApprovalError| *error == ApprovalError::RenewToken;
    let cause = match end {
        Ok(Outcome::Unconfirmed { cause, .. }) => Some(cause),
        _ => None,
    };
    error_in(end).is_some_and(is_it) || cause.is_some_and(is_it)
}

/// The error with which the last call for an answer has ended, if it's one.
fn error_in(end: &Result<Outcome, ApprovalError>) -> Option<&ApprovalError> {
    match end {
        Err(error) => Some(error),
        Ok(Outcome::Changed { now } | Outcome::Unconfirmed { now, .. }) => match now {
            CardNow::Unknown(error) => Some(error),
            CardNow::Waiting(_) | CardNow::NotWaiting { .. } => None,
        },
        Ok(Outcome::DeviceDecided(_) | Outcome::RemovalDecided(_) | Outcome::LinkStopped(_)) => {
            None
        }
    }
}

/// How an answer has ended, for the record. **Never the outcome itself:** its text has the digits.
fn words_for(outcome: &Outcome) -> String {
    let now = |now: &CardNow| match now {
        CardNow::Waiting(_) => "it waits".to_owned(),
        CardNow::NotWaiting { .. } => "it doesn't wait any more".to_owned(),
        CardNow::Unknown(error) => format!("nobody knows how it stands: {}", word_for(error)),
    };
    match outcome {
        Outcome::DeviceDecided(_) | Outcome::RemovalDecided(_) | Outcome::LinkStopped(_) => {
            "confirmed".to_owned()
        }
        Outcome::Changed { now: its } => format!("nothing changed, {}", now(its)),
        Outcome::Unconfirmed { now: its, cause } => {
            format!("not confirmed ({}), {}", word_for(cause), now(its))
        }
    }
}

/// An error of the library for the record. Its texts are the library's own, and a refusal has a code of its own table.
fn word_for(error: &ApprovalError) -> String {
    error.to_string()
}
