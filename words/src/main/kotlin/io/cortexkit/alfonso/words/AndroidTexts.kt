package io.cortexkit.alfonso.words

import android.content.Context
import android.content.res.Resources
import android.icu.text.DisplayContext
import android.icu.text.ListFormatter
import android.icu.text.NumberFormat
import android.icu.text.RelativeDateTimeFormatter
import android.icu.util.ULocale
import android.os.Build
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

    // The existing English does not have a comma before the conjunction.
    private val listLocale = if (locale.language == "en") Locale.UK else locale

    override fun list(items: List<String>, alternatives: Boolean): String = when {
        !alternatives -> ListFormatter.getInstance(listLocale).format(items)
        Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU ->
            ListFormatter.getInstance(listLocale, ListFormatter.Type.OR, ListFormatter.Width.WIDE).format(items)
        else -> super.list(items, alternatives)
    }

    private val compact by lazy { relativeFormatter(if (locale.language == "en") Locale.US else locale, RelativeDateTimeFormatter.Style.NARROW) }
    private val abbreviated by lazy { relativeFormatter(listLocale, RelativeDateTimeFormatter.Style.SHORT) }
    private val spelledOut by lazy { relativeFormatter(locale, RelativeDateTimeFormatter.Style.LONG) }

    override fun relative(time: Filling.Relative): String {
        val formatter = when (time.style) {
            RelativeStyle.Compact -> compact
            RelativeStyle.Abbreviated -> abbreviated
            RelativeStyle.SpelledOut -> spelledOut
        }
        val unit = when (time.unit) {
            RelativeUnit.Minute -> RelativeDateTimeFormatter.RelativeUnit.MINUTES
            RelativeUnit.Hour -> RelativeDateTimeFormatter.RelativeUnit.HOURS
            RelativeUnit.Day -> RelativeDateTimeFormatter.RelativeUnit.DAYS
        }
        val direction = if (time.upcoming) RelativeDateTimeFormatter.Direction.NEXT else RelativeDateTimeFormatter.Direction.LAST
        val formatted = formatter.format(time.count.toDouble(), direction, unit)
        if (locale.language != "en") return formatted
        // Android updates its language data independently of the app. Keep the app's English wording if it differs.
        val fallback = super.relative(time)
        return if (formatted == fallback) formatted else fallback
    }
}

private fun relativeFormatter(locale: Locale, style: RelativeDateTimeFormatter.Style): RelativeDateTimeFormatter {
    val language = ULocale.forLocale(locale)
    val numbers = NumberFormat.getInstance(language).apply { isGroupingUsed = false }
    return RelativeDateTimeFormatter.getInstance(language, numbers, style, DisplayContext.CAPITALIZATION_NONE)
}

/** Whether these texts are written from the right to the left. Every page goes that way, and the direction of the phone's own language doesn't count. */
fun isFromRight(resources: Resources): Boolean = resources.getBoolean(R.bool.is_from_right)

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
