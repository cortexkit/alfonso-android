package io.cortexkit.alfonso

import android.annotation.SuppressLint
import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import androidx.core.content.edit

internal class AndroidIconAliases(private val context: Context) : IconAliases {
    private val packages = context.packageManager

    override fun isOn(alias: String) = when (packages.getComponentEnabledSetting(component(alias))) {
        PackageManager.COMPONENT_ENABLED_STATE_DEFAULT -> null
        PackageManager.COMPONENT_ENABLED_STATE_ENABLED -> true
        else -> false
    }

    override fun switch(alias: String, on: Boolean) {
        val state = if (on) PackageManager.COMPONENT_ENABLED_STATE_ENABLED else PackageManager.COMPONENT_ENABLED_STATE_DISABLED
        // Without this flag Android ends the app after each call, also between "on" and "off".
        packages.setComponentEnabledSetting(component(alias), state, PackageManager.DONT_KILL_APP)
    }

    // The debug app has another package name, but its classes and aliases are called the same.
    private fun component(alias: String) = ComponentName(context, alias)
}

/**
 * A file of its own and not the database of the app's Rust part, where the other settings are: the icon has to be put right at
 * every start, also when that part doesn't start or its database is broken.
 */
internal class FileIconMemory(context: Context) : IconMemory {
    private val file by lazy { context.getSharedPreferences("icon", Context.MODE_PRIVATE) }

    override fun read(): String? = file.getString(COLOR, null)

    @SuppressLint("UseKtx") // `edit { }`, which lint wants here, doesn't say whether the write has worked.
    override fun write(id: String): Boolean {
        val before = read()
        // Not apply(), which returns before anything is on the storage.
        if (file.edit().putString(COLOR, id).commit()) return true
        // Android goes on showing a value that it couldn't write, until the app ends.
        file.edit { putString(COLOR, before) }
        return false
    }

    private companion object {
        const val COLOR = "color"
    }
}
