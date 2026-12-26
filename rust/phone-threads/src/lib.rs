//! Reading a conversation between two Fonsos, without a clock, connection or thread.

mod machine;
mod page;
mod wire;

pub use machine::{Action, Event, Route, Routes, Thread};
pub use page::{Group, Message, OnThread, Phase, Reading, Side, ThreadPage, Urgency};
pub use wire::{End, OPERATION, Position, Query};
