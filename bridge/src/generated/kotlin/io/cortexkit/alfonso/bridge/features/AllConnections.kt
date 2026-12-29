// Made by rust/phone-mirror from rust/phone-all/src/connections.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.causes.Trouble
import io.cortexkit.alfonso.bridge.connections.ConnectionKey
import io.cortexkit.alfonso.bridge.connections.ConnectionPage
import io.cortexkit.alfonso.bridge.connections.DraftPage
import io.cortexkit.alfonso.bridge.connections.Edit
import io.cortexkit.alfonso.bridge.connections.Effect
import io.cortexkit.alfonso.bridge.connections.ListPage
import io.cortexkit.alfonso.bridge.connections.Seen
import io.cortexkit.alfonso.bridge.connections.Stamp
import io.cortexkit.alfonso.bridge.connections.ToolKey
import io.cortexkit.alfonso.bridge.connections.ToolsPage
import io.cortexkit.alfonso.bridge.connections.UseId
import io.cortexkit.alfonso.bridge.connections.UsePage

/** A connection that the person opens. */
data class OpenConnection(
    /** Which one. */
    val key: ConnectionKey,
    /**
     * From the row that they have tapped. If another sign-in is there by now, the page says that the connection is
     * gone. `null` when they haven't come from a row of the list.
     */
    val seen: Seen?,
)

/** Where the person is. Each one but the list lies over those before it. */
sealed interface ConnectionsAt {
    /** At the list of all connections. */
    data object List : ConnectionsAt

    /** At this one. */
    data class One(val openConnection: OpenConnection) : ConnectionsAt

    /** At its tools. */
    data class Tools(val openConnection: OpenConnection) : ConnectionsAt

    /** At everything that was done with it. */
    data class History(val openConnection: OpenConnection) : ConnectionsAt
}

/** What the person does on the page. */
sealed interface OnConnections {
    /** They go to another place of the page, or back. */
    data class Goes(val connectionsAt: ConnectionsAt) : OnConnections

    /** They pull the page, or tap "Try again". */
    data object Pull : OnConnections

    /** They choose another setting for an action. */
    data class Set(
        /** [SettingRow.action][io.cortexkit.alfonso.bridge.connections.SettingRow.action]. */
        val action: String,
        /** [SettingRow.stamp][io.cortexkit.alfonso.bridge.connections.SettingRow.stamp]. */
        val stamp: Stamp,
        /** What they have chosen. */
        val effect: Effect,
    ) : OnConnections

    /** "Remove…" on a rule. The question opens on a sheet over the page. */
    data class RemoveRule(
        /** [RuleRow.id][io.cortexkit.alfonso.bridge.connections.RuleRow.id]. */
        val rule: String,
        /** [RuleRow.stamp][io.cortexkit.alfonso.bridge.connections.RuleRow.stamp]. */
        val stamp: Stamp,
    ) : OnConnections

    /** "Ask for access" is switched. */
    data class AskForAccess(val on: Boolean) : OnConnections

    /**
     * They open the approval that a Fonso has asked for:
     * [NeedsAccess.card][io.cortexkit.alfonso.bridge.connections.NeedsAccess.card].
     */
    data class OpenCard(
        /** Its id. */
        val card: String,
    ) : OnConnections

    /** "Add a rule". The draft is in the next page. */
    data object StartRule : OnConnections

    /** They change the draft. For the field after each letter. */
    data class Draft(val edit: Edit) : OnConnections

    /**
     * They add the rule of the draft, as it stands on the screen:
     * [DraftPage.stamp][io.cortexkit.alfonso.bridge.connections.DraftPage.stamp].
     */
    data class AddRule(val stamp: Stamp) : OnConnections

    /** They close the draft. If it was sent already, it goes on. */
    data object EndRule : OnConnections

    /** A tool is chosen for the approval, or not any more. */
    data class Choose(val tool: ToolKey, val on: Boolean) : OnConnections

    /** "Approve", for [Approve.stamp][io.cortexkit.alfonso.bridge.connections.Approve.stamp]. */
    data class Approve(val stamp: Stamp) : OnConnections

    /** A tool is switched off or on. */
    data class SwitchTool(val tool: ToolKey, val on: Boolean) : OnConnections

    /**
     * They come near a place where more uses are, see
     * [HistoryItem.More][io.cortexkit.alfonso.bridge.connections.HistoryItem.More].
     */
    data class MoreUses(val use: UseId?) : OnConnections

    /** "Try again" at a place of the history that leads in a circle. */
    data object HistoryAnew : OnConnections

    /** They tap a use, and it opens on a sheet. */
    data class OpenUse(val use: UseId) : OnConnections

    /** They close it. */
    data object CloseUse : OnConnections
}

/** All that the page shows. */
data class ConnectionsPage(
    /** Where the person is. */
    val at: ConnectionsAt,
    /** The list. */
    val list: ListPage,
    /** The connection that is open, everywhere but at the list. */
    val one: ConnectionPage?,
    /** What is in the way of the open connection. */
    val problemExplanation: Trouble?,
    /**
     * Why the last change was refused, when the computer sent a known cause in place of its prose or a general refusal.
     */
    val changeExplanation: Trouble?,
    /** Why the rule on the sheet could not be saved. */
    val draftExplanation: Trouble?,
    /** Its tools, while the person is there. */
    val tools: ToolsPage?,
    /** Everything that was done with it, while they are there. */
    val history: io.cortexkit.alfonso.bridge.connections.HistoryPage?,
    /** The draft of a rule, on a sheet. */
    val draft: DraftPage?,
    /** A use whole, on a sheet. */
    val oneUse: UsePage?,
    /** The [change][ConnectionPage.change] that the person has made last still goes on. */
    val isChanging: Boolean,
    /** It's the rule of the draft that is being added. What stands in the draft can't be changed meanwhile. */
    val isAdding: Boolean,
    /** The faces of all Fonsos that the page names, in the size of a row, each once. */
    val faces: List<FaceOf>,
)
