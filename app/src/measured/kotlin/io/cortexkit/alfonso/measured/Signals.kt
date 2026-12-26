package io.cortexkit.alfonso.measured

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

/**
 * What scripts/measure-app.py orders: `adb shell am broadcast -n …/io.cortexkit.alfonso.measured.Signals --es do start`. The answer is the data of
 * the result, which `am` prints. Without one it couldn't be done.
 *
 * | `do` | What happens | Answer |
 * |---|---|---|
 * | `start` | frames are recorded from now on. With `--es scene chat` the opening of a chat, too | `ok` |
 * | `stop` | the recording ends | the path of its file |
 * | `home` | | how many nanoseconds after its first frame the app has shown the home page |
 * | `play` | the reply `--es reply` is played into the open chat: `quick`, `tools`, `long`, `correction`, or `stop` | `ok` |
 */
class Signals : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        when (intent.getStringExtra("do")) {
            "start" -> if (Recording.starts(opensChat = intent.getStringExtra("scene") == "chat")) answers("ok")
            "home" -> Recording.homeAfterFirstFrame()?.let { answers(it.toString()) }
            "play" -> if (World.play(intent.getStringExtra("reply").orEmpty())) answers("ok")
            "stop" -> {
                val answer = goAsync()
                Recording.stops { path ->
                    if (path != null) answer.setResult(Activity.RESULT_OK, path, null)
                    answer.finish()
                }
            }
        }
    }

    private fun answers(text: String) = setResult(Activity.RESULT_OK, text, null)
}
