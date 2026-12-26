package io.cortexkit.alfonso.ui

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.text.BasicText
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import io.cortexkit.alfonso.design.TextLook
import io.cortexkit.alfonso.words.LinkWords
import io.cortexkit.alfonso.words.R

/**
 * Asks before opening a link whose words name another site than its address leads to.
 *
 * Neither "Open …" nor "Cancel" is the prominent button, because nobody should press "Open" without reading. The whole address
 * stands below in lines of its own however long it is, inside the sheet's scrolling body, while both answers stay at the foot.
 * Back, a tap beside it, a drag down and "Cancel" all close it through [onClose], which opens nothing.
 *
 * @param says the site the link's words name, from the core's rule.
 * @param leads the site the address leads to, from the core's rule. Also on the "Open …" button.
 * @param address the whole address as it may be read, from the core's rule. What opens belongs to the caller and is never this string.
 */
@Composable
fun OpenLinkSheet(says: String, leads: String, address: String, onOpen: () -> Unit, onClose: () -> Unit) {
    Sheet(
        onClose = onClose,
        title = say(R.string.link_open_title),
        foot = { close ->
            MainButton(say(LinkWords.open(leads)), onOpen, look = ButtonLook.Plain)
            MainButton(say(R.string.cancel), close, look = ButtonLook.Plain)
        },
    ) {
        Text(
            say(LinkWords.saysButLeads(says, leads)),
            TextLook.body,
            colors.ink,
            Modifier.padding(horizontal = 22.dp),
        )
        val shown = exact(address)
        BasicText(
            text = shown.shown,
            modifier = Modifier.padding(start = 22.dp, end = 22.dp, top = 12.dp, bottom = 16.dp).says(shown),
            style = LocalLook.current.style(TextLook.code).copy(fontSize = 13.5.sp, lineHeight = 20.sp, color = colors.soft),
            maxLines = Int.MAX_VALUE,
            overflow = TextOverflow.Clip,
        )
    }
}
