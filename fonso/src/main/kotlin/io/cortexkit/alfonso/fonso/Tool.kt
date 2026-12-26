package io.cortexkit.alfonso.fonso

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.bridge.features.OnMakeup
import io.cortexkit.alfonso.bridge.features.OpenTool
import io.cortexkit.alfonso.bridge.makeup.Tap
import io.cortexkit.alfonso.ui.Letters
import io.cortexkit.alfonso.ui.Page
import io.cortexkit.alfonso.ui.Paragraph
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Steps3
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Wash
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.MakeupWords
import io.cortexkit.alfonso.words.R

/** A single tool: how the Fonso gets it, which service it's from, and what is in it. What isn't saved yet stands at the foot, as on the tabs. */
@Composable
internal fun ToolScreen(tool: OpenTool, isOpen: Boolean, words: MakeupWords, foot: (@Composable ColumnScope.() -> Unit)?, does: (OnMakeup) -> Unit) {
    val page = tool.page
    val changes = { tap: Tap -> does(OnMakeup.Changes(tap)) }
    Page(
        page?.let { own(it.row.name) }, { does(OnMakeup.OpensTool(null)) }, say(R.string.page_back), foot = foot,
        above = { page?.row?.summary?.let { Box(Modifier.padding(start = 22.dp, end = 22.dp, bottom = 6.dp)) { Paragraph(own(it), isCentered = true) } } },
    ) {
        if (page == null) return@Page note(say(words.noTool()))
        val canChange = isOpen && page.canChange
        page.clash?.let { item("clash") { Wash(null) { Paragraph(say(words.clash(it)), tone = Tone.Ink) } } }
        for (line in words.tool(page.row)) note(say(line))
        section(say(words.howItGetsIt()))
        if (page.ways.isNotEmpty()) item("ways") {
            Box(Modifier.padding(horizontal = 16.dp)) {
                Steps3(
                    page.ways.map { say(words.way(it)) }, page.ways.indexOf(page.way), { changes(Tap.Way(page.tag, page.ways[it])) },
                    can = if (canChange) null else emptySet(),
                )
            }
        }
        words.how(page)?.let { note(say(it)) }
        if (page.services.isNotEmpty()) {
            section(say(R.string.makeup_served_by))
            rowsCard(page.services, { "service ${it.first}" }) { (service, isChosen) ->
                Row(say(words.servedBy(service)), start = Start.AChoice(isChosen), onTap = if (canChange) ({ changes(Tap.ServedBy(page.tag, service)) }) else null)
            }
        }
        if (page.tools.isNotEmpty()) {
            section(say(R.string.makeup_tab_tools), page.tools.size.toLong())
            rowsCard(page.tools, { "tool ${it.first}" }) { (name, isOn) ->
                Row(
                    exact(name), if (isOn) null else say(R.string.makeup_unchecked), Start.ACheck(isOn), titleLetters = Letters.Code,
                    onTap = if (canChange) ({ changes(Tap.Single(page.tag, name, !isOn)) }) else null,
                )
            }
        }
    }
}
