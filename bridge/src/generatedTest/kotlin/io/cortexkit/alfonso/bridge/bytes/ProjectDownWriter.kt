// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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
import io.cortexkit.alfonso.bridge.project.Meaning as MeaningOfProject
import io.cortexkit.alfonso.bridge.project.Member as MemberOfProject
import io.cortexkit.alfonso.bridge.project.Outside as OutsideOfProject
import io.cortexkit.alfonso.bridge.project.Pack as PackOfProject
import io.cortexkit.alfonso.bridge.project.PackId as PackIdOfProject
import io.cortexkit.alfonso.bridge.project.PackNow as PackNowOfProject
import io.cortexkit.alfonso.bridge.project.Page as PageOfProject
import io.cortexkit.alfonso.bridge.project.Question as QuestionOfProject
import io.cortexkit.alfonso.bridge.project.Step as StepOfProject
import io.cortexkit.alfonso.bridge.project.Subject as SubjectOfProject

/** Each function puts one value into the buffer and returns its place there. */
internal class ProjectDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inProjectPage(from: PageOfProject): Int {
        val computer = text(from.computer)
        val name = from.name?.let { text(it) } ?: 0
        val folders = inProjectFactOfFolders(from.folders)
        val members = inProjectFactOfListOfMember(from.members)
        val kind = inProjectFactOfMaybeKind(from.kind)
        val pack = inProjectFactOfPackNow(from.pack)
        val kinds = from.kinds?.let { places(it, evenIfEmpty = true) { inProjectChoice(it) } } ?: 0
        val packs = from.packs?.let { places(it, evenIfEmpty = true) { inProjectChoice(it) } } ?: 0
        val back = from.back?.let { inProjectSubject(it) } ?: 0
        val step = from.step?.let { inProjectStep(it) } ?: 0
        FlatInProjectPage.startInProjectPage(to)
        FlatInProjectPage.addComputer(to, computer)
        FlatInProjectPage.addName(to, name)
        FlatInProjectPage.addIsGone(to, from.isGone)
        FlatInProjectPage.addFolders(to, folders)
        FlatInProjectPage.addMembers(to, members)
        FlatInProjectPage.addKind(to, kind)
        FlatInProjectPage.addPack(to, pack)
        FlatInProjectPage.addKinds(to, kinds)
        FlatInProjectPage.addPacks(to, packs)
        FlatInProjectPage.addMayChoose(to, from.mayChoose)
        FlatInProjectPage.addOnlyAtTheComputer(to, from.onlyAtTheComputer)
        FlatInProjectPage.addBack(to, back)
        FlatInProjectPage.addStep(to, step)
        return FlatInProjectPage.endInProjectPage(to)
    }

    fun inProjectFolders(from: FoldersOfProject): Int {
        val paths = places(from.paths) { text(it) }
        FlatInProjectFolders.startInProjectFolders(to)
        FlatInProjectFolders.addPaths(to, paths)
        FlatInProjectFolders.addNeverHasAny(to, from.neverHasAny)
        return FlatInProjectFolders.endInProjectFolders(to)
    }

    fun inProjectFactOfFolders(from: FactOfFoldersOfProject): Int = when (from) {
        FactOfFoldersOfProject.Reading -> {
            FlatInProjectFactOfFolders.startInProjectFactOfFolders(to)
            FlatInProjectFactOfFolders.addVariant(to, FlatInProjectFactOfFoldersVariant.Reading)
            FlatInProjectFactOfFolders.endInProjectFactOfFolders(to)
        }
        is FactOfFoldersOfProject.Is -> {
            val value = inProjectFolders(from.value)
            FlatInProjectFactOfFolders.startInProjectFactOfFolders(to)
            FlatInProjectFactOfFolders.addVariant(to, FlatInProjectFactOfFoldersVariant.Is)
            FlatInProjectFactOfFolders.addValue(to, value)
            FlatInProjectFactOfFolders.endInProjectFactOfFolders(to)
        }
        is FactOfFoldersOfProject.CantRead -> {
            val last = from.last?.let { inProjectFolders(it) } ?: 0
            FlatInProjectFactOfFolders.startInProjectFactOfFolders(to)
            FlatInProjectFactOfFolders.addVariant(to, FlatInProjectFactOfFoldersVariant.CantRead)
            FlatInProjectFactOfFolders.addLast(to, last)
            FlatInProjectFactOfFolders.endInProjectFactOfFolders(to)
        }
    }

    fun inProjectMember(from: MemberOfProject): Int {
        val id = text(from.id.text)
        val name = text(from.name)
        FlatInProjectMember.startInProjectMember(to)
        FlatInProjectMember.addId(to, id)
        FlatInProjectMember.addName(to, name)
        FlatInProjectMember.addLeads(to, from.leads)
        return FlatInProjectMember.endInProjectMember(to)
    }

    fun inProjectFactOfListOfMember(from: FactOfListOfMemberOfProject): Int = when (from) {
        FactOfListOfMemberOfProject.Reading -> {
            FlatInProjectFactOfListOfMember.startInProjectFactOfListOfMember(to)
            FlatInProjectFactOfListOfMember.addVariant(to, FlatInProjectFactOfListOfMemberVariant.Reading)
            FlatInProjectFactOfListOfMember.endInProjectFactOfListOfMember(to)
        }
        is FactOfListOfMemberOfProject.Is -> {
            val value = places(from.value) { inProjectMember(it) }
            FlatInProjectFactOfListOfMember.startInProjectFactOfListOfMember(to)
            FlatInProjectFactOfListOfMember.addVariant(to, FlatInProjectFactOfListOfMemberVariant.Is)
            FlatInProjectFactOfListOfMember.addValue(to, value)
            FlatInProjectFactOfListOfMember.endInProjectFactOfListOfMember(to)
        }
        is FactOfListOfMemberOfProject.CantRead -> {
            val last = from.last?.let { places(it, evenIfEmpty = true) { inProjectMember(it) } } ?: 0
            FlatInProjectFactOfListOfMember.startInProjectFactOfListOfMember(to)
            FlatInProjectFactOfListOfMember.addVariant(to, FlatInProjectFactOfListOfMemberVariant.CantRead)
            FlatInProjectFactOfListOfMember.addLast(to, last)
            FlatInProjectFactOfListOfMember.endInProjectFactOfListOfMember(to)
        }
    }

    fun inProjectKind(from: KindOfProject): Int {
        val id = text(from.id)
        val title = from.title?.let { text(it) } ?: 0
        val summary = from.summary?.let { text(it) } ?: 0
        FlatInProjectKind.startInProjectKind(to)
        FlatInProjectKind.addId(to, id)
        FlatInProjectKind.addTitle(to, title)
        FlatInProjectKind.addSummary(to, summary)
        return FlatInProjectKind.endInProjectKind(to)
    }

    fun inProjectFactOfMaybeKind(from: FactOfMaybeKindOfProject): Int = when (from) {
        FactOfMaybeKindOfProject.Reading -> {
            FlatInProjectFactOfMaybeKind.startInProjectFactOfMaybeKind(to)
            FlatInProjectFactOfMaybeKind.addVariant(to, FlatInProjectFactOfMaybeKindVariant.Reading)
            FlatInProjectFactOfMaybeKind.endInProjectFactOfMaybeKind(to)
        }
        is FactOfMaybeKindOfProject.Is -> {
            val value = from.value?.let { inProjectKind(it) } ?: 0
            FlatInProjectFactOfMaybeKind.startInProjectFactOfMaybeKind(to)
            FlatInProjectFactOfMaybeKind.addVariant(to, FlatInProjectFactOfMaybeKindVariant.Is)
            FlatInProjectFactOfMaybeKind.addValue(to, value)
            FlatInProjectFactOfMaybeKind.endInProjectFactOfMaybeKind(to)
        }
        is FactOfMaybeKindOfProject.CantRead -> {
            val last = from.last?.let { all.bytes.lastKind(it) } ?: 0
            FlatInProjectFactOfMaybeKind.startInProjectFactOfMaybeKind(to)
            FlatInProjectFactOfMaybeKind.addVariant(to, FlatInProjectFactOfMaybeKindVariant.CantRead)
            FlatInProjectFactOfMaybeKind.addLast(to, last)
            FlatInProjectFactOfMaybeKind.endInProjectFactOfMaybeKind(to)
        }
    }

    fun inProjectPackNow(from: PackNowOfProject): Int = when (from) {
        is PackNowOfProject.Chosen -> {
            val pack = inProjectPack(from.pack)
            FlatInProjectPackNow.startInProjectPackNow(to)
            FlatInProjectPackNow.addVariant(to, FlatInProjectPackNowVariant.Chosen)
            FlatInProjectPackNow.addPack(to, pack)
            FlatInProjectPackNow.addStatus(to, from.status.ordinal)
            FlatInProjectPackNow.endInProjectPackNow(to)
        }
        is PackNowOfProject.Default -> {
            val fact = inProjectFactOfDefaultPack(from.fact)
            FlatInProjectPackNow.startInProjectPackNow(to)
            FlatInProjectPackNow.addVariant(to, FlatInProjectPackNowVariant.Default)
            FlatInProjectPackNow.addFact(to, fact)
            FlatInProjectPackNow.endInProjectPackNow(to)
        }
    }

    fun inProjectPack(from: PackOfProject): Int {
        val id = inProjectPackId(from.id)
        val title = from.title?.let { text(it) } ?: 0
        val publisher = from.publisher?.let { text(it) } ?: 0
        FlatInProjectPack.startInProjectPack(to)
        FlatInProjectPack.addId(to, id)
        FlatInProjectPack.addTitle(to, title)
        FlatInProjectPack.addPublisher(to, publisher)
        FlatInProjectPack.addMark(to, from.mark.ordinal)
        return FlatInProjectPack.endInProjectPack(to)
    }

    fun inProjectPackId(from: PackIdOfProject): Int {
        val name = text(from.name)
        val version = text(from.version)
        FlatInProjectPackId.startInProjectPackId(to)
        FlatInProjectPackId.addName(to, name)
        FlatInProjectPackId.addVersion(to, version)
        return FlatInProjectPackId.endInProjectPackId(to)
    }

    fun inProjectDefaultPack(from: DefaultPackOfProject): Int = when (from) {
        is DefaultPackOfProject.Pack -> {
            val pack = inProjectPack(from.pack)
            FlatInProjectDefaultPack.startInProjectDefaultPack(to)
            FlatInProjectDefaultPack.addVariant(to, FlatInProjectDefaultPackVariant.Pack)
            FlatInProjectDefaultPack.addPack(to, pack)
            FlatInProjectDefaultPack.addFrom(to, from.from.ordinal)
            FlatInProjectDefaultPack.endInProjectDefaultPack(to)
        }
        DefaultPackOfProject.Nothing -> {
            FlatInProjectDefaultPack.startInProjectDefaultPack(to)
            FlatInProjectDefaultPack.addVariant(to, FlatInProjectDefaultPackVariant.Nothing)
            FlatInProjectDefaultPack.endInProjectDefaultPack(to)
        }
    }

    fun inProjectFactOfDefaultPack(from: FactOfDefaultPackOfProject): Int = when (from) {
        FactOfDefaultPackOfProject.Reading -> {
            FlatInProjectFactOfDefaultPack.startInProjectFactOfDefaultPack(to)
            FlatInProjectFactOfDefaultPack.addVariant(to, FlatInProjectFactOfDefaultPackVariant.Reading)
            FlatInProjectFactOfDefaultPack.endInProjectFactOfDefaultPack(to)
        }
        is FactOfDefaultPackOfProject.Is -> {
            val value = inProjectDefaultPack(from.value)
            FlatInProjectFactOfDefaultPack.startInProjectFactOfDefaultPack(to)
            FlatInProjectFactOfDefaultPack.addVariant(to, FlatInProjectFactOfDefaultPackVariant.Is)
            FlatInProjectFactOfDefaultPack.addValue(to, value)
            FlatInProjectFactOfDefaultPack.endInProjectFactOfDefaultPack(to)
        }
        is FactOfDefaultPackOfProject.CantRead -> {
            val last = from.last?.let { inProjectDefaultPack(it) } ?: 0
            FlatInProjectFactOfDefaultPack.startInProjectFactOfDefaultPack(to)
            FlatInProjectFactOfDefaultPack.addVariant(to, FlatInProjectFactOfDefaultPackVariant.CantRead)
            FlatInProjectFactOfDefaultPack.addLast(to, last)
            FlatInProjectFactOfDefaultPack.endInProjectFactOfDefaultPack(to)
        }
    }

    fun inProjectFactOfPackNow(from: FactOfPackNowOfProject): Int = when (from) {
        FactOfPackNowOfProject.Reading -> {
            FlatInProjectFactOfPackNow.startInProjectFactOfPackNow(to)
            FlatInProjectFactOfPackNow.addVariant(to, FlatInProjectFactOfPackNowVariant.Reading)
            FlatInProjectFactOfPackNow.endInProjectFactOfPackNow(to)
        }
        is FactOfPackNowOfProject.Is -> {
            val value = inProjectPackNow(from.value)
            FlatInProjectFactOfPackNow.startInProjectFactOfPackNow(to)
            FlatInProjectFactOfPackNow.addVariant(to, FlatInProjectFactOfPackNowVariant.Is)
            FlatInProjectFactOfPackNow.addValue(to, value)
            FlatInProjectFactOfPackNow.endInProjectFactOfPackNow(to)
        }
        is FactOfPackNowOfProject.CantRead -> {
            val last = from.last?.let { inProjectPackNow(it) } ?: 0
            FlatInProjectFactOfPackNow.startInProjectFactOfPackNow(to)
            FlatInProjectFactOfPackNow.addVariant(to, FlatInProjectFactOfPackNowVariant.CantRead)
            FlatInProjectFactOfPackNow.addLast(to, last)
            FlatInProjectFactOfPackNow.endInProjectFactOfPackNow(to)
        }
    }

    fun inProjectChoice(from: ChoiceOfProject): Int {
        val subject = inProjectSubject(from.subject)
        FlatInProjectChoice.startInProjectChoice(to)
        FlatInProjectChoice.addSubject(to, subject)
        FlatInProjectChoice.addIsCurrent(to, from.isCurrent)
        return FlatInProjectChoice.endInProjectChoice(to)
    }

    fun inProjectSubject(from: SubjectOfProject): Int = when (from) {
        is SubjectOfProject.Kind -> {
            val kind = from.kind?.let { inProjectKind(it) } ?: 0
            FlatInProjectSubject.startInProjectSubject(to)
            FlatInProjectSubject.addVariant(to, FlatInProjectSubjectVariant.Kind)
            FlatInProjectSubject.addKind(to, kind)
            FlatInProjectSubject.endInProjectSubject(to)
        }
        is SubjectOfProject.Pack -> {
            val pack = inProjectPack(from.pack)
            FlatInProjectSubject.startInProjectSubject(to)
            FlatInProjectSubject.addVariant(to, FlatInProjectSubjectVariant.Pack)
            FlatInProjectSubject.addPack(to, pack)
            FlatInProjectSubject.endInProjectSubject(to)
        }
        SubjectOfProject.DefaultPack -> {
            FlatInProjectSubject.startInProjectSubject(to)
            FlatInProjectSubject.addVariant(to, FlatInProjectSubjectVariant.DefaultPack)
            FlatInProjectSubject.endInProjectSubject(to)
        }
    }

    fun inProjectStep(from: StepOfProject): Int = when (from) {
        is StepOfProject.Checking -> {
            val subject = inProjectSubject(from.subject)
            FlatInProjectStep.startInProjectStep(to)
            FlatInProjectStep.addVariant(to, FlatInProjectStepVariant.Checking)
            FlatInProjectStep.addSubject(to, subject)
            FlatInProjectStep.endInProjectStep(to)
        }
        is StepOfProject.Ask -> {
            val question = inProjectQuestion(from.question)
            FlatInProjectStep.startInProjectStep(to)
            FlatInProjectStep.addVariant(to, FlatInProjectStepVariant.Ask)
            FlatInProjectStep.addQuestion(to, question)
            FlatInProjectStep.endInProjectStep(to)
        }
        is StepOfProject.CantCheck -> {
            val subject = inProjectSubject(from.subject)
            FlatInProjectStep.startInProjectStep(to)
            FlatInProjectStep.addVariant(to, FlatInProjectStepVariant.CantCheck)
            FlatInProjectStep.addSubject(to, subject)
            FlatInProjectStep.endInProjectStep(to)
        }
        StepOfProject.NoReplacement -> {
            FlatInProjectStep.startInProjectStep(to)
            FlatInProjectStep.addVariant(to, FlatInProjectStepVariant.NoReplacement)
            FlatInProjectStep.endInProjectStep(to)
        }
        is StepOfProject.Sending -> {
            val question = inProjectQuestion(from.question)
            FlatInProjectStep.startInProjectStep(to)
            FlatInProjectStep.addVariant(to, FlatInProjectStepVariant.Sending)
            FlatInProjectStep.addQuestion(to, question)
            FlatInProjectStep.endInProjectStep(to)
        }
        is StepOfProject.NotKnown -> {
            val question = inProjectQuestion(from.question)
            FlatInProjectStep.startInProjectStep(to)
            FlatInProjectStep.addVariant(to, FlatInProjectStepVariant.NotKnown)
            FlatInProjectStep.addQuestion(to, question)
            FlatInProjectStep.addIsLooking(to, from.isLooking)
            FlatInProjectStep.endInProjectStep(to)
        }
        is StepOfProject.Ended -> {
            val subject = inProjectSubject(from.subject)
            val ending = inProjectEnding(from.ending)
            FlatInProjectStep.startInProjectStep(to)
            FlatInProjectStep.addVariant(to, FlatInProjectStepVariant.Ended)
            FlatInProjectStep.addSubject(to, subject)
            FlatInProjectStep.addEnding(to, ending)
            FlatInProjectStep.endInProjectStep(to)
        }
    }

    fun inProjectQuestion(from: QuestionOfProject): Int {
        val subject = inProjectSubject(from.subject)
        val meaning = inProjectMeaning(from.meaning)
        FlatInProjectQuestion.startInProjectQuestion(to)
        FlatInProjectQuestion.addId(to, from.id.number)
        FlatInProjectQuestion.addSubject(to, subject)
        FlatInProjectQuestion.addMeaning(to, meaning)
        return FlatInProjectQuestion.endInProjectQuestion(to)
    }

    fun inProjectMeaning(from: MeaningOfProject): Int = when (from) {
        is MeaningOfProject.PackStays -> {
            val pack = inProjectPack(from.pack)
            FlatInProjectMeaning.startInProjectMeaning(to)
            FlatInProjectMeaning.addVariant(to, FlatInProjectMeaningVariant.PackStays)
            FlatInProjectMeaning.addPack(to, pack)
            FlatInProjectMeaning.addStatus(to, from.status.ordinal)
            FlatInProjectMeaning.endInProjectMeaning(to)
        }
        is MeaningOfProject.Uses -> {
            val pack = inProjectPack(from.pack)
            val outside = inProjectOutside(from.outside)
            FlatInProjectMeaning.startInProjectMeaning(to)
            FlatInProjectMeaning.addVariant(to, FlatInProjectMeaningVariant.Uses)
            FlatInProjectMeaning.addPack(to, pack)
            FlatInProjectMeaning.addFrom(to, from.from.ordinal)
            FlatInProjectMeaning.addOutside(to, outside)
            FlatInProjectMeaning.endInProjectMeaning(to)
        }
        is MeaningOfProject.StopsSaving -> {
            FlatInProjectMeaning.startInProjectMeaning(to)
            FlatInProjectMeaning.addVariant(to, FlatInProjectMeaningVariant.StopsSaving)
            FlatInProjectMeaning.addMemories(to, from.memories)
            FlatInProjectMeaning.endInProjectMeaning(to)
        }
        MeaningOfProject.NotKnown -> {
            FlatInProjectMeaning.startInProjectMeaning(to)
            FlatInProjectMeaning.addVariant(to, FlatInProjectMeaningVariant.NotKnown)
            FlatInProjectMeaning.endInProjectMeaning(to)
        }
    }

    fun inProjectOutside(from: OutsideOfProject): Int = when (from) {
        OutsideOfProject.None -> {
            FlatInProjectOutside.startInProjectOutside(to)
            FlatInProjectOutside.addVariant(to, FlatInProjectOutsideVariant.None)
            FlatInProjectOutside.endInProjectOutside(to)
        }
        is OutsideOfProject.Memories -> {
            FlatInProjectOutside.startInProjectOutside(to)
            FlatInProjectOutside.addVariant(to, FlatInProjectOutsideVariant.Memories)
            FlatInProjectOutside.addNumber(to, from.number)
            FlatInProjectOutside.endInProjectOutside(to)
        }
        OutsideOfProject.CantRead -> {
            FlatInProjectOutside.startInProjectOutside(to)
            FlatInProjectOutside.addVariant(to, FlatInProjectOutsideVariant.CantRead)
            FlatInProjectOutside.endInProjectOutside(to)
        }
    }

    fun inProjectEnding(from: EndingOfProject): Int = when (from) {
        EndingOfProject.Saved -> {
            FlatInProjectEnding.startInProjectEnding(to)
            FlatInProjectEnding.addVariant(to, FlatInProjectEndingVariant.Saved)
            FlatInProjectEnding.endInProjectEnding(to)
        }
        EndingOfProject.Declined -> {
            FlatInProjectEnding.startInProjectEnding(to)
            FlatInProjectEnding.addVariant(to, FlatInProjectEndingVariant.Declined)
            FlatInProjectEnding.endInProjectEnding(to)
        }
        EndingOfProject.Changed -> {
            FlatInProjectEnding.startInProjectEnding(to)
            FlatInProjectEnding.addVariant(to, FlatInProjectEndingVariant.Changed)
            FlatInProjectEnding.endInProjectEnding(to)
        }
        is EndingOfProject.Refused -> {
            val code = from.code?.let { text(it) } ?: 0
            FlatInProjectEnding.startInProjectEnding(to)
            FlatInProjectEnding.addVariant(to, FlatInProjectEndingVariant.Refused)
            FlatInProjectEnding.addWhy(to, from.why.ordinal)
            FlatInProjectEnding.addCode(to, code)
            FlatInProjectEnding.endInProjectEnding(to)
        }
        EndingOfProject.NotSent -> {
            FlatInProjectEnding.startInProjectEnding(to)
            FlatInProjectEnding.addVariant(to, FlatInProjectEndingVariant.NotSent)
            FlatInProjectEnding.endInProjectEnding(to)
        }
    }
}
