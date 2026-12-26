//! The toy driver. It keeps to the contract of a real one: it only notes the orders. The world of the test carries them to
//! the computers and brings back what comes of them.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use phone_core::{Driver, LibraryStore, MakeDriver, Order, Report, Reports};

#[derive(Default)]
struct Wire {
    orders: VecDeque<Order>,
    reports: Option<Reports>,
    /// The library's part of the open store. It goes before the reports do.
    library: Option<Arc<LibraryStore>>,
    /// The driver hasn't said yet how the phone stands. The world does that.
    is_new: bool,
    /// The driver keeps its reports after its end, as one whose thread hangs.
    never_ends: bool,
    made: u32,
    dropped: u32,
}

/// The world's end of the toy driver.
#[derive(Clone, Default)]
pub struct Net(Arc<Mutex<Wire>>);

struct Toy(Net);

impl Driver for Toy {
    fn take(&mut self, order: Order) {
        self.0.wire(|wire| wire.orders.push_back(order));
    }
}

impl Drop for Toy {
    fn drop(&mut self) {
        // Nothing comes after it, and what was open is over.
        self.0.wire(|wire| {
            wire.orders.clear();
            wire.library = None;
            wire.is_new = false;
            wire.dropped += 1;
        });
        let reports = self.0.wire(|wire| wire.reports.take());
        if self.0.wire(|wire| wire.never_ends) {
            std::mem::forget(reports);
            return;
        }
        drop(reports);
    }
}

impl Net {
    fn wire<T>(&self, with: impl FnOnce(&mut Wire) -> T) -> T {
        with(&mut self.0.lock().expect("nobody panics with it"))
    }

    pub fn maker(&self) -> MakeDriver {
        let net = self.clone();
        Box::new(move |reports, library| {
            net.wire(|wire| {
                wire.reports = Some(reports);
                wire.library = Some(library);
                wire.is_new = true;
                wire.made += 1;
            });
            Box::new(Toy(net.clone()))
        })
    }

    pub fn never_ends(&self, never_ends: bool) {
        self.wire(|wire| wire.never_ends = never_ends);
    }

    /// The library's part of the store, while there is a driver.
    pub fn library(&self) -> Option<Arc<LibraryStore>> {
        self.wire(|wire| wire.library.clone())
    }

    /// The same, once for each driver.
    pub fn is_new(&self) -> Option<Arc<LibraryStore>> {
        self.wire(|wire| {
            let is_new = std::mem::take(&mut wire.is_new);
            wire.library.clone().filter(|_| is_new)
        })
    }

    pub fn next_order(&self) -> Option<Order> {
        self.wire(|wire| wire.orders.pop_front())
    }

    pub fn report(&self, report: Report) {
        self.wire(|wire| {
            if let Some(reports) = &wire.reports {
                reports.send(report);
            }
        });
    }

    pub fn is_there(&self) -> bool {
        self.wire(|wire| wire.reports.is_some())
    }
}
