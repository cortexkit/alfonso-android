// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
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

/** Each function puts one value into the buffer and returns its place there. */
internal class WireWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun vaultCode(from: VaultCode): Int = when (from) {
        VaultCode.ApprovalInvalid -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.ApprovalInvalid)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneNotRegistered -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneNotRegistered)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneNotAttested -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneNotAttested)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneKeyConflict -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneKeyConflict)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.ApprovalKeyUnproven -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.ApprovalKeyUnproven)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PairingUnavailable -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PairingUnavailable)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.StoreError -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.StoreError)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.NotFound -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.NotFound)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PhoneAccessOff -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PhoneAccessOff)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.SyncNotReady -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.SyncNotReady)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.LocalProgramsDisabled -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.LocalProgramsDisabled)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.HomeElsewhere -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.HomeElsewhere)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.SetupIncomplete -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.SetupIncomplete)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.RemoteSetupIncomplete -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.RemoteSetupIncomplete)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.AlreadyDecided -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.AlreadyDecided)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.Expired -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.Expired)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.StatementChanged -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.StatementChanged)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.PrincipalNotEnrolled -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.PrincipalNotEnrolled)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.EnrollmentNameInUse -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.EnrollmentNameInUse)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.EnrollmentNameHasGrants -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.EnrollmentNameHasGrants)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.GrantConflict -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.GrantConflict)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.CredentialReplaced -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.CredentialReplaced)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.GrantRevocationsPending -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.GrantRevocationsPending)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.LimitExceeded -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.LimitExceeded)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.InvalidParams -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.InvalidParams)
            FlatVaultCode.endVaultCode(to)
        }
        VaultCode.UnknownMethod -> {
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.UnknownMethod)
            FlatVaultCode.endVaultCode(to)
        }
        is VaultCode.Other -> {
            val word = text(from.word)
            FlatVaultCode.startVaultCode(to)
            FlatVaultCode.addVariant(to, FlatVaultCodeVariant.Other)
            FlatVaultCode.addWord(to, word)
            FlatVaultCode.endVaultCode(to)
        }
    }

    fun personIs(from: PersonIs): Int = when (from) {
        is PersonIs.InFront -> {
            val chatOf = from.chatOf?.let { text(it) } ?: 0
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.InFront)
            FlatPersonIs.addChatOf(to, chatOf)
            FlatPersonIs.endPersonIs(to)
        }
        PersonIs.InBack -> {
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.InBack)
            FlatPersonIs.endPersonIs(to)
        }
        PersonIs.Locked -> {
            FlatPersonIs.startPersonIs(to)
            FlatPersonIs.addVariant(to, FlatPersonIsVariant.Locked)
            FlatPersonIs.endPersonIs(to)
        }
    }

    fun personaInfo(from: PersonaInfo): Int {
        val title = from.title?.let { text(it) } ?: 0
        val source = from.source?.let { personaSource(it) } ?: 0
        FlatPersonaInfo.startPersonaInfo(to)
        FlatPersonaInfo.addTitle(to, title)
        FlatPersonaInfo.addSource(to, source)
        return FlatPersonaInfo.endPersonaInfo(to)
    }

    fun personaSource(from: PersonaSource): Int = when (from) {
        PersonaSource.BuiltIn -> {
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.BuiltIn)
            FlatPersonaSource.endPersonaSource(to)
        }
        is PersonaSource.Package -> {
            val name = text(from.name)
            val version = from.version?.let { text(it) } ?: 0
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.Package)
            FlatPersonaSource.addName(to, name)
            FlatPersonaSource.addVersion(to, version)
            FlatPersonaSource.endPersonaSource(to)
        }
        PersonaSource.Workspace -> {
            FlatPersonaSource.startPersonaSource(to)
            FlatPersonaSource.addVariant(to, FlatPersonaSourceVariant.Workspace)
            FlatPersonaSource.endPersonaSource(to)
        }
    }
}
