// Made by rust/phone-mirror from rust/phone-setup/src/zone.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.setup

/** The phone's time zone from now on. */
data class Zone(
    /** By how much its clock is ahead of Unix time now. West of Greenwich it's negative. */
    val offset: Long,
    /**
     * The next changes of that, in their order. Those of the next two days are enough, because nobody asks further
     * ahead. Empty if none is known.
     */
    val changes: List<ZoneChange>,
)

/** A moment at which the clocks of a time zone change. */
data class ZoneChange(
    /** The moment, in Unix milliseconds. */
    val at: Long,
    /** By how much the clock is ahead of Unix time from then on. */
    val offset: Long,
)
