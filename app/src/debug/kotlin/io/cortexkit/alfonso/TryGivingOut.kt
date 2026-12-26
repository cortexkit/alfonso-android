package io.cortexkit.alfonso

import android.app.Activity
import android.app.AlertDialog
import android.content.Intent
import android.os.Bundle
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.webkit.MimeTypeMap
import android.widget.Button
import android.widget.LinearLayout
import io.cortexkit.alfonso.bridge.Offers
import io.cortexkit.alfonso.exchange.GivingOut
import io.cortexkit.alfonso.exchange.Saved
import java.io.File
import kotlin.concurrent.thread

private const val PLACE_TO_SAVE = 4
private const val SAVING = "saving"

/** The buttons of [TryPage] for everything that leaves the app: a sample file, a text, a secret and a link. */
internal class TryGivingOut(private val page: Activity, before: Bundle?, private val say: (String) -> Unit) {
    private val exchange = (page.application as AlfonsoApplication).exchange

    /** The file for which Android's dialog is open. */
    private var saving = before?.getString(SAVING)?.let(::File)

    val buttons = LinearLayout(page).apply {
        fun button(name: Int, press: () -> Unit) =
            addView(Button(page).apply { setText(name); setOnClickListener { press() } }, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        button(R.string.try_share) { chooseOne { file, offers -> exchange.givingOut.share(file, offers, ::opens) } }
        button(R.string.try_open) { chooseOne { file, offers -> exchange.givingOut.open(file, offers, ::opens) } }
        button(R.string.try_save) { chooseOne(::save) }
        button(R.string.try_copy) { say("copied: ${exchange.copy("a made-up secret", isSecret = true)}") }
        button(R.string.try_link) { chooseLink() }
    }

    fun save(state: Bundle) = state.putString(SAVING, saving?.path)

    /** Whether the answer was for these buttons. */
    fun hears(request: Int, data: Intent?): Boolean {
        if (request != PLACE_TO_SAVE) return false
        val address = data?.data ?: return true
        val file = saving
        saving = null
        if (file == null) exchange.saving.forget(address) else exchange.saving.at(address, file, ::isSaved)
        return true
    }

    private fun save(file: File, offers: Offers) {
        if (exchange.saving.isForGallery(offers.mime)) return exchange.saving.intoGallery(file, offers.name, offers.mime, ::isSaved)
        saving = file
        @Suppress("DEPRECATION") // What takes its place is in a library that this page does without.
        page.startActivityForResult(exchange.saving.dialog(offers.name), PLACE_TO_SAVE)
    }

    private fun isSaved(what: Saved) = say(what.toString())

    private fun opens(what: GivingOut.Result) = when (what) {
        is GivingOut.Result.Opens -> page.startActivity(what.page)
        is GivingOut.Result.Not -> say(what.toString())
    }

    /** One of the files that viewer/samples/make.py has made, at the place where the core puts its copies for other apps. */
    private fun chooseOne(then: (File, Offers) -> Unit) {
        val names = page.assets.list("")!!.filter { File(it).extension in listOf("pdf", "mp4", "mov") }.toTypedArray()
        AlertDialog.Builder(page).setItems(names) { _, index ->
            thread {
                val name = names[index]
                val file = File(page.cacheDir, "handed/${System.currentTimeMillis()}-0/$name")
                file.parentFile!!.mkdirs()
                page.assets.open(name).use { input -> file.outputStream().use(input::copyTo) }
                val type = MimeTypeMap.getSingleton().getMimeTypeFromExtension(file.extension)!!
                page.runOnUiThread { then(file, Offers(name, type, mayBeOpened = true)) }
            }
        }.show()
    }

    private fun chooseLink() {
        val links = arrayOf("https://example.org/", "mailto:ada@example.org?subject=Fox&attach=/sdcard/fox.jpg", "intent:#Intent;action=android.intent.action.DIAL;end")
        AlertDialog.Builder(page).setItems(links) { _, index -> say(exchange.follow(page, links[index]).toString()) }.show()
    }
}
