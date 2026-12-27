// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.FonsoId
import io.cortexkit.alfonso.bridge.automations.Action as ActionOfAutomations
import io.cortexkit.alfonso.bridge.automations.AutomationKey as AutomationKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.Filter as FilterOfAutomations
import io.cortexkit.alfonso.bridge.automations.GroupKey as GroupKeyOfAutomations
import io.cortexkit.alfonso.bridge.automations.View as ViewOfAutomations
import io.cortexkit.alfonso.bridge.automations.Which as WhichOfAutomations
import io.cortexkit.alfonso.bridge.flat.InAutomationsAutomationKey as FlatInAutomationsAutomationKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsFilter as FlatInAutomationsFilter
import io.cortexkit.alfonso.bridge.flat.InAutomationsGroupKey as FlatInAutomationsGroupKey
import io.cortexkit.alfonso.bridge.flat.InAutomationsGroupKeyVariant as FlatInAutomationsGroupKeyVariant
import io.cortexkit.alfonso.bridge.flat.InAutomationsView as FlatInAutomationsView
import io.cortexkit.alfonso.bridge.flat.InAutomationsViewVariant as FlatInAutomationsViewVariant

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class AutomationsUpReader(private val all: UpReader) {
    private val inAutomationsGroupKeySingleAutomation = FlatInAutomationsAutomationKey()
    private val inAutomationsViewGroupGroup = FlatInAutomationsGroupKey()
    private val inAutomationsViewGroupsFilter = FlatInAutomationsFilter()

    fun inAutomationsView(from: FlatInAutomationsView): ViewOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsViewVariant.Groups -> ViewOfAutomations.Groups(
            search = from.search(),
            filter = inAutomationsFilter(from.filter(inAutomationsViewGroupsFilter)),
        )
        FlatInAutomationsViewVariant.Group -> ViewOfAutomations.Group(
            group = inAutomationsGroupKey(from.group(inAutomationsViewGroupGroup)),
        )
        FlatInAutomationsViewVariant.Templates -> ViewOfAutomations.Templates(search = from.search())
        FlatInAutomationsViewVariant.Template -> ViewOfAutomations.Template(text = from.text())
        FlatInAutomationsViewVariant.Removed -> ViewOfAutomations.Removed
        else -> throw BadBytes("ViewOfAutomations $variant")
    }

    fun inAutomationsFilter(from: FlatInAutomationsFilter): FilterOfAutomations = FilterOfAutomations(
        which = inAutomationsWhich(from.which()),
        fonso = from.fonso()?.let { FonsoId(it) },
    )

    fun inAutomationsWhich(number: Int): WhichOfAutomations = WhichOfAutomations.entries[number]

    fun inAutomationsGroupKey(from: FlatInAutomationsGroupKey): GroupKeyOfAutomations = when (val variant = from.variant()) {
        FlatInAutomationsGroupKeyVariant.Persona -> GroupKeyOfAutomations.Persona(id = from.id(), `package` = from.packageIt())
        FlatInAutomationsGroupKeyVariant.Template -> GroupKeyOfAutomations.Template(template = from.template())
        FlatInAutomationsGroupKeyVariant.Single -> GroupKeyOfAutomations.Single(
            automation = inAutomationsAutomationKey(from.automation(inAutomationsGroupKeySingleAutomation)),
        )
        else -> throw BadBytes("GroupKeyOfAutomations $variant")
    }

    fun inAutomationsAutomationKey(from: FlatInAutomationsAutomationKey): AutomationKeyOfAutomations = AutomationKeyOfAutomations(
        computer = ComputerKey(from.computer()),
        id = from.id(),
    )

    fun inAutomationsAction(number: Int): ActionOfAutomations = ActionOfAutomations.entries[number]
}
