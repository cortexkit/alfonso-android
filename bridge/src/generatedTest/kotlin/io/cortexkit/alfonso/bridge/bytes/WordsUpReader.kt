// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InWordsMisled as FlatInWordsMisled
import io.cortexkit.alfonso.bridge.flat.InWordsTarget as FlatInWordsTarget
import io.cortexkit.alfonso.bridge.flat.InWordsTargetVariant as FlatInWordsTargetVariant
import io.cortexkit.alfonso.bridge.words.Misled as MisledOfWords
import io.cortexkit.alfonso.bridge.words.Target as TargetOfWords

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class WordsUpReader(private val all: UpReader) {
    private val inWordsTargetWebMisled = FlatInWordsMisled()

    fun inWordsTarget(from: FlatInWordsTarget): TargetOfWords = when (val variant = from.variant()) {
        FlatInWordsTargetVariant.Web -> TargetOfWords.Web(
            address = from.address(),
            misled = from.misled(inWordsTargetWebMisled)?.let { inWordsMisled(it) },
        )
        FlatInWordsTargetVariant.File -> TargetOfWords.File(path = from.path(), line = if (from.hasLine()) from.line() else null)
        FlatInWordsTargetVariant.Artifact -> TargetOfWords.Artifact(id = from.id(), words = from.words())
        FlatInWordsTargetVariant.Question -> TargetOfWords.Question(id = from.id())
        FlatInWordsTargetVariant.Nothing -> TargetOfWords.Nothing
        else -> throw BadBytes("TargetOfWords $variant")
    }

    fun inWordsMisled(from: FlatInWordsMisled): MisledOfWords = MisledOfWords(
        says = from.says(),
        leads = from.leads(),
        address = from.address(),
    )
}
