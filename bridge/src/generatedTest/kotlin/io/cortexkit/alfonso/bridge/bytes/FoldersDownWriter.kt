// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InFoldersPage as FlatInFoldersPage
import io.cortexkit.alfonso.bridge.flat.InFoldersRow as FlatInFoldersRow
import io.cortexkit.alfonso.bridge.flat.InFoldersSheet as FlatInFoldersSheet
import io.cortexkit.alfonso.bridge.flat.InFoldersState as FlatInFoldersState
import io.cortexkit.alfonso.bridge.flat.InFoldersStateVariant as FlatInFoldersStateVariant
import io.cortexkit.alfonso.bridge.flat.InFoldersTapped as FlatInFoldersTapped
import io.cortexkit.alfonso.bridge.flat.InFoldersTappedState as FlatInFoldersTappedState
import io.cortexkit.alfonso.bridge.flat.InFoldersTappedStateVariant as FlatInFoldersTappedStateVariant
import io.cortexkit.alfonso.bridge.folders.Page as PageOfFolders
import io.cortexkit.alfonso.bridge.folders.Row as RowOfFolders
import io.cortexkit.alfonso.bridge.folders.Sheet as SheetOfFolders
import io.cortexkit.alfonso.bridge.folders.State as StateOfFolders
import io.cortexkit.alfonso.bridge.folders.Tapped as TappedOfFolders
import io.cortexkit.alfonso.bridge.folders.TappedState as TappedStateOfFolders

/** Each function puts one value into the buffer and returns its place there. */
internal class FoldersDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inFoldersPage(from: PageOfFolders): Int {
        val computer = text(from.computer.text)
        val workspaces = places(from.workspaces) { inFoldersRow(it) }
        val projects = places(from.projects) { inFoldersRow(it) }
        val tapped = places(from.tapped) { inFoldersTapped(it) }
        val sheet = from.sheet?.let { inFoldersSheet(it) } ?: 0
        FlatInFoldersPage.startInFoldersPage(to)
        FlatInFoldersPage.addComputer(to, computer)
        FlatInFoldersPage.addWorkspaces(to, workspaces)
        FlatInFoldersPage.addProjects(to, projects)
        FlatInFoldersPage.addNothing(to, from.nothing)
        FlatInFoldersPage.addIsReading(to, from.isReading)
        from.trouble?.let { present { FlatInFoldersPage.addTrouble(to, it.ordinal) } }
        FlatInFoldersPage.addUnreadable(to, from.unreadable)
        FlatInFoldersPage.addTapped(to, tapped)
        FlatInFoldersPage.addWasChanged(to, from.wasChanged)
        FlatInFoldersPage.addSheet(to, sheet)
        return FlatInFoldersPage.endInFoldersPage(to)
    }

    fun inFoldersRow(from: RowOfFolders): Int {
        val key = text(from.key.text)
        val name = places(from.name) { all.approval.inApprovalPart(it) }
        val path = places(from.path) { all.approval.inApprovalPathStep(it) }
        val state = inFoldersState(from.state)
        FlatInFoldersRow.startInFoldersRow(to)
        FlatInFoldersRow.addKey(to, key)
        FlatInFoldersRow.addName(to, name)
        FlatInFoldersRow.addPath(to, path)
        FlatInFoldersRow.addState(to, state)
        from.why?.let { present { FlatInFoldersRow.addWhy(to, it.ordinal) } }
        return FlatInFoldersRow.endInFoldersRow(to)
    }

    fun inFoldersState(from: StateOfFolders): Int = when (from) {
        StateOfFolders.Approved -> {
            FlatInFoldersState.startInFoldersState(to)
            FlatInFoldersState.addVariant(to, FlatInFoldersStateVariant.Approved)
            FlatInFoldersState.endInFoldersState(to)
        }
        StateOfFolders.ToApprove -> {
            FlatInFoldersState.startInFoldersState(to)
            FlatInFoldersState.addVariant(to, FlatInFoldersStateVariant.ToApprove)
            FlatInFoldersState.endInFoldersState(to)
        }
        StateOfFolders.Waiting -> {
            FlatInFoldersState.startInFoldersState(to)
            FlatInFoldersState.addVariant(to, FlatInFoldersStateVariant.Waiting)
            FlatInFoldersState.endInFoldersState(to)
        }
        StateOfFolders.Reading -> {
            FlatInFoldersState.startInFoldersState(to)
            FlatInFoldersState.addVariant(to, FlatInFoldersStateVariant.Reading)
            FlatInFoldersState.endInFoldersState(to)
        }
        is StateOfFolders.NotNow -> {
            FlatInFoldersState.startInFoldersState(to)
            FlatInFoldersState.addVariant(to, FlatInFoldersStateVariant.NotNow)
            FlatInFoldersState.addNotNow(to, from.notNow.ordinal)
            FlatInFoldersState.endInFoldersState(to)
        }
        StateOfFolders.CannotVerify -> {
            FlatInFoldersState.startInFoldersState(to)
            FlatInFoldersState.addVariant(to, FlatInFoldersStateVariant.CannotVerify)
            FlatInFoldersState.endInFoldersState(to)
        }
    }

    fun inFoldersTapped(from: TappedOfFolders): Int {
        val name = places(from.name) { all.approval.inApprovalPart(it) }
        val path = places(from.path) { all.approval.inApprovalPathStep(it) }
        val state = inFoldersTappedState(from.state)
        FlatInFoldersTapped.startInFoldersTapped(to)
        FlatInFoldersTapped.addKind(to, from.kind.ordinal)
        FlatInFoldersTapped.addName(to, name)
        FlatInFoldersTapped.addPath(to, path)
        FlatInFoldersTapped.addState(to, state)
        return FlatInFoldersTapped.endInFoldersTapped(to)
    }

    fun inFoldersTappedState(from: TappedStateOfFolders): Int = when (from) {
        TappedStateOfFolders.Waiting -> {
            FlatInFoldersTappedState.startInFoldersTappedState(to)
            FlatInFoldersTappedState.addVariant(to, FlatInFoldersTappedStateVariant.Waiting)
            FlatInFoldersTappedState.endInFoldersTappedState(to)
        }
        TappedStateOfFolders.Reading -> {
            FlatInFoldersTappedState.startInFoldersTappedState(to)
            FlatInFoldersTappedState.addVariant(to, FlatInFoldersTappedStateVariant.Reading)
            FlatInFoldersTappedState.endInFoldersTappedState(to)
        }
        is TappedStateOfFolders.Ended -> {
            FlatInFoldersTappedState.startInFoldersTappedState(to)
            FlatInFoldersTappedState.addVariant(to, FlatInFoldersTappedStateVariant.Ended)
            FlatInFoldersTappedState.addWhy(to, from.why.ordinal)
            FlatInFoldersTappedState.endInFoldersTappedState(to)
        }
    }

    fun inFoldersSheet(from: SheetOfFolders): Int {
        val name = places(from.name) { all.approval.inApprovalPart(it) }
        val path = places(from.path) { all.approval.inApprovalPathStep(it) }
        FlatInFoldersSheet.startInFoldersSheet(to)
        FlatInFoldersSheet.addId(to, from.id.number)
        FlatInFoldersSheet.addKind(to, from.kind.ordinal)
        FlatInFoldersSheet.addName(to, name)
        FlatInFoldersSheet.addPath(to, path)
        FlatInFoldersSheet.addState(to, from.state.ordinal)
        return FlatInFoldersSheet.endInFoldersSheet(to)
    }
}
