package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.repeatOnLifecycle
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.End
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OnFeature
import io.cortexkit.alfonso.bridge.features.Input
import io.cortexkit.alfonso.bridge.features.OnSetup
import io.cortexkit.alfonso.bridge.features.Open
import io.cortexkit.alfonso.bridge.features.OpenSetup
import io.cortexkit.alfonso.bridge.setup.Place
import io.cortexkit.alfonso.bridge.setup.QuietKind
import io.cortexkit.alfonso.bridge.setup.QuietRow
import io.cortexkit.alfonso.bridge.setup.Trouble
import io.cortexkit.alfonso.chat.AroundChat
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.navigation.Pane
import io.cortexkit.alfonso.ui.ChatFieldNote
import io.cortexkit.alfonso.ui.Press
import io.cortexkit.alfonso.ui.rememberIsCovered
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.ChatWords
import io.cortexkit.alfonso.words.SetupWords

@Composable
internal fun WakeInChat(around: AroundChat, core: Core, navigator: Navigator, open: OpenPages) {
    val fonso = around.fonso
    val its = remember(fonso) { Needs.OfFeature(fonso, Open.Setup(OpenSetup(fonso, Place.Chat, zoneNow())), isPart = true) }
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    val covered = rememberIsCovered()
    val where = navigator.where.collectAsStateWithLifecycle()
    LaunchedEffect(its, lifecycle, open, covered) {
        lifecycle.repeatOnLifecycle(Lifecycle.State.RESUMED) {
            try {
                snapshotFlow { where.value.let { it.pane == Pane.Chat && it.above.isEmpty() && it.sheet == null } && !covered() }
                    .collect { visible -> open.offersWake(fonso, its.takeIf { visible }) }
            } finally {
                open.offersWake(fonso, null)
            }
        }
    }

    val newest by core.pages.setup.collectAsStateWithLifecycle()
    val opening = open.openingOf(its)
    val page = newest?.takeIf { it.opening == opening && !it.isOver }
    val row = page?.page?.its?.setup?.quiet?.firstOrNull { it.kind == QuietKind.Sleep }
    var pending by remember(opening) { mutableStateOf<QuietRow?>(null) }
    var notSent by remember(opening) { mutableStateOf(false) }
    LaunchedEffect(row) { if (row != pending) pending = null }
    val news = row?.let { SetupWords.quietNews(if (notSent) it.copy(news = Trouble.NotSent) else it, around.name, around.computer) }
    val explanation = say(news ?: ChatWords.stillAsleep(around.name))
    val press = when {
        pending != null || row?.isSending == true -> Press.UnderWay
        row?.canEnd == true -> Press.Yes
        else -> Press.Not(explanation, isSaidElsewhere = true)
    }
    ChatFieldNote(explanation, say(SetupWords.endQuiet(QuietKind.Sleep, around.name)), press) {
        val now = core.pages.setup.value?.takeIf { it.opening == open.openingOf(its) && !it.isOver } ?: return@ChatFieldNote
        if (now.number != page?.number || covered() || row?.canEnd != true || pending != null) return@ChatFieldNote
        pending = row
        notSent = false
        core.command(Kind.Feature(OnFeature.Input(now.number, Input.Setup(OnSetup.EndQuiet(QuietKind.Sleep))))) { end ->
            if (end != End.Done) {
                pending = null
                notSent = true
            }
        }
    }
}
