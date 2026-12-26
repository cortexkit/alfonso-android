package io.cortexkit.alfonso.words

import android.content.Context
import android.content.res.Resources
import android.text.format.DateFormat
import java.math.BigDecimal
import java.text.DecimalFormat
import java.text.DecimalFormatSymbols
import java.time.ZoneId
import java.util.Locale

// The only file of this module that needs a phone.

/** The texts in the language of these resources. To be made anew when the person changes the language. */
fun textsOf(resources: Resources): Texts = object : Texts() {
    private val locale = resources.configuration.locales[0]
    override val languageLocale get() = locale

    override fun string(resource: Int) = resources.getString(resource)
    override fun plural(resource: Int, count: Int) = resources.getQuantityString(resource, count)
    override fun decimal(number: Double) = decimalIn(locale, number)
    override fun amount(amount: BigDecimal) = amountIn(locale, amount)
}

/** The clock as the person has set it. To be made anew when Android says that the time zone, the language or the form of the time has changed. */
fun clockOf(context: Context): Clock {
    val locale = context.resources.configuration.locales[0]
    val hours = if (DateFormat.is24HourFormat(context)) "H" else "h"
    return Clock(ZoneId.systemDefault(), locale) { parts -> DateFormat.getBestDateTimePattern(locale, parts.replace("j", hours)) }
}

/** No mark between the thousands: a person has to be able to type the same number again. */
internal fun decimalIn(locale: Locale, number: Double): String =
    DecimalFormat("0.######", DecimalFormatSymbols.getInstance(locale)).format(number)

/** Money is only read here and never typed again, so it has the mark between the thousands. */
internal fun amountIn(locale: Locale, amount: BigDecimal): String = DecimalFormat("#,##0", DecimalFormatSymbols.getInstance(locale)).run {
    minimumFractionDigits = amount.scale()
    maximumFractionDigits = amount.scale()
    format(amount)
}
