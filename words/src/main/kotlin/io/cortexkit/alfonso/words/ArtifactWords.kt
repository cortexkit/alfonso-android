package io.cortexkit.alfonso.words

import io.cortexkit.alfonso.bridge.artifacts.About
import io.cortexkit.alfonso.bridge.artifacts.Opens
import io.cortexkit.alfonso.bridge.artifacts.Page
import io.cortexkit.alfonso.bridge.artifacts.Phase
import io.cortexkit.alfonso.bridge.artifacts.Row
import io.cortexkit.alfonso.bridge.artifacts.ShortType
import io.cortexkit.alfonso.bridge.artifacts.WithoutNotes

/** The words for the tab with what a Fonso has made, and with the files that the person and the Fonso have notes on. */
object ArtifactWords {
    /** What stands in place of the rows. Null when there are some, and when [failed] says why there are none. */
    fun empty(page: Page?): Sentence? = when {
        page == null || page.count > 0 -> null
        page.hasFailed -> null
        page.phase == Phase.Reading -> say(R.string.artifacts_reading)
        else -> say(R.string.artifacts_none)
    }

    /** That the last reading has failed. Below it "Try again" is offered when there are no rows. Null when all is well. */
    fun failed(page: Page): Sentence? = when {
        !page.hasFailed -> null
        page.count > 0 -> say(R.string.artifacts_old)
        else -> say(R.string.artifacts_failed)
    }

    /** The second line of a row: "3 open notes", "PNG · 412 KB", or the host of a link. */
    fun about(row: Row): Line = when (val about = row.about) {
        is About.Notes -> Line.Ours(
            when {
                about.open > 0 -> count(R.plurals.notes_open_count, about.open)
                about.all > 0 -> say(R.string.artifact_done, Filling.Words(count(R.plurals.note_count, about.all)))
                else -> say(R.string.notes_none)
            },
        )
        is About.File -> {
            // A finished page of the web says what it is and not that it's written in HTML.
            val type = if (row.opens is Opens.WebPage) say(R.string.doc_page) else short(about.short)
            Line.Ours(type.then(about.bytes?.let(::size)))
        }
        is About.Link -> about.host?.let(Line::Own) ?: Line.Ours(say(R.string.attachment_link))
    }

    private fun short(type: ShortType): Sentence = when (type) {
        ShortType.Markdown -> say(R.string.artifact_markdown)
        ShortType.Text -> say(R.string.doc_text)
        ShortType.Image -> say(R.string.artifact_image)
        ShortType.Video -> say(R.string.doc_video)
        ShortType.Diff -> say(R.string.artifact_diff)
        ShortType.File -> say(R.string.attachment_file)
        // Letters and digits only, the core sees to it.
        is ShortType.Named -> nameOf(type.word)?.let { say(R.string.name_alone, it) } ?: say(R.string.attachment_file)
    }

    /** Why the notes of a review can't be seen here. Null when they can. */
    fun withoutNotes(why: WithoutNotes?): Sentence? = when (why) {
        null -> null
        WithoutNotes.CodeChange -> say(R.string.artifact_no_diff)
        WithoutNotes.NoQuestion, WithoutNotes.Unknown -> say(R.string.artifact_no_notes)
    }

    /** The number on the tab: "7", or "50+" while the computer has older ones. Null before anything was read, and when there are none. */
    fun count(page: Page?): Sentence? = when {
        page == null || page.count == 0L -> null
        page.hasMore -> say(R.string.artifacts_and_more, number(page.count))
        else -> say(R.string.name_alone, number(page.count))
    }
}
