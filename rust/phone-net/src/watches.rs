//! The watches of one computer.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use cortexkit_fed_client::{Watch, WatchError};
use futures_util::StreamExt as _;
use phone_core::phone_chat::Number;
use phone_core::{Call, ChatRefusal, ChatReport, Report, SessionId, WatchEnd, WatchId};
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::oneshot;
use tokio::time::{Instant, timeout};

use crate::computer::{Computer, Session, Shared, since};
use crate::meanings::{self, WatchOver};
use crate::record::Line;

/// A computer that hasn't opened a watch after this time is taken for one that can't now. It can take a minute and a half
/// itself to find out that a service doesn't start.
const OPENING: Duration = Duration::from_secs(20);

/// What the task of the watches has to do.
pub(crate) enum WatchOrder {
    Open(Whose, SessionId, Call),
    Close(Whose),
}

/// Whose watch it is. The keeper, the open chat and the features count theirs each for itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Whose {
    Keeper(WatchId),
    Chat(Number),
    Feature(Number),
}

impl Whose {
    /// What the open chat or a feature hears. The keeper has reports of its own.
    fn report(self, said: impl FnOnce(Number) -> ChatReport) -> Option<Report> {
        match self {
            Self::Keeper(_) => None,
            Self::Chat(number) => Some(Report::Chat(said(number))),
            Self::Feature(number) => Some(Report::Feature(said(number))),
        }
    }
}

/// Asks a watch to end. It answers when the goodbye is on its way.
type Goodbye = oneshot::Sender<oneshot::Sender<()>>;

/// Opens and closes the watches of one computer in the order in which it's ordered.
///
/// A computer has a limited number of places for watches. A goodbye that is overtaken by the next watch costs one more place
/// for a moment, and that can be the one that isn't there.
pub(crate) async fn run(
    shared: Arc<Shared>,
    computer: Arc<Computer>,
    mut orders: UnboundedReceiver<WatchOrder>,
) {
    let mut open: HashMap<Whose, (Arc<Session>, Goodbye)> = HashMap::new();
    while let Some(order) = orders.recv().await {
        match order {
            WatchOrder::Open(id, session, call) => {
                open.retain(|_, (_, goodbye)| !goodbye.is_closed());
                // An order for a session that is over is thrown away. The report of its end is on its way.
                let Some(session) = computer.session_with(session) else {
                    continue;
                };
                let begun = Instant::now();
                #[cfg(feature = "traffic")]
                let bytes_out = call.params.len();
                let made = tokio::select! {
                    biased;
                    () = session.over() => continue,
                    made = session.wire.open_watch(call.service, call.operation, call.params.into_bytes()) => made,
                };
                let its = Its {
                    shared: shared.clone(),
                    computer: computer.clone(),
                    session: session.clone(),
                    id,
                    operation: call.operation,
                    #[cfg(feature = "traffic")]
                    service: call.service,
                    #[cfg(feature = "traffic")]
                    bytes_out,
                    begun,
                };
                match made {
                    Ok(watch) => {
                        let (goodbye, is_asked) = oneshot::channel();
                        open.insert(id, (session, goodbye));
                        shared.tasks.spawn(its.follow(watch, is_asked));
                    }
                    Err(error) => its.ended(Some(&error)),
                }
            }
            WatchOrder::Close(id) => {
                let Some((session, goodbye)) = open.remove(&id) else {
                    continue;
                };
                let (sent, is_sent) = oneshot::channel();
                // When the watch or its session has ended by itself, nobody has to say goodbye.
                if goodbye.send(sent).is_ok() {
                    tokio::select! {
                        biased;
                        () = session.over() => {}
                        _ = is_sent => {}
                    }
                }
            }
        }
    }
}

/// What belongs to one watch.
struct Its {
    shared: Arc<Shared>,
    computer: Arc<Computer>,
    session: Arc<Session>,
    id: Whose,
    operation: &'static str,
    #[cfg(feature = "traffic")]
    service: &'static str,
    #[cfg(feature = "traffic")]
    bytes_out: usize,
    begun: Instant,
}

impl Its {
    /// Hands on every notice at once, until the watch ends. **So nothing else happens here.** What the app doesn't take lies in the
    /// library, which has room for 1,024 notices of one watch and for 8 MiB of all together. When that's used up, it ends the watch that
    /// has the most as one that has `lagged`, and the others go on. It's then opened again like any other that has ended, and what is
    /// missing is read anew.
    async fn follow(self, mut watch: Watch, mut is_asked: oneshot::Receiver<oneshot::Sender<()>>) {
        let opened = tokio::select! {
            biased;
            () = self.session.over() => return,
            Ok(sent) = &mut is_asked => return say_goodbye(watch, sent).await,
            opened = timeout(OPENING, watch.opened()) => opened,
        };
        match opened {
            Ok(Ok(())) => {}
            Ok(Err(error)) => return self.ended(Some(&error)),
            Err(_) => {
                watch.unsubscribe().await;
                let late = ChatRefusal::WayLost("nobody has opened the watch".to_owned());
                return self.over(WatchOver::Ended(WatchEnd::NotNow), Err(late));
            }
        }
        let opened = Line::WatchOpened(self.computer.number, self.operation);
        self.shared.note(opened);
        #[cfg(feature = "traffic")]
        if let Some(observe) = &self.shared.traffic {
            let ticket = match self.id {
                Whose::Keeper(id) => crate::TrafficTicket::Watch(id),
                Whose::Chat(number) => crate::TrafficTicket::ChatWatch(number.0),
                Whose::Feature(number) => crate::TrafficTicket::FeatureWatch(number.0),
            };
            observe(crate::Traffic {
                ticket,
                computer: self.computer.number,
                service: self.service,
                operation: self.operation,
                is_watch: true,
                bytes_out: self.bytes_out,
                bytes_back: 0,
                took_ms: since(self.begun),
                end: crate::TrafficEnd::Answer,
            });
        }
        if let Some(stands) = self.id.report(ChatReport::WatchStands) {
            self.shared.outlet.tell(stands);
        }
        let end: Option<WatchError> = loop {
            tokio::select! {
                biased;
                () = self.session.over() => return,
                Ok(sent) = &mut is_asked => return say_goodbye(watch, sent).await,
                notice = watch.next() => match notice {
                    Some(Ok(body)) => self.shared.outlet.tell(match self.id {
                        Whose::Keeper(id) => Report::Notice(id, body),
                        Whose::Chat(number) => Report::Chat(ChatReport::Notice(number, body)),
                        Whose::Feature(number) => {
                            Report::Feature(ChatReport::Notice(number, body))
                        }
                    }),
                    Some(Err(error)) => break Some(error),
                    None => break None,
                },
            }
        };
        self.ended(end.as_ref());
    }

    fn ended(self, error: Option<&WatchError>) {
        self.over(meanings::watch(error), meanings::chat_watch(error));
    }

    /// Reports the end, or has the end of the session reported.
    fn over(self, over: WatchOver, for_a_chat: Result<(), ChatRefusal>) {
        if self.session.is_over() {
            return;
        }
        self.shared.note(Line::WatchEnded {
            computer: self.computer.number,
            operation: self.operation,
            end: match over {
                WatchOver::Ended(end) => format!("{end:?}"),
                WatchOver::SessionOver => "SessionOver".to_owned(),
            },
            lasted: since(self.begun),
        });
        match over {
            WatchOver::Ended(end) => {
                (self.shared.outlet).tell(match self.id {
                    Whose::Keeper(id) => Report::WatchEnded(id, end),
                    Whose::Chat(number) => Report::Chat(ChatReport::WatchEnded(number, for_a_chat)),
                    Whose::Feature(number) => {
                        Report::Feature(ChatReport::WatchEnded(number, for_a_chat))
                    }
                });
            }
            WatchOver::SessionOver => self.session.lose(),
        }
    }
}

/// The goodbye is in the list of what goes out when this returns. The library keeps the place until the computer has
/// answered it, and throws away what still arrives.
async fn say_goodbye(mut watch: Watch, sent: oneshot::Sender<()>) {
    watch.unsubscribe().await;
    let _ = sent.send(());
}
