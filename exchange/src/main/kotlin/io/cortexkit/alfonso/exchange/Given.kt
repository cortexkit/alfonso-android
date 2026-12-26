package io.cortexkit.alfonso.exchange

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.cortexkit.alfonso.bridge.End.Refused
import io.cortexkit.alfonso.files.Trouble
import io.cortexkit.alfonso.ui.Action
import io.cortexkit.alfonso.ui.ActionRow
import io.cortexkit.alfonso.ui.Came
import io.cortexkit.alfonso.ui.End
import io.cortexkit.alfonso.ui.OnTile
import io.cortexkit.alfonso.ui.Row
import io.cortexkit.alfonso.ui.RowsCard
import io.cortexkit.alfonso.ui.Sign
import io.cortexkit.alfonso.ui.Start
import io.cortexkit.alfonso.ui.Tone
import io.cortexkit.alfonso.ui.Words
import io.cortexkit.alfonso.ui.exact
import io.cortexkit.alfonso.ui.say
import io.cortexkit.alfonso.words.R
import io.cortexkit.alfonso.words.Sentence
import io.cortexkit.alfonso.words.ShareWords
import io.cortexkit.alfonso.words.TapWords
import io.cortexkit.alfonso.words.size

/** What the other app has given: all photos in one row, each other file in its own, the link, and how the text begins. */
@Composable
internal fun GivenCard(share: ShareState, onTryAgain: () -> Unit) = RowsCard {
    val canTryAgain = share.canTryAgain
    // Those that couldn't be read stand apart, with their reason. The others come first.
    val photos = share.files.filter { it.isPhoto }.groupBy { (it.state as? SharedFile.State.Not)?.why?.words(isPhoto = true) }
    photos[null]?.let { those ->
        val isComing = those.any { it.state is SharedFile.State.Coming }
        val isLess = those.any { (it.state as? SharedFile.State.There)?.onlyFirstPicture == true }
        FileRow(Sign.Picture, say(ShareWords.photos(those.size)), null, isComing, isLess)
    }
    for ((why, those) in photos) if (why != null) NotRead(Sign.Picture, say(ShareWords.photos(those.size)), say(why), canTryAgain && those.canPass, onTryAgain)
    for (file in share.files) if (!file.isPhoto) when (val state = file.state) {
        // Nobody knows its name before it's there.
        SharedFile.State.Coming -> FileRow(Sign.File, say(ShareWords.files(1)), null, isComing = true, isLess = false)
        is SharedFile.State.There -> FileRow(Sign.File, exact(state.file.name), say(size(state.file.size)), isComing = false, state.onlyFirstPicture)
        is SharedFile.State.Not -> NotRead(Sign.File, say(ShareWords.files(1)), say(state.why.words(isPhoto = false)), canTryAgain && state.why.canPass, onTryAgain)
    }
    val words = share.words ?: return@RowsCard
    words.link?.let { link ->
        val title = remember(link) { link.title?.let { ShareWords.beginning(listOf(it)) } }
        val address = remember(link) { ShareWords.beginning(listOf(link.address)) }
        val host = exact(link.host)
        Row(title?.let { say(it) } ?: host, if (title != null) host else address?.let { say(it) }, Start.ATile(OnTile.ASign(Sign.Link)))
    }
    val text = remember(words) { ShareWords.beginning(words.texts) }
    if (text != null) Row(say(text), start = Start.ATile(OnTile.ASign(Sign.Text)))
}

private val List<SharedFile>.canPass get() = any { (it.state as? SharedFile.State.Not)?.why?.canPass == true }

/** @param isLess it's a picture that moves, and only its first one goes along. */
@Composable
private fun FileRow(sign: Sign, name: Words, second: Words?, isComing: Boolean, isLess: Boolean) = Row(
    name, second, Start.ATile(OnTile.ASign(sign)), if (isComing) End.HowItCame(Came.UnderWay) else null,
    note = if (isLess) say(R.string.share_only_first) else null, noteTone = Tone.Soft,
)

@Composable
private fun NotRead(sign: Sign, name: Words, why: Words, canTryAgain: Boolean, onTryAgain: () -> Unit) {
    val start = Start.ATile(OnTile.ASign(sign))
    if (canTryAgain) ActionRow(name, Action.Button(say(R.string.try_again), onPress = onTryAgain), start = start, note = why, noteTone = Tone.Brick)
    else Row(name, start = start, note = why, noteTone = Tone.Brick)
}

/** Why a file isn't there. Most of the reasons are the same to the person: the other app didn't give it. */
internal fun NotThere.words(isPhoto: Boolean): Sentence {
    fun its(resource: Int) = Sentence(resource, null, emptyList())
    val unreadable = its(if (isPhoto) R.string.share_photo_unreadable else R.string.share_file_unreadable)
    return when (this) {
        is NotThere.Core -> TapWords.end(Refused(why), null, null) ?: unreadable
        NotThere.TooSlow -> unreadable
        is NotThere.Phone -> when (why) {
            Trouble.TooLarge -> its(R.string.stop_file_too_large_text)
            Trouble.NoSpace -> its(R.string.refused_storage_full)
            Trouble.SaysPlace -> its(R.string.share_says_place)
            Trouble.Gone, Trouble.NotAllowed, Trouble.NoMemory, is Trouble.Other -> unreadable
        }
    }
}
