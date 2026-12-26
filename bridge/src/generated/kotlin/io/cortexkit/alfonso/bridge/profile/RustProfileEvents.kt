// Made by rust/phone-mirror from rust/phone-profile/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.profile

/**
 * One tap on "Save".
 *
 * **The caller gives a random number that never comes twice,** also not after a new start of the app: the computer gets
 * it as the key of the request, and does nothing for a key that it has seen before.
 */
@JvmInline
value class SaveId(val number: Long)
