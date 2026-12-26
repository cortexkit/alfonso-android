@file:OptIn(ExperimentalTestApi::class)

package io.cortexkit.alfonso.documents

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.click
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performTouchInput
import io.cortexkit.alfonso.bridge.CopyIs
import io.cortexkit.alfonso.bridge.OnDocument
import io.cortexkit.alfonso.bridge.documents.Format
import io.cortexkit.alfonso.bridge.documents.Kind
import io.cortexkit.alfonso.bridge.documents.State
import io.cortexkit.alfonso.bridge.documents.Stored
import io.cortexkit.alfonso.ui.checks.Display
import io.cortexkit.alfonso.ui.checks.ScreenTest
import io.cortexkit.alfonso.viewer.pdf.PdfState
import io.cortexkit.alfonso.viewer.video.VideoState
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Pictures, PDFs and videos. The sheets of a PDF come from another process and the frames of a video from Android's own, so a test without a phone sees
 * everything around them, and in their place a plain area.
 */
class PlayersTest : ScreenTest() {
    private val picture = paper(page("harbour.jpg", ready(Kind.Picture(Format.Jpeg, 800, 600)), 212_000), offers("harbour.jpg", "image/jpeg"))
    private val pdf = paper(page("harbour-map.pdf", ready(Kind.Pdf), 38_000), offers("harbour-map.pdf", "application/pdf"))
    private val video = paper(page("harbour-morning.mp4", ready(Kind.Video), 8_400_000), offers("harbour-morning.mp4", "video/mp4"))
    private val stuck = paper(page("harbour-morning.mp4", State.Playing(Stored.Folder("v"), emptyList(), isStuck = true), 8_400_000), offers = null)

    @Composable
    private fun Shown(paper: Paper, files: PaperFiles, heard: MutableList<Any> = ArrayList()) =
        DocumentScreen(paper, null, around, files, { heard += (it as? OnPaper.Document)?.what ?: it }, { heard += it })

    @Composable
    private fun Sheets(state: PdfState, at: Pair<Int, Int>? = null, paper: Paper = pdf, heard: MutableList<Any> = ArrayList()) =
        PdfFrame(paper, state, at, around, { heard += it }, { heard += it }) { Box(Modifier.fillMaxSize().background(Color(0xffece8dd))) }

    @Composable
    private fun Film(state: VideoState, areControlsShown: Boolean = true, paper: Paper = video, heard: MutableList<Any> = ArrayList()) =
        VideoFrame(paper, state, areControlsShown, around, { heard += "again" }, { heard += it }, { heard += it }) {}

    @Test
    fun pictures() {
        looks("50-picture", Display.all, { comes() }) { Shown(picture, SampleFiles(harbour())) }
        looks("picture-unreadable", before = { comes() }) { Shown(picture, SampleFiles(PaperFiles.Drawn.Unreadable)) }
        looks("picture-loading", before = { comes() }) { Shown(paper(page("harbour.jpg", State.Loading, 4_000_000, 1_000_000, small = Stored.Folder("s")), offers = null), SampleFiles()) }
        looks("picture-high", before = { comes() }) { Shown(picture, SampleFiles(harbour(300, 1_200))) }
    }

    @Test
    fun pdfs() {
        looks("71-pdf", Display.all) { Sheets(PdfState.Open(2, 0), 1 to 2) }
        looks("71-pdf-menu", before = { onNodeWithContentDescription("More").performTouchInput { click() } }) { Sheets(PdfState.Open(2, 0)) }
        looks("pdf-opening") { Sheets(PdfState.Opening) }
        looks("pdf-password") { Sheets(PdfState.NeedsPassword) }
        looks("pdf-unreadable") { Sheets(PdfState.NotAPdf) }
        looks("pdf-white-sheets") { Sheets(PdfState.Open(9, 2)) }
    }

    @Test
    fun videos() {
        looks("72-video", Display.all) { Film(VideoState.Standing) }
        looks("video-loading") { Film(VideoState.Loading) }
        looks("video-stuck") { Film(VideoState.Waiting, paper = stuck) }
        looks("video-stopped") { Film(VideoState.StoppedLoading) }
        looks("video-unknown") { Film(VideoState.NotPlayable(VideoState.Why.UnknownKind)) }
        looks("video-alone") { Film(VideoState.Playing, areControlsShown = false) }
    }

    @Test
    fun `the source is gone`() {
        looks("gone-picture", listOf(Display.Light, Display.Large, Display.Small), { comes() }) { Shown(picture.withoutSource(), SampleFiles(harbour())) }
        looks("gone-pdf") { Sheets(PdfState.Open(2, 0), 1 to 2, pdf.withoutSource()) }
        looks("gone-video") { Film(VideoState.Standing, paper = video.withoutSource()) }
    }

    @Test
    fun `the first lines of a PDF can be read again after a while`() = screen({ Sheets(PdfState.Open(2, 0), paper = pdf.withoutSource()) }) {
        onNodeWithText("The file isn’t there anymore.", substring = true).assertExists()
        mainClock.advanceTimeBy(9_000)
        waitForIdle()
        onNodeWithText("The file isn’t there anymore.", substring = true).assertDoesNotExist()
    }

    @Test
    fun `a tap on a picture hides the buttons and brings them back, and a file that has gone is asked for once`() {
        val heard = ArrayList<Any>()
        screen({ Shown(picture, SampleFiles(harbour()), heard) }) {
            comes()
            onNodeWithContentDescription("Save").performTouchInput { click() }
            assertEquals(listOf<Any>(ToPaper.Save(Stored.Folder("a"), picture.news.offers!!)), heard)
            onNodeWithContentDescription("harbour.jpg").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithContentDescription("Save").assertDoesNotExist()
            onNodeWithContentDescription("harbour.jpg").performTouchInput { click() }
            mainClock.advanceTimeBy(1_000)
            onNodeWithContentDescription("Save").assertExists()
        }
        val files = SampleFiles()
        screen({ Shown(picture, files) }) {
            waitUntil { files.gone.isNotEmpty() }
            assertEquals(listOf<Stored>(Stored.Folder("a")), files.gone)
        }
    }

    @Test
    fun `what the menu of a PDF offers`() {
        val heard = ArrayList<Any>()
        val there = pdf.copy(news = pdf.news.copy(copy = CopyIs.There("/cache/map.pdf")))
        for ((name, expected) in listOf("Open with…" to ToPaper.OpenWith("/cache/map.pdf", pdf.news.offers!!), "Share" to ToPaper.Share("/cache/map.pdf", pdf.news.offers), "Save" to ToPaper.Save(Stored.Folder("a"), pdf.news.offers!!))) {
            heard.clear()
            screen({ Sheets(PdfState.Open(2, 0), paper = there, heard = heard) }) {
                onNodeWithContentDescription("More").performTouchInput { click() }
                onNodeWithText(name).performTouchInput { click() }
                waitForIdle()
                assertEquals(expected, heard.last())
                assertEquals(expected !is ToPaper.Save, OnPaper.Document(OnDocument.Copy) in heard)
            }
        }
    }

    @Test
    fun `a video that has stopped loading is tried again`() {
        val heard = ArrayList<Any>()
        screen({ Film(VideoState.StoppedLoading, heard = heard) }) {
            onNodeWithText("Try again").performTouchInput { click() }
            assertEquals(listOf<Any>("again"), heard)
        }
    }
}
