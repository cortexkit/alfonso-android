// Made by rust/phone-mirror from the types that come up, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.call.CameraTrouble as CameraTroubleOfCall
import io.cortexkit.alfonso.bridge.call.Hindrance as HindranceOfCall
import io.cortexkit.alfonso.bridge.call.Side as SideOfCall

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class CallUpReader(private val all: UpReader) {

    fun inCallCameraTrouble(number: Int): CameraTroubleOfCall = CameraTroubleOfCall.entries[number]

    fun inCallSide(number: Int): SideOfCall = SideOfCall.entries[number]

    fun inCallHindrance(number: Int): HindranceOfCall = HindranceOfCall.entries[number]
}
