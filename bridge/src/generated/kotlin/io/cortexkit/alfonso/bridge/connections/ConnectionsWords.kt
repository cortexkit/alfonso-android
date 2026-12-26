// Made by rust/phone-mirror from rust/phone-connections/src/words.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.connections

/**
 * Something that a computer, a service or a server wrote: the title of an action, an address, what a tool says about
 * itself.
 *
 * It's shown as it stands and never becomes a part of the app's own sentences unmarked. Line ends and characters that
 * turn the direction of the text around are spaces, because with them one action could read as another. A character
 * that nobody can see is written as its code, because with it one address could look like another.
 */
@JvmInline
value class TheirWords(val text: String)
