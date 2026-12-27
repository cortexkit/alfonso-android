package io.cortexkit.alfonso

import android.annotation.SuppressLint
import android.app.Activity
import android.os.Bundle
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.Button
import android.widget.CheckBox
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import io.cortexkit.alfonso.page.PageEvents
import io.cortexkit.alfonso.page.PageOpening
import io.cortexkit.alfonso.page.PageState
import io.cortexkit.alfonso.page.PageWish
import io.cortexkit.alfonso.page.Pages
import io.cortexkit.alfonso.page.SamplePages

/**
 * For trying out the pages of a Fonso on a real phone, with samples that come from the app itself. It's only in the
 * debug app and isn't meant to look good.
 *
 * "hostile" shows on its own screen what it got. What left the phone only a computer can say, see page/trial/README.md.
 */
@SuppressLint("SetTextI18n") // Nobody translates what only its builders read.
class TryWebPages : Activity() {
    private lateinit var text: TextView
    private lateinit var network: CheckBox
    private lateinit var missing: CheckBox
    private lateinit var computer: EditText

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pages = Pages.files as? SamplePages ?: SamplePages(applicationContext).also { Pages.files = it }
        text = TextView(this)
        network = CheckBox(this).apply { this.text = "Its Fonso may use the network"; isChecked = true }
        missing = CheckBox(this).apply { this.text = "Two files were left out" }
        computer = EditText(this).apply { hint = "Address that the hostile page aims at"; setText("127.0.0.1"); isSingleLine = true }
        val list = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            listOf(network, missing, computer).forEach(::addView)
            for (name in pages.names) addView(Button(context).apply { this.text = name; setOnClickListener { open(pages, name) } })
            for ((name, state) in STATES) addView(Button(context).apply { this.text = name; setOnClickListener { open(pages, "harmless", state) } })
            addView(this@TryWebPages.text, MATCH_PARENT, WRAP_CONTENT)
        }
        setContentView(ScrollView(this).apply { fitsSystemWindows = true; addView(list) })
        Pages.onScreen = {
            (application as AlfonsoApplication).core.isShownElsewhere(it)
            say("a page is on the screen: $it")
        }
    }

    private fun open(pages: SamplePages, name: String, state: PageState? = null) {
        lateinit var opening: PageOpening
        fun ready() {
            val words = if (name == "hostile") SamplePages.aims(applicationContext, "phone", "main", computer.text.toString(), "example.com") else emptyMap()
            val leftOut = "2 files were left out: harbour.jpg (the Fonso isn’t allowed to read it), fonts/walk.woff2 (not found).".takeIf { missing.isChecked }
            pages.ready(opening, name, network.isChecked, fully = false, words, leftOut)
        }
        opening = Pages.open(
            this, "$name.html", "home-pc · ${pages.list(name).size} files", "home-pc", isFromRight = false,
            object : PageEvents {
                override fun wish(wish: PageWish) {
                    say("the person wants: $wish")
                    if (wish == PageWish.TRY_AGAIN) ready()
                }

                override fun closed() = say("$name was closed")
            },
        )
        if (state == null) ready() else opening.show(state)
    }

    private fun say(what: String) {
        text.text = "$what\n${text.text}".take(2000)
    }

    private companion object {
        val STATES = listOf(
            "state: preparing" to PageState.Preparing,
            "state: refused" to PageState.Refused("The page is too large for this phone."),
            "state: failed" to PageState.Failed("home-pc is busy."),
        )
    }
}
