// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.catalog.Filter as FilterOfCatalog
import io.cortexkit.alfonso.bridge.catalog.PackageId as PackageIdOfCatalog
import io.cortexkit.alfonso.bridge.catalog.View as ViewOfCatalog
import io.cortexkit.alfonso.bridge.flat.InCatalogPackageId as FlatInCatalogPackageId
import io.cortexkit.alfonso.bridge.flat.InCatalogView as FlatInCatalogView

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CatalogUpReader(private val all: UpReader) {
    private val inCatalogViewTop = FlatInCatalogPackageId()

    fun inCatalogPackageId(from: FlatInCatalogPackageId): PackageIdOfCatalog = PackageIdOfCatalog(
        kind = from.kind(),
        name = from.name(),
    )

    fun inCatalogView(from: FlatInCatalogView): ViewOfCatalog = ViewOfCatalog(
        filter = inCatalogFilter(from.filter()),
        search = from.search(),
        top = from.top(inCatalogViewTop)?.let { inCatalogPackageId(it) },
    )

    fun inCatalogFilter(number: Int): FilterOfCatalog = FilterOfCatalog.entries[number]
}
