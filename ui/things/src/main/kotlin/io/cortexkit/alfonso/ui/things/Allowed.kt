package io.cortexkit.alfonso.ui.things

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.approval.ForGood
import io.cortexkit.alfonso.bridge.approvalwords.PermissionWords
import io.cortexkit.alfonso.bridge.signed.SubjectKind
import io.cortexkit.alfonso.ui.Fact
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.clock
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.say
import io.cortexkit.alfonso.ui.timed
import io.cortexkit.alfonso.words.OutsideApprovalWords

/**
 * Everything that these permissions allow. The core has made each sentence of exactly the bytes that this phone signs. Below the sentences stands
 * on which computers and for how long they count, and only once for all permissions where both are the same. For the inside of a card, on an
 * approval and in the review of an installation.
 */
@Composable
fun Allowed(permissions: List<ForGood>, words: List<PermissionWords>? = null) {
    val clock = clock()
    val alike = permissions.groupBy { Triple(it.permission.computers, it.lasts, packagesOf(it)) }
    alike.entries.forEachIndexed { at, (_, some) ->
        Column(Modifier.padding(top = if (at == 0) 0.dp else 14.dp)) {
            for (one in some) for (line in one.lines) {
                Paragraph(own(line.text), Letters.Body)
                for (more in line.leavesOut) Paragraph(own(more))
            }
            val first = some.first()
            for (id in packagesOf(first)) Paragraph(id, Letters.Code, Tone.Soft)
            Column(Modifier.padding(top = 6.dp)) {
                val here = words?.getOrNull(permissions.indexOf(first))
                if (words == null) OutsideApprovalWords.computers(first, areAll = true)?.let { Fact(Sign.Computer, say(it)) }
                else here?.computers?.let { Fact(Sign.Computer, say(it)) }
                timed { OutsideApprovalWords.lasts(first.lasts, it, clock) }?.let { Fact(Sign.Clock, it) }
                for (one in some) {
                    if (words == null) OutsideApprovalWords.replaces(one.permission)?.let { Fact(Sign.Undo, say(it)) }
                    else words.getOrNull(permissions.indexOf(one))?.replaces?.let { Fact(Sign.Undo, say(it)) }
                }
            }
        }
    }
}

/** The exact ids of the packages in it. A package's name comes from the computer that asks and isn't signed, but its id is. */
fun packagesOf(one: ForGood): List<Words> =
    one.permission.rows.map { it.subject }.filter { it.kind == SubjectKind.Package }.map { it.name.id }.distinct().map(::exact)
