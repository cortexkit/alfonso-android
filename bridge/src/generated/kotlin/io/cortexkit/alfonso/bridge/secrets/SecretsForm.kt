// Made by rust/phone-mirror from rust/phone-secrets/src/form.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.secrets

/** Something that the person has done in a form. */
sealed interface Edit {
    /** They want to save another kind of secret. The sealed fields begin empty. */
    data class Kind(val secretKind: SecretKind) : Edit

    /** The name. */
    data class Name(val text: String) : Edit

    /** The address with this number. */
    data class Address(val number: Long, val text: String) : Edit

    /** Its path. */
    data class Path(val number: Long, val text: String) : Edit

    /** They have left the address with this number, or its path. Now it's cleaned. */
    data class LeftAddress(val number: Long) : Edit

    /** One more address. */
    data object AddAddress : Edit

    /** This one goes. */
    data class RemoveAddress(val number: Long) : Edit

    /** Where the key goes. */
    data class Place(val placeKind: PlaceKind) : Edit

    /** The name of that place. */
    data class PlaceName(val text: String) : Edit

    /** The website with this number. */
    data class Site(val number: Long, val text: String) : Edit

    /** They have left it. Now it's cleaned. */
    data class LeftSite(val number: Long) : Edit

    /** One more website. */
    data object AddSite : Edit

    /** This one goes. */
    data class RemoveSite(val number: Long) : Edit
}
