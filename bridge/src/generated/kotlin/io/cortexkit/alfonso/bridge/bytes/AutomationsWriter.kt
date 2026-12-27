// Made by rust/phone-mirror from the types that come up. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.automations.AutomationKey as AutomationKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.GroupKey as GroupKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsFilter as FlatInAutomationsFilter
import io.cortexkit.alfonso.bridge.flat.InAutomationsGroupKey as FlatInAutomationsGroupKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsGroupKeyVariant as FlatInAutomationsGroupKeyVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InAutomationsViewVariant as FlatInAutomationsViewVariant

/** Each function puts one value into the buffer and returns its place there. */
internal class AutomationsWriter(private val all: UpWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inAutomationsView(from: ViewOfAutomations): Int = when (from) {
        is ViewOfAutomations.Groups -> {
            val search = text(from.search)
            val filter = inAutomationsFilter(from.filter)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Groups)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.addFilter(to, filter)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Group -> {
            val group = inAutomationsGroupKey(from.group)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Group)
            FlatInAutomationsView.addGroup(to, group)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Templates -> {
            val search = text(from.search)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Templates)
            FlatInAutomationsView.addSearch(to, search)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        is ViewOfAutomations.Template -> {
            val text = text(from.text)
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Template)
            FlatInAutomationsView.addText(to, text)
            FlatInAutomationsView.endInAutomationsView(to)
        }
        ViewOfAutomations.Removed -> {
            FlatInAutomationsView.startInAutomationsView(to)
            FlatInAutomationsView.addVariant(to, FlatInAutomationsViewVariant.Removed)
            FlatInAutomationsView.endInAutomationsView(to)
        }
    }

    fun inAutomationsFilter(from: FilterOfAutomations): Int {
        val fonso = from.fonso?.let { text(it.text) } ?: 0
        FlatInAutomationsFilter.startInAutomationsFilter(to)
        FlatInAutomationsFilter.addWhich(to, from.which.ordinal)
        FlatInAutomationsFilter.addFonso(to, fonso)
        return FlatInAutomationsFilter.endInAutomationsFilter(to)
    }

    fun inAutomationsGroupKey(from: GroupKeyOfAutomations): Int = when (from) {
        is GroupKeyOfAutomations.Persona -> {
            val id = text(from.id)
            val packageIt = text(from.`package`)
            FlatInAutomationsGroupKey.startInAutomationsGroupKey(to)
            FlatInAutomationsGroupKey.addVariant(to, FlatInAutomationsGroupKeyVariant.Persona)
            FlatInAutomationsGroupKey.addId(to, id)
            FlatInAutomationsGroupKey.addPackageIt(to, packageIt)
            FlatInAutomationsGroupKey.endInAutomationsGroupKey(to)
        }
        is GroupKeyOfAutomations.Template -> {
            val template = text(from.template)
            FlatInAutomationsGroupKey.startInAutomationsGroupKey(to)
            FlatInAutomationsGroupKey.addVariant(to, FlatInAutomationsGroupKeyVariant.Template)
            FlatInAutomationsGroupKey.addTemplate(to, template)
            FlatInAutomationsGroupKey.endInAutomationsGroupKey(to)
        }
        is GroupKeyOfAutomations.Single -> {
            val automation = inAutomationsAutomationKey(from.automation)
            FlatInAutomationsGroupKey.startInAutomationsGroupKey(to)
            FlatInAutomationsGroupKey.addVariant(to, FlatInAutomationsGroupKeyVariant.Single)
            FlatInAutomationsGroupKey.addAutomation(to, automation)
            FlatInAutomationsGroupKey.endInAutomationsGroupKey(to)
        }
    }

    fun inAutomationsAutomationKey(from: AutomationKeyOfAutomations): Int {
        val computer = text(from.computer.text)
        val id = text(from.id)
        FlatInAutomationsAutomationKey.startInAutomationsAutomationKey(to)
        FlatInAutomationsAutomationKey.addComputer(to, computer)
        FlatInAutomationsAutomationKey.addId(to, id)
        return FlatInAutomationsAutomationKey.endInAutomationsAutomationKey(to)
    }
}
