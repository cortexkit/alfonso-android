package io.cortexkit.alfonso.chat

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.chat.Admission
import io.cortexkit.alfonso.bridge.chat.AdmissionPage
import io.cortexkit.alfonso.ui.ChatFieldCard
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.words.R

/** A chat that was imported and hasn't started has nothing in it yet, so its card stands where the messages will come. */
val Admission.isOfAnImport get() = this is Admission.ImportStopped || this == Admission.ImportStarting

/**
 * The whole chat is on hold, not just its last message.
 *
 * @param choosesModel opens the list in which a model starts an imported chat again.
 */
@Composable
fun AdmissionNote(note: Admission, choosesModel: () -> Unit = {}, open: (AdmissionPage) -> Unit) = when (note) {
    is Admission.Status -> {
        val label = if (note.temporary) R.string.standing_no_messages_yet else R.string.standing_no_messages
        ChatFieldCard(say(label), null, null) {}
    }
    is Admission.Explained -> {
        val title = when (note.opens) {
            is AdmissionPage.Folders -> say(R.string.chat_folder_approvals)
            AdmissionPage.Computers -> say(R.string.menu_computers)
            null -> null
        }
        ChatFieldCard(say(note.says), say(note.help), title) { note.opens?.let(open) }
    }
    is Admission.ImportStopped -> ChatFieldCard(say(R.string.chat_start_failed), say(note.says), if (note.offersModels) say(R.string.offer_choose_model) else null, choosesModel)
    Admission.ImportStarting -> ChatFieldCard(say(R.string.chat_import_starting), null, null) {}
}
