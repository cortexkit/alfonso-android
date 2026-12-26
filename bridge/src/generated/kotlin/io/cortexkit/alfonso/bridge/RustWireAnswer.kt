// Made by rust/phone-mirror from rust/phone-wire/src/answer.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/**
 * JSON exactly as the computer sent it, byte for byte.
 *
 * It derefs to `RawValue`, whose `get` gives the text. Two are equal if their bytes are, so the same content with its
 * fields in another order is not equal.
 */
@JvmInline
value class Json(val text: String)
