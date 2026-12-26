// Made by rust/phone-mirror from rust/phone-makeup/src/draft/tools.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.makeup

/** Two different tools with one name, both in the list of tools. The Fonso couldn't tell them apart. */
data class Clash(
    /** The name. */
    val name: String,
    /** The tags of the two groups that have it. */
    val tags: List<String>,
    /** The services that have it. */
    val services: List<String>,
    /** The names of the two groups. */
    val titles: List<String>,
)
