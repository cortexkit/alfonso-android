package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.CardPrompt
import io.cortexkit.alfonso.bridge.CheckFor
import io.cortexkit.alfonso.bridge.Prompt
import io.cortexkit.alfonso.bridge.PromptSheet
import io.cortexkit.alfonso.bridge.Sheet
import io.cortexkit.alfonso.bridge.approval.Check
import io.cortexkit.alfonso.bridge.devices.PromptFor
import io.cortexkit.alfonso.bridge.Sentence as PromptSentence

/**
 * What stands on Android's own page for a finger, a face or the screen lock. The three have places of their own there.
 *
 * Android takes no page without a title, so nobody may leave it empty.
 */
data class PromptPage(val title: Line, val second: Line? = null, val text: Sentence? = null)

/** The words on Android's own page when it checks the person. */
object PromptWords {
    fun page(sheet: PromptSheet): PromptPage = when (sheet) {
        is Sheet.CheckPerson -> check(sheet.check)
        is Sheet.CheckFor -> checkFor(sheet.what)
        is Sheet.CheckToRun -> checkToRun(sheet.title)
        is Sheet.SignApproval -> prompt(sheet.what).let { PromptPage(Line.Ours(it.title), text = it.text) }
    }

    /** Before a yes: what the person has just read on the card, who asks, and what they have tapped. */
    fun check(check: Check) = PromptPage(ApprovalWords.checkTitle(check), Line.Ours(ApprovalWords.checkLine(check)))

    /** Its own sentence isn't written yet. The page behind it says what it's for. */
    @Suppress("UNUSED_PARAMETER")
    fun checkFor(what: CheckFor) = PromptPage(Line.Ours(say(R.string.prompt_its_you)))

    /** Its own sentence isn't written yet. Until then the command's [title] stands below, in the words of its service. */
    fun checkToRun(title: String) =
        PromptPage(Line.Ours(say(R.string.prompt_its_you)), title.ifBlank { null }?.let(Line::Own))

    /**
     * The words when this phone signs something.
     *
     * **They are always the same for each kind,** and nothing that came from outside can get into them: the function has no place for a
     * name. A device could call itself something that changes what a person believes to allow.
     */
    fun prompt(prompt: Prompt): Heading = when (prompt) {
        is Prompt.Account -> account(prompt.what)
        is Prompt.Card -> Heading(card(prompt.kind), say(R.string.prompt_card_text))
        is Prompt.Feature -> Heading(
            when (prompt.sentence) {
                PromptSentence.ItsYou -> say(R.string.prompt_its_you)
                // The page behind it says which ones they are, as on the page of the permissions.
                PromptSentence.ConfirmsPermission -> say(R.string.prompt_permission)
                PromptSentence.InstallsWithPermissions -> say(R.string.permission_install_use)
                PromptSentence.MakesRecoveryFile -> say(R.string.prompt_recovery_file)
                PromptSentence.DeletesSavedKey -> say(R.string.prompt_delete_saved_key)
            },
        )
    }

    private fun account(what: PromptFor): Heading = when (what) {
        PromptFor.SetUp -> Heading(say(R.string.prompt_set_up))
        PromptFor.ApproveDevice -> Heading(say(R.string.prompt_approve_device))
        PromptFor.CancelDevice -> Heading(say(R.string.prompt_cancel_device))
        PromptFor.RemoveDevice -> Heading(say(R.string.prompt_remove_device))
        PromptFor.ReplaceToken -> Heading(say(R.string.prompt_replace_token))
        PromptFor.CancelRemoval -> Heading(say(R.string.prompt_cancel_removal))
        PromptFor.StopLink -> Heading(say(R.string.prompt_stop_link))
        PromptFor.Leave -> Heading(say(R.string.prompt_leave), say(R.string.prompt_leave_text))
    }

    private fun card(kind: CardPrompt): Sentence = when (kind) {
        CardPrompt.Permission -> say(R.string.prompt_permission)
        CardPrompt.SavedKey -> say(R.string.prompt_saved_key)
        CardPrompt.Settings -> say(R.string.prompt_settings)
        CardPrompt.Automation -> say(R.string.prompt_automation)
        CardPrompt.VaultAccess -> say(R.string.prompt_vault)
    }
}
