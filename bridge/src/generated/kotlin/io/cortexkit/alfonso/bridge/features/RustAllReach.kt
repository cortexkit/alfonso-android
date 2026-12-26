// Made by rust/phone-mirror from rust/phone-all/src/reach.rs. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.features

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.ComputerName
import io.cortexkit.alfonso.bridge.reach.GroupPage
import io.cortexkit.alfonso.bridge.reach.ServicePage

/** Opens the pages of a computer, for example by a link to one of its services. */
data class OpenReach(
    /** Whose. */
    val computer: ComputerKey,
    /** Which of them lies on top. */
    val at: ReachAt,
)

/**
 * Where the person is among the pages of one computer. They are one visit, and one answer of the computer is enough for
 * all of them.
 */
sealed interface ReachAt {
    /** The list of the services. */
    data object Services : ReachAt

    /** The service with this id. */
    data class Service(val service: String) : ReachAt

    /** The group with the second id, in the service with the first one. */
    data class Group(val service: String, val group: String) : ReachAt
}

/** What the person does on the pages. */
sealed interface OnReach {
    /** They go to another one, or back. */
    data class GoTo(val reachAt: ReachAt) : OnReach

    /** They want to know it once more. */
    data object Look : OnReach
}

/** The page that lies on top, and those under it. */
data class ReachPage(
    /** The computer, as the person calls it. */
    val on: ComputerName,
    /**
     * The services of the computer are still starting. "Not offered" anywhere on the page only means "not yet" then.
     * **So the screen shows the skeleton of the page for what isn't offered, and never says that the computer is too
     * old.**
     */
    val isStarting: Boolean,
    /** Where the person is. */
    val at: ReachAt,
    /** The list of the services. */
    val its: io.cortexkit.alfonso.bridge.reach.Page,
    /** The page of the service, when the person is at one or at one of its groups. */
    val service: ServicePage?,
    /** The page of the group, when they are at one. */
    val group: GroupPage?,
)
