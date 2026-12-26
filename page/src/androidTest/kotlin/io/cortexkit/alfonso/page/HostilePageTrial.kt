package io.cortexkit.alfonso.page

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith

/**
 * One opening of the hostile page, for page/trial/run.py. That script starts the listeners on the computer, opens the
 * page once for each way that needs a page of its own, and compares what the page says with what has arrived.
 */
@RunWith(AndroidJUnit4::class)
class HostilePageTrial {
    private val arguments = InstrumentationRegistry.getArguments()
    private fun argument(name: String, otherwise: String = "") = arguments.getString(name) ?: otherwise

    @Test
    fun one() {
        val case = argument("case")
        assumeTrue("it's only run by page/trial/run.py", case.isNotEmpty())
        val part = argument("part", "main")
        val computer = argument("computer", "10.0.2.2")
        val site = argument("site", "web.trial.example")
        val taps = argument("tap").split(",").filter(String::isNotEmpty).map { it.replace('_', ' ') }
        File(context.filesDir, "page-trial-secret.js").writeText("window.PAGE_TRIAL_SECRET = 'a file of the app';")
        context.assets.open("pages/harmless/harbour.png").use { from -> File(context.filesDir, "page-trial-secret.png").outputStream().use(from::copyTo) }

        if (argument("rules", "yes") == "no") {
            openTestPage()
            TrialWatcher.log(context).delete()
            openPageWithoutRules("http://$computer:47700/open/$case/$part/${context.packageName}/index.html")
            try {
                finish(case, taps, scripts = part == "main")
            } finally {
                TrialWatcher.log(context).copyTo(File(context.filesDir, "page-trial-$case.log"), overwrite = true)
            }
            return
        }

        val earlier = File(context.filesDir, "page-trial-earlier").takeIf(File::exists)?.readText() ?: "none.invalid"
        val before = allFiles()
        val network = argument("network", "yes") == "yes"
        val page = Opened(
            "hostile", network, fully = argument("fully") == "yes", lift = argument("lift", "yes") == "yes",
            words = SamplePages.aims(context, case, part, computer, site, earlier),
        )
        page.waitForLoad()
        File(context.filesDir, "page-trial-earlier").writeText(page.host())
        finish(case, taps, scripts = seen().any { it.what == "rules" && "scripts=true" in it.detail })
        val during = allFiles()
        page.close()
        waitUntil("the folder of the page is empty") { leftByPages().isEmpty() }
        val log = TrialWatcher.log(context)
        fun note(what: String, detail: String) = log.appendText(org.json.JSONObject().put("what", what).put("detail", detail).toString() + "\n")
        note("files during", (during.keys - before.keys).joinToString(" "))
        note("files after", (allFiles().keys - before.keys).joinToString(" "))
        note("wishes", page.wishes.joinToString())
        log.copyTo(File(context.filesDir, "page-trial-$case.log"), overwrite = true)
    }

    private fun finish(case: String, taps: List<String>, scripts: Boolean) {
        when {
            taps.isNotEmpty() -> for (words in taps) {
                tap(words)
                Thread.sleep(2500)
                shell("screencap -p /sdcard/page-trial-$case.png")
            }
            scripts -> waitUntil("the page has said everything", 60) { said().any { it.way == "page" && it.result == "over" } || seen().any { it.what == "gone" } }
            else -> Thread.sleep(5000)
        }
        // What was asked for at the very end may still be on its way.
        Thread.sleep(1000)
        if (taps.isEmpty()) shell("screencap -p /sdcard/page-trial-$case.png")
        TrialWatcher.log(context).copyTo(File(context.filesDir, "page-trial-$case.log"), overwrite = true)
    }
}
