package io.cortexkit.alfonso.host

import android.app.Activity
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Intent
import android.database.Cursor
import android.net.Uri
import android.net.VpnService
import android.os.Bundle
import android.os.ParcelFileDescriptor
import android.os.Process
import java.util.concurrent.atomic.AtomicInteger

/** An empty page that Android can turn, leave and open again. */
class TestScreen : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        made.incrementAndGet()
    }

    companion object {
        val made = AtomicInteger()
    }
}

/** Wraps and unwraps in a process of its own, which a test can end. */
class OtherProcess : ContentProvider() {
    override fun call(method: String, arg: String?, extras: Bundle?): Bundle {
        val keys = Keys(AndroidKeyStorage(context!!), Thread::sleep)
        val bytes = extras!!.getByteArray(BYTES)!!
        val result = when (method) {
            WRAP -> (keys.wrap(bytes) as Answer.KeyWrapped).wrapped
            else -> (keys.unwrap(bytes) as Answer.KeyUnwrapped).key
        }
        return Bundle().apply {
            putByteArray(BYTES, result)
            putInt(PROCESS, Process.myPid())
        }
    }

    override fun onCreate() = true
    override fun query(uri: Uri, p: Array<String>?, s: String?, a: Array<String>?, o: String?): Cursor? = null
    override fun getType(uri: Uri): String? = null
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null
    override fun delete(uri: Uri, s: String?, a: Array<String>?) = 0
    override fun update(uri: Uri, values: ContentValues?, s: String?, a: Array<String>?) = 0

    companion object {
        const val AUTHORITY = "io.cortexkit.alfonso.host.test.other"
        const val WRAP = "wrap"
        const val UNWRAP = "unwrap"
        const val BYTES = "bytes"
        const val PROCESS = "process"
    }
}

/** A VPN that leads nowhere, with addresses like those of Tailscale. */
class TestVpn : VpnService() {
    private var tunnel: ParcelFileDescriptor? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        tunnel?.close()
        tunnel = null
        if (intent?.action == UP) {
            tunnel = Builder()
                .addAddress(ADDRESS_4, 32)
                .addAddress(ADDRESS_6, 128)
                .addRoute("100.64.0.0", 10)
                .addRoute("fd7a:115c:a1e0::", 48)
                .establish()
        } else {
            stopSelf()
        }
        return START_NOT_STICKY
    }

    companion object {
        const val UP = "up"
        const val DOWN = "down"
        const val ADDRESS_4 = "100.101.102.103"
        const val ADDRESS_6 = "fd7a:115c:a1e0::1"
    }
}
