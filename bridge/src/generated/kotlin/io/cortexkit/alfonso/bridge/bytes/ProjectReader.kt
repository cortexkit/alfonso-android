// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.InProjectChoice as FlatInProjectChoice
import io.cortexkit.alfonso.bridge.flat.InProjectDefaultPack as FlatInProjectDefaultPack
import io.cortexkit.alfonso.bridge.flat.InProjectDefaultPackVariant as FlatInProjectDefaultPackVariant
import io.cortexkit.alfonso.bridge.flat.InProjectEnding as FlatInProjectEnding
import io.cortexkit.alfonso.bridge.flat.InProjectEndingVariant as FlatInProjectEndingVariant
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfDefaultPack as FlatInProjectFactOfDefaultPack
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfDefaultPackVariant as FlatInProjectFactOfDefaultPackVariant
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfFolders as FlatInProjectFactOfFolders
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfFoldersVariant as FlatInProjectFactOfFoldersVariant
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfListOfMember as FlatInProjectFactOfListOfMember
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfListOfMemberVariant as FlatInProjectFactOfListOfMemberVariant
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfMaybeKind as FlatInProjectFactOfMaybeKind
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfMaybeKindVariant as FlatInProjectFactOfMaybeKindVariant
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfPackNow as FlatInProjectFactOfPackNow
import io.cortexkit.alfonso.bridge.flat.InProjectFactOfPackNowVariant as FlatInProjectFactOfPackNowVariant
import io.cortexkit.alfonso.bridge.flat.InProjectFolders as FlatInProjectFolders
import io.cortexkit.alfonso.bridge.flat.InProjectKind as FlatInProjectKind
import io.cortexkit.alfonso.bridge.flat.InProjectMeaning as FlatInProjectMeaning
import io.cortexkit.alfonso.bridge.flat.InProjectMeaningVariant as FlatInProjectMeaningVariant
import io.cortexkit.alfonso.bridge.flat.InProjectMember as FlatInProjectMember
import io.cortexkit.alfonso.bridge.flat.InProjectOutside as FlatInProjectOutside
import io.cortexkit.alfonso.bridge.flat.InProjectOutsideVariant as FlatInProjectOutsideVariant
import io.cortexkit.alfonso.bridge.flat.InProjectPack as FlatInProjectPack
import io.cortexkit.alfonso.bridge.flat.InProjectPackId as FlatInProjectPackId
import io.cortexkit.alfonso.bridge.flat.InProjectPackNow as FlatInProjectPackNow
import io.cortexkit.alfonso.bridge.flat.InProjectPackNowVariant as FlatInProjectPackNowVariant
import io.cortexkit.alfonso.bridge.flat.InProjectPage as FlatInProjectPage
import io.cortexkit.alfonso.bridge.flat.InProjectQuestion as FlatInProjectQuestion
import io.cortexkit.alfonso.bridge.flat.InProjectStep as FlatInProjectStep
import io.cortexkit.alfonso.bridge.flat.InProjectStepVariant as FlatInProjectStepVariant
import io.cortexkit.alfonso.bridge.flat.InProjectSubject as FlatInProjectSubject
import io.cortexkit.alfonso.bridge.flat.InProjectSubjectVariant as FlatInProjectSubjectVariant
import io.cortexkit.alfonso.bridge.flat.LastKind as FlatLastKind
import io.cortexkit.alfonso.bridge.project.Choice as ChoiceOfProject
import io.cortexkit.alfonso.bridge.project.DefaultPack as DefaultPackOfProject
import io.cortexkit.alfonso.bridge.project.Ending as EndingOfProject
import io.cortexkit.alfonso.bridge.project.FactOfDefaultPack as FactOfDefaultPackOfProject
import io.cortexkit.alfonso.bridge.project.FactOfFolders as FactOfFoldersOfProject
import io.cortexkit.alfonso.bridge.project.FactOfListOfMember as FactOfListOfMemberOfProject
import io.cortexkit.alfonso.bridge.project.FactOfMaybeKind as FactOfMaybeKindOfProject
import io.cortexkit.alfonso.bridge.project.FactOfPackNow as FactOfPackNowOfProject
import io.cortexkit.alfonso.bridge.project.Folders as FoldersOfProject
import io.cortexkit.alfonso.bridge.project.Kind as KindOfProject
import io.cortexkit.alfonso.bridge.project.Mark as MarkOfProject
import io.cortexkit.alfonso.bridge.project.Meaning as MeaningOfProject
import io.cortexkit.alfonso.bridge.project.Member as MemberOfProject
import io.cortexkit.alfonso.bridge.project.Origin as OriginOfProject
import io.cortexkit.alfonso.bridge.project.Outside as OutsideOfProject
import io.cortexkit.alfonso.bridge.project.Pack as PackOfProject
import io.cortexkit.alfonso.bridge.project.PackId as PackIdOfProject
import io.cortexkit.alfonso.bridge.project.PackNow as PackNowOfProject
import io.cortexkit.alfonso.bridge.project.PackStatus as PackStatusOfProject
import io.cortexkit.alfonso.bridge.project.Page as PageOfProject
import io.cortexkit.alfonso.bridge.project.Question as QuestionOfProject
import io.cortexkit.alfonso.bridge.project.QuestionId as QuestionIdOfProject
import io.cortexkit.alfonso.bridge.project.Refusal as RefusalOfProject
import io.cortexkit.alfonso.bridge.project.Step as StepOfProject
import io.cortexkit.alfonso.bridge.project.Subject as SubjectOfProject

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class ProjectReader(private val all: DownReader) {
    private val inProjectChoiceSubject = FlatInProjectSubject()
    private val inProjectDefaultPackPackPack = FlatInProjectPack()
    private val inProjectFactOfDefaultPackCantReadLast = FlatInProjectDefaultPack()
    private val inProjectFactOfDefaultPackIsValue = FlatInProjectDefaultPack()
    private val inProjectFactOfFoldersCantReadLast = FlatInProjectFolders()
    private val inProjectFactOfFoldersIsValue = FlatInProjectFolders()
    private val inProjectFactOfListOfMemberCantReadLast = FlatInProjectMember()
    private val inProjectFactOfListOfMemberIsValue = FlatInProjectMember()
    private val inProjectFactOfMaybeKindCantReadLast = FlatLastKind()
    private val inProjectFactOfMaybeKindIsValue = FlatInProjectKind()
    private val inProjectFactOfPackNowCantReadLast = FlatInProjectPackNow()
    private val inProjectFactOfPackNowIsValue = FlatInProjectPackNow()
    private val inProjectMeaningPackStaysPack = FlatInProjectPack()
    private val inProjectMeaningUsesOutside = FlatInProjectOutside()
    private val inProjectMeaningUsesPack = FlatInProjectPack()
    private val inProjectPackId = FlatInProjectPackId()
    private val inProjectPackNowChosenPack = FlatInProjectPack()
    private val inProjectPackNowDefaultFact = FlatInProjectFactOfDefaultPack()
    private val inProjectPageBack = FlatInProjectSubject()
    private val inProjectPageFolders = FlatInProjectFactOfFolders()
    private val inProjectPageKind = FlatInProjectFactOfMaybeKind()
    private val inProjectPageKinds = FlatInProjectChoice()
    private val inProjectPageMembers = FlatInProjectFactOfListOfMember()
    private val inProjectPagePack = FlatInProjectFactOfPackNow()
    private val inProjectPagePacks = FlatInProjectChoice()
    private val inProjectPageStep = FlatInProjectStep()
    private val inProjectQuestionMeaning = FlatInProjectMeaning()
    private val inProjectQuestionSubject = FlatInProjectSubject()
    private val inProjectStepAskQuestion = FlatInProjectQuestion()
    private val inProjectStepCantCheckSubject = FlatInProjectSubject()
    private val inProjectStepCheckingSubject = FlatInProjectSubject()
    private val inProjectStepEndedEnding = FlatInProjectEnding()
    private val inProjectStepEndedSubject = FlatInProjectSubject()
    private val inProjectStepNotKnownQuestion = FlatInProjectQuestion()
    private val inProjectStepSendingQuestion = FlatInProjectQuestion()
    private val inProjectSubjectKindKind = FlatInProjectKind()
    private val inProjectSubjectPackPack = FlatInProjectPack()

    fun inProjectPage(from: FlatInProjectPage): PageOfProject = PageOfProject(
        computer = from.computer(),
        name = from.name(),
        isGone = from.isGone(),
        folders = inProjectFactOfFolders(from.folders(inProjectPageFolders)),
        members = inProjectFactOfListOfMember(from.members(inProjectPageMembers)),
        kind = inProjectFactOfMaybeKind(from.kind(inProjectPageKind)),
        pack = inProjectFactOfPackNow(from.pack(inProjectPagePack)),
        kinds = if (from.kindsVector() == null) null else list(from.kindsLength()) { inProjectChoice(from.kinds(inProjectPageKinds, it)) },
        packs = if (from.packsVector() == null) null else list(from.packsLength()) { inProjectChoice(from.packs(inProjectPagePacks, it)) },
        mayChoose = from.mayChoose(),
        onlyAtTheComputer = from.onlyAtTheComputer(),
        back = from.back(inProjectPageBack)?.let { inProjectSubject(it) },
        step = from.step(inProjectPageStep)?.let { inProjectStep(it) },
    )

    fun inProjectFolders(from: FlatInProjectFolders): FoldersOfProject = FoldersOfProject(
        paths = list(from.pathsLength()) { from.paths(it) },
        neverHasAny = from.neverHasAny(),
    )

    fun inProjectFactOfFolders(from: FlatInProjectFactOfFolders): FactOfFoldersOfProject = when (val variant = from.variant()) {
        FlatInProjectFactOfFoldersVariant.Reading -> FactOfFoldersOfProject.Reading
        FlatInProjectFactOfFoldersVariant.Is -> FactOfFoldersOfProject.Is(value = inProjectFolders(from.value(inProjectFactOfFoldersIsValue)))
        FlatInProjectFactOfFoldersVariant.CantRead -> FactOfFoldersOfProject.CantRead(
            last = from.last(inProjectFactOfFoldersCantReadLast)?.let { inProjectFolders(it) },
        )
        else -> throw BadBytes("FactOfFoldersOfProject $variant")
    }

    fun inProjectMember(from: FlatInProjectMember): MemberOfProject = MemberOfProject(
        id = FonsoId(from.id()),
        name = from.name(),
        leads = from.leads(),
    )

    fun inProjectFactOfListOfMember(from: FlatInProjectFactOfListOfMember): FactOfListOfMemberOfProject = when (val variant = from.variant()) {
        FlatInProjectFactOfListOfMemberVariant.Reading -> FactOfListOfMemberOfProject.Reading
        FlatInProjectFactOfListOfMemberVariant.Is -> FactOfListOfMemberOfProject.Is(
            value = list(from.valueLength()) { inProjectMember(from.value(inProjectFactOfListOfMemberIsValue, it)) },
        )
        FlatInProjectFactOfListOfMemberVariant.CantRead -> FactOfListOfMemberOfProject.CantRead(
            last = if (from.lastVector() == null) null else list(from.lastLength()) { inProjectMember(from.last(inProjectFactOfListOfMemberCantReadLast, it)) },
        )
        else -> throw BadBytes("FactOfListOfMemberOfProject $variant")
    }

    fun inProjectKind(from: FlatInProjectKind): KindOfProject = KindOfProject(
        id = from.id(),
        title = from.title(),
        summary = from.summary(),
    )

    fun inProjectFactOfMaybeKind(from: FlatInProjectFactOfMaybeKind): FactOfMaybeKindOfProject = when (val variant = from.variant()) {
        FlatInProjectFactOfMaybeKindVariant.Reading -> FactOfMaybeKindOfProject.Reading
        FlatInProjectFactOfMaybeKindVariant.Is -> FactOfMaybeKindOfProject.Is(
            value = from.value(inProjectFactOfMaybeKindIsValue)?.let { inProjectKind(it) },
        )
        FlatInProjectFactOfMaybeKindVariant.CantRead -> FactOfMaybeKindOfProject.CantRead(
            last = from.last(inProjectFactOfMaybeKindCantReadLast)?.let { all.bytes.lastKind(it) },
        )
        else -> throw BadBytes("FactOfMaybeKindOfProject $variant")
    }

    fun inProjectPackNow(from: FlatInProjectPackNow): PackNowOfProject = when (val variant = from.variant()) {
        FlatInProjectPackNowVariant.Chosen -> PackNowOfProject.Chosen(
            pack = inProjectPack(from.pack(inProjectPackNowChosenPack)),
            status = inProjectPackStatus(from.status()),
        )
        FlatInProjectPackNowVariant.Default -> PackNowOfProject.Default(
            fact = inProjectFactOfDefaultPack(from.fact(inProjectPackNowDefaultFact)),
        )
        else -> throw BadBytes("PackNowOfProject $variant")
    }

    fun inProjectPack(from: FlatInProjectPack): PackOfProject = PackOfProject(
        id = inProjectPackId(from.id(inProjectPackId)),
        title = from.title(),
        publisher = from.publisher(),
        mark = inProjectMark(from.mark()),
    )

    fun inProjectPackId(from: FlatInProjectPackId): PackIdOfProject = PackIdOfProject(
        name = from.name(),
        version = from.version(),
    )

    fun inProjectMark(number: Int): MarkOfProject = MarkOfProject.entries[number]

    fun inProjectPackStatus(number: Int): PackStatusOfProject = PackStatusOfProject.entries[number]

    fun inProjectDefaultPack(from: FlatInProjectDefaultPack): DefaultPackOfProject = when (val variant = from.variant()) {
        FlatInProjectDefaultPackVariant.Pack -> DefaultPackOfProject.Pack(
            pack = inProjectPack(from.pack(inProjectDefaultPackPackPack)),
            from = inProjectOrigin(from.from()),
        )
        FlatInProjectDefaultPackVariant.Nothing -> DefaultPackOfProject.Nothing
        else -> throw BadBytes("DefaultPackOfProject $variant")
    }

    fun inProjectOrigin(number: Int): OriginOfProject = OriginOfProject.entries[number]

    fun inProjectFactOfDefaultPack(from: FlatInProjectFactOfDefaultPack): FactOfDefaultPackOfProject = when (val variant = from.variant()) {
        FlatInProjectFactOfDefaultPackVariant.Reading -> FactOfDefaultPackOfProject.Reading
        FlatInProjectFactOfDefaultPackVariant.Is -> FactOfDefaultPackOfProject.Is(
            value = inProjectDefaultPack(from.value(inProjectFactOfDefaultPackIsValue)),
        )
        FlatInProjectFactOfDefaultPackVariant.CantRead -> FactOfDefaultPackOfProject.CantRead(
            last = from.last(inProjectFactOfDefaultPackCantReadLast)?.let { inProjectDefaultPack(it) },
        )
        else -> throw BadBytes("FactOfDefaultPackOfProject $variant")
    }

    fun inProjectFactOfPackNow(from: FlatInProjectFactOfPackNow): FactOfPackNowOfProject = when (val variant = from.variant()) {
        FlatInProjectFactOfPackNowVariant.Reading -> FactOfPackNowOfProject.Reading
        FlatInProjectFactOfPackNowVariant.Is -> FactOfPackNowOfProject.Is(value = inProjectPackNow(from.value(inProjectFactOfPackNowIsValue)))
        FlatInProjectFactOfPackNowVariant.CantRead -> FactOfPackNowOfProject.CantRead(
            last = from.last(inProjectFactOfPackNowCantReadLast)?.let { inProjectPackNow(it) },
        )
        else -> throw BadBytes("FactOfPackNowOfProject $variant")
    }

    fun inProjectChoice(from: FlatInProjectChoice): ChoiceOfProject = ChoiceOfProject(
        subject = inProjectSubject(from.subject(inProjectChoiceSubject)),
        isCurrent = from.isCurrent(),
    )

    fun inProjectSubject(from: FlatInProjectSubject): SubjectOfProject = when (val variant = from.variant()) {
        FlatInProjectSubjectVariant.Kind -> SubjectOfProject.Kind(kind = from.kind(inProjectSubjectKindKind)?.let { inProjectKind(it) })
        FlatInProjectSubjectVariant.Pack -> SubjectOfProject.Pack(pack = inProjectPack(from.pack(inProjectSubjectPackPack)))
        FlatInProjectSubjectVariant.DefaultPack -> SubjectOfProject.DefaultPack
        else -> throw BadBytes("SubjectOfProject $variant")
    }

    fun inProjectStep(from: FlatInProjectStep): StepOfProject = when (val variant = from.variant()) {
        FlatInProjectStepVariant.Checking -> StepOfProject.Checking(
            subject = inProjectSubject(from.subject(inProjectStepCheckingSubject)),
        )
        FlatInProjectStepVariant.Ask -> StepOfProject.Ask(question = inProjectQuestion(from.question(inProjectStepAskQuestion)))
        FlatInProjectStepVariant.CantCheck -> StepOfProject.CantCheck(
            subject = inProjectSubject(from.subject(inProjectStepCantCheckSubject)),
        )
        FlatInProjectStepVariant.NoReplacement -> StepOfProject.NoReplacement
        FlatInProjectStepVariant.Sending -> StepOfProject.Sending(
            question = inProjectQuestion(from.question(inProjectStepSendingQuestion)),
        )
        FlatInProjectStepVariant.NotKnown -> StepOfProject.NotKnown(
            question = inProjectQuestion(from.question(inProjectStepNotKnownQuestion)),
            isLooking = from.isLooking(),
        )
        FlatInProjectStepVariant.Ended -> StepOfProject.Ended(
            subject = inProjectSubject(from.subject(inProjectStepEndedSubject)),
            ending = inProjectEnding(from.ending(inProjectStepEndedEnding)),
        )
        else -> throw BadBytes("StepOfProject $variant")
    }

    fun inProjectQuestion(from: FlatInProjectQuestion): QuestionOfProject = QuestionOfProject(
        id = QuestionIdOfProject(from.id()),
        subject = inProjectSubject(from.subject(inProjectQuestionSubject)),
        meaning = inProjectMeaning(from.meaning(inProjectQuestionMeaning)),
    )

    fun inProjectMeaning(from: FlatInProjectMeaning): MeaningOfProject = when (val variant = from.variant()) {
        FlatInProjectMeaningVariant.PackStays -> MeaningOfProject.PackStays(
            pack = inProjectPack(from.pack(inProjectMeaningPackStaysPack)),
            status = inProjectPackStatus(from.status()),
        )
        FlatInProjectMeaningVariant.Uses -> MeaningOfProject.Uses(
            pack = inProjectPack(from.pack(inProjectMeaningUsesPack)),
            from = inProjectOrigin(from.from()),
            outside = inProjectOutside(from.outside(inProjectMeaningUsesOutside)),
        )
        FlatInProjectMeaningVariant.StopsSaving -> MeaningOfProject.StopsSaving(memories = from.memories())
        FlatInProjectMeaningVariant.NotKnown -> MeaningOfProject.NotKnown
        else -> throw BadBytes("MeaningOfProject $variant")
    }

    fun inProjectOutside(from: FlatInProjectOutside): OutsideOfProject = when (val variant = from.variant()) {
        FlatInProjectOutsideVariant.None -> OutsideOfProject.None
        FlatInProjectOutsideVariant.Memories -> OutsideOfProject.Memories(number = from.number())
        FlatInProjectOutsideVariant.CantRead -> OutsideOfProject.CantRead
        else -> throw BadBytes("OutsideOfProject $variant")
    }

    fun inProjectEnding(from: FlatInProjectEnding): EndingOfProject = when (val variant = from.variant()) {
        FlatInProjectEndingVariant.Saved -> EndingOfProject.Saved
        FlatInProjectEndingVariant.Declined -> EndingOfProject.Declined
        FlatInProjectEndingVariant.Changed -> EndingOfProject.Changed
        FlatInProjectEndingVariant.Refused -> EndingOfProject.Refused(why = inProjectRefusal(from.why()), code = from.code())
        FlatInProjectEndingVariant.NotSent -> EndingOfProject.NotSent
        else -> throw BadBytes("EndingOfProject $variant")
    }

    fun inProjectRefusal(number: Int): RefusalOfProject = RefusalOfProject.entries[number]
}
