// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InWorkerLoss as FlatInWorkerLoss
import io.cortexkit.alfonso.bridge.flat.InWorkerNotice as FlatInWorkerNotice
import io.cortexkit.alfonso.bridge.flat.InWorkerNoticeVariant as FlatInWorkerNoticeVariant
import io.cortexkit.alfonso.bridge.flat.InWorkerQuestion as FlatInWorkerQuestion
import io.cortexkit.alfonso.bridge.flat.InWorkerView as FlatInWorkerView
import io.cortexkit.alfonso.bridge.worker.Action as ActionOfWorker
import io.cortexkit.alfonso.bridge.worker.Loss as LossOfWorker
import io.cortexkit.alfonso.bridge.worker.Notice as NoticeOfWorker
import io.cortexkit.alfonso.bridge.worker.Question as QuestionOfWorker
import io.cortexkit.alfonso.bridge.worker.State as StateOfWorker
import io.cortexkit.alfonso.bridge.worker.View as ViewOfWorker

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class WorkerReader(private val all: DownReader) {
    private val inWorkerQuestionLoss = FlatInWorkerLoss()
    private val inWorkerViewNotice = FlatInWorkerNotice()
    private val inWorkerViewQuestion = FlatInWorkerQuestion()

    fun inWorkerView(from: FlatInWorkerView): ViewOfWorker = ViewOfWorker(
        mark = from.mark(),
        reserves = from.reserves(),
        state = if (from.hasState()) inWorkerState(from.state()) else null,
        actions = list(from.actionsLength()) { inWorkerAction(from.actions(it)) },
        sending = if (from.hasSending()) inWorkerAction(from.sending()) else null,
        question = from.question(inWorkerViewQuestion)?.let { inWorkerQuestion(it) },
        notice = from.notice(inWorkerViewNotice)?.let { inWorkerNotice(it) },
    )

    fun inWorkerState(number: Int): StateOfWorker = StateOfWorker.entries[number]

    fun inWorkerAction(number: Int): ActionOfWorker = ActionOfWorker.entries[number]

    fun inWorkerQuestion(from: FlatInWorkerQuestion): QuestionOfWorker = QuestionOfWorker(
        loss = from.loss(inWorkerQuestionLoss)?.let { inWorkerLoss(it) },
        ready = from.ready(),
        mark = from.mark(),
    )

    fun inWorkerLoss(from: FlatInWorkerLoss): LossOfWorker = LossOfWorker(
        commits = from.commits(),
        uncommitted = from.uncommitted(),
    )

    fun inWorkerNotice(from: FlatInWorkerNotice): NoticeOfWorker = when (val variant = from.variant()) {
        FlatInWorkerNoticeVariant.Busy -> NoticeOfWorker.Busy
        FlatInWorkerNoticeVariant.OnlyFonso -> NoticeOfWorker.OnlyFonso
        FlatInWorkerNoticeVariant.PauseUnsupported -> NoticeOfWorker.PauseUnsupported
        FlatInWorkerNoticeVariant.NotFound -> NoticeOfWorker.NotFound
        FlatInWorkerNoticeVariant.OnlyLooks -> NoticeOfWorker.OnlyLooks
        FlatInWorkerNoticeVariant.Campaign -> NoticeOfWorker.Campaign
        FlatInWorkerNoticeVariant.CampaignPaused -> NoticeOfWorker.CampaignPaused
        FlatInWorkerNoticeVariant.Refused -> NoticeOfWorker.Refused(code = from.code())
        FlatInWorkerNoticeVariant.NoAnswer -> NoticeOfWorker.NoAnswer
        else -> throw BadBytes("NoticeOfWorker $variant")
    }
}
