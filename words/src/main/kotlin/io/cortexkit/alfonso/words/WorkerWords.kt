package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.worker.Action
import io.cortexkit.alfonso.bridge.worker.Loss
import io.cortexkit.alfonso.bridge.worker.Notice
import io.cortexkit.alfonso.bridge.worker.State

/** The app's words for worker controls. Refusals never supply anything but a code. */
object WorkerWords {
    fun action(action: Action, sending: Boolean = false): Sentence = say(when (action) {
        Action.Pause -> if (sending) R.string.worker_pausing else R.string.flow_pause
        Action.Resume -> if (sending) R.string.worker_resuming else R.string.flow_resume
        Action.Cancel -> if (sending) R.string.shells_stopping else R.string.worker_stop_ask
    })

    fun state(state: State?, fonso: String?): Sentence? = when (state) {
        State.Running -> say(R.string.details_running)
        State.Paused -> say(R.string.details_paused)
        State.PausedByYou -> say(R.string.worker_paused_by_you)
        State.PausedByFonso -> say(R.string.worker_paused_by_fonso, theFonso(fonso))
        State.WaitsForAccount -> say(R.string.worker_waits_account)
        State.Resuming -> say(R.string.worker_resuming)
        State.Ended, State.Unknown, null -> null
    }

    fun notice(notice: Notice, fonso: String?, computer: ComputerName?): Sentence = when (notice) {
        Notice.Busy -> say(R.string.worker_busy)
        Notice.OnlyFonso -> say(R.string.worker_only_fonso, theFonso(fonso))
        Notice.PauseUnsupported -> say(R.string.worker_unsupported)
        Notice.NotFound -> say(R.string.worker_not_found, computer.inside())
        Notice.OnlyLooks -> say(R.string.worker_only_looks, computer.inside())
        Notice.Campaign -> say(R.string.worker_campaign)
        Notice.CampaignPaused -> say(R.string.worker_campaign_paused, theFonso(fonso))
        is Notice.Refused -> say(R.string.worker_refused, computer.first())
        Notice.NoAnswer -> say(R.string.worker_no_answer, computer.first())
    }

    fun loss(loss: Loss?): Sentence? = when {
        loss == null -> say(R.string.worker_unknown_loss)
        loss.commits > 0 && loss.uncommitted -> count(R.plurals.worker_loss_both, loss.commits, words(R.string.worker_uncommitted))
        loss.commits > 0 -> count(R.plurals.worker_loss_commits, loss.commits)
        loss.uncommitted -> say(R.string.worker_loss_files, words(R.string.worker_uncommitted))
        else -> null
    }

    /** The passage about each kind of loss is emphasized, not a separate sentence for TalkBack. */
    fun lossesToMark(loss: Loss?): List<Sentence> = listOfNotNull(
        loss?.commits?.takeIf { it > 0 }?.let { count(R.plurals.worker_commit_count, it) },
        if (loss?.uncommitted == true) say(R.string.worker_uncommitted) else null,
    )

    fun fonsoSees(fonso: String?): Sentence = say(R.string.worker_fonso_sees, theFonsoFirst(fonso))
}
