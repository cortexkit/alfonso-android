package io.cortexkit.alfonso.ui.checks

import android.graphics.BitmapFactory
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import io.cortexkit.alfonso.ui.Faces
import io.cortexkit.alfonso.ui.MarkOfProvider
import io.cortexkit.alfonso.ui.Icons
import io.cortexkit.alfonso.ui.drawn
import io.cortexkit.alfonso.ui.markOfProvider
import org.robolectric.RuntimeEnvironment

/** The same creature for every name, there from the beginning. */
internal object SampleFaces : Faces {
    override fun picture(file: String): State<ImageBitmap?> {
        val bytes = checkNotNull(javaClass.getResourceAsStream("/creature.png")).use { it.readBytes() }
        return mutableStateOf(BitmapFactory.decodeByteArray(bytes, 0, bytes.size).asImageBitmap())
    }

    override fun drawing(resource: Int): State<ImageBitmap?> = mutableStateOf(drawn(RuntimeEnvironment.getApplication().resources, resource))

    override fun mark(provider: String): State<MarkOfProvider> = mutableStateOf(markOfProvider(RuntimeEnvironment.getApplication().assets, provider))

    override fun icons(): State<Icons?> = mutableStateOf(Icons.read(RuntimeEnvironment.getApplication().resources))
}
