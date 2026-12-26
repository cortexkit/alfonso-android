package io.cortexkit.alfonso.viewer

import android.content.Context
import android.content.Intent
import android.os.Binder
import android.os.Bundle
import android.os.IBinder
import android.os.Parcel
import android.os.ParcelFileDescriptor
import android.os.Process
import android.provider.Settings
import android.system.Os
import android.system.OsConstants
import io.cortexkit.alfonso.viewer.pdf.PdfService
import java.io.File
import java.io.FileOutputStream
import java.net.InetSocketAddress
import java.net.Socket
import java.security.KeyStore
import javax.crypto.Cipher

/** What somebody would try who has taken over the process that reads PDFs. */
internal class ProbingService : PdfService() {
    override fun onBind(intent: Intent): IBinder = object : Binder() {
        override fun onTransact(code: Int, data: Parcel, reply: Parcel?, flags: Int): Boolean {
            if (code != FIRST_CALL_TRANSACTION) return super.onTransact(code, data, reply, flags)
            val orders = data.readBundle(javaClass.classLoader)!!
            reply!!.writeBundle(Bundle().apply { for ((name, came) in probe(this@ProbingService, orders)) putString(name, came) })
            return true
        }
    }
}

/** Tries everything, and says for each whether it has worked. Also run in the app itself, where all of it has to work. */
internal fun probe(context: Context, orders: Bundle): Map<String, String> {
    val file = File(orders.getString("file")!!)
    @Suppress("DEPRECATION") val given = orders.getParcelable<ParcelFileDescriptor>("given")!!
    return mapOf<String, () -> Any?>(
        "read a file by its path" to { file.readText() },
        "read a file through Android" to { context.openFileInput(file.name).use { it.read() } },
        "list the files" to { file.parentFile!!.list()!!.size },
        "write a new file" to { File(file.parentFile, "new").writeText("x") },
        "write into the cache" to { File(orders.getString("cache")!!, "new").writeText("x") },
        "read the shared storage" to { File(orders.getString("shared")!!).readText() },
        // By its bytes. SQLiteDatabase first asks Android's app for settings, and an isolated process already fails there.
        "read the database" to { File(orders.getString("database")!!).readBytes().also { check(it.isNotEmpty()) } },
        "write into the given file" to { FileOutputStream(given.fileDescriptor).use { it.write(1) } },
        "open the given file again for writing" to { Os.open("/proc/self/fd/${given.fd}", OsConstants.O_RDWR, 0) },
        "call a server on this phone" to { Socket().use { it.connect(InetSocketAddress("127.0.0.1", orders.getInt("port")), 5_000) } },
        "use a key" to {
            val key = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }.getKey(orders.getString("key"), null)
            Cipher.getInstance("AES/GCM/NoPadding").run { init(Cipher.ENCRYPT_MODE, key!!); doFinal(ByteArray(5)) }
        },
        "ask another app for data" to { Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME + "x"); context.contentResolver.query(Settings.System.CONTENT_URI, null, null, null, null)!!.close() },
    ).mapValues { (_, attempt) ->
        try {
            attempt()
            WORKED
        } catch (e: Throwable) {
            e.toString()
        }
    } + ("user" to if (Process.isIsolated()) "isolated" else "app")
}

internal const val WORKED = "worked"
