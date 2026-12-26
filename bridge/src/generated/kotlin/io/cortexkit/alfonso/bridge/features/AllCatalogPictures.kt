// Made by rust/phone-mirror from rust/phone-all/src/catalog/pictures.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.Bytes

/**
 * A picture of a package.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class PackagePicture(
    /** Its SHA-256, by which a row [names][Row.picture] it. The same digest is always the same picture. */
    val digest: String,
    /** The file, as the publisher has made it. */
    val bytes: Bytes,
) {
    override fun toString() = "PackagePicture(..)"
}
