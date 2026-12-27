// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.InApprovalPart as FlatInApprovalPart
import io.cortexkit.alfonso.bridge.flat.InApprovalPathStep as FlatInApprovalPathStep
import io.cortexkit.alfonso.bridge.flat.InFoldersPage as FlatInFoldersPage
import io.cortexkit.alfonso.bridge.flat.InFoldersRow as FlatInFoldersRow
import io.cortexkit.alfonso.bridge.flat.InFoldersSheet as FlatInFoldersSheet
import io.cortexkit.alfonso.bridge.flat.InFoldersState as FlatInFoldersState
import io.cortexkit.alfonso.bridge.flat.InFoldersStateVariant as FlatInFoldersStateVariant
import io.cortexkit.alfonso.bridge.flat.InFoldersTapped as FlatInFoldersTapped
import io.cortexkit.alfonso.bridge.flat.InFoldersTappedState as FlatInFoldersTappedState
import io.cortexkit.alfonso.bridge.flat.InFoldersTappedStateVariant as FlatInFoldersTappedStateVariant
import io.cortexkit.alfonso.bridge.folders.Kind as KindOfFolders
import io.cortexkit.alfonso.bridge.folders.NotNow as NotNowOfFolders
import io.cortexkit.alfonso.bridge.folders.Page as PageOfFolders
import io.cortexkit.alfonso.bridge.folders.Row as RowOfFolders
import io.cortexkit.alfonso.bridge.folders.RowKey as RowKeyOfFolders
import io.cortexkit.alfonso.bridge.folders.Sheet as SheetOfFolders
import io.cortexkit.alfonso.bridge.folders.SheetId as SheetIdOfFolders
import io.cortexkit.alfonso.bridge.folders.SheetState as SheetStateOfFolders
import io.cortexkit.alfonso.bridge.folders.State as StateOfFolders
import io.cortexkit.alfonso.bridge.folders.Tapped as TappedOfFolders
import io.cortexkit.alfonso.bridge.folders.TappedState as TappedStateOfFolders
import io.cortexkit.alfonso.bridge.folders.Trouble as TroubleOfFolders
import io.cortexkit.alfonso.bridge.folders.Why as WhyOfFolders

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class FoldersReader(private val all: DownReader) {
    private val inFoldersPageProjects = FlatInFoldersRow()
    private val inFoldersPageSheet = FlatInFoldersSheet()
    private val inFoldersPageTapped = FlatInFoldersTapped()
    private val inFoldersPageWorkspaces = FlatInFoldersRow()
    private val inFoldersRowName = FlatInApprovalPart()
    private val inFoldersRowPath = FlatInApprovalPathStep()
    private val inFoldersRowState = FlatInFoldersState()
    private val inFoldersSheetName = FlatInApprovalPart()
    private val inFoldersSheetPath = FlatInApprovalPathStep()
    private val inFoldersTappedName = FlatInApprovalPart()
    private val inFoldersTappedPath = FlatInApprovalPathStep()
    private val inFoldersTappedState = FlatInFoldersTappedState()

    fun inFoldersPage(from: FlatInFoldersPage, last: PageOfFolders? = null): PageOfFolders = PageOfFolders(
        computer = ComputerKey(from.computer()),
        workspaces = list(from.workspacesLength()) { inFoldersRow(from.workspaces(inFoldersPageWorkspaces, it)) },
        projects = list(from.projectsLength()) { inFoldersRow(from.projects(inFoldersPageProjects, it)) },
        nothing = from.nothing(),
        isReading = from.isReading(),
        trouble = if (from.hasTrouble()) inFoldersTrouble(from.trouble()) else null,
        unreadable = from.unreadable(),
        tapped = list(from.tappedLength()) { inFoldersTapped(from.tapped(inFoldersPageTapped, it)) },
        wasChanged = from.wasChanged(),
        sheet = from.sheet(inFoldersPageSheet)?.let { inFoldersSheet(it, last?.sheet) },
    )

    fun inFoldersRow(from: FlatInFoldersRow): RowOfFolders = RowOfFolders(
        key = RowKeyOfFolders(from.key()),
        name = list(from.nameLength()) { all.approval.inApprovalPart(from.name(inFoldersRowName, it)) },
        path = list(from.pathLength()) { all.approval.inApprovalPathStep(from.path(inFoldersRowPath, it)) },
        state = inFoldersState(from.state(inFoldersRowState)),
        why = if (from.hasWhy()) inFoldersWhy(from.why()) else null,
    )

    fun inFoldersState(from: FlatInFoldersState): StateOfFolders = when (val variant = from.variant()) {
        FlatInFoldersStateVariant.Approved -> StateOfFolders.Approved
        FlatInFoldersStateVariant.ToApprove -> StateOfFolders.ToApprove
        FlatInFoldersStateVariant.Waiting -> StateOfFolders.Waiting
        FlatInFoldersStateVariant.Reading -> StateOfFolders.Reading
        FlatInFoldersStateVariant.NotNow -> StateOfFolders.NotNow(notNow = inFoldersNotNow(from.notNow()))
        FlatInFoldersStateVariant.CannotVerify -> StateOfFolders.CannotVerify
        else -> throw BadBytes("StateOfFolders $variant")
    }

    fun inFoldersNotNow(number: Int): NotNowOfFolders = NotNowOfFolders.entries[number]

    fun inFoldersWhy(number: Int): WhyOfFolders = WhyOfFolders.entries[number]

    fun inFoldersTrouble(number: Int): TroubleOfFolders = TroubleOfFolders.entries[number]

    fun inFoldersTapped(from: FlatInFoldersTapped): TappedOfFolders = TappedOfFolders(
        kind = inFoldersKind(from.kind()),
        name = list(from.nameLength()) { all.approval.inApprovalPart(from.name(inFoldersTappedName, it)) },
        path = list(from.pathLength()) { all.approval.inApprovalPathStep(from.path(inFoldersTappedPath, it)) },
        state = inFoldersTappedState(from.state(inFoldersTappedState)),
    )

    fun inFoldersKind(number: Int): KindOfFolders = KindOfFolders.entries[number]

    fun inFoldersTappedState(from: FlatInFoldersTappedState): TappedStateOfFolders = when (val variant = from.variant()) {
        FlatInFoldersTappedStateVariant.Waiting -> TappedStateOfFolders.Waiting
        FlatInFoldersTappedStateVariant.Reading -> TappedStateOfFolders.Reading
        FlatInFoldersTappedStateVariant.Ended -> TappedStateOfFolders.Ended(why = inFoldersWhy(from.why()))
        else -> throw BadBytes("TappedStateOfFolders $variant")
    }

    fun inFoldersSheet(from: FlatInFoldersSheet, last: SheetOfFolders? = null): SheetOfFolders = SheetOfFolders(
        id = SheetIdOfFolders(from.id()),
        kind = inFoldersKind(from.kind()),
        name = if (from.nameSame()) before(last).name else list(from.nameLength()) { all.approval.inApprovalPart(from.name(inFoldersSheetName, it)) },
        path = if (from.pathSame()) before(last).path else list(from.pathLength()) { all.approval.inApprovalPathStep(from.path(inFoldersSheetPath, it)) },
        state = inFoldersSheetState(from.state()),
    )

    fun inFoldersSheetState(number: Int): SheetStateOfFolders = SheetStateOfFolders.entries[number]
}
