// Made by rust/phone-mirror from rust/phone-link/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge

/** A paired computer. The caller gives out the numbers and never uses one again for another computer. */
@JvmInline
value class ComputerId(val number: Long)
