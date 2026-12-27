//! The approvals page through the real outgoing queue, its storage and the service readers.

mod list;
mod random;
mod signed_world;

// The same cards and the same pretend phone as in the tests of the page.
use phone_approval_fakes::{
    ordinary_choices as choice_support, phone as support, signed_cards as signed_support,
};
