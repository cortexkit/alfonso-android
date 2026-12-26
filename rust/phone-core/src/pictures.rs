//! What the Fonsos' pictures need beside decisions: a library that draws, a folder, and a thread.
//!
//! [`phone_pictures`] decides which picture is fetched, drawn and shown, and does nothing itself. The work loop asks it at
//! the end of each turn, in `meeting/faces`. What it wants done goes to three places:
//!
//! - a call to a computer to the driver, like every other;
//! - a genome, what a picture is drawn from, to the thread of the storage;
//! - a picture, and everything that has to do with its file, to the drawing thread in [`easel`]. On a cheap phone, a picture
//!   takes up to a tenth of a second. This thread stands behind all others, and only what they leave over is spent on it.
//!
//! [`drawing`] calls the library, [`folder`] knows how a file looks, and [`wants`] puts the pages in their order.

pub(crate) mod drawing;
pub(crate) mod easel;
pub(crate) mod folder;
pub(crate) mod wants;
