package io.cortexkit.alfonso

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.core.graphics.createBitmap
import io.cortexkit.alfonso.drawing.DrawingScreen
import io.cortexkit.alfonso.drawing.PhotoScreen
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** A made-up photo of 12 megapixels, or an empty sheet. What was drawn becomes the photo, so it can be looked at and drawn on again. */
@Composable
internal fun TryDrawing(isSheet: Boolean, onClose: () -> Unit) {
    val context = LocalContext.current
    var photo by rememberSaveable { mutableStateOf<String?>(null) }
    var draws by rememberSaveable { mutableStateOf(isSheet) }
    if (!isSheet) LaunchedEffect(Unit) { if (photo == null) photo = withContext(Dispatchers.IO) { madeUp(context).path } }
    if (!isSheet && photo == null) return
    if (draws) DrawingScreen(photo?.let(::File), File(context.cacheDir, "drawn"), { if (photo == null) onClose() else draws = false }) {
        photo = it.file.path
        draws = false
    } else PhotoScreen(File(photo!!), true, onClose, onClose) { draws = true }
}

private fun madeUp(context: Context) = File(context.cacheDir, "made-up.jpg").also { file ->
    val bitmap = createBitmap(3_000, 4_000)
    val canvas = Canvas(bitmap)
    val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    canvas.drawColor(0xffc9d8dc.toInt())
    canvas.drawRect(0f, 1_600f, 3_000f, 4_000f, paint.apply { color = 0xff7f9fa8.toInt() })
    canvas.drawRect(0f, 2_600f, 3_000f, 4_000f, paint.apply { color = 0xffa9a48f.toInt() })
    canvas.drawRect(900f, 2_500f, 2_300f, 3_000f, paint.apply { color = 0xfff1ead6.toInt() })
    canvas.drawText("Password: harbour-7", 1_000f, 2_790f, paint.apply { color = 0xff6b6250.toInt(); textSize = 120f })
    file.outputStream().use { bitmap.compress(Bitmap.CompressFormat.JPEG, 90, it) }
}
