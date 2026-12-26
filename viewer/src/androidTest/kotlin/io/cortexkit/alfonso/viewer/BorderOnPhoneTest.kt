package io.cortexkit.alfonso.viewer

import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.ServiceConnection
import android.content.pm.ServiceInfo
import android.os.Binder
import android.os.Bundle
import android.os.IBinder
import android.os.Parcel
import android.os.ParcelFileDescriptor
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import androidx.test.ext.junit.runners.AndroidJUnit4
import io.cortexkit.alfonso.viewer.pdf.PdfService
import java.io.File
import java.net.ServerSocket
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import javax.crypto.KeyGenerator
import kotlin.concurrent.thread
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

private const val KEY = "viewer-test"

/** The process that reads PDFs has nothing but the file that it was given. */
@RunWith(AndroidJUnit4::class)
class BorderOnPhoneTest {
    private val calls = AtomicInteger()

    private fun orders(port: Int): Bundle {
        File(context.filesDir, "secret").writeText("invented")
        context.openOrCreateDatabase("store", Context.MODE_PRIVATE, null).use { it.version = 3 }
        File(context.getExternalFilesDir(null), "shared").writeText("invented")
        val spec = KeyGenParameterSpec.Builder(KEY, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build()
        KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply { init(spec) }.generateKey()
        return Bundle().apply {
            putString("file", File(context.filesDir, "secret").path)
            putString("cache", context.cacheDir.path)
            putString("shared", File(context.getExternalFilesDir(null), "shared").path)
            putString("database", context.getDatabasePath("store").path)
            putString("key", KEY)
            putInt("port", port)
        }
    }

    private fun given(mode: Int) = ParcelFileDescriptor.open(sample("no-pages.pdf"), mode)

    @Test
    fun fromInsideTheServiceNothingWorks() {
        ServerSocket(0).use { server ->
            thread {
                while (true) try {
                    server.accept().close()
                    calls.incrementAndGet()
                } catch (_: java.io.IOException) {
                    break
                }
            }
            val orders = orders(server.localPort)

            // First from the app, where all of it has to work. Otherwise the second half would show nothing.
            val here = probe(context, Bundle(orders).apply { putParcelable("given", given(ParcelFileDescriptor.MODE_READ_WRITE)) })
            assertEquals("app", here["user"])
            assertEquals(here.keys - "user", here.filterValues { it == WORKED }.keys)
            waitUntil("the server has seen the call") { calls.get() == 1 }

            val answer = CompletableFuture<IBinder>()
            val connection = object : ServiceConnection {
                override fun onServiceConnected(name: ComponentName, binder: IBinder) {
                    answer.complete(binder)
                }

                override fun onServiceDisconnected(name: ComponentName) = Unit
            }
            assertTrue(context.bindIsolatedService(Intent(context, ProbingService::class.java), Context.BIND_AUTO_CREATE, "probe", context.mainExecutor, connection))
            val data = Parcel.obtain()
            val reply = Parcel.obtain()
            data.writeBundle(Bundle(orders).apply { putParcelable("given", given(ParcelFileDescriptor.MODE_READ_ONLY)) })
            answer.get(30, TimeUnit.SECONDS).transact(Binder.FIRST_CALL_TRANSACTION, data, reply, 0)
            val there = reply.readBundle(javaClass.classLoader)!!
            context.unbindService(connection)

            for (name in here.keys) note("from inside: $name: ${there.getString(name)}")
            assertEquals("isolated", there.getString("user"))
            for (name in here.keys - "user") assertTrue(name, there.getString(name).let { it != null && it != WORKED })
            assertEquals("the server has seen no other call", 1, calls.get())
        }
    }

    @Test
    fun theRealServiceIsWhatWasProbed() {
        fun service(type: Class<*>) = context.packageManager.getServiceInfo(ComponentName(context, type), 0)
        val real = service(PdfService::class.java)
        assertTrue(real.flags and ServiceInfo.FLAG_ISOLATED_PROCESS != 0)
        assertTrue(!real.exported)
        for (stand in listOf(ProbingService::class.java, MisbehavingService::class.java)) {
            val other = service(stand)
            assertEquals(real.flags to real.exported, other.flags to other.exported)
        }
    }
}
