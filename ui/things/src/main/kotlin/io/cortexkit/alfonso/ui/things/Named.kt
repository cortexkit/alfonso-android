package io.cortexkit.alfonso.ui.things

import android.content.res.Resources
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.Face
import io.cortexkit.alfonso.bridge.HomeRow
import io.cortexkit.alfonso.bridge.PairedRow
import io.cortexkit.alfonso.bridge.approval.Paragraph
import io.cortexkit.alfonso.bridge.approval.Part
import io.cortexkit.alfonso.bridge.readFace
import io.cortexkit.alfonso.ui.FaceOf
import io.cortexkit.alfonso.ui.Named
import io.cortexkit.alfonso.ui.PicturesOf
import io.cortexkit.alfonso.ui.Revealed
import io.cortexkit.alfonso.words.computerName
import io.cortexkit.alfonso.words.fonsoName
import java.io.File
import java.util.concurrent.Executor

/** A Fonso's picture for the part `Face`. */
fun Face.shown() = FaceOf(file, color?.let { it.number or OPAQUE })

/** All faces that the core has made, see `Core.picturesFolder`. A demo has a folder of its own, so it's asked for each time. */
fun facesOf(resources: Resources, folder: () -> File, reads: Executor, isGone: (file: String) -> Unit) = PicturesOf(resources, { readFace(folder(), it) }, reads, isGone)

/** The Fonso of a row of the home page, for every part that takes a name. */
fun HomeRow.named() = fonso(name, face)

/**
 * A Fonso.
 *
 * @param apart what tells it from another one with this name, when the core says that the name isn't enough (`needsId`).
 */
fun fonso(name: String?, face: Face, apart: String? = null) = Named.Fonso(fonsoName(name), face.shown(), apart)

/** A computer by the name that the person has given it, with its mark when two are called the same. */
fun ComputerName?.named() = Named.Computer(computerName(this))
fun PairedRow.named() = name.named()

/** A paragraph of a text that somebody else has written, with a code for each sign that nobody can see. For the part `Paragraph`. */
fun Paragraph.shown() = parts.shown()

/** The same for words on one line, as in the changes of settings. */
fun List<Part>.shown() = shown(markLookalikes = false)

/** For a command approval, where the warning tells the reader what the underline means. */
fun Paragraph.shown(markLookalikes: Boolean) = parts.shown(markLookalikes)

private fun List<Part>.shown(markLookalikes: Boolean) = Revealed(
    map {
        when (it) {
            is Part.Words -> Revealed.Part(it.text, isCode = false)
            is Part.Code -> Revealed.Part(it.text, isCode = true)
            is Part.Lookalike -> Revealed.Part(it.text, isCode = false, isLookalike = markLookalikes)
        }
    },
)

private const val OPAQUE = 0xff shl 24
