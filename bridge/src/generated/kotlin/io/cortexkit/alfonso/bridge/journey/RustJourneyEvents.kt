// Made by rust/phone-mirror from rust/phone-journey/src/events.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.journey

/**
 * Names the choice in the sheet together with what it will cost. **A tap on the button brings back the one that was on
 * the screen,** and when the choice or its cost is another one by now, the tap does nothing.
 */
@JvmInline
value class Stamp(val number: Long)
