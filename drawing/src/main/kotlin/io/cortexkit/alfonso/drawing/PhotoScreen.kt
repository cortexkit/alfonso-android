package io.cortexkit.alfonso.drawing

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import io.cortexkit.alfonso.ui.BlackButton
import io.cortexkit.alfonso.ui.BlackNote
import io.cortexkit.alfonso.ui.BlackPage
import io.cortexkit.alfonso.ui.BlackWaiting
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.ui.text
import io.cortexkit.alfonso.words.R
import java.io.File
import java.io.IOException
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.withContext

/**
 * A photo from the message field, large. Two fingers make it larger.
 *
 * @param isReady false while the photo is still being prepared. It can be looked at and removed then, but not drawn on.
 * @param onRemove takes it out of the message, without a question.
 */
@Composable
fun PhotoScreen(photo: File, isReady: Boolean, onClose: () -> Unit, onRemove: () -> Unit, onDraw: () -> Unit) {
    var shown by remember(photo) { mutableStateOf<Shown?>(null) }
    var isBroken by remember(photo) { mutableStateOf(false) }
    LaunchedEffect(photo) {
        try {
            shown = withContext(Keeper.work.asCoroutineDispatcher()) { shown(photo) }
        } catch (_: IOException) {
            isBroken = true
        } catch (_: OutOfMemoryError) {
            isBroken = true
        }
    }
    PhotoPage(shown, isBroken, isReady && !isBroken, onClose, onRemove, onDraw)
}

/** @param photo null until it's read. */
@Composable
internal fun PhotoPage(photo: Shown?, isBroken: Boolean, canDraw: Boolean, onClose: () -> Unit, onRemove: () -> Unit, onDraw: () -> Unit) {
    BackHandler(onBack = onClose)
    val looking = remember { Looking() }
    val means = remember(looking) { Looks(looking) }
    BlackPage(
        start = { BlackButton(Sign.Close, say(R.string.page_close), onClose) },
        end = {},
        foot = {
            Row(Modifier.padding(bottom = 20.dp), Arrangement.spacedBy(44.dp)) {
                BlackButton(Sign.Bin, say(R.string.drawing_remove), onRemove, isLarge = true)
                if (canDraw) BlackButton(Sign.Pen, say(R.string.photo_draw), onDraw, isLarge = true)
            }
        },
        above = { if (isBroken) BlackNote(say(R.string.photo_not_shown)) },
    ) { room ->
        val name = text(say(R.string.drawing_photo))
        Box(
            Modifier.fillMaxSize().measures(looking, room) { photo?.paper }.hears(means, draws = false) { photo != null }
                .then(if (isBroken) Modifier else Modifier.semantics {
                    role = Role.Image
                    contentDescription = name
                }),
        ) { if (photo != null) PhotoLayer(looking, photo) else if (!isBroken) BlackWaiting() }
    }
}

/** Nothing is drawn here. */
private class Looks(private val looking: Looking) : Means {
    override fun begins(x: Float, y: Float) = Unit
    override fun goesOn(x: Float, y: Float) = Unit
    override fun ends() = Unit
    override fun drops() = Unit
    override fun moves(byX: Float, byY: Float, larger: Float, aroundX: Float, aroundY: Float) = looking.moves(byX, byY, larger, aroundX, aroundY)
    override fun rests() = looking.rests()
}
