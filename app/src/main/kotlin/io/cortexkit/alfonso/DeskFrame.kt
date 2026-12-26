package io.cortexkit.alfonso

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.runtime.Composable
import androidx.compose.runtime.key
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.navigation.Destination
import io.cortexkit.alfonso.ui.WindowLayout

/** Keep the page's state and back gesture with the page when the rail appears. */
@Composable
internal fun DeskFrame(desk: WindowLayout.Desk?, rail: @Composable () -> Unit, pages: @Composable () -> Unit) {
    Row(Modifier.fillMaxSize().semantics { isTraversalGroup = true }) {
        if (desk != null) key("rail") {
            Box(Modifier.width(desk.railWidth).semantics {
                isTraversalGroup = true
                traversalIndex = -1f
            }) { rail() }
        }
        Box(Modifier.weight(1f).fillMaxSize()) { pages() }
    }
}

@Composable
internal fun DeskPage(atDesk: Boolean, content: @Composable () -> Unit) {
    Box(Modifier.fillMaxSize(), contentAlignment = Alignment.TopCenter) {
        Box((if (atDesk) Modifier.widthIn(max = 600.dp) else Modifier).fillMaxSize()) { content() }
    }
}

internal val Destination.coversDesk: Boolean
    get() = this == Destination.AddComputer || this == Destination.ScanCode
