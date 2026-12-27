// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKey as FlatInPermissionsHolderKey
import io.cortexkit.alfonso.bridge.flat.InPermissionsHolderKeyVariant as FlatInPermissionsHolderKeyVariant
import io.cortexkit.alfonso.bridge.permissions.HolderKey as HolderKeyOfPermissions

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class PermissionsUpReader(private val all: UpReader) {

    fun inPermissionsHolderKey(from: FlatInPermissionsHolderKey): HolderKeyOfPermissions = when (val variant = from.variant()) {
        FlatInPermissionsHolderKeyVariant.Fonso -> HolderKeyOfPermissions.Fonso(fonso = FonsoId(from.fonso()))
        FlatInPermissionsHolderKeyVariant.FonsoAndWorkers -> HolderKeyOfPermissions.FonsoAndWorkers(fonso = FonsoId(from.fonso()))
        FlatInPermissionsHolderKeyVariant.AnyFonso -> HolderKeyOfPermissions.AnyFonso
        FlatInPermissionsHolderKeyVariant.Project -> HolderKeyOfPermissions.Project(folder = from.folder())
        FlatInPermissionsHolderKeyVariant.Modules -> HolderKeyOfPermissions.Modules
        FlatInPermissionsHolderKeyVariant.Installed -> HolderKeyOfPermissions.Installed(text = from.text())
        FlatInPermissionsHolderKeyVariant.Programs -> HolderKeyOfPermissions.Programs
        FlatInPermissionsHolderKeyVariant.Flows -> HolderKeyOfPermissions.Flows
        FlatInPermissionsHolderKeyVariant.Yours -> HolderKeyOfPermissions.Yours
        FlatInPermissionsHolderKeyVariant.Others -> HolderKeyOfPermissions.Others
        else -> throw BadBytes("HolderKeyOfPermissions $variant")
    }
}
