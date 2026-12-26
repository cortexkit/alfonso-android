package io.cortexkit.alfonso

import android.util.Log
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.DockCommand
import io.cortexkit.alfonso.bridge.Field
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.bridge.Kind
import io.cortexkit.alfonso.bridge.OpenChat
import io.cortexkit.alfonso.bridge.OpenPage
import io.cortexkit.alfonso.bridge.RoomEntry
import io.cortexkit.alfonso.bridge.View
import io.cortexkit.alfonso.bridge.chat.Aim
import io.cortexkit.alfonso.navigation.Navigator
import io.cortexkit.alfonso.ui.Chips
import io.cortexkit.alfonso.ui.Covered
import io.cortexkit.alfonso.ui.own
import io.cortexkit.alfonso.ui.things.shown
import io.cortexkit.alfonso.writing.To
import io.cortexkit.alfonso.writing.WithMessageBar
import io.cortexkit.alfonso.writing.Written
import kotlinx.coroutines.delay

/**
 * The message bar below a grey list, for trying it before the chat is there. The chips at the top change between two Fonsos and a room, so that
 * it can be seen that each keeps its own words.
 */
@Composable
internal fun WritingForNow(core: Core, navigator: Navigator, home: HomePage?) {
    val app = LocalContext.current.applicationContext as AlfonsoApplication
    var at by rememberSaveable { mutableIntStateOf(0) }
    val rooms by core.pages.rooms.collectAsStateWithLifecycle()
    val chat by core.pages.chat.collectAsStateWithLifecycle()
    LaunchedEffect(core) { core.command(Kind.Show(View.Rooms)) }
    val fonsos = home?.rows.orEmpty().filter { it.on != null }.take(2)
    val room = rooms?.rooms?.firstNotNullOfOrNull { line -> (line.room as? RoomEntry.Room)?.let { line to it.room } }
    val names = fonsos.map { it.name ?: "?" } + listOfNotNull(room?.second?.title?.let { "Room $it" })
    val one = fonsos.getOrNull(at)
    val chosen = home?.facts?.chosen
    // The panel belongs to the Fonso that is chosen on the home page, as in the real chat. When it's another one, the app shows its page first,
    // and only behind that the chat can open.
    if (one != null) LaunchedEffect(one.fonso, chosen) {
        if (chosen != one.fonso) core.command(Kind.Dock(DockCommand.Chosen(one.fonso)))
        delay(300)
        core.command(Kind.Open(OpenPage.Chat(OpenChat(one.fonso, Aim.Usual))))
    }
    val written = when {
        one != null -> Written(
            Field.Fonso(one.fonso), one.on, To.AFonso(one.name, one.face.shown(), one.computer), chat?.number, chat?.batch?.facts?.stops, chat?.batch?.facts?.thinks == true,
        )
        room != null -> Written(Field.Room(room.first.key), room.second.computer, To.ARoom(room.second.title, room.first.computer, room.second.canPost != false))
        else -> return
    }
    val page: @Composable (Covered) -> Unit = { covered ->
        LazyColumn(Modifier.fillMaxSize().safeDrawingPadding()) {
            item { Column { Chips(names.map(::own), setOf(at), { at = it }) } }
            items(24) { Box(Modifier.padding(horizontal = 16.dp, vertical = 5.dp).fillMaxWidth().height(if (it % 3 == 0) 90.dp else 44.dp).background(GREY, RoundedCornerShape(16.dp))) }
            item { Spacer(Modifier.layout { own, constraints -> own.measure(constraints).run { layout(width, covered.pixels) {} } }) }
        }
    }
    if (one != null) WithBarOf(one.fonso, written, core, navigator, app.screens.open, page = page)
    else WithMessageBar(core, app.screens.writings, app.exchange, written, goes = { Log.i("Writing", "leads to $it") }, page = page)
}

private val GREY = Color(0x22808080)
