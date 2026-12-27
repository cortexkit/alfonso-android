// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.QuestionId
import io.cortexkit.alfonso.bridge.RoomId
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
import io.cortexkit.alfonso.bridge.flat.InWordsWritten as FlatInWordsWritten
import io.cortexkit.alfonso.bridge.rooms.Addresses as AddressesOfRooms
import io.cortexkit.alfonso.bridge.rooms.Agreement as AgreementOfRooms
import io.cortexkit.alfonso.bridge.rooms.Answered as AnsweredOfRooms
import io.cortexkit.alfonso.bridge.rooms.Answers as AnswersOfRooms
import io.cortexkit.alfonso.bridge.rooms.Author as AuthorOfRooms
import io.cortexkit.alfonso.bridge.rooms.Channel as ChannelOfRooms
import io.cortexkit.alfonso.bridge.rooms.Count as CountOfRooms
import io.cortexkit.alfonso.bridge.rooms.Fault as FaultOfRooms
import io.cortexkit.alfonso.bridge.rooms.FormAnswer as FormAnswerOfRooms
import io.cortexkit.alfonso.bridge.rooms.Happened as HappenedOfRooms
import io.cortexkit.alfonso.bridge.rooms.HubTrouble as HubTroubleOfRooms
import io.cortexkit.alfonso.bridge.rooms.ListedRoom as ListedRoomOfRooms
import io.cortexkit.alfonso.bridge.rooms.Making as MakingOfRooms
import io.cortexkit.alfonso.bridge.rooms.MakingState as MakingStateOfRooms
import io.cortexkit.alfonso.bridge.rooms.Names as NamesOfRooms
import io.cortexkit.alfonso.bridge.rooms.PostRow as PostRowOfRooms
import io.cortexkit.alfonso.bridge.rooms.Quote as QuoteOfRooms
import io.cortexkit.alfonso.bridge.rooms.RoomKind as RoomKindOfRooms
import io.cortexkit.alfonso.bridge.rooms.RoomState as RoomStateOfRooms
import io.cortexkit.alfonso.bridge.rooms.Row as RowOfRooms
import io.cortexkit.alfonso.bridge.rooms.RowKey as RowKeyOfRooms
import io.cortexkit.alfonso.bridge.rooms.Rsvp as RsvpOfRooms
import io.cortexkit.alfonso.bridge.rooms.Shown as ShownOfRooms
import io.cortexkit.alfonso.bridge.rooms.Way as WayOfRooms
import io.cortexkit.alfonso.bridge.rooms.Who as WhoOfRooms
import io.cortexkit.alfonso.bridge.rooms.Words as WordsOfRooms

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class RoomsReader(private val all: DownReader) {
    private val inRoomsAgreementAuthor = FlatInRoomsAuthor()
    private val inRoomsAnsweredHereAuthor = FlatInRoomsAuthor()
    private val inRoomsAnswersPost = FlatInRoomsAnswered()
    private val inRoomsAuthorWho = FlatInRoomsWho()
    private val inRoomsHappenedAgreedAgreement = FlatInRoomsAgreement()
    private val inRoomsHappenedCameNames = FlatInRoomsNames()
    private val inRoomsHappenedCancelledAuthor = FlatInRoomsAuthor()
    private val inRoomsHappenedEndedAuthor = FlatInRoomsAuthor()
    private val inRoomsHappenedInvitedBy = FlatInRoomsAuthor()
    private val inRoomsHappenedInvitedWhom = FlatInRoomsNames()
    private val inRoomsHappenedLeftNames = FlatInRoomsNames()
    private val inRoomsHappenedRemovedNames = FlatInRoomsNames()
    private val inRoomsListedRoomNamesYou = FlatInRoomsCount()
    private val inRoomsListedRoomUnread = FlatInRoomsCount()
    private val inRoomsMakingState = FlatInRoomsMakingState()
    private val inRoomsNamesFirst = FlatInRoomsAuthor()
    private val inRoomsPostRowAgreed = FlatInRoomsAgreement()
    private val inRoomsPostRowAnswers = FlatInRoomsAnswers()
    private val inRoomsPostRowAuthor = FlatInRoomsAuthor()
    private val inRoomsPostRowQuotes = FlatInRoomsQuote()
    private val inRoomsPostRowWritten = FlatInWordsWritten()
    private val inRoomsQuoteAnswerForm = FlatInRoomsFormAnswer()
    private val inRoomsRowKey = FlatInRoomsRowKey()
    private val inRoomsRowWhat = FlatInRoomsShown()
    private val inRoomsShownHappenedHappened = FlatInRoomsHappened()
    private val inRoomsShownPostPost = FlatInRoomsPostRow()
    private val inRoomsShownUnreadableAuthor = FlatInRoomsAuthor()
    private val inRoomsWayHereRow = FlatInRoomsRowKey()

    fun inRoomsMaking(from: FlatInRoomsMaking): MakingOfRooms = MakingOfRooms(
        room = RoomId(from.room()),
        computer = ComputerKey(from.computer()),
        title = from.title(),
        kind = inRoomsRoomKind(from.kind()),
        state = inRoomsMakingState(from.state(inRoomsMakingState)),
        sendId = from.sendId(),
    )

    fun inRoomsRoomKind(number: Int): RoomKindOfRooms = RoomKindOfRooms.entries[number]

    fun inRoomsMakingState(from: FlatInRoomsMakingState): MakingStateOfRooms = when (val variant = from.variant()) {
        FlatInRoomsMakingStateVariant.OnItsWay -> MakingStateOfRooms.OnItsWay(
            waitsFor = if (from.hasWaitsFor()) inRoomsHubTrouble(from.waitsFor()) else null,
        )
        FlatInRoomsMakingStateVariant.Refused -> MakingStateOfRooms.Refused(reason = from.reason())
        FlatInRoomsMakingStateVariant.Unknown -> MakingStateOfRooms.Unknown
        else -> throw BadBytes("MakingStateOfRooms $variant")
    }

    fun inRoomsHubTrouble(number: Int): HubTroubleOfRooms = HubTroubleOfRooms.entries[number]

    fun inRoomsListedRoom(from: FlatInRoomsListedRoom): ListedRoomOfRooms = ListedRoomOfRooms(
        room = RoomId(from.room()),
        computer = ComputerKey(from.computer()),
        silentSince = if (from.hasSilentSince()) from.silentSince() else null,
        title = from.title(),
        kind = inRoomsRoomKind(from.kind()),
        state = inRoomsRoomState(from.state()),
        at = if (from.hasAt()) from.at() else null,
        memberCount = if (from.hasMemberCount()) from.memberCount() else null,
        namesYou = from.namesYou(inRoomsListedRoomNamesYou)?.let { inRoomsCount(it) },
        unread = from.unread(inRoomsListedRoomUnread)?.let { inRoomsCount(it) },
        fault = if (from.hasFault()) inRoomsFault(from.fault()) else null,
        canPost = if (from.hasCanPost()) from.canPost() else null,
    )

    fun inRoomsRoomState(number: Int): RoomStateOfRooms = RoomStateOfRooms.entries[number]

    fun inRoomsCount(from: FlatInRoomsCount): CountOfRooms = when (val variant = from.variant()) {
        FlatInRoomsCountVariant.Exactly -> CountOfRooms.Exactly(number = from.number())
        FlatInRoomsCountVariant.Over99 -> CountOfRooms.Over99
        else -> throw BadBytes("CountOfRooms $variant")
    }

    fun inRoomsFault(number: Int): FaultOfRooms = FaultOfRooms.entries[number]

    fun inRoomsRow(from: FlatInRoomsRow): RowOfRooms = RowOfRooms(
        key = inRoomsRowKey(from.key(inRoomsRowKey)),
        at = if (from.hasAt()) from.at() else null,
        seq = if (from.hasSeq()) from.seq() else null,
        what = inRoomsShown(from.what(inRoomsRowWhat)),
    )

    fun inRoomsRowKey(from: FlatInRoomsRowKey): RowKeyOfRooms = when (val variant = from.variant()) {
        FlatInRoomsRowKeyVariant.Event -> RowKeyOfRooms.Event(seq = from.seq())
        FlatInRoomsRowKeyVariant.Sent -> RowKeyOfRooms.Sent(command = from.command())
        FlatInRoomsRowKeyVariant.Gap -> RowKeyOfRooms.Gap(after = from.after())
        FlatInRoomsRowKeyVariant.New -> RowKeyOfRooms.New
        else -> throw BadBytes("RowKeyOfRooms $variant")
    }

    fun inRoomsShown(from: FlatInRoomsShown): ShownOfRooms = when (val variant = from.variant()) {
        FlatInRoomsShownVariant.Post -> ShownOfRooms.Post(post = inRoomsPostRow(from.post(inRoomsShownPostPost)))
        FlatInRoomsShownVariant.Happened -> ShownOfRooms.Happened(
            happened = inRoomsHappened(from.happened(inRoomsShownHappenedHappened)),
        )
        FlatInRoomsShownVariant.Unreadable -> ShownOfRooms.Unreadable(author = inRoomsAuthor(from.author(inRoomsShownUnreadableAuthor)))
        FlatInRoomsShownVariant.Gap -> ShownOfRooms.Gap(isComing = from.isComing())
        FlatInRoomsShownVariant.New -> ShownOfRooms.New
        else -> throw BadBytes("ShownOfRooms $variant")
    }

    fun inRoomsPostRow(from: FlatInRoomsPostRow): PostRowOfRooms = PostRowOfRooms(
        seq = from.seq(),
        eventId = from.eventId(),
        sendId = from.sendId(),
        author = inRoomsAuthor(from.author(inRoomsPostRowAuthor)),
        begins = from.begins(),
        ends = from.ends(),
        words = WordsOfRooms(from.words()),
        written = all.words.inWordsWritten(from.written(inRoomsPostRowWritten)),
        isCut = from.isCut(),
        namesYou = from.namesYou(),
        isUrgent = from.isUrgent(),
        answers = from.answers(inRoomsPostRowAnswers)?.let { inRoomsAnswers(it) },
        quotes = list(from.quotesLength()) { inRoomsQuote(from.quotes(inRoomsPostRowQuotes, it)) },
        unreadableQuotes = from.unreadableQuotes(),
        agreed = list(from.agreedLength()) { inRoomsAgreement(from.agreed(inRoomsPostRowAgreed, it)) },
        youAgreed = from.youAgreed(),
    )

    fun inRoomsAuthor(from: FlatInRoomsAuthor): AuthorOfRooms = AuthorOfRooms(
        who = inRoomsWho(from.who(inRoomsAuthorWho)),
        name = from.name(),
    )

    fun inRoomsWho(from: FlatInRoomsWho): WhoOfRooms = when (val variant = from.variant()) {
        FlatInRoomsWhoVariant.You -> WhoOfRooms.You
        FlatInRoomsWhoVariant.Member -> WhoOfRooms.Member(fonso = from.fonso()?.let { FonsoId(it) })
        FlatInRoomsWhoVariant.Room -> WhoOfRooms.Room
        FlatInRoomsWhoVariant.Unknown -> WhoOfRooms.Unknown
        else -> throw BadBytes("WhoOfRooms $variant")
    }

    fun inRoomsAnswers(from: FlatInRoomsAnswers): AnswersOfRooms = AnswersOfRooms(
        seq = from.seq(),
        post = inRoomsAnswered(from.post(inRoomsAnswersPost)),
    )

    fun inRoomsAnswered(from: FlatInRoomsAnswered): AnsweredOfRooms = when (val variant = from.variant()) {
        FlatInRoomsAnsweredVariant.Here -> AnsweredOfRooms.Here(
            author = inRoomsAuthor(from.author(inRoomsAnsweredHereAuthor)),
            beginning = from.beginning(),
        )
        FlatInRoomsAnsweredVariant.NotHere -> AnsweredOfRooms.NotHere
        FlatInRoomsAnsweredVariant.Gone -> AnsweredOfRooms.Gone
        else -> throw BadBytes("AnsweredOfRooms $variant")
    }

    fun inRoomsQuote(from: FlatInRoomsQuote): QuoteOfRooms = when (val variant = from.variant()) {
        FlatInRoomsQuoteVariant.Answer -> QuoteOfRooms.Answer(
            questionId = from.questionId()?.let { QuestionId(it) },
            question = from.question(),
            answer = from.answer(),
            form = list(from.formLength()) { inRoomsFormAnswer(from.form(inRoomsQuoteAnswerForm, it)) },
            at = if (from.hasAt()) from.at() else null,
            channel = if (from.hasChannel()) inRoomsChannel(from.channel()) else null,
        )
        FlatInRoomsQuoteVariant.Clarification -> QuoteOfRooms.Clarification(
            questionId = from.questionId()?.let { QuestionId(it) },
            question = from.question(),
            words = from.words(),
            at = if (from.hasAt()) from.at() else null,
            channel = if (from.hasChannel()) inRoomsChannel(from.channel()) else null,
        )
        FlatInRoomsQuoteVariant.Message -> QuoteOfRooms.Message(words = from.words())
        else -> throw BadBytes("QuoteOfRooms $variant")
    }

    fun inRoomsFormAnswer(from: FlatInRoomsFormAnswer): FormAnswerOfRooms = FormAnswerOfRooms(
        title = from.title(),
        subtitle = from.subtitle(),
        chosen = if (from.chosenVector() == null) null else list(from.chosenLength()) { from.chosen(it) },
    )

    fun inRoomsChannel(number: Int): ChannelOfRooms = ChannelOfRooms.entries[number]

    fun inRoomsAgreement(from: FlatInRoomsAgreement): AgreementOfRooms = AgreementOfRooms(
        author = inRoomsAuthor(from.author(inRoomsAgreementAuthor)),
        note = from.note(),
        at = if (from.hasAt()) from.at() else null,
    )

    fun inRoomsHappened(from: FlatInRoomsHappened): HappenedOfRooms = when (val variant = from.variant()) {
        FlatInRoomsHappenedVariant.Came -> HappenedOfRooms.Came(names = inRoomsNames(from.names(inRoomsHappenedCameNames)))
        FlatInRoomsHappenedVariant.Invited -> HappenedOfRooms.Invited(
            by = inRoomsAuthor(from.by(inRoomsHappenedInvitedBy)),
            whom = inRoomsNames(from.whom(inRoomsHappenedInvitedWhom)),
        )
        FlatInRoomsHappenedVariant.Left -> HappenedOfRooms.Left(names = inRoomsNames(from.names(inRoomsHappenedLeftNames)))
        FlatInRoomsHappenedVariant.Removed -> HappenedOfRooms.Removed(names = inRoomsNames(from.names(inRoomsHappenedRemovedNames)))
        FlatInRoomsHappenedVariant.Began -> HappenedOfRooms.Began
        FlatInRoomsHappenedVariant.Ended -> HappenedOfRooms.Ended(author = inRoomsAuthor(from.author(inRoomsHappenedEndedAuthor)))
        FlatInRoomsHappenedVariant.Cancelled -> HappenedOfRooms.Cancelled(author = inRoomsAuthor(from.author(inRoomsHappenedCancelledAuthor)))
        FlatInRoomsHappenedVariant.Agreed -> HappenedOfRooms.Agreed(
            agreement = inRoomsAgreement(from.agreement(inRoomsHappenedAgreedAgreement)),
        )
        else -> throw BadBytes("HappenedOfRooms $variant")
    }

    fun inRoomsNames(from: FlatInRoomsNames): NamesOfRooms = NamesOfRooms(
        first = list(from.firstLength()) { inRoomsAuthor(from.first(inRoomsNamesFirst, it)) },
        others = from.others(),
    )

    fun inRoomsWay(from: FlatInRoomsWay): WayOfRooms = when (val variant = from.variant()) {
        FlatInRoomsWayVariant.Here -> WayOfRooms.Here(row = inRoomsRowKey(from.row(inRoomsWayHereRow)))
        FlatInRoomsWayVariant.Coming -> WayOfRooms.Coming
        FlatInRoomsWayVariant.Gone -> WayOfRooms.Gone
        else -> throw BadBytes("WayOfRooms $variant")
    }

    fun inRoomsAddresses(number: Int): AddressesOfRooms = AddressesOfRooms.entries[number]

    fun inRoomsRsvp(number: Int): RsvpOfRooms = RsvpOfRooms.entries[number]
}
