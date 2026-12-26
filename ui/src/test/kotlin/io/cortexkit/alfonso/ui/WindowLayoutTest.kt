package io.cortexkit.alfonso.ui

import androidx.compose.ui.unit.dp
import org.junit.Assert.assertEquals
import org.junit.Test

class WindowLayoutTest {
    @Test fun `both dimensions have to fit a desk`() {
        assertEquals(WindowLayout.Phone, windowLayout(719.dp, 900.dp))
        assertEquals(WindowLayout.Phone, windowLayout(1340.dp, 479.dp))
        assertEquals(WindowLayout.Desk(340.dp, false), windowLayout(720.dp, 480.dp))
    }

    @Test fun `the waiting column and the wider board have separate breakpoints`() {
        assertEquals(WindowLayout.Desk(340.dp, false), windowLayout(999.dp, 900.dp))
        assertEquals(WindowLayout.Desk(340.dp, true), windowLayout(1000.dp, 900.dp))
        assertEquals(WindowLayout.Desk(340.dp, true), windowLayout(1099.dp, 900.dp))
        assertEquals(WindowLayout.Desk(360.dp, true), windowLayout(1100.dp, 900.dp))
    }
}
