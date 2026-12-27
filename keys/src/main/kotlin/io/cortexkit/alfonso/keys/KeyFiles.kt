package io.cortexkit.alfonso.keys

import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.cortexkit.alfonso.bridge.Bytes
import io.cortexkit.alfonso.bridge.TypedSecret
import io.cortexkit.alfonso.bridge.features.OnSecrets
import io.cortexkit.alfonso.bridge.secrets.Field
import io.cortexkit.alfonso.bridge.secrets.SealedField
import io.cortexkit.alfonso.bridge.secrets.SheetId
import java.nio.ByteBuffer
import java.nio.CharBuffer

/** The app opens the dialog, then checks the bytes on a worker before handing them over on the main thread. */
fun interface PickKeyFile {
    fun pick(most: Long, accepts: (ByteArray) -> Boolean, says: (KeyFileResult) -> Unit)
}

sealed interface KeyFileResult {
    data object Closed : KeyFileResult
    data object Reading : KeyFileResult
    data object Unreadable : KeyFileResult
    class Read(val name: String, val bytes: ByteArray) : KeyFileResult
}

/** Kept with the open form, not with the activity. Only the name and the state live here; the core owns the value. */
@Stable
class KeyFiles {
    private val names = mutableStateMapOf<Pair<SheetId, Field.Part>, String>()
    private val seenInCore = mutableSetOf<Pair<SheetId, Field.Part>>()
    private val failures = mutableStateMapOf<Pair<SheetId, Field.Part>, Unit>()
    private var choosing by mutableStateOf<Pair<SheetId, Field.Part>?>(null)
    private var reading by mutableStateOf<Pair<SheetId, Field.Part>?>(null)

    internal fun name(sheet: SheetId, part: Field.Part) = names[sheet to part]
    internal fun failed(sheet: SheetId, part: Field.Part) = (sheet to part) in failures
    internal fun isReading(sheet: SheetId, part: Field.Part) = reading == (sheet to part)
    internal fun isBusy(sheet: SheetId) = reading?.first == sheet
    internal fun hasChange(sheet: SheetId) = names.keys.any { it.first == sheet }
    internal fun hasFailure(sheet: SheetId) = failures.keys.any { it.first == sheet }

    internal fun shows(sheet: SheetId, fields: List<SealedField>) {
        for (one in fields) {
            val part = one.field as? Field.Part ?: continue
            val at = sheet to part
            // The displayed fields may not reflect a new choice yet. Once the core showed the value was filled, it can tell us it was wiped.
            if (one.isFilled && at in names) seenInCore.add(at)
            if (!one.isFilled && seenInCore.remove(at)) names.remove(at)
        }
    }

    internal fun choose(sheet: SheetId, part: Field.Part, picker: PickKeyFile, does: (OnSecrets.Types) -> Unit) {
        if (choosing != null) return
        val at = sheet to part
        val most = part.fieldName.most
        choosing = at
        picker.pick(most, { it.size <= most && isNonblankUtf8(it) }) { result ->
            if (result == KeyFileResult.Reading) {
                reading = at
            } else {
                try {
                    when (result) {
                        is KeyFileResult.Read -> {
                            does(OnSecrets.Types(sheet, part, TypedSecret(Bytes(result.bytes))))
                            names[at] = result.name
                            failures.remove(at)
                        }
                        KeyFileResult.Unreadable -> {
                            does(OnSecrets.Types(sheet, part, TypedSecret(Bytes(ByteArray(0)))))
                            names.remove(at)
                            seenInCore.remove(at)
                            failures[at] = Unit
                        }
                        KeyFileResult.Closed, KeyFileResult.Reading -> Unit
                    }
                } finally {
                    if (result is KeyFileResult.Read) result.bytes.fill(0)
                    choosing = null
                    reading = null
                }
            }
        }
    }
}

/** Decode only to check the file. A String would keep an extra copy of the key that can't be wiped. */
private fun isNonblankUtf8(bytes: ByteArray): Boolean {
    val chars = CharArray(bytes.size)
    return try {
        val out = CharBuffer.wrap(chars)
        val decoder = Charsets.UTF_8.newDecoder()
        decoder.decode(ByteBuffer.wrap(bytes), out, true).isUnderflow && decoder.flush(out).isUnderflow &&
            (0 until out.position()).any { !chars[it].isWhitespace() }
    } finally {
        chars.fill('\u0000')
    }
}
