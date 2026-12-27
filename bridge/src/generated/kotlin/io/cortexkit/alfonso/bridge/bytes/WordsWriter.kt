// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InWordsMisled as FlatInWordsMisled
import io.cortexkit.alfonso.bridge.flat.InWordsTarget as FlatInWordsTarget
import io.cortexkit.alfonso.bridge.flat.InWordsTargetVariant as FlatInWordsTargetVariant
import io.cortexkit.alfonso.bridge.words.Misled as MisledOfWords
import io.cortexkit.alfonso.bridge.words.Target as TargetOfWords

/** Each function puts one value into the buffer and returns its place there. */
internal class WordsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inWordsTarget(from: TargetOfWords): Int = when (from) {
        is TargetOfWords.Web -> {
            val address = text(from.address)
            val misled = from.misled?.let { inWordsMisled(it) } ?: 0
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Web)
            FlatInWordsTarget.addAddress(to, address)
            FlatInWordsTarget.addMisled(to, misled)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.File -> {
            val path = text(from.path)
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.File)
            FlatInWordsTarget.addPath(to, path)
            from.line?.let { present { FlatInWordsTarget.addLine(to, it) } }
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.Artifact -> {
            val id = text(from.id)
            val words = from.words?.let { text(it) } ?: 0
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Artifact)
            FlatInWordsTarget.addId(to, id)
            FlatInWordsTarget.addWords(to, words)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        is TargetOfWords.Question -> {
            val id = text(from.id)
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Question)
            FlatInWordsTarget.addId(to, id)
            FlatInWordsTarget.endInWordsTarget(to)
        }
        TargetOfWords.Nothing -> {
            FlatInWordsTarget.startInWordsTarget(to)
            FlatInWordsTarget.addVariant(to, FlatInWordsTargetVariant.Nothing)
            FlatInWordsTarget.endInWordsTarget(to)
        }
    }

    fun inWordsMisled(from: MisledOfWords): Int {
        val says = text(from.says)
        val leads = text(from.leads)
        val address = text(from.address)
        FlatInWordsMisled.startInWordsMisled(to)
        FlatInWordsMisled.addSays(to, says)
        FlatInWordsMisled.addLeads(to, leads)
        FlatInWordsMisled.addAddress(to, address)
        return FlatInWordsMisled.endInWordsMisled(to)
    }
}
