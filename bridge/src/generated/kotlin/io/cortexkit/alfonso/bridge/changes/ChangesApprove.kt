// Made by rust/phone-mirror from rust/phone-changes/src/approve.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.changes

import io.cortexkit.alfonso.bridge.Json

/**
 * An answer to an approval, made by its page.
 *
 * Its text says nothing about what it holds, because that belongs into no record.
 */
data class Approve(
    /** The parameters of the call: a JSON object. */
    val params: Json,
) {
    override fun toString() = "Approve(..)"
}
