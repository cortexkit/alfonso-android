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
        State.PausedByFonso -> nameOf(fonso)?.let { say(R.string.worker_paused_by_fonso, it) } ?: say(R.string.worker_paused_by_fonso_unknown)
        State.WaitsForAccount -> say(R.string.worker_waits_account)
        State.Resuming -> say(R.string.worker_resuming)
        State.Ended, State.Unknown, null -> null
    }

    fun notice(notice: Notice, fonso: String?, computer: ComputerName?): Sentence = when (notice) {
        Notice.Busy -> say(R.string.worker_busy)
        Notice.OnlyFonso -> nameOf(fonso)?.let { say(R.string.worker_only_fonso, it) } ?: say(R.string.worker_only_fonso_unknown)
        Notice.PauseUnsupported -> say(R.string.worker_unsupported)
        Notice.NotFound -> say(R.string.worker_not_found, computer.calledComputer())
        Notice.OnlyLooks -> say(R.string.worker_only_looks, computer.calledComputer())
        Notice.Campaign -> say(R.string.worker_campaign)
        Notice.CampaignPaused -> nameOf(fonso)?.let { say(R.string.worker_campaign_paused, it) } ?: say(R.string.worker_campaign_paused_unknown)
        is Notice.Refused -> say(R.string.worker_refused, computer.calledComputer())
        Notice.NoAnswer -> say(R.string.worker_no_answer, computer.calledComputer())
    }

    fun loss(loss: Loss?): Sentence? = when {
        loss == null -> say(R.string.worker_unknown_loss)
        loss.commits > 0 && loss.uncommitted -> count(R.plurals.worker_loss_both, loss.commits)
        loss.commits > 0 -> count(R.plurals.worker_loss_commits, loss.commits)
        loss.uncommitted -> say(R.string.worker_loss_files)
        else -> null
    }

    /** The passage about each kind of loss is emphasized, not a separate sentence for TalkBack. */
    fun lossesToMark(loss: Loss?): List<Sentence> = listOfNotNull(
        loss?.commits?.takeIf { it > 0 }?.let { count(R.plurals.worker_commit_count, it) },
        if (loss?.uncommitted == true) say(R.string.worker_uncommitted) else null,
    )

    fun fonsoSees(fonso: String?): Sentence =
        nameOf(fonso)?.let { say(R.string.worker_fonso_sees, it) } ?: say(R.string.worker_fonso_sees_unknown)
}
