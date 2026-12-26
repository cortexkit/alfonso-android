// Made by rust/phone-mirror from rust/phone-secrets/src/place.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.secrets

/** Where in a request a key goes. The vault has a word for each. */
sealed interface Place {
    /** The header `Authorization`, as a bearer token. */
    data object Bearer : Place

    /** It's the password of an ordinary sign-in with this user. */
    data class SignIn(val text: String) : Place

    /** The header with this name. */
    data class Header(val text: String) : Place

    /** The query parameter with this name. */
    data class Query(val text: String) : Place

    /** The field of a JSON body at this place, for example `/auth/token`. */
    data class Json(val text: String) : Place
}

/** The five places without their names. */
enum class PlaceKind {
    /** [Place.Bearer], the usual one. It has no name. */
    Bearer,

    /** [Place.SignIn]. */
    SignIn,

    /** [Place.Header]. */
    Header,

    /** [Place.Query]. */
    Query,

    /** [Place.Json]. */
    Json,
}

/** What is wrong with the name of a place. */
sealed interface PlaceTrouble {
    /** It holds a character that such a name can't have, or doesn't begin as it has to. */
    data object Form : PlaceTrouble

    /** It's too long. */
    data class TooLong(
        /** So many bytes are taken. */
        val most: Long,
    ) : PlaceTrouble

    /** The vault puts no key into this header. */
    data object Forbidden : PlaceTrouble
}
