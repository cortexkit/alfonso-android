package io.cortexkit.alfonso.calls

import androidx.compose.runtime.Composable
import io.cortexkit.alfonso.ui.NothingLeaves
import io.cortexkit.alfonso.ui.PageStack

private val APP = listOf("app")
private val WITH_CALL = APP + "call"

/**
 * The page of a call over everything else that the app shows. What lies below keeps its place and what was typed there.
 *
 * **While the phone is locked, nothing of the app is even made.** Whoever holds the phone may be somebody else, and what isn't made can't be seen for
 * a moment either. So everything that can come over a page (sheets, menus, words at the foot) has to be called inside of [app].
 *
 * @param isShown the page of the call is open.
 * @param isLocked the app stands before Android's lock, or it isn't known yet whether it does.
 * @param call draws the page of the call. It's still drawn for the moment in which it goes.
 */
@Composable
fun OverTheApp(isShown: Boolean, isLocked: Boolean, onBack: () -> Unit, call: @Composable () -> Unit, app: @Composable () -> Unit) {
    if (isLocked) NothingLeaves()
    PageStack(if (isShown) WITH_CALL else APP, { it }, onBack) { page -> if (page != APP.single()) call() else if (!isLocked) app() }
}
