// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.flat.InInstallAsked as FlatInInstallAsked
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKind as FlatInInstallPackageKind
import io.cortexkit.alfonso.bridge.flat.InInstallPackageKindVariant as FlatInInstallPackageKindVariant
import io.cortexkit.alfonso.bridge.flat.InInstallWhat as FlatInInstallWhat
import io.cortexkit.alfonso.bridge.flat.InInstallWhatVariant as FlatInInstallWhatVariant
import io.cortexkit.alfonso.bridge.install.Asked as AskedOfInstall
import io.cortexkit.alfonso.bridge.install.PackageKind as PackageKindOfInstall
import io.cortexkit.alfonso.bridge.install.What as WhatOfInstall

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class InstallUpReader(private val all: UpReader) {
    private val inInstallAskedKind = FlatInInstallPackageKind()
    private val inInstallAskedWhat = FlatInInstallWhat()

    fun inInstallAsked(from: FlatInInstallAsked): AskedOfInstall = AskedOfInstall(
        computer = from.computer(),
        what = inInstallWhat(from.what(inInstallAskedWhat)),
        kind = inInstallPackageKind(from.kind(inInstallAskedKind)),
        name = from.name(),
        version = from.version(),
        content = from.content(),
        title = from.title(),
    )

    fun inInstallWhat(from: FlatInInstallWhat): WhatOfInstall = when (val variant = from.variant()) {
        FlatInInstallWhatVariant.Add -> WhatOfInstall.Add
        FlatInInstallWhatVariant.Update -> WhatOfInstall.Update(from = from.from())
        FlatInInstallWhatVariant.ApproveHere -> WhatOfInstall.ApproveHere
        else -> throw BadBytes("WhatOfInstall $variant")
    }

    fun inInstallPackageKind(from: FlatInInstallPackageKind): PackageKindOfInstall = when (val variant = from.variant()) {
        FlatInInstallPackageKindVariant.Skill -> PackageKindOfInstall.Skill
        FlatInInstallPackageKindVariant.Persona -> PackageKindOfInstall.Persona
        FlatInInstallPackageKindVariant.Ability -> PackageKindOfInstall.Ability
        FlatInInstallPackageKindVariant.Flow -> PackageKindOfInstall.Flow
        FlatInInstallPackageKindVariant.Plugin -> PackageKindOfInstall.Plugin
        FlatInInstallPackageKindVariant.MemoryPack -> PackageKindOfInstall.MemoryPack
        FlatInInstallPackageKindVariant.Other -> PackageKindOfInstall.Other(word = from.word())
        else -> throw BadBytes("PackageKindOfInstall $variant")
    }
}
