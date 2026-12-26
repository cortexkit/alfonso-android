package io.cortexkit.alfonso

import android.content.Context
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import java.util.concurrent.Executor

/** The pages of ours that stand before a question of Android's. Each is shown once by itself, and later only when somebody looks for it. */
internal enum class Question { Network, Approvals }

/**
 * Which of these the person has seen and put off. It lasts until the phone leaves its account.
 *
 * @param worker does the reading and writing, because the main thread never waits for a file.
 */
@Stable
internal class PutOff(context: Context, private val worker: Executor, main: Executor) {
    private val file by lazy { context.getSharedPreferences("put_off", Context.MODE_PRIVATE) }
    private var read by mutableStateOf<Set<Question>?>(null)

    init {
        worker.execute {
            val names = file.getStringSet(NAMES, null).orEmpty()
            val known = Question.entries.filter { it.name in names }.toSet()
            main.execute { read = read.orEmpty() + known }
        }
    }

    /** Whether the page before this question still has to come. False as long as nobody knows. */
    fun isOpen(question: Question) = read?.let { question !in it } ?: false

    fun add(question: Question) = keep(read.orEmpty() + question)
    fun forget() = keep(emptySet())

    private fun keep(all: Set<Question>) {
        read = all
        worker.execute { file.edit { putStringSet(NAMES, all.map { it.name }.toSet()) } }
    }

    private companion object {
        const val NAMES = "names"
    }
}
