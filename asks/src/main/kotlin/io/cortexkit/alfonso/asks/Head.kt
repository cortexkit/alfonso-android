package io.cortexkit.alfonso.asks

import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.question.Page
import io.cortexkit.alfonso.bridge.question.State
import io.cortexkit.alfonso.ui.Asking
import io.cortexkit.alfonso.ui.PageScope
import io.cortexkit.alfonso.ui.PageState
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.words.QuestionWords
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.computerName
import io.cortexkit.alfonso.words.fonsoName
import io.cortexkit.alfonso.ui.Page as PagePart

/**
 * The page on which a Fonso asks: who it is, on which computer, and the cross that closes it.
 *
 * @param foot what stays in sight at the lower edge.
 */
@Composable
internal fun Asked(page: Page?, state: PageState, onClose: () -> Unit, foot: (@Composable ColumnScope.() -> Unit)?, content: PageScope.() -> Unit) {
    // Over a proposal stands only the name of the Fonso: the card below begins with "Juniper proposes hiring a Fonso".
    val title = page?.let { if (it.proposal == null) QuestionWords.title(it) else fonsoName(it.who?.fonso?.name) }
    val asks = title?.let { Asking(say(it), page.computer?.let { on -> say(computerName(on)) }, page.who?.fonso?.face?.shown()) }
    PagePart(null, onClose, say(R.string.page_close), isOver = true, asks = asks, foot = foot, state = state, hasCome = page != null && !(page.state == State.Looking && page.about == null), content = content)
}
