// Made by rust/phone-mirror from rust/phone-join/src/name.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.join

/** What Android says about the phone, unchanged. */
data class GivenNames(
    /** The name that the person has given the phone in Android's settings. */
    val byPerson: String?,
    /** The maker. */
    val maker: String,
    /** The model. */
    val model: String,
)
