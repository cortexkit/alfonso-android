// Made by rust/phone-mirror from the types that go down, for tests. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import com.google.flatbuffers.FlatBufferBuilder
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKey as FlatInQuotasAccountKey
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountKeyVariant as FlatInQuotasAccountKeyVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountPage as FlatInQuotasAccountPage
import io.cortexkit.alfonso.bridge.flat.InQuotasAccountRow as FlatInQuotasAccountRow
import io.cortexkit.alfonso.bridge.flat.InQuotasAge as FlatInQuotasAge
import io.cortexkit.alfonso.bridge.flat.InQuotasAgeVariant as FlatInQuotasAgeVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasAmount as FlatInQuotasAmount
import io.cortexkit.alfonso.bridge.flat.InQuotasBlocked as FlatInQuotasBlocked
import io.cortexkit.alfonso.bridge.flat.InQuotasBlockedVariant as FlatInQuotasBlockedVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasButton as FlatInQuotasButton
import io.cortexkit.alfonso.bridge.flat.InQuotasButtonVariant as FlatInQuotasButtonVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasCard as FlatInQuotasCard
import io.cortexkit.alfonso.bridge.flat.InQuotasCreditPool as FlatInQuotasCreditPool
import io.cortexkit.alfonso.bridge.flat.InQuotasLimit as FlatInQuotasLimit
import io.cortexkit.alfonso.bridge.flat.InQuotasLimitName as FlatInQuotasLimitName
import io.cortexkit.alfonso.bridge.flat.InQuotasLimitNameVariant as FlatInQuotasLimitNameVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasPage as FlatInQuotasPage
import io.cortexkit.alfonso.bridge.flat.InQuotasPageState as FlatInQuotasPageState
import io.cortexkit.alfonso.bridge.flat.InQuotasPageStateVariant as FlatInQuotasPageStateVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasPerson as FlatInQuotasPerson
import io.cortexkit.alfonso.bridge.flat.InQuotasPersonVariant as FlatInQuotasPersonVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKind as FlatInQuotasResetKind
import io.cortexkit.alfonso.bridge.flat.InQuotasResetKindVariant as FlatInQuotasResetKindVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasResetOutcome as FlatInQuotasResetOutcome
import io.cortexkit.alfonso.bridge.flat.InQuotasResetOutcomeVariant as FlatInQuotasResetOutcomeVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasResetRow as FlatInQuotasResetRow
import io.cortexkit.alfonso.bridge.flat.InQuotasSavedResets as FlatInQuotasSavedResets
import io.cortexkit.alfonso.bridge.flat.InQuotasShows as FlatInQuotasShows
import io.cortexkit.alfonso.bridge.flat.InQuotasShowsVariant as FlatInQuotasShowsVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasTile as FlatInQuotasTile
import io.cortexkit.alfonso.bridge.flat.InQuotasTogether as FlatInQuotasTogether
import io.cortexkit.alfonso.bridge.flat.InQuotasUnmeteredPool as FlatInQuotasUnmeteredPool
import io.cortexkit.alfonso.bridge.flat.InQuotasWhyNoReading as FlatInQuotasWhyNoReading
import io.cortexkit.alfonso.bridge.flat.InQuotasWhyNoReadingVariant as FlatInQuotasWhyNoReadingVariant
import io.cortexkit.alfonso.bridge.flat.InQuotasWhyStale as FlatInQuotasWhyStale
import io.cortexkit.alfonso.bridge.flat.InQuotasWhyStaleVariant as FlatInQuotasWhyStaleVariant
import io.cortexkit.alfonso.bridge.quotas.AccountKey as AccountKeyOfQuotas
import io.cortexkit.alfonso.bridge.quotas.AccountPage as AccountPageOfQuotas
import io.cortexkit.alfonso.bridge.quotas.AccountRow as AccountRowOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Age as AgeOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Amount as AmountOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Blocked as BlockedOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Button as ButtonOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Card as CardOfQuotas
import io.cortexkit.alfonso.bridge.quotas.CreditPool as CreditPoolOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Limit as LimitOfQuotas
import io.cortexkit.alfonso.bridge.quotas.LimitName as LimitNameOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Page as PageOfQuotas
import io.cortexkit.alfonso.bridge.quotas.PageState as PageStateOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Person as PersonOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetKind as ResetKindOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetOutcome as ResetOutcomeOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetRow as ResetRowOfQuotas
import io.cortexkit.alfonso.bridge.quotas.SavedResets as SavedResetsOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Shows as ShowsOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Tile as TileOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Together as TogetherOfQuotas
import io.cortexkit.alfonso.bridge.quotas.UnmeteredPool as UnmeteredPoolOfQuotas
import io.cortexkit.alfonso.bridge.quotas.WhyNoReading as WhyNoReadingOfQuotas
import io.cortexkit.alfonso.bridge.quotas.WhyStale as WhyStaleOfQuotas

/** Each function puts one value into the buffer and returns its place there. */
internal class QuotasDownWriter(private val all: DownWriter, to: FlatBufferBuilder) : Writing(to) {
    fun inQuotasPage(from: PageOfQuotas): Int {
        val state = inQuotasPageState(from.state)
        val tiles = places(from.tiles) { inQuotasTile(it) }
        val cards = places(from.cards) { inQuotasCard(it) }
        FlatInQuotasPage.startInQuotasPage(to)
        FlatInQuotasPage.addState(to, state)
        FlatInQuotasPage.addTiles(to, tiles)
        FlatInQuotasPage.addCards(to, cards)
        FlatInQuotasPage.addRefreshFailed(to, from.refreshFailed)
        FlatInQuotasPage.addUnreadable(to, from.unreadable)
        return FlatInQuotasPage.endInQuotasPage(to)
    }

    fun inQuotasPageState(from: PageStateOfQuotas): Int = when (from) {
        PageStateOfQuotas.Loading -> {
            FlatInQuotasPageState.startInQuotasPageState(to)
            FlatInQuotasPageState.addVariant(to, FlatInQuotasPageStateVariant.Loading)
            FlatInQuotasPageState.endInQuotasPageState(to)
        }
        is PageStateOfQuotas.NotOffered -> {
            val computers = places(from.computers) { text(it.text) }
            FlatInQuotasPageState.startInQuotasPageState(to)
            FlatInQuotasPageState.addVariant(to, FlatInQuotasPageStateVariant.NotOffered)
            FlatInQuotasPageState.addComputers(to, computers)
            FlatInQuotasPageState.endInQuotasPageState(to)
        }
        PageStateOfQuotas.NotRead -> {
            FlatInQuotasPageState.startInQuotasPageState(to)
            FlatInQuotasPageState.addVariant(to, FlatInQuotasPageStateVariant.NotRead)
            FlatInQuotasPageState.endInQuotasPageState(to)
        }
        PageStateOfQuotas.Nothing -> {
            FlatInQuotasPageState.startInQuotasPageState(to)
            FlatInQuotasPageState.addVariant(to, FlatInQuotasPageStateVariant.Nothing)
            FlatInQuotasPageState.endInQuotasPageState(to)
        }
        PageStateOfQuotas.Ready -> {
            FlatInQuotasPageState.startInQuotasPageState(to)
            FlatInQuotasPageState.addVariant(to, FlatInQuotasPageStateVariant.Ready)
            FlatInQuotasPageState.endInQuotasPageState(to)
        }
    }

    fun inQuotasTile(from: TileOfQuotas): Int {
        val provider = text(from.provider)
        val name = text(from.name)
        val shows = inQuotasShows(from.shows)
        FlatInQuotasTile.startInQuotasTile(to)
        FlatInQuotasTile.addProvider(to, provider)
        FlatInQuotasTile.addName(to, name)
        FlatInQuotasTile.addShows(to, shows)
        return FlatInQuotasTile.endInQuotasTile(to)
    }

    fun inQuotasShows(from: ShowsOfQuotas): Int = when (from) {
        is ShowsOfQuotas.Limit -> {
            val name = inQuotasLimitName(from.name)
            FlatInQuotasShows.startInQuotasShows(to)
            FlatInQuotasShows.addVariant(to, FlatInQuotasShowsVariant.Limit)
            FlatInQuotasShows.addName(to, name)
            FlatInQuotasShows.addLeft(to, from.left)
            FlatInQuotasShows.addTone(to, from.tone.ordinal)
            FlatInQuotasShows.endInQuotasShows(to)
        }
        ShowsOfQuotas.QuotaUnknown -> {
            FlatInQuotasShows.startInQuotasShows(to)
            FlatInQuotasShows.addVariant(to, FlatInQuotasShowsVariant.QuotaUnknown)
            FlatInQuotasShows.endInQuotasShows(to)
        }
        ShowsOfQuotas.PayAsYouGo -> {
            FlatInQuotasShows.startInQuotasShows(to)
            FlatInQuotasShows.addVariant(to, FlatInQuotasShowsVariant.PayAsYouGo)
            FlatInQuotasShows.endInQuotasShows(to)
        }
        ShowsOfQuotas.Credit -> {
            FlatInQuotasShows.startInQuotasShows(to)
            FlatInQuotasShows.addVariant(to, FlatInQuotasShowsVariant.Credit)
            FlatInQuotasShows.endInQuotasShows(to)
        }
        ShowsOfQuotas.NoReading -> {
            FlatInQuotasShows.startInQuotasShows(to)
            FlatInQuotasShows.addVariant(to, FlatInQuotasShowsVariant.NoReading)
            FlatInQuotasShows.endInQuotasShows(to)
        }
    }

    fun inQuotasLimitName(from: LimitNameOfQuotas): Int = when (from) {
        is LimitNameOfQuotas.Named -> {
            val text = text(from.text)
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Named)
            FlatInQuotasLimitName.addText(to, text)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
        is LimitNameOfQuotas.Minutes -> {
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Minutes)
            FlatInQuotasLimitName.addNumber(to, from.number)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
        is LimitNameOfQuotas.Hours -> {
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Hours)
            FlatInQuotasLimitName.addNumber(to, from.number)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
        LimitNameOfQuotas.Day -> {
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Day)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
        is LimitNameOfQuotas.Days -> {
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Days)
            FlatInQuotasLimitName.addNumber(to, from.number)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
        LimitNameOfQuotas.Week -> {
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Week)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
        LimitNameOfQuotas.Month -> {
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Month)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
        LimitNameOfQuotas.Unnamed -> {
            FlatInQuotasLimitName.startInQuotasLimitName(to)
            FlatInQuotasLimitName.addVariant(to, FlatInQuotasLimitNameVariant.Unnamed)
            FlatInQuotasLimitName.endInQuotasLimitName(to)
        }
    }

    fun inQuotasCard(from: CardOfQuotas): Int {
        val provider = text(from.provider)
        val name = text(from.name)
        val together = places(from.together) { inQuotasTogether(it) }
        val accounts = places(from.accounts) { inQuotasAccountRow(it) }
        FlatInQuotasCard.startInQuotasCard(to)
        FlatInQuotasCard.addProvider(to, provider)
        FlatInQuotasCard.addName(to, name)
        FlatInQuotasCard.addTogether(to, together)
        FlatInQuotasCard.addAccounts(to, accounts)
        FlatInQuotasCard.addKnown(to, from.known)
        FlatInQuotasCard.addKeys(to, from.keys)
        return FlatInQuotasCard.endInQuotasCard(to)
    }

    fun inQuotasTogether(from: TogetherOfQuotas): Int {
        val name = inQuotasLimitName(from.name)
        val used = fractions(from.used)
        FlatInQuotasTogether.startInQuotasTogether(to)
        FlatInQuotasTogether.addName(to, name)
        FlatInQuotasTogether.addAccounts(to, from.accounts)
        FlatInQuotasTogether.addLeft(to, from.left)
        FlatInQuotasTogether.addUsed(to, used)
        FlatInQuotasTogether.addTone(to, from.tone.ordinal)
        return FlatInQuotasTogether.endInQuotasTogether(to)
    }

    fun inQuotasAccountRow(from: AccountRowOfQuotas): Int {
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val key = inQuotasAccountKey(from.key)
        val name = from.name?.let { text(it) } ?: 0
        val person = from.person?.let { inQuotasPerson(it) } ?: 0
        val plan = from.plan?.let { text(it) } ?: 0
        val age = inQuotasAge(from.age)
        val limits = places(from.limits) { inQuotasLimit(it) }
        val unmetered = places(from.unmetered) { inQuotasUnmeteredPool(it) }
        val credit = places(from.credit) { inQuotasCreditPool(it) }
        FlatInQuotasAccountRow.startInQuotasAccountRow(to)
        FlatInQuotasAccountRow.addTrouble(to, trouble)
        FlatInQuotasAccountRow.addKey(to, key)
        FlatInQuotasAccountRow.addName(to, name)
        FlatInQuotasAccountRow.addPerson(to, person)
        FlatInQuotasAccountRow.addPlan(to, plan)
        from.point?.let { present { FlatInQuotasAccountRow.addPoint(to, it.ordinal) } }
        FlatInQuotasAccountRow.addSavedResets(to, from.savedResets)
        FlatInQuotasAccountRow.addAge(to, age)
        FlatInQuotasAccountRow.addLimits(to, limits)
        FlatInQuotasAccountRow.addUnmetered(to, unmetered)
        FlatInQuotasAccountRow.addCredit(to, credit)
        return FlatInQuotasAccountRow.endInQuotasAccountRow(to)
    }

    fun inQuotasAccountKey(from: AccountKeyOfQuotas): Int = when (from) {
        is AccountKeyOfQuotas.Shared -> {
            val provider = text(from.provider)
            val account = text(from.account)
            val person = from.person?.let { text(it) } ?: 0
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.Shared)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addAccount(to, account)
            FlatInQuotasAccountKey.addPerson(to, person)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
        is AccountKeyOfQuotas.SameKey -> {
            val provider = text(from.provider)
            val key = text(from.key)
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.SameKey)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addKey(to, key)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
        is AccountKeyOfQuotas.Own -> {
            val computer = text(from.computer.text)
            val provider = text(from.provider)
            val ownAccount = from.account?.let { text(it) } ?: 0
            val person = from.person?.let { text(it) } ?: 0
            val signIn = from.signIn?.let { text(it) } ?: 0
            FlatInQuotasAccountKey.startInQuotasAccountKey(to)
            FlatInQuotasAccountKey.addVariant(to, FlatInQuotasAccountKeyVariant.Own)
            FlatInQuotasAccountKey.addComputer(to, computer)
            FlatInQuotasAccountKey.addProvider(to, provider)
            FlatInQuotasAccountKey.addOwnAccount(to, ownAccount)
            FlatInQuotasAccountKey.addPerson(to, person)
            FlatInQuotasAccountKey.addSignIn(to, signIn)
            FlatInQuotasAccountKey.addNumber(to, from.number)
            FlatInQuotasAccountKey.endInQuotasAccountKey(to)
        }
    }

    fun inQuotasPerson(from: PersonOfQuotas): Int = when (from) {
        is PersonOfQuotas.Known -> {
            val text = text(from.text)
            FlatInQuotasPerson.startInQuotasPerson(to)
            FlatInQuotasPerson.addVariant(to, FlatInQuotasPersonVariant.Known)
            FlatInQuotasPerson.addText(to, text)
            FlatInQuotasPerson.endInQuotasPerson(to)
        }
        PersonOfQuotas.NotKnown -> {
            FlatInQuotasPerson.startInQuotasPerson(to)
            FlatInQuotasPerson.addVariant(to, FlatInQuotasPersonVariant.NotKnown)
            FlatInQuotasPerson.endInQuotasPerson(to)
        }
    }

    fun inQuotasAge(from: AgeOfQuotas): Int = when (from) {
        AgeOfQuotas.Fresh -> {
            FlatInQuotasAge.startInQuotasAge(to)
            FlatInQuotasAge.addVariant(to, FlatInQuotasAgeVariant.Fresh)
            FlatInQuotasAge.endInQuotasAge(to)
        }
        is AgeOfQuotas.Stale -> {
            val why = from.why?.let { inQuotasWhyStale(it) } ?: 0
            FlatInQuotasAge.startInQuotasAge(to)
            FlatInQuotasAge.addVariant(to, FlatInQuotasAgeVariant.Stale)
            from.readAt?.let { present { FlatInQuotasAge.addReadAt(to, it) } }
            from.since?.let { present { FlatInQuotasAge.addSince(to, it) } }
            FlatInQuotasAge.addWhy(to, why)
            FlatInQuotasAge.endInQuotasAge(to)
        }
        is AgeOfQuotas.Old -> {
            FlatInQuotasAge.startInQuotasAge(to)
            FlatInQuotasAge.addVariant(to, FlatInQuotasAgeVariant.Old)
            from.readAt?.let { present { FlatInQuotasAge.addReadAt(to, it) } }
            FlatInQuotasAge.endInQuotasAge(to)
        }
        is AgeOfQuotas.NoReading -> {
            val whyNoReading = inQuotasWhyNoReading(from.whyNoReading)
            FlatInQuotasAge.startInQuotasAge(to)
            FlatInQuotasAge.addVariant(to, FlatInQuotasAgeVariant.NoReading)
            FlatInQuotasAge.addWhyNoReading(to, whyNoReading)
            FlatInQuotasAge.endInQuotasAge(to)
        }
    }

    fun inQuotasWhyStale(from: WhyStaleOfQuotas): Int = when (from) {
        WhyStaleOfQuotas.ProviderSilent -> {
            FlatInQuotasWhyStale.startInQuotasWhyStale(to)
            FlatInQuotasWhyStale.addVariant(to, FlatInQuotasWhyStaleVariant.ProviderSilent)
            FlatInQuotasWhyStale.endInQuotasWhyStale(to)
        }
        WhyStaleOfQuotas.SignInRefused -> {
            FlatInQuotasWhyStale.startInQuotasWhyStale(to)
            FlatInQuotasWhyStale.addVariant(to, FlatInQuotasWhyStaleVariant.SignInRefused)
            FlatInQuotasWhyStale.endInQuotasWhyStale(to)
        }
        WhyStaleOfQuotas.ProviderLimits -> {
            FlatInQuotasWhyStale.startInQuotasWhyStale(to)
            FlatInQuotasWhyStale.addVariant(to, FlatInQuotasWhyStaleVariant.ProviderLimits)
            FlatInQuotasWhyStale.endInQuotasWhyStale(to)
        }
        is WhyStaleOfQuotas.Other -> {
            val word = text(from.word)
            FlatInQuotasWhyStale.startInQuotasWhyStale(to)
            FlatInQuotasWhyStale.addVariant(to, FlatInQuotasWhyStaleVariant.Other)
            FlatInQuotasWhyStale.addWord(to, word)
            FlatInQuotasWhyStale.endInQuotasWhyStale(to)
        }
    }

    fun inQuotasWhyNoReading(from: WhyNoReadingOfQuotas): Int = when (from) {
        WhyNoReadingOfQuotas.NoSignIn -> {
            FlatInQuotasWhyNoReading.startInQuotasWhyNoReading(to)
            FlatInQuotasWhyNoReading.addVariant(to, FlatInQuotasWhyNoReadingVariant.NoSignIn)
            FlatInQuotasWhyNoReading.endInQuotasWhyNoReading(to)
        }
        WhyNoReadingOfQuotas.NoQuota -> {
            FlatInQuotasWhyNoReading.startInQuotasWhyNoReading(to)
            FlatInQuotasWhyNoReading.addVariant(to, FlatInQuotasWhyNoReadingVariant.NoQuota)
            FlatInQuotasWhyNoReading.endInQuotasWhyNoReading(to)
        }
        WhyNoReadingOfQuotas.SignInRefused -> {
            FlatInQuotasWhyNoReading.startInQuotasWhyNoReading(to)
            FlatInQuotasWhyNoReading.addVariant(to, FlatInQuotasWhyNoReadingVariant.SignInRefused)
            FlatInQuotasWhyNoReading.endInQuotasWhyNoReading(to)
        }
        WhyNoReadingOfQuotas.SignInBroken -> {
            FlatInQuotasWhyNoReading.startInQuotasWhyNoReading(to)
            FlatInQuotasWhyNoReading.addVariant(to, FlatInQuotasWhyNoReadingVariant.SignInBroken)
            FlatInQuotasWhyNoReading.endInQuotasWhyNoReading(to)
        }
        is WhyNoReadingOfQuotas.Says -> {
            val text = text(from.text)
            FlatInQuotasWhyNoReading.startInQuotasWhyNoReading(to)
            FlatInQuotasWhyNoReading.addVariant(to, FlatInQuotasWhyNoReadingVariant.Says)
            FlatInQuotasWhyNoReading.addText(to, text)
            FlatInQuotasWhyNoReading.endInQuotasWhyNoReading(to)
        }
        is WhyNoReadingOfQuotas.Other -> {
            val word = text(from.word)
            FlatInQuotasWhyNoReading.startInQuotasWhyNoReading(to)
            FlatInQuotasWhyNoReading.addVariant(to, FlatInQuotasWhyNoReadingVariant.Other)
            FlatInQuotasWhyNoReading.addWord(to, word)
            FlatInQuotasWhyNoReading.endInQuotasWhyNoReading(to)
        }
    }

    fun inQuotasLimit(from: LimitOfQuotas): Int {
        val id = text(from.id)
        val name = inQuotasLimitName(from.name)
        FlatInQuotasLimit.startInQuotasLimit(to)
        FlatInQuotasLimit.addId(to, id)
        FlatInQuotasLimit.addName(to, name)
        FlatInQuotasLimit.addUsedPercent(to, from.usedPercent)
        FlatInQuotasLimit.addTone(to, from.tone.ordinal)
        from.resetsAt?.let { present { FlatInQuotasLimit.addResetsAt(to, it) } }
        return FlatInQuotasLimit.endInQuotasLimit(to)
    }

    fun inQuotasUnmeteredPool(from: UnmeteredPoolOfQuotas): Int {
        val id = text(from.id)
        val title = from.title?.let { text(it) } ?: 0
        FlatInQuotasUnmeteredPool.startInQuotasUnmeteredPool(to)
        FlatInQuotasUnmeteredPool.addId(to, id)
        FlatInQuotasUnmeteredPool.addTitle(to, title)
        FlatInQuotasUnmeteredPool.addCharge(to, from.charge.ordinal)
        return FlatInQuotasUnmeteredPool.endInQuotasUnmeteredPool(to)
    }

    fun inQuotasCreditPool(from: CreditPoolOfQuotas): Int {
        val id = text(from.id)
        val label = text(from.label)
        val remaining = from.remaining?.let { inQuotasAmount(it) } ?: 0
        val total = from.total?.let { inQuotasAmount(it) } ?: 0
        FlatInQuotasCreditPool.startInQuotasCreditPool(to)
        FlatInQuotasCreditPool.addId(to, id)
        FlatInQuotasCreditPool.addLabel(to, label)
        from.funding?.let { present { FlatInQuotasCreditPool.addFunding(to, it.ordinal) } }
        FlatInQuotasCreditPool.addRemaining(to, remaining)
        FlatInQuotasCreditPool.addTotal(to, total)
        from.used?.let { present { FlatInQuotasCreditPool.addUsed(to, it) } }
        FlatInQuotasCreditPool.addIsEmpty(to, from.isEmpty)
        from.expiresAt?.let { present { FlatInQuotasCreditPool.addExpiresAt(to, it) } }
        from.resetsAt?.let { present { FlatInQuotasCreditPool.addResetsAt(to, it) } }
        return FlatInQuotasCreditPool.endInQuotasCreditPool(to)
    }

    fun inQuotasAmount(from: AmountOfQuotas): Int {
        val unit = text(from.unit)
        FlatInQuotasAmount.startInQuotasAmount(to)
        FlatInQuotasAmount.addMinor(to, from.minor)
        FlatInQuotasAmount.addExponent(to, from.exponent)
        FlatInQuotasAmount.addUnit(to, unit)
        return FlatInQuotasAmount.endInQuotasAmount(to)
    }

    fun inQuotasAccountPage(from: AccountPageOfQuotas): Int {
        val provider = text(from.provider)
        val providerName = text(from.providerName)
        val row = inQuotasAccountRow(from.row)
        val organisation = from.organisation?.let { text(it) } ?: 0
        val readBy = text(from.readBy.text)
        val computers = places(from.computers) { text(it.text) }
        val resets = from.resets?.let { inQuotasSavedResets(it) } ?: 0
        FlatInQuotasAccountPage.startInQuotasAccountPage(to)
        FlatInQuotasAccountPage.addStanding(to, from.standing.ordinal)
        FlatInQuotasAccountPage.addProvider(to, provider)
        FlatInQuotasAccountPage.addProviderName(to, providerName)
        FlatInQuotasAccountPage.addRow(to, row)
        FlatInQuotasAccountPage.addOrganisation(to, organisation)
        FlatInQuotasAccountPage.addReadBy(to, readBy)
        from.readAt?.let { present { FlatInQuotasAccountPage.addReadAt(to, it) } }
        FlatInQuotasAccountPage.addComputers(to, computers)
        FlatInQuotasAccountPage.addResets(to, resets)
        return FlatInQuotasAccountPage.endInQuotasAccountPage(to)
    }

    fun inQuotasSavedResets(from: SavedResetsOfQuotas): Int {
        val expiries = numbers(from.expiries)
        val rows = places(from.rows) { inQuotasResetRow(it) }
        FlatInQuotasSavedResets.startInQuotasSavedResets(to)
        FlatInQuotasSavedResets.addAvailable(to, from.available)
        FlatInQuotasSavedResets.addExpiries(to, expiries)
        FlatInQuotasSavedResets.addRows(to, rows)
        FlatInQuotasSavedResets.addByItself(to, from.byItself.ordinal)
        return FlatInQuotasSavedResets.endInQuotasSavedResets(to)
    }

    fun inQuotasResetRow(from: ResetRowOfQuotas): Int {
        val trouble = from.trouble?.let { all.causes.inCausesTrouble(it) } ?: 0
        val kind = from.kind?.let { inQuotasResetKind(it) } ?: 0
        val button = from.button?.let { inQuotasButton(it) } ?: 0
        val outcome = from.outcome?.let { inQuotasResetOutcome(it) } ?: 0
        FlatInQuotasResetRow.startInQuotasResetRow(to)
        FlatInQuotasResetRow.addTrouble(to, trouble)
        FlatInQuotasResetRow.addKind(to, kind)
        FlatInQuotasResetRow.addAvailable(to, from.available)
        from.expiresAt?.let { present { FlatInQuotasResetRow.addExpiresAt(to, it) } }
        FlatInQuotasResetRow.addButton(to, button)
        FlatInQuotasResetRow.addOutcome(to, outcome)
        return FlatInQuotasResetRow.endInQuotasResetRow(to)
    }

    fun inQuotasResetKind(from: ResetKindOfQuotas): Int = when (from) {
        ResetKindOfQuotas.Session -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Session)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.Weekly -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Weekly)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.Full -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Full)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        ResetKindOfQuotas.ModelWeekly -> {
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.ModelWeekly)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
        is ResetKindOfQuotas.Other -> {
            val word = text(from.word)
            FlatInQuotasResetKind.startInQuotasResetKind(to)
            FlatInQuotasResetKind.addVariant(to, FlatInQuotasResetKindVariant.Other)
            FlatInQuotasResetKind.addWord(to, word)
            FlatInQuotasResetKind.endInQuotasResetKind(to)
        }
    }

    fun inQuotasButton(from: ButtonOfQuotas): Int = when (from) {
        ButtonOfQuotas.Hold -> {
            FlatInQuotasButton.startInQuotasButton(to)
            FlatInQuotasButton.addVariant(to, FlatInQuotasButtonVariant.Hold)
            FlatInQuotasButton.endInQuotasButton(to)
        }
        ButtonOfQuotas.Working -> {
            FlatInQuotasButton.startInQuotasButton(to)
            FlatInQuotasButton.addVariant(to, FlatInQuotasButtonVariant.Working)
            FlatInQuotasButton.endInQuotasButton(to)
        }
        is ButtonOfQuotas.HoldAgain -> {
            val computer = text(from.computer.text)
            FlatInQuotasButton.startInQuotasButton(to)
            FlatInQuotasButton.addVariant(to, FlatInQuotasButtonVariant.HoldAgain)
            FlatInQuotasButton.addComputer(to, computer)
            FlatInQuotasButton.endInQuotasButton(to)
        }
        is ButtonOfQuotas.Blocked -> {
            val blocked = inQuotasBlocked(from.blocked)
            FlatInQuotasButton.startInQuotasButton(to)
            FlatInQuotasButton.addVariant(to, FlatInQuotasButtonVariant.Blocked)
            FlatInQuotasButton.addBlocked(to, blocked)
            FlatInQuotasButton.endInQuotasButton(to)
        }
    }

    fun inQuotasBlocked(from: BlockedOfQuotas): Int = when (from) {
        BlockedOfQuotas.ByAnother -> {
            FlatInQuotasBlocked.startInQuotasBlocked(to)
            FlatInQuotasBlocked.addVariant(to, FlatInQuotasBlockedVariant.ByAnother)
            FlatInQuotasBlocked.endInQuotasBlocked(to)
        }
        is BlockedOfQuotas.Until -> {
            FlatInQuotasBlocked.startInQuotasBlocked(to)
            FlatInQuotasBlocked.addVariant(to, FlatInQuotasBlockedVariant.Until)
            FlatInQuotasBlocked.addAt(to, from.at)
            FlatInQuotasBlocked.endInQuotasBlocked(to)
        }
    }

    fun inQuotasResetOutcome(from: ResetOutcomeOfQuotas): Int = when (from) {
        ResetOutcomeOfQuotas.Reset -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.Reset)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        is ResetOutcomeOfQuotas.AnEarlierOne -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.AnEarlierOne)
            FlatInQuotasResetOutcome.addRedeemedAt(to, from.redeemedAt)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.NobodyKnows -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.NobodyKnows)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.NoneLeft -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.NoneLeft)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.NothingToReset -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.NothingToReset)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.NotUnderstood -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.NotUnderstood)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        is ResetOutcomeOfQuotas.RecentlyReset -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.RecentlyReset)
            from.lastResetAt?.let { present { FlatInQuotasResetOutcome.addLastResetAt(to, it) } }
            from.cooldownUntil?.let { present { FlatInQuotasResetOutcome.addCooldownUntil(to, it) } }
            from.againAt?.let { present { FlatInQuotasResetOutcome.addAgainAt(to, it) } }
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        is ResetOutcomeOfQuotas.ProviderRefused -> {
            val said = from.said?.let { text(it) } ?: 0
            val result = from.result?.let { text(it) } ?: 0
            val reason = from.reason?.let { text(it) } ?: 0
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.ProviderRefused)
            FlatInQuotasResetOutcome.addWhy(to, from.why.ordinal)
            FlatInQuotasResetOutcome.addSaid(to, said)
            FlatInQuotasResetOutcome.addResult(to, result)
            FlatInQuotasResetOutcome.addReason(to, reason)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.ProviderSilent -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.ProviderSilent)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.Forbidden -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.Forbidden)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.AccountGone -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.AccountGone)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.PersonNeeded -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.PersonNeeded)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.ProviderNotSupported -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.ProviderNotSupported)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.RequestRefused -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.RequestRefused)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        is ResetOutcomeOfQuotas.Refused -> {
            val code = text(from.code)
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.Refused)
            FlatInQuotasResetOutcome.addCode(to, code)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.NotReached -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.NotReached)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        is ResetOutcomeOfQuotas.NotStored -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.NotStored)
            FlatInQuotasResetOutcome.addIsFull(to, from.isFull)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
        ResetOutcomeOfQuotas.NotConfirmed -> {
            FlatInQuotasResetOutcome.startInQuotasResetOutcome(to)
            FlatInQuotasResetOutcome.addVariant(to, FlatInQuotasResetOutcomeVariant.NotConfirmed)
            FlatInQuotasResetOutcome.endInQuotasResetOutcome(to)
        }
    }
}
