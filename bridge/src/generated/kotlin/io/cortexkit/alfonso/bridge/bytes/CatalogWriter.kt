// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.catalog.PackageId as PackageIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.View as ViewOfCatalog
import io.cortexkit.alfonso.bridge.flat.InCatalogPackageId as FlatInCatalogPackageId
import io.cortexkit.alfonso.bridge.flat.InCatalogView as FlatInCatalogView

/** Each function puts one value into the buffer and returns its place there. */
internal class CatalogWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inCatalogPackageId(from: PackageIdOfCatalog): Int {
        val kind = text(from.kind)
        val name = text(from.name)
        FlatInCatalogPackageId.startInCatalogPackageId(to)
        FlatInCatalogPackageId.addKind(to, kind)
        FlatInCatalogPackageId.addName(to, name)
        return FlatInCatalogPackageId.endInCatalogPackageId(to)
    }

    fun inCatalogView(from: ViewOfCatalog): Int {
        val search = text(from.search)
        val top = from.top?.let { inCatalogPackageId(it) } ?: 0
        FlatInCatalogView.startInCatalogView(to)
        FlatInCatalogView.addFilter(to, from.filter.ordinal)
        FlatInCatalogView.addSearch(to, search)
        FlatInCatalogView.addTop(to, top)
        return FlatInCatalogView.endInCatalogView(to)
    }
}
