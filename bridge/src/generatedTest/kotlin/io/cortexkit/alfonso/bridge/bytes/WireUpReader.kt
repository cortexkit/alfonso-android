// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.PersonIs
import io.cortexkit.alfonso.bridge.PersonaInfo
import io.cortexkit.alfonso.bridge.PersonaSource
import io.cortexkit.alfonso.bridge.VaultCode
import io.cortexkit.alfonso.bridge.flat.PersonIs as FlatPersonIs
import io.cortexkit.alfonso.bridge.flat.PersonIsVariant as FlatPersonIsVariant
import io.cortexkit.alfonso.bridge.flat.PersonaInfo as FlatPersonaInfo
import io.cortexkit.alfonso.bridge.flat.PersonaSource as FlatPersonaSource
import io.cortexkit.alfonso.bridge.flat.PersonaSourceVariant as FlatPersonaSourceVariant
import io.cortexkit.alfonso.bridge.flat.VaultCode as FlatVaultCode
import io.cortexkit.alfonso.bridge.flat.VaultCodeVariant as FlatVaultCodeVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class WireUpReader(private val all: UpReader) {
    private val personaInfoSource = FlatPersonaSource()

    fun vaultCode(from: FlatVaultCode): VaultCode = when (val variant = from.variant()) {
        FlatVaultCodeVariant.ApprovalInvalid -> VaultCode.ApprovalInvalid
        FlatVaultCodeVariant.PhoneNotRegistered -> VaultCode.PhoneNotRegistered
        FlatVaultCodeVariant.PhoneNotAttested -> VaultCode.PhoneNotAttested
        FlatVaultCodeVariant.PhoneKeyConflict -> VaultCode.PhoneKeyConflict
        FlatVaultCodeVariant.ApprovalKeyUnproven -> VaultCode.ApprovalKeyUnproven
        FlatVaultCodeVariant.PairingUnavailable -> VaultCode.PairingUnavailable
        FlatVaultCodeVariant.StoreError -> VaultCode.StoreError
        FlatVaultCodeVariant.NotFound -> VaultCode.NotFound
        FlatVaultCodeVariant.PhoneAccessOff -> VaultCode.PhoneAccessOff
        FlatVaultCodeVariant.SyncNotReady -> VaultCode.SyncNotReady
        FlatVaultCodeVariant.LocalProgramsDisabled -> VaultCode.LocalProgramsDisabled
        FlatVaultCodeVariant.HomeElsewhere -> VaultCode.HomeElsewhere
        FlatVaultCodeVariant.SetupIncomplete -> VaultCode.SetupIncomplete
        FlatVaultCodeVariant.RemoteSetupIncomplete -> VaultCode.RemoteSetupIncomplete
        FlatVaultCodeVariant.AlreadyDecided -> VaultCode.AlreadyDecided
        FlatVaultCodeVariant.Expired -> VaultCode.Expired
        FlatVaultCodeVariant.StatementChanged -> VaultCode.StatementChanged
        FlatVaultCodeVariant.PrincipalNotEnrolled -> VaultCode.PrincipalNotEnrolled
        FlatVaultCodeVariant.EnrollmentNameInUse -> VaultCode.EnrollmentNameInUse
        FlatVaultCodeVariant.EnrollmentNameHasGrants -> VaultCode.EnrollmentNameHasGrants
        FlatVaultCodeVariant.GrantConflict -> VaultCode.GrantConflict
        FlatVaultCodeVariant.CredentialReplaced -> VaultCode.CredentialReplaced
        FlatVaultCodeVariant.GrantRevocationsPending -> VaultCode.GrantRevocationsPending
        FlatVaultCodeVariant.LimitExceeded -> VaultCode.LimitExceeded
        FlatVaultCodeVariant.InvalidParams -> VaultCode.InvalidParams
        FlatVaultCodeVariant.UnknownMethod -> VaultCode.UnknownMethod
        FlatVaultCodeVariant.Other -> VaultCode.Other(word = from.word())
        else -> throw BadBytes("VaultCode $variant")
    }

    fun personIs(from: FlatPersonIs): PersonIs = when (val variant = from.variant()) {
        FlatPersonIsVariant.InFront -> PersonIs.InFront(chatOf = from.chatOf())
        FlatPersonIsVariant.InBack -> PersonIs.InBack
        FlatPersonIsVariant.Locked -> PersonIs.Locked
        else -> throw BadBytes("PersonIs $variant")
    }

    fun personaInfo(from: FlatPersonaInfo): PersonaInfo = PersonaInfo(
        title = from.title(),
        source = from.source(personaInfoSource)?.let { personaSource(it) },
    )

    fun personaSource(from: FlatPersonaSource): PersonaSource = when (val variant = from.variant()) {
        FlatPersonaSourceVariant.BuiltIn -> PersonaSource.BuiltIn
        FlatPersonaSourceVariant.Package -> PersonaSource.Package(name = from.name(), version = from.version())
        FlatPersonaSourceVariant.Workspace -> PersonaSource.Workspace
        else -> throw BadBytes("PersonaSource $variant")
    }
}
