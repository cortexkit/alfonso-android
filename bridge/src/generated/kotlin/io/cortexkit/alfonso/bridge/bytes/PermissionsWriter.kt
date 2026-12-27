// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKey as FlatInPermissionsHolderKey
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKeyVariant as FlatInPermissionsHolderKeyVariant
import io.cortexkit.alfonso.bridge.permissions.HolderKey as HolderKeyOfPermissions

/** Each function puts one value into the buffer and returns its place there. */
internal class PermissionsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inPermissionsHolderKey(from: HolderKeyOfPermissions): Int = when (from) {
        is HolderKeyOfPermissions.Fonso -> {
            val fonso = text(from.fonso.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Fonso)
            FlatInPermissionsHolderKey.addFonso(to, fonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.FonsoAndWorkers -> {
            val fonso = text(from.fonso.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.FonsoAndWorkers)
            FlatInPermissionsHolderKey.addFonso(to, fonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.AnyFonso -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.AnyFonso)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.Project -> {
            val folder = text(from.folder)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Project)
            FlatInPermissionsHolderKey.addFolder(to, folder)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Modules -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Modules)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        is HolderKeyOfPermissions.Installed -> {
            val text = text(from.text)
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Installed)
            FlatInPermissionsHolderKey.addText(to, text)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Programs -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Programs)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Flows -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Flows)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Yours -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Yours)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
        HolderKeyOfPermissions.Others -> {
            FlatInPermissionsHolderKey.startInPermissionsHolderKey(to)
            FlatInPermissionsHolderKey.addVariant(to, FlatInPermissionsHolderKeyVariant.Others)
            FlatInPermissionsHolderKey.endInPermissionsHolderKey(to)
        }
    }
}
