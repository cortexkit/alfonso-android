// Made by rust/phone-mirror from the types that go down. To change it, change the type there and run scripts/mirror.sh.
package io.cortexkit.alfonso.bridge.bytes

import io.cortexkit.alfonso.bridge.ComputerKey
import io.cortexkit.alfonso.bridge.flat.InCausesTrouble as FlatInCausesTrouble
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
import io.cortexkit.alfonso.bridge.quotas.Charge as ChargeOfQuotas
import io.cortexkit.alfonso.bridge.quotas.CreditPool as CreditPoolOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Funding as FundingOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Limit as LimitOfQuotas
import io.cortexkit.alfonso.bridge.quotas.LimitName as LimitNameOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Page as PageOfQuotas
import io.cortexkit.alfonso.bridge.quotas.PageState as PageStateOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Person as PersonOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ProviderRefusal as ProviderRefusalOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetKind as ResetKindOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetOutcome as ResetOutcomeOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetRow as ResetRowOfQuotas
import io.cortexkit.alfonso.bridge.quotas.ResetUse as ResetUseOfQuotas
import io.cortexkit.alfonso.bridge.quotas.SavedResets as SavedResetsOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Shows as ShowsOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Standing as StandingOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Tile as TileOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Together as TogetherOfQuotas
import io.cortexkit.alfonso.bridge.quotas.Tone as ToneOfQuotas
import io.cortexkit.alfonso.bridge.quotas.UnmeteredPool as UnmeteredPoolOfQuotas
import io.cortexkit.alfonso.bridge.quotas.WhyNoReading as WhyNoReadingOfQuotas
import io.cortexkit.alfonso.bridge.quotas.WhyStale as WhyStaleOfQuotas

/**
 * It keeps the accessors of the generated code, one for each place that needs one, instead of making a new one for each row. So
 * only one thread may use it. Only a type that can hold itself gets a new one each time.
 */
internal class QuotasReader(private val all: DownReader) {
    private val inQuotasAccountPageResets = FlatInQuotasSavedResets()
    private val inQuotasAccountPageRow = FlatInQuotasAccountRow()
    private val inQuotasAccountRowAge = FlatInQuotasAge()
    private val inQuotasAccountRowCredit = FlatInQuotasCreditPool()
    private val inQuotasAccountRowKey = FlatInQuotasAccountKey()
    private val inQuotasAccountRowLimits = FlatInQuotasLimit()
    private val inQuotasAccountRowPerson = FlatInQuotasPerson()
    private val inQuotasAccountRowTrouble = FlatInCausesTrouble()
    private val inQuotasAccountRowUnmetered = FlatInQuotasUnmeteredPool()
    private val inQuotasAgeNoReadingWhyNoReading = FlatInQuotasWhyNoReading()
    private val inQuotasAgeStaleWhy = FlatInQuotasWhyStale()
    private val inQuotasButtonBlockedBlocked = FlatInQuotasBlocked()
    private val inQuotasCardAccounts = FlatInQuotasAccountRow()
    private val inQuotasCardTogether = FlatInQuotasTogether()
    private val inQuotasCreditPoolRemaining = FlatInQuotasAmount()
    private val inQuotasCreditPoolTotal = FlatInQuotasAmount()
    private val inQuotasLimitName = FlatInQuotasLimitName()
    private val inQuotasPageCards = FlatInQuotasCard()
    private val inQuotasPageState = FlatInQuotasPageState()
    private val inQuotasPageTiles = FlatInQuotasTile()
    private val inQuotasResetRowButton = FlatInQuotasButton()
    private val inQuotasResetRowKind = FlatInQuotasResetKind()
    private val inQuotasResetRowOutcome = FlatInQuotasResetOutcome()
    private val inQuotasResetRowTrouble = FlatInCausesTrouble()
    private val inQuotasSavedResetsRows = FlatInQuotasResetRow()
    private val inQuotasShowsLimitName = FlatInQuotasLimitName()
    private val inQuotasTileShows = FlatInQuotasShows()
    private val inQuotasTogetherName = FlatInQuotasLimitName()

    fun inQuotasPage(from: FlatInQuotasPage): PageOfQuotas = PageOfQuotas(
        state = inQuotasPageState(from.state(inQuotasPageState)),
        tiles = list(from.tilesLength()) { inQuotasTile(from.tiles(inQuotasPageTiles, it)) },
        cards = list(from.cardsLength()) { inQuotasCard(from.cards(inQuotasPageCards, it)) },
        refreshFailed = from.refreshFailed(),
        unreadable = from.unreadable(),
    )

    fun inQuotasPageState(from: FlatInQuotasPageState): PageStateOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasPageStateVariant.Loading -> PageStateOfQuotas.Loading
        FlatInQuotasPageStateVariant.NotOffered -> PageStateOfQuotas.NotOffered(
            computers = list(from.computersLength()) { ComputerKey(from.computers(it)) },
        )
        FlatInQuotasPageStateVariant.NotRead -> PageStateOfQuotas.NotRead
        FlatInQuotasPageStateVariant.Nothing -> PageStateOfQuotas.Nothing
        FlatInQuotasPageStateVariant.Ready -> PageStateOfQuotas.Ready
        else -> throw BadBytes("PageStateOfQuotas $variant")
    }

    fun inQuotasTile(from: FlatInQuotasTile): TileOfQuotas = TileOfQuotas(
        provider = from.provider(),
        name = from.name(),
        shows = inQuotasShows(from.shows(inQuotasTileShows)),
    )

    fun inQuotasShows(from: FlatInQuotasShows): ShowsOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasShowsVariant.Limit -> ShowsOfQuotas.Limit(
            name = inQuotasLimitName(from.name(inQuotasShowsLimitName)),
            left = from.left(),
            tone = inQuotasTone(from.tone()),
        )
        FlatInQuotasShowsVariant.QuotaUnknown -> ShowsOfQuotas.QuotaUnknown
        FlatInQuotasShowsVariant.PayAsYouGo -> ShowsOfQuotas.PayAsYouGo
        FlatInQuotasShowsVariant.Credit -> ShowsOfQuotas.Credit
        FlatInQuotasShowsVariant.NoReading -> ShowsOfQuotas.NoReading
        else -> throw BadBytes("ShowsOfQuotas $variant")
    }

    fun inQuotasLimitName(from: FlatInQuotasLimitName): LimitNameOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasLimitNameVariant.Named -> LimitNameOfQuotas.Named(text = from.text())
        FlatInQuotasLimitNameVariant.Minutes -> LimitNameOfQuotas.Minutes(number = from.number())
        FlatInQuotasLimitNameVariant.Hours -> LimitNameOfQuotas.Hours(number = from.number())
        FlatInQuotasLimitNameVariant.Day -> LimitNameOfQuotas.Day
        FlatInQuotasLimitNameVariant.Days -> LimitNameOfQuotas.Days(number = from.number())
        FlatInQuotasLimitNameVariant.Week -> LimitNameOfQuotas.Week
        FlatInQuotasLimitNameVariant.Month -> LimitNameOfQuotas.Month
        FlatInQuotasLimitNameVariant.Unnamed -> LimitNameOfQuotas.Unnamed
        else -> throw BadBytes("LimitNameOfQuotas $variant")
    }

    fun inQuotasTone(number: Int): ToneOfQuotas = ToneOfQuotas.entries[number]

    fun inQuotasCard(from: FlatInQuotasCard): CardOfQuotas = CardOfQuotas(
        provider = from.provider(),
        name = from.name(),
        together = list(from.togetherLength()) { inQuotasTogether(from.together(inQuotasCardTogether, it)) },
        accounts = list(from.accountsLength()) { inQuotasAccountRow(from.accounts(inQuotasCardAccounts, it)) },
        known = from.known(),
        keys = from.keys(),
    )

    fun inQuotasTogether(from: FlatInQuotasTogether): TogetherOfQuotas = TogetherOfQuotas(
        name = inQuotasLimitName(from.name(inQuotasTogetherName)),
        accounts = from.accounts(),
        left = from.left(),
        used = list(from.usedLength()) { from.used(it) },
        tone = inQuotasTone(from.tone()),
    )

    fun inQuotasAccountRow(from: FlatInQuotasAccountRow): AccountRowOfQuotas = AccountRowOfQuotas(
        trouble = from.trouble(inQuotasAccountRowTrouble)?.let { all.causes.inCausesTrouble(it) },
        key = inQuotasAccountKey(from.key(inQuotasAccountRowKey)),
        name = from.name(),
        person = from.person(inQuotasAccountRowPerson)?.let { inQuotasPerson(it) },
        plan = from.plan(),
        point = if (from.hasPoint()) inQuotasTone(from.point()) else null,
        savedResets = from.savedResets(),
        age = inQuotasAge(from.age(inQuotasAccountRowAge)),
        limits = list(from.limitsLength()) { inQuotasLimit(from.limits(inQuotasAccountRowLimits, it)) },
        unmetered = list(from.unmeteredLength()) { inQuotasUnmeteredPool(from.unmetered(inQuotasAccountRowUnmetered, it)) },
        credit = list(from.creditLength()) { inQuotasCreditPool(from.credit(inQuotasAccountRowCredit, it)) },
    )

    fun inQuotasAccountKey(from: FlatInQuotasAccountKey): AccountKeyOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasAccountKeyVariant.Shared -> AccountKeyOfQuotas.Shared(
            provider = from.provider(),
            account = from.account(),
            person = from.person(),
        )
        FlatInQuotasAccountKeyVariant.SameKey -> AccountKeyOfQuotas.SameKey(provider = from.provider(), key = from.key())
        FlatInQuotasAccountKeyVariant.Own -> AccountKeyOfQuotas.Own(
            computer = ComputerKey(from.computer()),
            provider = from.provider(),
            account = from.ownAccount(),
            person = from.person(),
            signIn = from.signIn(),
            number = from.number(),
        )
        else -> throw BadBytes("AccountKeyOfQuotas $variant")
    }

    fun inQuotasPerson(from: FlatInQuotasPerson): PersonOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasPersonVariant.Known -> PersonOfQuotas.Known(text = from.text())
        FlatInQuotasPersonVariant.NotKnown -> PersonOfQuotas.NotKnown
        else -> throw BadBytes("PersonOfQuotas $variant")
    }

    fun inQuotasAge(from: FlatInQuotasAge): AgeOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasAgeVariant.Fresh -> AgeOfQuotas.Fresh
        FlatInQuotasAgeVariant.Stale -> AgeOfQuotas.Stale(
            readAt = if (from.hasReadAt()) from.readAt() else null,
            since = if (from.hasSince()) from.since() else null,
            why = from.why(inQuotasAgeStaleWhy)?.let { inQuotasWhyStale(it) },
        )
        FlatInQuotasAgeVariant.Old -> AgeOfQuotas.Old(readAt = if (from.hasReadAt()) from.readAt() else null)
        FlatInQuotasAgeVariant.NoReading -> AgeOfQuotas.NoReading(
            whyNoReading = inQuotasWhyNoReading(from.whyNoReading(inQuotasAgeNoReadingWhyNoReading)),
        )
        else -> throw BadBytes("AgeOfQuotas $variant")
    }

    fun inQuotasWhyStale(from: FlatInQuotasWhyStale): WhyStaleOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasWhyStaleVariant.ProviderSilent -> WhyStaleOfQuotas.ProviderSilent
        FlatInQuotasWhyStaleVariant.SignInRefused -> WhyStaleOfQuotas.SignInRefused
        FlatInQuotasWhyStaleVariant.ProviderLimits -> WhyStaleOfQuotas.ProviderLimits
        FlatInQuotasWhyStaleVariant.Other -> WhyStaleOfQuotas.Other(word = from.word())
        else -> throw BadBytes("WhyStaleOfQuotas $variant")
    }

    fun inQuotasWhyNoReading(from: FlatInQuotasWhyNoReading): WhyNoReadingOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasWhyNoReadingVariant.NoSignIn -> WhyNoReadingOfQuotas.NoSignIn
        FlatInQuotasWhyNoReadingVariant.NoQuota -> WhyNoReadingOfQuotas.NoQuota
        FlatInQuotasWhyNoReadingVariant.SignInRefused -> WhyNoReadingOfQuotas.SignInRefused
        FlatInQuotasWhyNoReadingVariant.SignInBroken -> WhyNoReadingOfQuotas.SignInBroken
        FlatInQuotasWhyNoReadingVariant.Says -> WhyNoReadingOfQuotas.Says(text = from.text())
        FlatInQuotasWhyNoReadingVariant.Other -> WhyNoReadingOfQuotas.Other(word = from.word())
        else -> throw BadBytes("WhyNoReadingOfQuotas $variant")
    }

    fun inQuotasLimit(from: FlatInQuotasLimit): LimitOfQuotas = LimitOfQuotas(
        id = from.id(),
        name = inQuotasLimitName(from.name(inQuotasLimitName)),
        usedPercent = from.usedPercent(),
        tone = inQuotasTone(from.tone()),
        resetsAt = if (from.hasResetsAt()) from.resetsAt() else null,
    )

    fun inQuotasUnmeteredPool(from: FlatInQuotasUnmeteredPool): UnmeteredPoolOfQuotas = UnmeteredPoolOfQuotas(
        id = from.id(),
        title = from.title(),
        charge = inQuotasCharge(from.charge()),
    )

    fun inQuotasCharge(number: Int): ChargeOfQuotas = ChargeOfQuotas.entries[number]

    fun inQuotasCreditPool(from: FlatInQuotasCreditPool): CreditPoolOfQuotas = CreditPoolOfQuotas(
        id = from.id(),
        label = from.label(),
        funding = if (from.hasFunding()) inQuotasFunding(from.funding()) else null,
        remaining = from.remaining(inQuotasCreditPoolRemaining)?.let { inQuotasAmount(it) },
        total = from.total(inQuotasCreditPoolTotal)?.let { inQuotasAmount(it) },
        used = if (from.hasUsed()) from.used() else null,
        isEmpty = from.isEmpty(),
        expiresAt = if (from.hasExpiresAt()) from.expiresAt() else null,
        resetsAt = if (from.hasResetsAt()) from.resetsAt() else null,
    )

    fun inQuotasFunding(number: Int): FundingOfQuotas = FundingOfQuotas.entries[number]

    fun inQuotasAmount(from: FlatInQuotasAmount): AmountOfQuotas = AmountOfQuotas(
        minor = from.minor(),
        exponent = from.exponent(),
        unit = from.unit(),
    )

    fun inQuotasAccountPage(from: FlatInQuotasAccountPage): AccountPageOfQuotas = AccountPageOfQuotas(
        standing = inQuotasStanding(from.standing()),
        provider = from.provider(),
        providerName = from.providerName(),
        row = inQuotasAccountRow(from.row(inQuotasAccountPageRow)),
        organisation = from.organisation(),
        readBy = ComputerKey(from.readBy()),
        readAt = if (from.hasReadAt()) from.readAt() else null,
        computers = list(from.computersLength()) { ComputerKey(from.computers(it)) },
        resets = from.resets(inQuotasAccountPageResets)?.let { inQuotasSavedResets(it) },
    )

    fun inQuotasStanding(number: Int): StandingOfQuotas = StandingOfQuotas.entries[number]

    fun inQuotasSavedResets(from: FlatInQuotasSavedResets): SavedResetsOfQuotas = SavedResetsOfQuotas(
        available = from.available(),
        expiries = list(from.expiriesLength()) { from.expiries(it) },
        rows = list(from.rowsLength()) { inQuotasResetRow(from.rows(inQuotasSavedResetsRows, it)) },
        byItself = inQuotasResetUse(from.byItself()),
    )

    fun inQuotasResetRow(from: FlatInQuotasResetRow): ResetRowOfQuotas = ResetRowOfQuotas(
        trouble = from.trouble(inQuotasResetRowTrouble)?.let { all.causes.inCausesTrouble(it) },
        kind = from.kind(inQuotasResetRowKind)?.let { inQuotasResetKind(it) },
        available = from.available(),
        expiresAt = if (from.hasExpiresAt()) from.expiresAt() else null,
        button = from.button(inQuotasResetRowButton)?.let { inQuotasButton(it) },
        outcome = from.outcome(inQuotasResetRowOutcome)?.let { inQuotasResetOutcome(it) },
    )

    fun inQuotasResetKind(from: FlatInQuotasResetKind): ResetKindOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasResetKindVariant.Session -> ResetKindOfQuotas.Session
        FlatInQuotasResetKindVariant.Weekly -> ResetKindOfQuotas.Weekly
        FlatInQuotasResetKindVariant.Full -> ResetKindOfQuotas.Full
        FlatInQuotasResetKindVariant.ModelWeekly -> ResetKindOfQuotas.ModelWeekly
        FlatInQuotasResetKindVariant.Other -> ResetKindOfQuotas.Other(word = from.word())
        else -> throw BadBytes("ResetKindOfQuotas $variant")
    }

    fun inQuotasButton(from: FlatInQuotasButton): ButtonOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasButtonVariant.Hold -> ButtonOfQuotas.Hold
        FlatInQuotasButtonVariant.Working -> ButtonOfQuotas.Working
        FlatInQuotasButtonVariant.HoldAgain -> ButtonOfQuotas.HoldAgain(computer = ComputerKey(from.computer()))
        FlatInQuotasButtonVariant.Blocked -> ButtonOfQuotas.Blocked(blocked = inQuotasBlocked(from.blocked(inQuotasButtonBlockedBlocked)))
        else -> throw BadBytes("ButtonOfQuotas $variant")
    }

    fun inQuotasBlocked(from: FlatInQuotasBlocked): BlockedOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasBlockedVariant.ByAnother -> BlockedOfQuotas.ByAnother
        FlatInQuotasBlockedVariant.Until -> BlockedOfQuotas.Until(at = from.at())
        else -> throw BadBytes("BlockedOfQuotas $variant")
    }

    fun inQuotasResetOutcome(from: FlatInQuotasResetOutcome): ResetOutcomeOfQuotas = when (val variant = from.variant()) {
        FlatInQuotasResetOutcomeVariant.Reset -> ResetOutcomeOfQuotas.Reset
        FlatInQuotasResetOutcomeVariant.AnEarlierOne -> ResetOutcomeOfQuotas.AnEarlierOne(redeemedAt = from.redeemedAt())
        FlatInQuotasResetOutcomeVariant.NobodyKnows -> ResetOutcomeOfQuotas.NobodyKnows
        FlatInQuotasResetOutcomeVariant.NoneLeft -> ResetOutcomeOfQuotas.NoneLeft
        FlatInQuotasResetOutcomeVariant.NothingToReset -> ResetOutcomeOfQuotas.NothingToReset
        FlatInQuotasResetOutcomeVariant.NotUnderstood -> ResetOutcomeOfQuotas.NotUnderstood
        FlatInQuotasResetOutcomeVariant.RecentlyReset -> ResetOutcomeOfQuotas.RecentlyReset(
            lastResetAt = if (from.hasLastResetAt()) from.lastResetAt() else null,
            cooldownUntil = if (from.hasCooldownUntil()) from.cooldownUntil() else null,
            againAt = if (from.hasAgainAt()) from.againAt() else null,
        )
        FlatInQuotasResetOutcomeVariant.ProviderRefused -> ResetOutcomeOfQuotas.ProviderRefused(
            why = inQuotasProviderRefusal(from.why()),
            said = from.said(),
            result = from.result(),
            reason = from.reason(),
        )
        FlatInQuotasResetOutcomeVariant.ProviderSilent -> ResetOutcomeOfQuotas.ProviderSilent
        FlatInQuotasResetOutcomeVariant.Forbidden -> ResetOutcomeOfQuotas.Forbidden
        FlatInQuotasResetOutcomeVariant.AccountGone -> ResetOutcomeOfQuotas.AccountGone
        FlatInQuotasResetOutcomeVariant.PersonNeeded -> ResetOutcomeOfQuotas.PersonNeeded
        FlatInQuotasResetOutcomeVariant.ProviderNotSupported -> ResetOutcomeOfQuotas.ProviderNotSupported
        FlatInQuotasResetOutcomeVariant.RequestRefused -> ResetOutcomeOfQuotas.RequestRefused
        FlatInQuotasResetOutcomeVariant.Refused -> ResetOutcomeOfQuotas.Refused(code = from.code())
        FlatInQuotasResetOutcomeVariant.NotReached -> ResetOutcomeOfQuotas.NotReached
        FlatInQuotasResetOutcomeVariant.NotStored -> ResetOutcomeOfQuotas.NotStored(isFull = from.isFull())
        FlatInQuotasResetOutcomeVariant.NotConfirmed -> ResetOutcomeOfQuotas.NotConfirmed
        else -> throw BadBytes("ResetOutcomeOfQuotas $variant")
    }

    fun inQuotasProviderRefusal(number: Int): ProviderRefusalOfQuotas = ProviderRefusalOfQuotas.entries[number]

    fun inQuotasResetUse(number: Int): ResetUseOfQuotas = ResetUseOfQuotas.entries[number]
}
