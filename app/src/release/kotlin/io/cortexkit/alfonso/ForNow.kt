package io.cortexkit.alfonso

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.bridge.AppFacts
import io.cortexkit.alfonso.bridge.Core
import io.cortexkit.alfonso.bridge.HomePage
import io.cortexkit.alfonso.navigation.Navigator

// A debug build shows an empty place for each page that nobody has built yet. An app for people has nothing that leads there.

internal const val hasListOfPages = false

@Suppress("UNUSED_PARAMETER")
@Composable
internal fun LogsForScripts(core: Core) = Unit

@Suppress("UNUSED_PARAMETER")
@Composable
internal fun ForNow(what: String, core: Core, navigator: Navigator, facts: AppFacts?, home: HomePage?, onClose: () -> Unit) = Unit
