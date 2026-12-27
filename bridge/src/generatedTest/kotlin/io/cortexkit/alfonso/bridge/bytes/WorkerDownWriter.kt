// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InWorkerLoss as FlatInWorkerLoss
import io.cortexkit.alfonso.bridge.flat.InWorkerNotice as FlatInWorkerNotice
import io.cortexkit.alfonso.bridge.flat.InWorkerNoticeVariant as FlatInWorkerNoticeVariant
import io.cortexkit.alfonso.bridge.flat.InWorkerQuestion as FlatInWorkerQuestion
import io.cortexkit.alfonso.bridge.flat.InWorkerView as FlatInWorkerView
import io.cortexkit.alfonso.bridge.worker.Loss as LossOfWorker
import io.cortexkit.alfonso.bridge.worker.Notice as NoticeOfWorker
import io.cortexkit.alfonso.bridge.worker.Question as QuestionOfWorker
import io.cortexkit.alfonso.bridge.worker.View as ViewOfWorker

/** Each function puts one value into the buffer and returns its place there. */
internal class WorkerDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inWorkerView(from: ViewOfWorker): Int {
        val actions = ordinals(from.actions) { it.ordinal }
        val question = from.question?.let { inWorkerQuestion(it) } ?: 0
        val notice = from.notice?.let { inWorkerNotice(it) } ?: 0
        FlatInWorkerView.startInWorkerView(to)
        FlatInWorkerView.addMark(to, from.mark)
        FlatInWorkerView.addReserves(to, from.reserves)
        from.state?.let { present { FlatInWorkerView.addState(to, it.ordinal) } }
        FlatInWorkerView.addActions(to, actions)
        from.sending?.let { present { FlatInWorkerView.addSending(to, it.ordinal) } }
        FlatInWorkerView.addQuestion(to, question)
        FlatInWorkerView.addNotice(to, notice)
        return FlatInWorkerView.endInWorkerView(to)
    }

    fun inWorkerQuestion(from: QuestionOfWorker): Int {
        val loss = from.loss?.let { inWorkerLoss(it) } ?: 0
        FlatInWorkerQuestion.startInWorkerQuestion(to)
        FlatInWorkerQuestion.addLoss(to, loss)
        FlatInWorkerQuestion.addReady(to, from.ready)
        FlatInWorkerQuestion.addMark(to, from.mark)
        return FlatInWorkerQuestion.endInWorkerQuestion(to)
    }

    fun inWorkerLoss(from: LossOfWorker): Int {
        FlatInWorkerLoss.startInWorkerLoss(to)
        FlatInWorkerLoss.addCommits(to, from.commits)
        FlatInWorkerLoss.addUncommitted(to, from.uncommitted)
        return FlatInWorkerLoss.endInWorkerLoss(to)
    }

    fun inWorkerNotice(from: NoticeOfWorker): Int = when (from) {
        NoticeOfWorker.Busy -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.Busy)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        NoticeOfWorker.OnlyFonso -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.OnlyFonso)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        NoticeOfWorker.PauseUnsupported -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.PauseUnsupported)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        NoticeOfWorker.NotFound -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.NotFound)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        NoticeOfWorker.OnlyLooks -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.OnlyLooks)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        NoticeOfWorker.Campaign -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.Campaign)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        NoticeOfWorker.CampaignPaused -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.CampaignPaused)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        is NoticeOfWorker.Refused -> {
            val code = text(from.code)
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.Refused)
            FlatInWorkerNotice.addCode(to, code)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
        NoticeOfWorker.NoAnswer -> {
            FlatInWorkerNotice.startInWorkerNotice(to)
            FlatInWorkerNotice.addVariant(to, FlatInWorkerNoticeVariant.NoAnswer)
            FlatInWorkerNotice.endInWorkerNotice(to)
        }
    }
}
