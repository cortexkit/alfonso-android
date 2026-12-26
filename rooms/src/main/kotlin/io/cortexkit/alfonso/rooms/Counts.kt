package io.cortexkit.alfonso.rooms

/** How many rows were composed, for the tests: work is counted there and never timed. In the app [now] is always null. Only on the main thread. */
internal class Counts {
    var rows = 0

    companion object {
        var now: Counts? = null
    }
}
