package io.cortexkit.alfonso.bridge

/**
 * Lets the core that was opened last `panic` or `hang` in its next turn, or `work` again. Only for tests on a phone, with a
 * library that was built with -Palfonso.hooks=true.
 */
fun plant(what: String) = TestHooks.plant(
    TestHooks.NEWEST,
    when (what) {
        "panic" -> TestHooks.PANICS
        "hang" -> TestHooks.HANGS
        "work" -> TestHooks.WORKS
        else -> error("nobody knows how to $what")
    },
)
