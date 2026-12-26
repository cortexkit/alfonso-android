package io.cortexkit.alfonso.viewer.pdf

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.graphics.Bitmap
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.os.RemoteException
import android.os.SharedMemory
import android.os.SystemClock
import android.system.ErrnoException
import java.nio.ByteBuffer
import java.util.UUID
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.ThreadPoolExecutor
import java.util.concurrent.TimeUnit

/** What the app holds beside the finished pictures: the shared memory, and the picture that is on its way out of it. */
internal const val BYTES_ON_THE_WAY = 2 * MOST_POINTS * BYTES_PER_POINT

private const val PATIENCE_MILLISECONDS = 10_000L

/** More pages than any PDF that a phone can open has. The number comes from the other process, and each page takes memory here. */
private const val MOST_PAGES = 200_000

/** Where a piece is on its page. */
internal class Part(val left: Int, val top: Int, val width: Int, val height: Int)

/** One process that reads one PDF, seen from the app. It does one piece of work at a time and ends with [end] or by itself. */
internal class PdfProcess(
    private val context: Context,
    private val service: Intent,
    private val file: ParcelFileDescriptor,
    private val listener: Listener,
) : ServiceConnection {
    /** Everything is said on the main thread, and nothing after [end]. */
    interface Listener {
        /** The number of pages, or one of the refusals. */
        fun onOpened(pages: Int)
        fun onMeasured(from: Int, sizes: IntArray)

        /** Null when the page can't be read. */
        fun onDrawn(piece: Piece, picture: Bitmap?, milliseconds: Long)

        /** It's gone, or it was ended because it took too long. */
        fun onEnd(hung: Boolean)
    }

    private val main = Handler(Looper.getMainLooper())

    // A thread for each process, because a call into a process that hangs comes back only when that process is gone.
    private val thread = ThreadPoolExecutor(1, 1, 5, TimeUnit.SECONDS, LinkedBlockingQueue()) { work -> Thread(work, "pdf") }
        .apply { allowCoreThreadTimeOut(true) }

    private val tooLong = Runnable { finish(hung = true) }
    private var ended = false

    // Only the thread touches these.
    private lateinit var remote: IPdfService
    private var memory: SharedMemory? = null
    private var points: ByteBuffer? = null
    private val onTheWay by lazy { Bitmap.createBitmap(MOST_POINTS, 1, Bitmap.Config.ARGB_8888) }

    /** Starts the process and opens the file. */
    fun start() {
        main.postDelayed(tooLong, PATIENCE_MILLISECONDS)
        val flags = Context.BIND_AUTO_CREATE or
            // When a file fills the memory, Android ends its process before this app.
            Context.BIND_NOT_PERCEPTIBLE
        // A name that was never used makes a new process, even while another PDF is open. Android takes no hyphens in it.
        val name = UUID.randomUUID().toString().replace("-", "")
        val isStarting = context.bindIsolatedService(service, flags, name, context.mainExecutor, this)
        if (!isStarting) main.post { finish(hung = false) }
    }

    override fun onServiceConnected(name: ComponentName, binder: IBinder) {
        if (ended) return
        ask({
            remote = IPdfService.Stub.asInterface(binder)
            val shared = SharedMemory.create("pdf", MOST_POINTS * BYTES_PER_POINT).also { memory = it }
            // Before the other side has it: from now on nobody can make it smaller under our hands.
            points = shared.mapReadOnly()
            remote.open(file, shared)
        }) { pages -> listener.onOpened(if (pages > MOST_PAGES) NOT_A_PDF else pages) }
    }

    fun measure(from: Int) {
        main.postDelayed(tooLong, PATIENCE_MILLISECONDS)
        ask({ remote.measure(from) }) { listener.onMeasured(from, it) }
    }

    fun draw(piece: Piece, part: Part) {
        main.postDelayed(tooLong, PATIENCE_MILLISECONDS)
        val start = SystemClock.uptimeMillis()
        ask({
            if (remote.draw(piece.page, piece.pageWidth, part.left, part.top, part.width, part.height)) take(part) else null
        }) { listener.onDrawn(piece, it, SystemClock.uptimeMillis() - start) }
    }

    private fun take(part: Part): Bitmap {
        onTheWay.reconfigure(part.width, part.height, Bitmap.Config.ARGB_8888)
        // Paper lets nothing through, and it's quicker to draw when Android knows it.
        onTheWay.setHasAlpha(false)
        onTheWay.copyPixelsFromBuffer(points!!.apply { rewind() })
        // This hands the points to the graphics chip here on this thread. Otherwise it would happen in the first frame
        // that shows the picture, and that frame would come too late.
        return onTheWay.copy(Bitmap.Config.HARDWARE, false) ?: onTheWay.copy(Bitmap.Config.ARGB_8888, false)
    }

    private fun <T> ask(question: () -> T, answer: (T) -> Unit) = thread.execute {
        val result = try {
            Result.success(question())
        } catch (e: RemoteException) {
            Result.failure(e)
        } catch (e: RuntimeException) {
            // The other side throws one, or its answer isn't what the interface promises.
            Result.failure(e)
        } catch (e: ErrnoException) {
            Result.failure(e)
        }
        main.post {
            if (ended) {
                (result.getOrNull() as? Bitmap)?.recycle()
                return@post
            }
            main.removeCallbacks(tooLong)
            result.fold(answer) { finish(hung = false) }
        }
    }

    // Without an own end after a crash, Android would start the service again and again.
    override fun onServiceDisconnected(name: ComponentName) = finish(hung = false)
    override fun onBindingDied(name: ComponentName) = finish(hung = false)
    override fun onNullBinding(name: ComponentName) = finish(hung = false)

    private fun finish(hung: Boolean) {
        if (ended) return
        end()
        listener.onEnd(hung)
    }

    /** Lets the process go. Android ends an isolated process as soon as nobody is bound to it, also one that hangs. */
    fun end() {
        if (ended) return
        ended = true
        main.removeCallbacks(tooLong)
        context.unbindService(this)
        thread.execute {
            points?.let(SharedMemory::unmap)
            memory?.close()
        }
        thread.shutdown()
    }
}
