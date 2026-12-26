package io.cortexkit.alfonso

import android.util.Log
import io.cortexkit.alfonso.bridge.AppPage
import io.cortexkit.alfonso.bridge.BellPage
import io.cortexkit.alfonso.bridge.HomePage

internal const val DEMO = "alfonso-demo"

/**
 * What the core knows, one line for each Fonso, with the names that the code has for everything. It proves that the bridge
 * works, and goes away with the first real screen. Only a debug build has it.
 */
internal fun demoLines(app: AppPage?, home: HomePage?, bell: BellPage?): String {
    val lines = ArrayList<String>()
    lines += "${app?.facts?.stage}, core ${app?.core}"
    bell?.let { lines += "${it.facts.questions} questions, ${it.facts.approvals} approvals, silent: ${it.facts.silent.map { one -> one.name.name }}" }
    for (row in home?.rows.orEmpty()) lines += "${row.name} · ${row.computer?.name} · ${row.mood} · ${row.badge.waiting} · ${row.standing} · ${row.speech}"
    // For scripts/hang-test.py, which looks at the app from outside.
    Log.i(DEMO, "shown ${lines[0]}, ${home?.rows?.size ?: 0} Fonsos, chosen ${home?.rows?.find { it.fonso == home.facts.chosen }?.name}")
    return lines.joinToString("\n")
}
