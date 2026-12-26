package io.cortexkit.alfonso.host

/**
 * What Android says about the phone, unchanged. The core makes the name of it under which other devices and people see this phone, because
 * the same rule holds for a name that the person types.
 */
data class GivenNames(
    /** The name that the person has given the phone in Android's settings. */
    val byPerson: String?,
    val maker: String,
    val model: String,
)
