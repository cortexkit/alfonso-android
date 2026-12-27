// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InRoomsAgreement as FlatInRoomsAgreement
import io.cortexkit.alfonso.bridge.flat.InRoomsAnswered as FlatInRoomsAnswered
import io.cortexkit.alfonso.bridge.flat.InRoomsAnsweredVariant as FlatInRoomsAnsweredVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsAnswers as FlatInRoomsAnswers
import io.cortexkit.alfonso.bridge.flat.InRoomsAuthor as FlatInRoomsAuthor
import io.cortexkit.alfonso.bridge.flat.InRoomsCount as FlatInRoomsCount
import io.cortexkit.alfonso.bridge.flat.InRoomsCountVariant as FlatInRoomsCountVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsFormAnswer as FlatInRoomsFormAnswer
import io.cortexkit.alfonso.bridge.flat.InRoomsHappened as FlatInRoomsHappened
import io.cortexkit.alfonso.bridge.flat.InRoomsHappenedVariant as FlatInRoomsHappenedVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsListedRoom as FlatInRoomsListedRoom
import io.cortexkit.alfonso.bridge.flat.InRoomsMaking as FlatInRoomsMaking
import io.cortexkit.alfonso.bridge.flat.InRoomsMakingState as FlatInRoomsMakingState
import io.cortexkit.alfonso.bridge.flat.InRoomsMakingStateVariant as FlatInRoomsMakingStateVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsNames as FlatInRoomsNames
import io.cortexkit.alfonso.bridge.flat.InRoomsPostRow as FlatInRoomsPostRow
import io.cortexkit.alfonso.bridge.flat.InRoomsQuote as FlatInRoomsQuote
import io.cortexkit.alfonso.bridge.flat.InRoomsQuoteVariant as FlatInRoomsQuoteVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsRow as FlatInRoomsRow
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKey as FlatInRoomsRowKey
import io.cortexkit.alfonso.bridge.flat.InRoomsRowKeyVariant as FlatInRoomsRowKeyVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsShown as FlatInRoomsShown
import io.cortexkit.alfonso.bridge.flat.InRoomsShownVariant as FlatInRoomsShownVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsWay as FlatInRoomsWay
import io.cortexkit.alfonso.bridge.flat.InRoomsWayVariant as FlatInRoomsWayVariant
import io.cortexkit.alfonso.bridge.flat.InRoomsWho as FlatInRoomsWho
import io.cortexkit.alfonso.bridge.flat.InRoomsWhoVariant as FlatInRoomsWhoVariant
import io.cortexkit.alfonso.bridge.rooms.Agreement as AgreementOfRooms
import io.cortexkit.alfonso.bridge.rooms.Answered as AnsweredOfRooms
import io.cortexkit.alfonso.bridge.rooms.Answers as AnswersOfRooms
import io.cortexkit.alfonso.bridge.rooms.Author as AuthorOfRooms
import io.cortexkit.alfonso.bridge.rooms.Count as CountOfRooms
import io.cortexkit.alfonso.bridge.rooms.FormAnswer as FormAnswerOfRooms
import io.cortexkit.alfonso.bridge.rooms.Happened as HappenedOfRooms
import io.cortexkit.alfonso.bridge.rooms.ListedRoom as ListedRoomOfRooms
import io.cortexkit.alfonso.bridge.rooms.Making as MakingOfRooms
import io.cortexkit.alfonso.bridge.rooms.MakingState as MakingStateOfRooms
import io.cortexkit.alfonso.bridge.rooms.Names as NamesOfRooms
import io.cortexkit.alfonso.bridge.rooms.PostRow as PostRowOfRooms
import io.cortexkit.alfonso.bridge.rooms.Quote as QuoteOfRooms
import io.cortexkit.alfonso.bridge.rooms.Row as RowOfRooms
import io.cortexkit.alfonso.bridge.rooms.RowKey as RowKeyOfRooms
import io.cortexkit.alfonso.bridge.rooms.Shown as ShownOfRooms
import io.cortexkit.alfonso.bridge.rooms.Way as WayOfRooms
import io.cortexkit.alfonso.bridge.rooms.Who as WhoOfRooms

/** Each function puts one value into the buffer and returns its place there. */
internal class RoomsDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inRoomsMaking(from: MakingOfRooms): Int {
        val room = text(from.room.text)
        val computer = text(from.computer.text)
        val title = from.title?.let { text(it) } ?: 0
        val state = inRoomsMakingState(from.state)
        val sendId = from.sendId?.let { text(it) } ?: 0
        FlatInRoomsMaking.startInRoomsMaking(to)
        FlatInRoomsMaking.addRoom(to, room)
        FlatInRoomsMaking.addComputer(to, computer)
        FlatInRoomsMaking.addTitle(to, title)
        FlatInRoomsMaking.addKind(to, from.kind.ordinal)
        FlatInRoomsMaking.addState(to, state)
        FlatInRoomsMaking.addSendId(to, sendId)
        return FlatInRoomsMaking.endInRoomsMaking(to)
    }

    fun inRoomsMakingState(from: MakingStateOfRooms): Int = when (from) {
        is MakingStateOfRooms.OnItsWay -> {
            FlatInRoomsMakingState.startInRoomsMakingState(to)
            FlatInRoomsMakingState.addVariant(to, FlatInRoomsMakingStateVariant.OnItsWay)
            from.waitsFor?.let { present { FlatInRoomsMakingState.addWaitsFor(to, it.ordinal) } }
            FlatInRoomsMakingState.endInRoomsMakingState(to)
        }
        is MakingStateOfRooms.Refused -> {
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInRoomsMakingState.startInRoomsMakingState(to)
            FlatInRoomsMakingState.addVariant(to, FlatInRoomsMakingStateVariant.Refused)
            FlatInRoomsMakingState.addReason(to, reason)
            FlatInRoomsMakingState.endInRoomsMakingState(to)
        }
        MakingStateOfRooms.Unknown -> {
            FlatInRoomsMakingState.startInRoomsMakingState(to)
            FlatInRoomsMakingState.addVariant(to, FlatInRoomsMakingStateVariant.Unknown)
            FlatInRoomsMakingState.endInRoomsMakingState(to)
        }
    }

    fun inRoomsListedRoom(from: ListedRoomOfRooms): Int {
        val room = text(from.room.text)
        val computer = text(from.computer.text)
        val title = from.title?.let { text(it) } ?: 0
        val namesYou = from.namesYou?.let { inRoomsCount(it) } ?: 0
        val unread = from.unread?.let { inRoomsCount(it) } ?: 0
        FlatInRoomsListedRoom.startInRoomsListedRoom(to)
        FlatInRoomsListedRoom.addRoom(to, room)
        FlatInRoomsListedRoom.addComputer(to, computer)
        from.silentSince?.let { present { FlatInRoomsListedRoom.addSilentSince(to, it) } }
        FlatInRoomsListedRoom.addTitle(to, title)
        FlatInRoomsListedRoom.addKind(to, from.kind.ordinal)
        FlatInRoomsListedRoom.addState(to, from.state.ordinal)
        from.at?.let { present { FlatInRoomsListedRoom.addAt(to, it) } }
        from.memberCount?.let { present { FlatInRoomsListedRoom.addMemberCount(to, it) } }
        FlatInRoomsListedRoom.addNamesYou(to, namesYou)
        FlatInRoomsListedRoom.addUnread(to, unread)
        from.fault?.let { present { FlatInRoomsListedRoom.addFault(to, it.ordinal) } }
        from.canPost?.let { present { FlatInRoomsListedRoom.addCanPost(to, it) } }
        return FlatInRoomsListedRoom.endInRoomsListedRoom(to)
    }

    fun inRoomsCount(from: CountOfRooms): Int = when (from) {
        is CountOfRooms.Exactly -> {
            FlatInRoomsCount.startInRoomsCount(to)
            FlatInRoomsCount.addVariant(to, FlatInRoomsCountVariant.Exactly)
            FlatInRoomsCount.addNumber(to, from.number)
            FlatInRoomsCount.endInRoomsCount(to)
        }
        CountOfRooms.Over99 -> {
            FlatInRoomsCount.startInRoomsCount(to)
            FlatInRoomsCount.addVariant(to, FlatInRoomsCountVariant.Over99)
            FlatInRoomsCount.endInRoomsCount(to)
        }
    }

    fun inRoomsRow(from: RowOfRooms): Int {
        val key = inRoomsRowKey(from.key)
        val what = inRoomsShown(from.what)
        FlatInRoomsRow.startInRoomsRow(to)
        FlatInRoomsRow.addKey(to, key)
        from.at?.let { present { FlatInRoomsRow.addAt(to, it) } }
        from.seq?.let { present { FlatInRoomsRow.addSeq(to, it) } }
        FlatInRoomsRow.addWhat(to, what)
        return FlatInRoomsRow.endInRoomsRow(to)
    }

    fun inRoomsRowKey(from: RowKeyOfRooms): Int = when (from) {
        is RowKeyOfRooms.Event -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Event)
            FlatInRoomsRowKey.addSeq(to, from.seq)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        is RowKeyOfRooms.Sent -> {
            val command = text(from.command)
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Sent)
            FlatInRoomsRowKey.addCommand(to, command)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        is RowKeyOfRooms.Gap -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.Gap)
            FlatInRoomsRowKey.addAfter(to, from.after)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
        RowKeyOfRooms.New -> {
            FlatInRoomsRowKey.startInRoomsRowKey(to)
            FlatInRoomsRowKey.addVariant(to, FlatInRoomsRowKeyVariant.New)
            FlatInRoomsRowKey.endInRoomsRowKey(to)
        }
    }

    fun inRoomsShown(from: ShownOfRooms): Int = when (from) {
        is ShownOfRooms.Post -> {
            val post = inRoomsPostRow(from.post)
            FlatInRoomsShown.startInRoomsShown(to)
            FlatInRoomsShown.addVariant(to, FlatInRoomsShownVariant.Post)
            FlatInRoomsShown.addPost(to, post)
            FlatInRoomsShown.endInRoomsShown(to)
        }
        is ShownOfRooms.Happened -> {
            val happened = inRoomsHappened(from.happened)
            FlatInRoomsShown.startInRoomsShown(to)
            FlatInRoomsShown.addVariant(to, FlatInRoomsShownVariant.Happened)
            FlatInRoomsShown.addHappened(to, happened)
            FlatInRoomsShown.endInRoomsShown(to)
        }
        is ShownOfRooms.Unreadable -> {
            val author = inRoomsAuthor(from.author)
            FlatInRoomsShown.startInRoomsShown(to)
            FlatInRoomsShown.addVariant(to, FlatInRoomsShownVariant.Unreadable)
            FlatInRoomsShown.addAuthor(to, author)
            FlatInRoomsShown.endInRoomsShown(to)
        }
        is ShownOfRooms.Gap -> {
            FlatInRoomsShown.startInRoomsShown(to)
            FlatInRoomsShown.addVariant(to, FlatInRoomsShownVariant.Gap)
            FlatInRoomsShown.addIsComing(to, from.isComing)
            FlatInRoomsShown.endInRoomsShown(to)
        }
        ShownOfRooms.New -> {
            FlatInRoomsShown.startInRoomsShown(to)
            FlatInRoomsShown.addVariant(to, FlatInRoomsShownVariant.New)
            FlatInRoomsShown.endInRoomsShown(to)
        }
    }

    fun inRoomsPostRow(from: PostRowOfRooms): Int {
        val eventId = from.eventId?.let { text(it) } ?: 0
        val sendId = from.sendId?.let { text(it) } ?: 0
        val author = inRoomsAuthor(from.author)
        val words = text(from.words.text)
        val written = all.words.inWordsWritten(from.written)
        val answers = from.answers?.let { inRoomsAnswers(it) } ?: 0
        val quotes = places(from.quotes) { inRoomsQuote(it) }
        val agreed = places(from.agreed) { inRoomsAgreement(it) }
        FlatInRoomsPostRow.startInRoomsPostRow(to)
        FlatInRoomsPostRow.addSeq(to, from.seq)
        FlatInRoomsPostRow.addEventId(to, eventId)
        FlatInRoomsPostRow.addSendId(to, sendId)
        FlatInRoomsPostRow.addAuthor(to, author)
        FlatInRoomsPostRow.addBegins(to, from.begins)
        FlatInRoomsPostRow.addEnds(to, from.ends)
        FlatInRoomsPostRow.addWords(to, words)
        FlatInRoomsPostRow.addWritten(to, written)
        FlatInRoomsPostRow.addIsCut(to, from.isCut)
        FlatInRoomsPostRow.addNamesYou(to, from.namesYou)
        FlatInRoomsPostRow.addIsUrgent(to, from.isUrgent)
        FlatInRoomsPostRow.addAnswers(to, answers)
        FlatInRoomsPostRow.addQuotes(to, quotes)
        FlatInRoomsPostRow.addUnreadableQuotes(to, from.unreadableQuotes)
        FlatInRoomsPostRow.addAgreed(to, agreed)
        FlatInRoomsPostRow.addYouAgreed(to, from.youAgreed)
        return FlatInRoomsPostRow.endInRoomsPostRow(to)
    }

    fun inRoomsAuthor(from: AuthorOfRooms): Int {
        val who = inRoomsWho(from.who)
        val name = from.name?.let { text(it) } ?: 0
        FlatInRoomsAuthor.startInRoomsAuthor(to)
        FlatInRoomsAuthor.addWho(to, who)
        FlatInRoomsAuthor.addName(to, name)
        return FlatInRoomsAuthor.endInRoomsAuthor(to)
    }

    fun inRoomsWho(from: WhoOfRooms): Int = when (from) {
        WhoOfRooms.You -> {
            FlatInRoomsWho.startInRoomsWho(to)
            FlatInRoomsWho.addVariant(to, FlatInRoomsWhoVariant.You)
            FlatInRoomsWho.endInRoomsWho(to)
        }
        is WhoOfRooms.Member -> {
            val fonso = from.fonso?.let { text(it.text) } ?: 0
            FlatInRoomsWho.startInRoomsWho(to)
            FlatInRoomsWho.addVariant(to, FlatInRoomsWhoVariant.Member)
            FlatInRoomsWho.addFonso(to, fonso)
            FlatInRoomsWho.endInRoomsWho(to)
        }
        WhoOfRooms.Room -> {
            FlatInRoomsWho.startInRoomsWho(to)
            FlatInRoomsWho.addVariant(to, FlatInRoomsWhoVariant.Room)
            FlatInRoomsWho.endInRoomsWho(to)
        }
        WhoOfRooms.Unknown -> {
            FlatInRoomsWho.startInRoomsWho(to)
            FlatInRoomsWho.addVariant(to, FlatInRoomsWhoVariant.Unknown)
            FlatInRoomsWho.endInRoomsWho(to)
        }
    }

    fun inRoomsAnswers(from: AnswersOfRooms): Int {
        val post = inRoomsAnswered(from.post)
        FlatInRoomsAnswers.startInRoomsAnswers(to)
        FlatInRoomsAnswers.addSeq(to, from.seq)
        FlatInRoomsAnswers.addPost(to, post)
        return FlatInRoomsAnswers.endInRoomsAnswers(to)
    }

    fun inRoomsAnswered(from: AnsweredOfRooms): Int = when (from) {
        is AnsweredOfRooms.Here -> {
            val author = inRoomsAuthor(from.author)
            val beginning = text(from.beginning)
            FlatInRoomsAnswered.startInRoomsAnswered(to)
            FlatInRoomsAnswered.addVariant(to, FlatInRoomsAnsweredVariant.Here)
            FlatInRoomsAnswered.addAuthor(to, author)
            FlatInRoomsAnswered.addBeginning(to, beginning)
            FlatInRoomsAnswered.endInRoomsAnswered(to)
        }
        AnsweredOfRooms.NotHere -> {
            FlatInRoomsAnswered.startInRoomsAnswered(to)
            FlatInRoomsAnswered.addVariant(to, FlatInRoomsAnsweredVariant.NotHere)
            FlatInRoomsAnswered.endInRoomsAnswered(to)
        }
        AnsweredOfRooms.Gone -> {
            FlatInRoomsAnswered.startInRoomsAnswered(to)
            FlatInRoomsAnswered.addVariant(to, FlatInRoomsAnsweredVariant.Gone)
            FlatInRoomsAnswered.endInRoomsAnswered(to)
        }
    }

    fun inRoomsQuote(from: QuoteOfRooms): Int = when (from) {
        is QuoteOfRooms.Answer -> {
            val questionId = from.questionId?.let { text(it.text) } ?: 0
            val question = from.question?.let { text(it) } ?: 0
            val answer = text(from.answer)
            val form = places(from.form) { inRoomsFormAnswer(it) }
            FlatInRoomsQuote.startInRoomsQuote(to)
            FlatInRoomsQuote.addVariant(to, FlatInRoomsQuoteVariant.Answer)
            FlatInRoomsQuote.addQuestionId(to, questionId)
            FlatInRoomsQuote.addQuestion(to, question)
            FlatInRoomsQuote.addAnswer(to, answer)
            FlatInRoomsQuote.addForm(to, form)
            from.at?.let { present { FlatInRoomsQuote.addAt(to, it) } }
            from.channel?.let { present { FlatInRoomsQuote.addChannel(to, it.ordinal) } }
            FlatInRoomsQuote.endInRoomsQuote(to)
        }
        is QuoteOfRooms.Clarification -> {
            val questionId = from.questionId?.let { text(it.text) } ?: 0
            val question = from.question?.let { text(it) } ?: 0
            val words = text(from.words)
            FlatInRoomsQuote.startInRoomsQuote(to)
            FlatInRoomsQuote.addVariant(to, FlatInRoomsQuoteVariant.Clarification)
            FlatInRoomsQuote.addQuestionId(to, questionId)
            FlatInRoomsQuote.addQuestion(to, question)
            FlatInRoomsQuote.addWords(to, words)
            from.at?.let { present { FlatInRoomsQuote.addAt(to, it) } }
            from.channel?.let { present { FlatInRoomsQuote.addChannel(to, it.ordinal) } }
            FlatInRoomsQuote.endInRoomsQuote(to)
        }
        is QuoteOfRooms.Message -> {
            val words = text(from.words)
            FlatInRoomsQuote.startInRoomsQuote(to)
            FlatInRoomsQuote.addVariant(to, FlatInRoomsQuoteVariant.Message)
            FlatInRoomsQuote.addWords(to, words)
            FlatInRoomsQuote.endInRoomsQuote(to)
        }
    }

    fun inRoomsFormAnswer(from: FormAnswerOfRooms): Int {
        val title = text(from.title)
        val subtitle = from.subtitle?.let { text(it) } ?: 0
        val chosen = from.chosen?.let { places(it, evenIfEmpty = true) { text(it) } } ?: 0
        FlatInRoomsFormAnswer.startInRoomsFormAnswer(to)
        FlatInRoomsFormAnswer.addTitle(to, title)
        FlatInRoomsFormAnswer.addSubtitle(to, subtitle)
        FlatInRoomsFormAnswer.addChosen(to, chosen)
        return FlatInRoomsFormAnswer.endInRoomsFormAnswer(to)
    }

    fun inRoomsAgreement(from: AgreementOfRooms): Int {
        val author = inRoomsAuthor(from.author)
        val note = from.note?.let { text(it) } ?: 0
        FlatInRoomsAgreement.startInRoomsAgreement(to)
        FlatInRoomsAgreement.addAuthor(to, author)
        FlatInRoomsAgreement.addNote(to, note)
        from.at?.let { present { FlatInRoomsAgreement.addAt(to, it) } }
        return FlatInRoomsAgreement.endInRoomsAgreement(to)
    }

    fun inRoomsHappened(from: HappenedOfRooms): Int = when (from) {
        is HappenedOfRooms.Came -> {
            val names = inRoomsNames(from.names)
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Came)
            FlatInRoomsHappened.addNames(to, names)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
        is HappenedOfRooms.Invited -> {
            val by = inRoomsAuthor(from.by)
            val whom = inRoomsNames(from.whom)
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Invited)
            FlatInRoomsHappened.addBy(to, by)
            FlatInRoomsHappened.addWhom(to, whom)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
        is HappenedOfRooms.Left -> {
            val names = inRoomsNames(from.names)
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Left)
            FlatInRoomsHappened.addNames(to, names)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
        is HappenedOfRooms.Removed -> {
            val names = inRoomsNames(from.names)
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Removed)
            FlatInRoomsHappened.addNames(to, names)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
        HappenedOfRooms.Began -> {
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Began)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
        is HappenedOfRooms.Ended -> {
            val author = inRoomsAuthor(from.author)
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Ended)
            FlatInRoomsHappened.addAuthor(to, author)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
        is HappenedOfRooms.Cancelled -> {
            val author = inRoomsAuthor(from.author)
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Cancelled)
            FlatInRoomsHappened.addAuthor(to, author)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
        is HappenedOfRooms.Agreed -> {
            val agreement = inRoomsAgreement(from.agreement)
            FlatInRoomsHappened.startInRoomsHappened(to)
            FlatInRoomsHappened.addVariant(to, FlatInRoomsHappenedVariant.Agreed)
            FlatInRoomsHappened.addAgreement(to, agreement)
            FlatInRoomsHappened.endInRoomsHappened(to)
        }
    }

    fun inRoomsNames(from: NamesOfRooms): Int {
        val first = places(from.first) { inRoomsAuthor(it) }
        FlatInRoomsNames.startInRoomsNames(to)
        FlatInRoomsNames.addFirst(to, first)
        FlatInRoomsNames.addOthers(to, from.others)
        return FlatInRoomsNames.endInRoomsNames(to)
    }

    fun inRoomsWay(from: WayOfRooms): Int = when (from) {
        is WayOfRooms.Here -> {
            val row = inRoomsRowKey(from.row)
            FlatInRoomsWay.startInRoomsWay(to)
            FlatInRoomsWay.addVariant(to, FlatInRoomsWayVariant.Here)
            FlatInRoomsWay.addRow(to, row)
            FlatInRoomsWay.endInRoomsWay(to)
        }
        WayOfRooms.Coming -> {
            FlatInRoomsWay.startInRoomsWay(to)
            FlatInRoomsWay.addVariant(to, FlatInRoomsWayVariant.Coming)
            FlatInRoomsWay.endInRoomsWay(to)
        }
        WayOfRooms.Gone -> {
            FlatInRoomsWay.startInRoomsWay(to)
            FlatInRoomsWay.addVariant(to, FlatInRoomsWayVariant.Gone)
            FlatInRoomsWay.endInRoomsWay(to)
        }
    }
}
