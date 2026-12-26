package io.cortexkit.alfonso.exchange

import io.cortexkit.alfonso.bridge.Shortcut
import io.cortexkit.alfonso.bridge.Stage
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged

// The Fonsos of a demo aren't the person's. They come onto no list of Android, where they would stay after it, and nothing can be shared
// with them.

internal fun shortcutsOutside(shortcuts: Flow<List<Shortcut>>, isDemo: Flow<Boolean>): Flow<List<Shortcut>> =
    shortcuts.combine(isDemo) { all, inADemo -> if (inADemo) emptyList() else all }.distinctUntilChanged()

/** For another app that shares something, a phone that shows a demo is one that nobody is signed in on. */
internal fun stageOutside(stage: Flow<Stage>, isDemo: Flow<Boolean>): Flow<Stage> =
    stage.combine(isDemo) { its, inADemo -> if (inADemo) Stage.SignedOut else its }.distinctUntilChanged()
