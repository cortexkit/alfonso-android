// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InInstallAsked as FlatInInstallAsked
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKind as FlatInInstallPackageKind
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKindVariant as FlatInInstallPackageKindVariant
import io.cortexkit.alfonso.bridge.flat.InInstallWhat as FlatInInstallWhat
import io.cortexkit.alfonso.bridge.flat.InInstallWhatVariant as FlatInInstallWhatVariant
import io.cortexkit.alfonso.bridge.install.Asked as AskedOfInstall
import io.cortexkit.alfonso.bridge.install.PackageKind as PackageKindOfInstall
import io.cortexkit.alfonso.bridge.install.What as WhatOfInstall

/** Each function puts one value into the buffer and returns its place there. */
internal class InstallWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inInstallAsked(from: AskedOfInstall): Int {
        val computer = text(from.computer)
        val what = inInstallWhat(from.what)
        val kind = inInstallPackageKind(from.kind)
        val name = text(from.name)
        val version = text(from.version)
        val content = from.content?.let { text(it) } ?: 0
        val title = from.title?.let { text(it) } ?: 0
        FlatInInstallAsked.startInInstallAsked(to)
        FlatInInstallAsked.addComputer(to, computer)
        FlatInInstallAsked.addWhat(to, what)
        FlatInInstallAsked.addKind(to, kind)
        FlatInInstallAsked.addName(to, name)
        FlatInInstallAsked.addVersion(to, version)
        FlatInInstallAsked.addContent(to, content)
        FlatInInstallAsked.addTitle(to, title)
        return FlatInInstallAsked.endInInstallAsked(to)
    }

    fun inInstallWhat(from: WhatOfInstall): Int = when (from) {
        WhatOfInstall.Add -> {
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.Add)
            FlatInInstallWhat.endInInstallWhat(to)
        }
        is WhatOfInstall.Update -> {
            val itsFrom = from.from?.let { text(it) } ?: 0
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.Update)
            FlatInInstallWhat.addFrom(to, itsFrom)
            FlatInInstallWhat.endInInstallWhat(to)
        }
        WhatOfInstall.ApproveHere -> {
            FlatInInstallWhat.startInInstallWhat(to)
            FlatInInstallWhat.addVariant(to, FlatInInstallWhatVariant.ApproveHere)
            FlatInInstallWhat.endInInstallWhat(to)
        }
    }

    fun inInstallPackageKind(from: PackageKindOfInstall): Int = when (from) {
        PackageKindOfInstall.Skill -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Skill)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Persona -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Persona)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Ability -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Ability)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Flow -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Flow)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.Plugin -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Plugin)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        PackageKindOfInstall.MemoryPack -> {
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.MemoryPack)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
        is PackageKindOfInstall.Other -> {
            val word = text(from.word)
            FlatInInstallPackageKind.startInInstallPackageKind(to)
            FlatInInstallPackageKind.addVariant(to, FlatInInstallPackageKindVariant.Other)
            FlatInInstallPackageKind.addWord(to, word)
            FlatInInstallPackageKind.endInInstallPackageKind(to)
        }
    }
}
