//! What the documents have to know from the lists.

use phone_views::{ComputerKey, QuestionId};

use super::Meeting;

impl Meeting {
    /// Whether the lists or the connections can be others since the last call. It looks at nothing.
    pub fn documents_may_differ(&mut self) -> bool {
        std::mem::take(&mut self.documents_may_differ)
    }

    /// The same for the links in a room.
    pub fn links_may_differ(&mut self) -> bool {
        std::mem::take(&mut self.links_may_differ)
    }

    /// The computer that lists this question.
    pub fn computer_with(&self, question: &QuestionId) -> Option<ComputerKey> {
        Some(self.views.listed_question(question)?.computer)
    }
}
