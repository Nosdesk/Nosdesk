## Fluent-catalogus nl-NL (Nederlands - Nederland).
##
## DRAFT — Eerste vertaling, nog niet door een moedertaalspreker
## nagekeken. Suggesties zijn welkom via PR; veranderingen
## blijven beperkt tot dit bestand, geen codewijzigingen nodig.
##
## Conventie: formele aanspreking ("u") zoals gangbaar in
## Nederlandse zakelijke software.

# Generic
greeting = Hallo { $name }.
unread-count = { $count ->
    [0] Geen nieuwe berichten.
    [one] Eén nieuw bericht.
   *[other] { $count } nieuwe berichten.
}

# Transactional email subjects.
password-reset-subject = Reset uw { $app }-wachtwoord
invitation-subject = U bent uitgenodigd voor { $app } - Account instellen
# Invitation email body.
invitation-title = Welkom bij { $app }!
invitation-greeting = Hallo <strong>{ $name }</strong>,
invitation-intro = U bent uitgenodigd voor <strong>{ $app }</strong> door <strong>{ $by }</strong>.
# MACHINE TRANSLATION, pending native review
email-greeting-anonymous = Hallo,
invitation-intro-anonymous = U bent uitgenodigd voor <strong>{ $app }</strong>.
invitation-body-text-anonymous =
    Hallo,

    U bent uitgenodigd voor { $app }.

    Open deze link in uw browser om uw account in te stellen en een wachtwoord aan te maken:

    { $link }

    Een paar punten om te weten:
      - Deze uitnodiging verloopt over 7 dagen.
      - U maakt tijdens het instellen een wachtwoord aan.
      - Kies een sterk wachtwoord van minstens 8 tekens.
      - Als u deze uitnodiging niet verwachtte, kunt u deze e-mail negeren.
password-reset-body-text-anonymous =
    Hallo,

    We hebben een verzoek ontvangen om het wachtwoord van uw { $app }-account opnieuw in te stellen. Als u dit verzoek niet hebt ingediend, kunt u deze e-mail negeren.

    Open deze link in uw browser om uw wachtwoord opnieuw in te stellen:

    { $link }

    Beveiligingsopmerkingen:
      - Deze link verloopt over 1 uur.
      - Deze link kan slechts één keer worden gebruikt.
      - Deel deze link nooit met iemand.
      - Als u dit verzoek niet hebt gedaan, beveilig dan uw account.

    Neem voor vragen contact op met uw systeembeheerder.
invitation-action-prompt = Klik op de knop hieronder om uw account in te stellen en een wachtwoord aan te maken:
invitation-cta-label = Account instellen
invitation-notice-expiry = Deze uitnodigingslink verloopt over <strong>7 dagen</strong>
invitation-notice-create-password = U maakt tijdens het instellen een wachtwoord aan
invitation-notice-strong-password = Kies een sterk wachtwoord van minstens 8 tekens
invitation-notice-unexpected = Als u deze uitnodiging niet verwachtte, kunt u deze e-mail negeren
invitation-footer = Neem voor vragen contact op met uw systeembeheerder.
invitation-body-text =
    Hallo { $name },

    U bent uitgenodigd voor { $app } door { $by }.

    Open deze link in uw browser om uw account in te stellen en een wachtwoord aan te maken:

    { $link }

    Een paar punten om te weten:
      - Deze uitnodiging verloopt over 7 dagen.
      - U maakt tijdens het instellen een wachtwoord aan.
      - Kies een sterk wachtwoord van minstens 8 tekens.
      - Als u deze uitnodiging niet verwachtte, kunt u deze e-mail negeren.

    -- { $app }

# Wachtwoordloze aanmelding bij het klantenportaal (automatische vertaling, in afwachting van revisie).
route-title-verify-email = E-mail bevestigen
verify-email-working = Je adres wordt bevestigd…
verify-email-success-title = Adres bevestigd
verify-email-success-body = Dit adres is nu bevestigd op je account.
verify-email-success-body-address = { $address } is nu bevestigd op je account.
verify-email-failed-title = Kan dit adres niet bevestigen
verify-email-failed-body = Deze bevestigingslink is ongeldig of verlopen.
verify-email-failed-hint = Bevestigingslinks verlopen na 24 uur en zijn eenmalig te gebruiken. Je kunt vanuit je profiel een nieuwe sturen.
verify-email-missing-token = In deze link ontbreekt de bevestigingscode.
verify-email-continue = Doorgaan
# MACHINE TRANSLATION, pending native review
verify-email-confirm-title = Dit adres bevestigen
verify-email-confirm-body = Druk op de knop om dit adres op uw account te bevestigen.
verify-email-confirm-button = Adres bevestigen
settings-emails-resend = Bevestiging opnieuw sturen
settings-emails-resend-sending = Versturen…
settings-emails-resend-sent = Bevestiging verstuurd
settings-emails-resend-error = Kan de bevestigingsmail niet versturen.

email-verify-subject = Bevestig je e-mailadres voor { $app }
email-verify-title = Bevestig je e-mailadres
email-verify-greeting = Hallo <strong>{ $name }</strong>,
email-verify-intro = Gebruik de knop hieronder om <strong>{ $address }</strong> te bevestigen zodat het bij je <strong>{ $app }</strong>-account gebruikt kan worden.
email-verify-cta-label = Dit adres bevestigen
email-verify-notice-expiry = Deze link verloopt over <strong>24 uur</strong> en kan één keer gebruikt worden
email-verify-notice-unexpected = Heb je dit adres niet toegevoegd, dan kun je deze e-mail negeren
email-verify-body-text =
    Hallo { $name },

    Gebruik deze link om { $address } te bevestigen zodat het bij je account gebruikt kan worden:

    { $link }

    Goed om te weten:
      - Deze link verloopt over 24 uur en kan één keer gebruikt worden.
      - Heb je dit adres niet toegevoegd, dan kun je deze e-mail negeren.

    -- { $app }

portal-magic-link-subject = Meld u aan bij { $app }-ondersteuning
portal-magic-link-title = Meld u aan bij { $app }
portal-magic-link-greeting = Hallo <strong>{ $name }</strong>,
portal-magic-link-intro = Gebruik de knop hieronder om u aan te melden bij het <strong>{ $app }</strong>-ondersteuningsportaal en uw tickets te bekijken.
portal-magic-link-cta-label = Aanmelden
portal-magic-link-notice-expiry = Deze link en code verlopen over <strong>20 minuten</strong> en werken één keer
portal-magic-link-code = Of vul deze code in op de inlogpagina: <strong>{ $code }</strong>
portal-magic-link-code-text = Of vul deze code in op de inlogpagina: { $code }
portal-magic-link-notice-unexpected = Als u dit niet hebt aangevraagd, kunt u deze e-mail negeren
portal-magic-link-body-text =
    Hallo { $name },

    Gebruik deze link om u aan te melden bij het { $app }-ondersteuningsportaal en uw tickets te bekijken:

    { $link }

    Goed om te weten:
      - Deze aanmeldlink verloopt over 20 minuten en kan eenmaal worden gebruikt.
      - Als u dit niet hebt aangevraagd, kunt u deze e-mail negeren.

    -- { $app }

# Notification email subjects.
notif-ticket-assigned = [{ $app }] Ticket toegewezen: { $title }
notif-ticket-status-changed = [{ $app }] Status gewijzigd: { $title }
notif-comment-added = [{ $app }] Nieuwe reactie: { $title }
notif-mentioned = [{ $app }] { $actor } heeft u genoemd
notif-ticket-referenced = [{ $app }] { $actor } heeft uw ticket vermeld
# MACHINE TRANSLATION, pending native review
notif-ticket-created-requester = [{ $app }] We hebben uw verzoek #{ $number } ontvangen
notif-ticket-redacted = [{ $app }] Update over verzoek #{ $number }
notif-redacted-body = Er is een update over verzoek #{ $number }.
notif-doc-page-updated = [{ $app }] Pagina bijgewerkt: { $title }
notif-asset-low-stock = [{ $app }] Low stock: { $title }
# MACHINE TRANSLATION, pending native review
notif-sla-breached = [{ $app }] SLA overschreden: { $title }
notif-loan-due-soon = [{ $app }] Uitlening bijna verlopen: { $title }
notif-loan-overdue = [{ $app }] Uitlening te laat: { $title }
# Notification email body.
notif-body-fallback = U hebt een nieuwe melding.
notif-from-row = <strong>Van:</strong> { $actor }
notif-cta-view-in = Openen in { $app }
# Resolved-request question (machine, pending native review)
notif-feedback-question = Is het opgelost?
notif-feedback-fixed = Ja, het is opgelost
notif-feedback-not-fixed = Nee, ik heb nog hulp nodig
participant-added-subject = [{ $app }] { $adder } heeft je toegevoegd aan een aanvraag: { $title }
participant-added-title = Je bent toegevoegd aan een aanvraag
participant-added-body = { $adder } heeft je toegevoegd aan aanvraag #{ $id }: { $title }.
participant-added-replies = Je ontvangt de antwoorden van het team per e-mail en kunt erop reageren.
participant-added-cta = Aanvraag bekijken
# MACHINE TRANSLATION, pending native review
participant-added-subject-redacted = [{ $app }] U bent toegevoegd aan aanvraag #{ $id }
participant-added-body-redacted = U bent toegevoegd aan aanvraag #{ $id }.
notif-footer-preferences = U ontvangt deze e-mail vanwege uw meldingsvoorkeuren.
# Notification digest (machine, pending native review)
notif-digest-subject = [{ $app }] { $count ->
    [one] { $count } nieuwe melding
   *[other] { $count } nieuwe meldingen
}
notif-digest-intro = { $count ->
    [one] U hebt { $count } nieuwe melding in { $app }:
   *[other] U hebt { $count } nieuwe meldingen in { $app }:
}
notif-digest-view = Bekijk ze: { $url }
notif-body-text =
    { $title }

    { $body }

    Van: { $actor }

    { $cta_label }: { $cta }

    -- U ontvangt deze e-mail vanwege uw meldingsvoorkeuren in { $app }.

notif-body-text-no-actor =
    { $title }

    { $body }

    { $cta_label }: { $cta }

    -- U ontvangt deze e-mail vanwege uw meldingsvoorkeuren in { $app }.

# Login + MFA challenge view.
login-subtitle = Log in op uw account
# Auth-titel en hero (machine, na te kijken door moedertaalspreker).
login-title = Welkom terug
auth-hero-pill = Zelf-gehost
# Native "kies je server"-scherm (machine, nog na te kijken).
connect-title = Verbinden met Nosdesk
connect-subtitle = Kies de server om in te loggen.
connect-hero-title = Je helpdesk, overal
connect-hero-subtitle = Verbind de app met Nosdesk Cloud of je eigen zelf-gehoste instantie.
connect-cloud = Nosdesk Cloud
connect-self-hosted = Een zelf-gehoste server gebruiken
connect-server-label = Serveradres
connect-server-placeholder = help.jouwbedrijf.com
connect-submit = Verbinden
connect-back = Terug
connect-no-account = Je hebt een Nosdesk-workspace nodig om in te loggen. Meer informatie op nosdesk.com.
connect-switch-server = Andere server
# MACHINE TRANSLATION, pending native review
connect-update-app = App bijwerken
login-email-label = E-mail
login-email-placeholder = Voer uw e-mailadres in
login-password-label = Wachtwoord
login-password-placeholder = Voer uw wachtwoord in
login-password-show = Wachtwoord tonen
login-password-hide = Wachtwoord verbergen
login-forgot-password = Wachtwoord vergeten?
login-submit = Inloggen
login-submitting = Bezig met inloggen...
login-passkey-cta = Inloggen met passkey
login-passkey-authenticating = Authenticatie...
login-microsoft-cta = Inloggen met Microsoft Entra
login-microsoft-connecting = Verbinden...
login-microsoft-logout-title = Uitloggen bij Microsoft-account
login-oidc-cta = Inloggen met { $provider }
login-oidc-logout-title = Uitloggen bij { $provider }-account
login-oidc-connecting = Verbinden...
login-divider-or = of
# MACHINE TRANSLATION, pending native review
login-error-no-seat = Dit account heeft nog geen toegang tot een werkruimte. Vraag uw beheerder om u toegang te geven en log daarna opnieuw in.
login-error-no-email = Uw identiteitsprovider heeft geen e-mailadres voor dit account doorgegeven. Vraag uw beheerder om de inlogconfiguratie te controleren.
login-error-email-unverified = Uw identiteitsprovider heeft uw e-mailadres niet geverifieerd, dus het kan hier niet worden gebruikt om in te loggen. Verifieer het bij de provider en probeer het opnieuw.
login-error-generic = Inloggen mislukt. Probeer het opnieuw.
login-error-state-expired = Het inloggen duurde te lang. Log opnieuw in.
login-error-provider-denied = Het inloggen is geannuleerd.
login-error-signin-failed = Het inloggen kon niet worden voltooid. Probeer het opnieuw.
# (machine, nog na te kijken door moedertaalspreker)
login-error-provider-mfa = Voor medewerkers is meervoudige verificatie bij uw identiteitsprovider vereist. Stel die daar in, of neem contact op met uw beheerder.
login-mfa-title = Tweefactorauthenticatie
login-mfa-subtitle = Voer uw authenticatiecode in
login-mfa-code-label = Authenticatiecode
login-mfa-code-help = Voer de zescijferige code uit uw authenticator-app in, of een 8-karakter back-upcode
login-mfa-back = Terug
login-mfa-verify = Verifiëren en inloggen
login-mfa-verifying = Verifiëren...
login-passkey-mfa-verified = Wachtwoord geverifieerd voor { $email }
login-passkey-mfa-verify-cta = Verifiëren met passkey
login-passkey-mfa-use-recovery = Een herstelcode gebruiken
login-passkey-mfa-back-to-login = Terug naar inloggen
login-recovery-code-label = Herstelcode
login-recovery-code-placeholder = Voer de herstelcode in
login-recovery-code-help = Voer een van de 8-karakter herstelcodes in die u tijdens de configuratie hebt opgeslagen

# Forgot-password modal.
forgot-password-title = Wachtwoord opnieuw instellen
forgot-password-close-modal = Venster sluiten
forgot-password-intro = Voer uw e-mailadres in en we sturen u een link om uw wachtwoord opnieuw in te stellen.
forgot-password-email-label = E-mailadres
forgot-password-email-placeholder = u@voorbeeld.nl
forgot-password-cancel = Annuleren
forgot-password-submit = Resetlink versturen
forgot-password-submitting = Versturen...
forgot-password-error-default = Resetmail kon niet worden verzonden. Probeer het opnieuw.
forgot-password-success-title = Controleer uw e-mail
forgot-password-success-body = Als er een account bestaat met dit e-mailadres, hebben we een wachtwoord-resetlink naar { $email } gestuurd
forgot-password-success-important = Belangrijk:
forgot-password-success-tip-expiry = De link verloopt over <strong>1 uur</strong>
forgot-password-success-tip-spam = Controleer uw spam-map als u hem niet ziet
forgot-password-success-tip-close = U kunt dit venster nu sluiten
forgot-password-success-done = Klaar

# Profile settings tabs.
settings-tab-profile = Profiel
settings-tab-appearance = Weergave
settings-tab-language = Taal
settings-tab-notifications = Meldingen
settings-tab-security = Beveiliging
settings-sidebar-heading = Instellingen
settings-subtitle = Beheer uw profiel, voorkeuren en beveiligingsinstellingen
settings-loading-user = Gebruikersinstellingen laden...
settings-user-heading = Gebruikersinstellingen
settings-section-suffix = - Instellingen

# Dashboard.
dashboard-greeting-morning = Goedemorgen { $name }.
dashboard-greeting-afternoon = Goedemiddag { $name }.
dashboard-greeting-evening = Goedenavond { $name }.
dashboard-greeting-late-night = Hallo { $name }, het wordt laat.
dashboard-subtitle = Welkom op uw { $app }-dashboard
dashboard-edit-button = Dashboard bewerken
dashboard-guest-fallback = Gast

# Tijdsbereikkiezer (machine, nog na te kijken door moedertaalspreker).
dashboard-time-range-today = Vandaag
dashboard-time-range-7d = 7 d
dashboard-time-range-30d = 30 d
dashboard-time-range-90d = 90 d
dashboard-time-range-1y = 1 jr
dashboard-time-range-3y = 3 jr
dashboard-time-range-custom = Aangepast
dashboard-time-range-custom-apply = Toepassen
dashboard-time-range-custom-cancel = Annuleren
# MACHINE TRANSLATION, pending native review
dashboard-compare-toggle-label = Vergelijken
dashboard-compare-toggle-tooltip = Dezelfde periode van het vorige tijdvak eroverheen leggen
dashboard-annotations-toggle-label = Annotaties
dashboard-annotations-toggle-tooltip = Wijzigingen in regels, SLA's en openingstijden markeren op tijdreeksgrafieken
dashboard-refresh-tooltip = Niet-live gegevens vernieuwen (R)
dashboard-refresh-updated-prefix = Bijgewerkt
dashboard-refresh-just-loaded = zojuist
dashboard-refresh-unknown = onlangs
dashboard-anchor-rail-aria-label = Dashboardsecties
dashboard-section-today = Vandaag
dashboard-section-volume-sla = Volume en SLA
dashboard-section-queue-health = Wachtrijstatus
dashboard-section-agents = Agenten
dashboard-section-categories = Categorieën
dashboard-section-backlog-ageing = Achterstand en veroudering
dashboard-section-audit-activity = Auditactiviteit

# Lege staten voor de belangrijkste overzichten.
empty-documentation-grid-title = Nog geen documentatie
empty-documentation-grid-description = Maak uw eerste documentatiepagina om te beginnen.
empty-documentation-index-title = Start uw kennisbank
empty-documentation-index-description = Documentatiepagina's leggen procedures, FAQ's en beleid van uw team vast. Maak de eerste pagina om te beginnen.
empty-documentation-archived-title = Geen gearchiveerde pagina's
empty-documentation-archived-description = Gearchiveerde pagina's verschijnen hier.
empty-documentation-trash-title = Prullenbak is leeg
empty-documentation-trash-description = Verwijderde pagina's verschijnen hier.
empty-project-search-title = Geen projecten gevonden
empty-project-search-description = Probeer uw zoekopdracht aan te passen
empty-project-available-title = Geen projecten beschikbaar
empty-project-available-description = Maak een project om te beginnen
empty-asset-search-prompt-title = Activa zoeken
empty-asset-search-prompt-description = Begin met typen om activa te zoeken op naam, serienummer of gebruiker
empty-asset-search-title = Geen activa gevonden
empty-asset-search-description = Probeer uw zoekopdracht aan te passen
empty-users-default-title = Geen gebruikers gevonden
empty-users-default-description = Nodig gebruikers uit om te beginnen
# empty-users-deleted-* (machine translation, pending native review).
empty-users-deleted-title = Geen verwijderde gebruikers
empty-users-deleted-description = Gebruikers die je verwijdert verschijnen hier 30 dagen, waar je ze kunt herstellen voordat ze definitief worden verwijderd.
empty-users-search-title = Geen gebruikers gevonden
empty-users-search-description = Probeer uw zoekopdracht aan te passen
empty-assets-default-title = Geen activa gevonden
empty-assets-default-description = Voeg je eerste activum toe om te beginnen
empty-assets-search-title = Geen activa komen overeen met je zoekopdracht
empty-assets-search-description = Probeer uw zoekopdracht of filters aan te passen
empty-groups-title = Nog geen groepen
empty-groups-description = Maak uw eerste groep om gebruikers te organiseren
empty-webhooks-title = Geen webhooks
empty-webhooks-description = Maak een webhook om gebeurtenissen naar externe diensten te sturen
empty-api-tokens-title = Geen API-tokens
empty-api-tokens-description = Maak een API-token om programmatische toegang tot de API mogelijk te maken
empty-categories-title = Nog geen categorieën
empty-categories-description = Maak categorieën om tickets te organiseren
empty-plugins-installed-title = Geen plugins geïnstalleerd
empty-plugins-installed-description = Plugins breiden { $app } uit met aangepaste integraties en functies. Blader door het register voor één-klik-installaties.

# Persistent shell.
nav-group-work = Werk
nav-group-resources = Bronnen
# machine, door een moedertaalspreker te controleren
nav-group-plugins = Plug-ins
nav-dashboard = Dashboard
nav-tickets = Tickets
# MACHINE TRANSLATION, pending native review
nav-triage-count-label = { $count ->
    [one] 1 ticket wacht op triage
   *[other] { $count } tickets wachten op triage
}
nav-projects = Projecten
nav-assets = Activa
nav-asset-planner = Activaplanner

# Tab strip across the top of the asset section. Used in place
asset-tabs-inventory = Inventory
asset-tabs-catalog = Catalogus
nav-users = Personen
nav-documentation = Documentatie
nav-inbox = Postvak
nav-collapse = Inklappen
nav-search = Zoeken
nav-more = Meer
# Machine translated, pending native review
nav-primary = Hoofdnavigatie
nav-expand-sidebar = Zijbalk uitklappen
nav-collapse-sidebar = Zijbalk inklappen
nav-search-with-shortcut = Zoeken ({ $shortcut })
nav-secondary = Secundaire navigatie
# TODO native-review nl-NL for the bottom-bar pin keys below.
nav-pins-edit = Bewerken
nav-pins-done = Klaar
nav-pins-reset = Opnieuw instellen
nav-pins-edit-hint = { $remaining } van { $max } plekken vrij
nav-pins-pin = { $name } vastpinnen aan de onderbalk
nav-pins-unpin = { $name } losmaken van de onderbalk
user-menu-aria = Gebruikersmenu
user-menu-view-profile = Profiel bekijken
user-menu-workspaces = Werkruimtes
user-menu-workspace-current = Huidige
user-menu-account = Account
user-menu-administration = Beheer
# MACHINE TRANSLATION, pending native review
user-menu-team = Team
# MACHINE TRANSLATION, pending native review
user-menu-plan-billing = Abonnement en facturering
user-menu-help = Help
user-menu-sign-out = Afmelden
user-menu-guest-name = Gast

# Herinneringen aan het einde van de Cloud-proefperiode, alleen voor de eigenaar.
# MACHINE TRANSLATION, pending native review
trial-notice-menu-line = { $days ->
    [0] Proefperiode eindigt vandaag
    [1] Proefperiode eindigt morgen, { $date }
   *[other] Proefperiode eindigt op { $date }, over { $days } dagen
}
trial-notice-menu-line-cancelled = Proefperiode eindigt op { $date }, wordt niet verlengd
trial-notice-soon-title = Uw proefperiode eindigt op { $date }, over { $days } dagen.
trial-notice-soon-body = Uw abonnement en de optie om op te zeggen vindt u onder Facturering beheren, in uw Nosdesk-account. Tot dan verandert er niets in uw werkruimte.
trial-notice-imminent-title = { $days ->
    [0] Uw proefperiode eindigt vandaag.
    [1] Uw proefperiode eindigt morgen, { $date }.
   *[other] Uw proefperiode eindigt over { $days } dagen, op { $date }.
}
trial-notice-imminent-body = Als u nog niet hebt besloten: uw abonnement en de optie om op te zeggen vindt u onder Facturering beheren, in uw Nosdesk-account. Alles wat u hebt ingesteld blijft tot dan zoals het is.
trial-notice-cancelled-title = Uw proefperiode eindigt op { $date } en wordt niet verlengd.
trial-notice-cancelled-body = U hoeft niets te doen. Wilt u Nosdesk toch houden, dan kan dat tot die tijd via Facturering beheren, in uw Nosdesk-account.
trial-notice-manage-billing = Facturering beheren
trial-notice-manage-billing-aria = Facturering beheren, opent uw Nosdesk-account in een nieuw tabblad
trial-notice-opens-account = Opent uw Nosdesk-account in een nieuw tabblad
trial-notice-dismiss = Herinnering over proefperiode sluiten

# Contact met support (alleen Cloud).
# MACHINE TRANSLATION, pending native review
contact-support-title = Contact met support
contact-support-body = Voor vragen over je account, abonnement of facturering kun je het Nosdesk-team mailen.
support-address-copy = Adres kopiëren
support-address-copied = Adres gekopieerd

# Tickets — lege staten + bulkactiebalk.
ticket-list-loading = Tickets laden…
# MACHINE TRANSLATION, pending native review
ticket-list-view-loading = Deze weergave wordt geladen…
# MACHINE TRANSLATION, pending native review
ticket-list-view-not-found-title = Deze weergave is niet beschikbaar
# MACHINE TRANSLATION, pending native review
ticket-list-view-not-found-description = Deze is misschien verwijderd, of kan niet als lijst worden getoond. Kies een andere weergave.
# MACHINE TRANSLATION, pending native review
ticket-list-view-unsupported-title = Deze weergave gebruikt een filter dat de lijst niet kan toepassen
# MACHINE TRANSLATION, pending native review
ticket-list-view-unsupported-description = Er worden geen tickets getoond in plaats van de verkeerde. Kies een andere weergave, of verwijder deze en sla haar opnieuw op.
# MACHINE TRANSLATION, pending native review
ticket-list-view-load-failed-title = Opgeslagen weergaven konden niet worden geladen
# MACHINE TRANSLATION, pending native review
ticket-list-load-failed-title = Tickets konden niet worden geladen
# MACHINE TRANSLATION, pending native review
ticket-list-load-failed-description = Controleer je verbinding en probeer het opnieuw.
# MACHINE TRANSLATION, pending native review
ticket-list-retry = Opnieuw proberen
# MACHINE TRANSLATION, pending native review
ticket-list-load-partial = Het laden kon niet worden voltooid.
# MACHINE TRANSLATION, pending native review
ticket-list-empty-no-assigned-message = Geen open tickets aan u toegewezen.
ticket-list-empty-showing-all-active = Alle actieve tickets worden weergegeven.
ticket-list-empty-no-match-title = Geen tickets gevonden.
ticket-list-empty-no-match-description = Verwijder filters om meer te zien.
# MACHINE TRANSLATION, pending native review
ticket-list-empty-triage-clear-title = Er wacht niets op triage.
# MACHINE TRANSLATION, pending native review
ticket-list-empty-triage-clear-description = Nieuwe aanvragen wachten hier tot iemand ze toewijst, een andere status geeft of als getrieerd markeert.
ticket-list-empty-all-caught-up-title = Alles bijgewerkt.
ticket-list-empty-all-caught-up-description = Geen open tickets aan u toegewezen.
ticket-list-empty-no-active-title = Geen actieve tickets.
ticket-list-empty-no-active-description = Elk ticket is opgelost of geannuleerd.
ticket-list-empty-all-tickets-title = Nog geen tickets.
ticket-list-empty-all-tickets-description = Tickets die in deze werkruimte worden aangemaakt, verschijnen hier.
ticket-list-empty-unassigned-title = Alles heeft een eigenaar.
ticket-list-empty-unassigned-description = Er wachten geen actieve tickets op toewijzing.
ticket-list-empty-overdue-title = Niets te laat.
ticket-list-empty-overdue-description = Elk actief ticket valt nog binnen zijn vervaldatum.
ticket-list-empty-no-in-view-title = Geen tickets in deze weergave.
ticket-list-empty-no-in-view-description = Pas het filter aan of kies een andere weergave.

# MACHINE TRANSLATION, pending native review
ticket-list-first-title = Nog geen tickets.
ticket-list-first-body-admin = Tickets komen op drie manieren binnen.
ticket-list-first-body = Maak de eerste aan, of wacht tot er een binnenkomt.
ticket-list-first-guide = Hoe het werkt
ticket-list-first-connect-mailbox = Een mailbox koppelen
ticket-list-first-share-form = Het aanvraagformulier delen
ticket-list-first-form-copied = Link naar het formulier gekopieerd
ticket-list-first-create = Er een aanmaken
ticket-list-first-invite = Je team uitnodigen
ticket-list-bulk-actions-aria = Bulkacties
ticket-list-bulk-status = Status
ticket-list-bulk-priority = Prioriteit
ticket-list-bulk-assign = Toewijzen
# MACHINE TRANSLATION, pending native review
ticket-list-bulk-mark-triaged = Markeren als getrieerd
ticket-list-bulk-clear-title = Selectie wissen (Esc)
ticket-list-bulk-clear = Wissen

# Wijziging die de server weigerde en die is teruggedraaid (machine, na te kijken door moedertaalspreker).
sync-rejected-assign = { $count ->
    [one] Kan 1 ticket niet toewijzen
   *[other] Kan { $count } tickets niet toewijzen
}
sync-rejected-status = { $count ->
    [one] Kan de status van 1 ticket niet wijzigen
   *[other] Kan de status van { $count } tickets niet wijzigen
}
sync-rejected-priority = { $count ->
    [one] Kan de prioriteit van 1 ticket niet wijzigen
   *[other] Kan de prioriteit van { $count } tickets niet wijzigen
}
sync-rejected-rename = { $count ->
    [one] Kan 1 ticket niet hernoemen
   *[other] Kan { $count } tickets niet hernoemen
}
sync-rejected-tags = { $count ->
    [one] Kan de tags van 1 ticket niet wijzigen
   *[other] Kan de tags van { $count } tickets niet wijzigen
}
sync-rejected-dates = { $count ->
    [one] Kan de datums van 1 ticket niet wijzigen
   *[other] Kan de datums van { $count } tickets niet wijzigen
}
sync-rejected-ticket = { $count ->
    [one] Kan 1 ticket niet bijwerken
   *[other] Kan { $count } tickets niet bijwerken
}
sync-rejected-project = { $count ->
    [one] Kan 1 project niet bijwerken
   *[other] Kan { $count } projecten niet bijwerken
}
sync-rejected-other = { $count ->
    [one] Kan 1 wijziging niet opslaan
   *[other] Kan { $count } wijzigingen niet opslaan
}
sync-rejected-reason-invalid-assignee = Alleen agents en beheerders kunnen tickets toegewezen krijgen.
sync-rejected-reason-forbidden = Je hebt geen toestemming om deze wijziging te maken.
sync-rejected-reason-ticket-merged = Samengevoegde tickets kunnen niet worden gewijzigd.
sync-rejected-reason-approval-pending = Aanvragen die op goedkeuring wachten blijven open. Keur eerst goed of sla de goedkeuring over.
sync-rejected-reason-invalid-reference = De wijziging verwijst naar iets dat niet meer bestaat.
sync-rejected-reason-not-found = { $count ->
    [one] Het is verwijderd, of je kunt het niet meer zien.
   *[other] Ze zijn verwijderd, of je kunt ze niet meer zien.
}
sync-rejected-reason-internal = Er ging iets mis op de server. Probeer het opnieuw.
sync-rejected-reason-unsupported = Deze wijziging kan hier niet worden opgeslagen. Laad de pagina opnieuw en probeer het nog eens.
sync-rejected-reason-generic = De server heeft de wijziging niet geaccepteerd.
# MACHINE TRANSLATION, pending native review
ticket-list-context-copy-number = Ticketnummer kopiëren
ticket-list-context-assign-to-me = Aan mij toewijzen
ticket-list-context-actions-heading = Acties
ticket-list-context-selection-heading = Selectie
ticket-list-context-select = Selecteren
ticket-list-context-deselect = Deselecteren
# Machine translation, pending native review.
ticket-list-context-merge-into = Samenvoegen in #{ $number }…
ticket-list-context-merge-hint = Selecteer minimaal 2 tickets om samen te voegen
ticket-list-context-flagged-toast = Gemarkeerd voor documentatie
ticket-flag-already-documented = Al gedocumenteerd in ‘{ $title }’
ticket-flag-failed = Kon het ticket niet markeren.
ticket-list-row-density-aria = Rijdichtheid
ticket-list-save-view-title = Huidige status opslaan als privéweergave
ticket-list-recurring-title = Terugkerend ticket
ticket-list-sla-breached-title = SLA overschreden

# Ticketdetails.
ticket-detail-reconnecting-title = Opnieuw verbinden met live updates
ticket-detail-connecting = Verbinden...
ticket-detail-more-actions = Meer acties
# MACHINE TRANSLATION, pending native review
ticket-detail-back-to-tickets = Terug naar tickets
ticket-detail-section-details = Ticketdetails
ticket-detail-section-notes = Ticketnotities
ticket-detail-section-comments = Reacties en bijlagen
ticket-detail-prop-title = Titel
ticket-detail-prop-requester = Aanvrager
ticket-detail-prop-assignee = Toegewezen aan
ticket-detail-prop-status = Status
ticket-detail-prop-priority = Prioriteit
ticket-detail-prop-category = Categorie
ticket-detail-prop-created = Aangemaakt
ticket-detail-prop-last-modified = Laatst gewijzigd
ticket-detail-delete-title = Ticket verwijderen
ticket-detail-delete-confirm-heading = Dit ticket verwijderen?
ticket-detail-delete-confirm-body = Dit kan niet ongedaan worden gemaakt. Het ticket en de geschiedenis worden verwijderd.
ticket-detail-delete-cancel = Annuleren
ticket-detail-delete-confirm = Verwijderen
# Ticket verwijderen mislukt (machine, na te kijken door moedertaalspreker).
ticket-delete-failed = Het ticket is niet verwijderd. Alleen beheerders kunnen tickets verwijderen.

# Settings.
settings-localization-title = Taal en tijdzone
settings-localization-help = Bepaalt de taal van berichten en hoe datums worden weergegeven. De siteinstelling wordt gebruikt als u niets selecteert.
settings-language-label = Taal
settings-timezone-label = Tijdzone
settings-locale-site-default = Sitestandaard
settings-locale-en-US = Engels (Verenigde Staten)
settings-locale-en-GB = Engels (Verenigd Koninkrijk)
settings-locale-en-AU = Engels (Australië)
settings-locale-fr-FR = Frans (Frankrijk)
settings-locale-nl-NL = Nederlands (Nederland)
settings-timezone-browser-detected = Browser-detectie ({ $tz })
settings-timezone-use-device = Apparaat-tijdzone gebruiken
settings-timezone-search-placeholder = Zoek op stad of UTC-offset (bijv. Amsterdam, UTC+1)
settings-timezone-no-matches = Geen tijdzones gevonden
settings-save = Opslaan
settings-saving = Opslaan...
settings-localization-saved = Taal- en tijdzonevoorkeuren opgeslagen
settings-localization-save-failed = Opslaan van voorkeuren mislukt

# MACHINE TRANSLATION, pending native review
settings-display-currency-title = Valuta
settings-display-currency-label = Totalen tonen in
settings-display-currency-follow = Valuta van de werkruimte
settings-display-currency-workspace-none = Niet ingesteld voor deze werkruimte
settings-display-currency-effect = Bedragen worden altijd in hun eigen valuta getoond, en nieuwe bedragen beginnen in die van de werkruimte. Als wisselkoersen aan staan, tonen totalen in andere valuta ook een benaderd totaal in deze valuta.
settings-display-currency-search-placeholder = Valuta zoeken
settings-display-currency-no-matches = Geen valuta gevonden voor deze zoekopdracht
settings-display-currency-saved = Valutavoorkeur opgeslagen
settings-display-currency-save-failed = Opslaan van de valutavoorkeur mislukt

# Footer on an agent reply sent with no email channel (replies to it are lost).
reply-email-reply-elsewhere = Antwoorden op deze e-mail komen niet bij ons aan. Open je verzoek om te antwoorden:
reply-email-view-request = Je verzoek bekijken
# MACHINE TRANSLATION, pending native review
reply-email-redacted-body = Er is een nieuw antwoord op verzoek #{ $number }.

# Channel auto-acknowledgement.
auto-ack-default-template = Uw verzoek (#{ $ticket_id }) is ontvangen en wordt beoordeeld door ons supportteam. Antwoord op deze e-mail om aanvullende opmerkingen toe te voegen.
# Machinevertaling, te controleren door moedertaalspreker.
ack-known-issue = We zijn op de hoogte van een probleem dat hiermee te maken kan hebben: { $title }

# Inbox-time connecting copy.
inbox-time-just-now = Zojuist
inbox-time-yesterday = Gisteren om { $time }
inbox-time-weekday = { $day } om { $time }

# Password-reset email body.
password-reset-title = Wachtwoord-resetverzoek
password-reset-greeting = Hallo <strong>{ $name }</strong>,
password-reset-intro = We hebben een verzoek ontvangen om het wachtwoord van uw <strong>{ $app }</strong>-account opnieuw in te stellen. Als u dit verzoek niet hebt ingediend, kunt u deze e-mail negeren.
password-reset-action-prompt = Klik op de knop hieronder om uw wachtwoord opnieuw in te stellen:
password-reset-cta-label = Wachtwoord resetten
password-reset-notice-expiry = Deze link verloopt over <strong>1 uur</strong>
password-reset-notice-single-use = Deze link kan slechts <strong>één keer</strong> worden gebruikt
password-reset-notice-never-share = Deel deze link nooit met iemand
password-reset-notice-account-security = Als u dit reset-verzoek niet hebt gedaan, beveilig dan onmiddellijk uw account
password-reset-footer = Neem voor vragen contact op met uw systeembeheerder.
password-reset-body-text =
    Hallo { $name },

    We hebben een verzoek ontvangen om het wachtwoord van uw { $app }-account opnieuw in te stellen. Als u dit verzoek niet hebt ingediend, kunt u deze e-mail negeren.

    Open deze link in uw browser om uw wachtwoord opnieuw in te stellen:

    { $link }

    Beveiligingsopmerkingen:
      - Deze link verloopt over 1 uur.
      - Deze link kan slechts één keer worden gebruikt.
      - Deel deze link nooit met iemand.
      - Als u dit verzoek niet hebt gedaan, beveilig dan uw account.

    Neem voor vragen contact op met uw systeembeheerder.

    -- { $app }

# Beheerders-onboarding (eerste start).
# MACHINE TRANSLATION, pending native review
onboarding-welcome-title = Nosdesk instellen
# MACHINE TRANSLATION, pending native review
onboarding-welcome-subtitle = Begin met uw beheerdersaccount. Het beheert de werkruimte en nodigt alle anderen uit.
# MACHINE TRANSLATION, pending native review
onboarding-hero-title = Je helpdesk begint hier
onboarding-hero-subtitle = Maak het beheerdersaccount aan, voeg een tweede factor toe en ga naar je werkruimte.
# MACHINE TRANSLATION, pending native review
onboarding-hero-subtitle-no-mfa = Maak het beheerdersaccount aan en ga naar je werkruimte.
# Onboarding hero (machine, na te kijken door moedertaalspreker).
onboarding-error-setup-status = Kan de installatiestatus niet verifiëren. Probeer het opnieuw.
onboarding-success-fallback = Account aangemaakt. Log in met uw gegevens.
onboarding-success-fallback-redirect = Account aangemaakt. Log in om door te gaan.
onboarding-error-setup-failed = De installatie is mislukt. Probeer het opnieuw.
onboarding-error-unexpected = Er is een onverwachte fout opgetreden. Probeer het opnieuw.
onboarding-validation-token = Bootstraptoken is vereist
onboarding-validation-name = Beheerdersnaam is vereist
onboarding-validation-email = E-mailadres is vereist
onboarding-validation-email-format = Voer een geldig e-mailadres in
onboarding-validation-password-length = Wachtwoord moet minimaal 8 tekens lang zijn
onboarding-validation-password-mismatch = Wachtwoorden komen niet overeen
onboarding-error-token-required = Er is een installatietoken vereist. Bekijk de opstartlogs van de server voor de installatie-URL, of plak het token dat daar wordt weergegeven.
onboarding-error-token-expired = Deze installatielink is verlopen. Start de server opnieuw op om een nieuwe installatielink te genereren en gebruik die om je beheerdersaccount aan te maken.
onboarding-error-token-mismatch = Het installatietoken is onjuist. Controleer het token in de opstartlogs van de server en probeer het opnieuw.
onboarding-error-token-not-present = Deze installatielink is niet meer geldig. Start de server opnieuw op om een nieuwe installatielink te genereren en gebruik die om je beheerdersaccount aan te maken.
onboarding-error-validation = Corrigeer de gemarkeerde velden en probeer het opnieuw.
onboarding-error-email-taken = Dat e-mailadres is al in gebruik.
onboarding-error-setup-complete = De installatie is al voltooid. Deze pagina is niet meer beschikbaar.
onboarding-token-label = Bootstraptoken
onboarding-token-placeholder = Plak het eenmalige token van de server
onboarding-token-hint = Bekijk de opstartlogs van de server voor een installatie-URL, of haal het handmatig op met
onboarding-name-label = Beheerdersnaam
onboarding-name-placeholder = Voer uw volledige naam in
onboarding-email-label = E-mailadres
onboarding-email-placeholder = Voer uw e-mailadres in
onboarding-password-label = Wachtwoord
onboarding-password-placeholder = Kies een sterk wachtwoord (8+ tekens)
onboarding-confirm-password-label = Wachtwoord bevestigen
onboarding-confirm-password-placeholder = Bevestig uw wachtwoord
onboarding-submit = Beheerdersaccount aanmaken
onboarding-submit-loading = Beheerder aanmaken...
# MACHINE TRANSLATION, pending native review
onboarding-progress-title = U wordt aangemeld
# MACHINE TRANSLATION, pending native review
onboarding-progress-subtitle = Uw beheerdersaccount is aangemaakt. Dit duurt even.
onboarding-complete-title = Welkom bij Nosdesk
# MACHINE TRANSLATION, pending native review
onboarding-complete-subtitle = Uw account is ingesteld en u bent aangemeld.
# MACHINE TRANSLATION, pending native review
onboarding-complete-eyebrow = Installatie voltooid
# MACHINE TRANSLATION, pending native review
onboarding-complete-role = Eigenaar
# MACHINE TRANSLATION, pending native review
onboarding-complete-hero-title = Uw helpdesk is klaar
# MACHINE TRANSLATION, pending native review
onboarding-complete-hero-subtitle = Nodig het team uit, koppel een mailbox en pak het eerste ticket op vanuit de werkruimte.
# MACHINE TRANSLATION, pending native review
onboarding-complete-opening = Uw werkruimte wordt geopend
# Herschreven (machine, na te kijken): voor restore hoeft vooraf geen account te worden aangemaakt.

# MFA-installatiewizard.
mfa-setup-header-default = Voltooi het instellen van uw account
mfa-setup-header-offer = Nog een methode toevoegen?
mfa-setup-header-additional = Reservemethode toevoegen
mfa-setup-subtitle-default = Uw accounttype vereist multifactor-authenticatie voor beveiliging
mfa-setup-subtitle-choose = Kies uw voorkeursmethode voor authenticatie
mfa-setup-subtitle-offer-passkey = Passkeys bieden een snellere, wachtwoordvrije aanmelding
mfa-setup-subtitle-offer-totp = Een authenticator-app biedt een reservemogelijkheid als u uw passkey verliest
mfa-setup-subtitle-passkey-additional = Stel een passkey in voor sneller aanmelden
mfa-setup-subtitle-totp-additional = Stel een authenticator-app in als reserve
mfa-setup-totp-name = Authenticator-app
mfa-setup-totp-description = Gebruik een app als Google Authenticator, Authy of 1Password om tijdgebaseerde codes te genereren
mfa-setup-passkey-name = Passkey
mfa-setup-passkey-description = Gebruik biometrie zoals Face ID, Touch ID of een hardwarebeveiligingssleutel voor wachtwoordvrije aanmelding
mfa-setup-which-title = Welke moet ik kiezen?
mfa-setup-which-passkey-label = Passkeys
mfa-setup-which-passkey-body = zijn veiliger en gemakkelijker, gewoon uw vingerafdruk of gezicht gebruiken.
mfa-setup-which-totp-label = Authenticator-apps
mfa-setup-which-totp-body = werken op elk apparaat en vereisen geen biometrie.
mfa-setup-totp-success-title = Authenticator-app ingesteld!
mfa-setup-totp-success-body = Wilt u ook een passkey toevoegen voor snellere, wachtwoordvrije aanmelding?
mfa-setup-passkey-success-title = Passkey aangemaakt!
mfa-setup-passkey-success-body = Wilt u ook een authenticator-app instellen als reservemethode?
mfa-setup-add-passkey-title = Passkey toevoegen
mfa-setup-add-passkey-description = Gebruik Face ID, Touch ID of een beveiligingssleutel
mfa-setup-add-totp-title = Authenticator-app instellen
mfa-setup-add-totp-description = Gebruik als reserve als u geen toegang meer heeft tot uw passkey
mfa-setup-skip-now = Voor nu overslaan
mfa-setup-back-to-login = Terug naar aanmelden
mfa-setup-back-skip = Overslaan
mfa-setup-back-different = Andere methode kiezen
mfa-setup-error-session-expired = Sessie verlopen. Meld opnieuw aan om MFA in te stellen.
mfa-setup-error-invalid-access = Ongeldige toegang. Doorverwijzen naar aanmelden...

# Wachtwoord herstellen.
password-reset-page-title = Wachtwoord opnieuw instellen
password-reset-subtitle = Voer hieronder uw nieuwe wachtwoord in
password-reset-success-title = Wachtwoord opnieuw ingesteld!
password-reset-success-body = Uw wachtwoord is bijgewerkt. U kunt nu inloggen met uw nieuwe wachtwoord.
password-reset-success-cta = Naar aanmelden
password-reset-field-new = Nieuw wachtwoord
password-reset-field-new-placeholder = Voer een nieuw wachtwoord in
password-reset-field-confirm = Nieuw wachtwoord bevestigen
password-reset-field-confirm-placeholder = Bevestig het nieuwe wachtwoord
password-reset-req-length = Minimaal 8 tekens
password-reset-match-yes = Wachtwoorden komen overeen
password-reset-match-no = Wachtwoorden komen niet overeen
password-reset-submit = Wachtwoord opnieuw instellen
password-reset-submit-loading = Wachtwoord opnieuw instellen...
password-reset-back-to-login = Terug naar aanmelden
password-reset-error-no-token = Ongeldig of ontbrekend reset-token. Vraag een nieuw wachtwoordherstel aan.
password-reset-error-failed = Wachtwoord herstellen is mislukt. De link is mogelijk verlopen.

# Uitnodiging / gast-ticket accepteren.
accept-invitation-heading-validating = Een moment…
accept-invitation-heading-guest = Bevestig uw ticketinzending
accept-invitation-heading-welcome = Welkom bij { $app }
# MACHINE TRANSLATION, pending native review
accept-invitation-heading-added = { $inviter } heeft je toegevoegd aan { $workspace }
accept-invitation-heading-workspace = Je bent toegevoegd aan { $workspace }
accept-invitation-subheading-validating = Uw link controleren.
accept-invitation-subheading-guest = Stel een wachtwoord in om uw ticket vrij te geven.
accept-invitation-subheading-guest-confirm = Bevestig je e-mailadres om je verzoek naar het team te sturen.
accept-invitation-submit-guest-confirm = Mijn verzoek bevestigen
accept-invitation-confirmed-guest = Je verzoek is bij het team. Antwoorden ontvang je per e-mail.
accept-invitation-subheading-invitation = Kies een wachtwoord en je bent binnen.
accept-invitation-checking = Uw link controleren…
accept-invitation-invalid-title-guest = Deze bevestigingslink is niet meer geldig
accept-invitation-invalid-title-invitation = Uitnodiging ongeldig
accept-invitation-go-to-signin = Naar aanmelden
accept-invitation-activating-title-guest = Uw ticket vrijgeven…
accept-invitation-activating-title-invitation = Uw account activeren…
accept-invitation-signing-in = Bezig met aanmelden…
accept-invitation-success-title-guest = U bent klaar
accept-invitation-success-title-invitation = Welkom bij { $app }
accept-invitation-manual-login = Meld u aan met het wachtwoord dat u zojuist hebt ingesteld.
accept-invitation-password-label = Wachtwoord
accept-invitation-password-placeholder = Minimaal 8 tekens
accept-invitation-confirm-label = Wachtwoord bevestigen
accept-invitation-confirm-placeholder = Voer het opnieuw in
accept-invitation-req-length = Minimaal 8 tekens
accept-invitation-match-yes = Wachtwoorden komen overeen
accept-invitation-match-no = Wachtwoorden komen niet overeen
accept-invitation-show-password = Wachtwoord tonen
accept-invitation-hide-password = Wachtwoord verbergen
accept-invitation-submit-guest = Bevestigen en ticket vrijgeven
accept-invitation-submit-loading-guest = Bezig met bevestigen…
accept-invitation-submit-invitation = Wachtwoord instellen en inloggen
accept-invitation-submit-loading-invitation = Bezig met activeren…
accept-invitation-back-to-signin = Terug naar aanmelden
accept-invitation-error-missing-token = Ongeldige of ontbrekende bevestigingslink.
accept-invitation-error-default = Deze link is ongeldig of verlopen.
accept-invitation-error-validation-failed = Link kon niet worden gevalideerd. Probeer het later opnieuw.
accept-invitation-error-submit = Bevestiging is mislukt. De link is mogelijk verlopen.

# Beheer: auditlogboek.
admin-audit-title = Auditlogboek
admin-audit-description = Forensisch overzicht van wie wat heeft gewijzigd op gecontroleerde entiteiten. Standaard de laatste 7 dagen en de 50 nieuwste vermeldingen; verfijn met de onderstaande filters.
admin-audit-filter-entity = Entiteit
admin-audit-filter-any = Alle
admin-audit-filter-entity-id = Entiteit-ID
admin-audit-filter-entity-id-placeholder = bijv. 42
admin-audit-filter-actor = Actor-UUID
admin-audit-filter-actor-placeholder = bijv. 0192…
admin-audit-clear-filters = Filters wissen
admin-audit-empty-title = Geen auditvermeldingen
admin-audit-empty-description = Er zijn geen gecontroleerde entiteiten gewijzigd in het geselecteerde venster, of de filters sluiten alle rijen uit.
admin-audit-by = door
admin-audit-corr = corr
admin-audit-diff-field = Veld
admin-audit-diff-old = Oud
admin-audit-diff-new = Nieuw
admin-audit-no-diff = Geen veldniveau-diff voor deze vermelding.
admin-audit-op-created = Aangemaakt
admin-audit-op-updated = Bijgewerkt
admin-audit-op-deleted = Verwijderd
admin-audit-actor-system = Systeem
# MT: pending native review
admin-audit-actor-support = Nosdesk-support
# machine, na te kijken door moedertaalspreker
admin-audit-actor-token = API-token
# machine, na te kijken door moedertaalspreker
admin-audit-actor-anonymous = Anoniem
# machine, na te kijken door moedertaalspreker
admin-audit-col-event = Gebeurtenis
# machine, na te kijken door moedertaalspreker
admin-audit-col-actor = Actor
# machine, na te kijken door moedertaalspreker
admin-audit-col-target = Doel
# machine, na te kijken door moedertaalspreker
admin-audit-col-time = Tijd
# machine, na te kijken door moedertaalspreker
admin-audit-source-field = Bron
# machine, na te kijken door moedertaalspreker
admin-audit-actor-any = Elke actor
# machine, na te kijken door moedertaalspreker
admin-audit-redacted = [geredigeerd]
# machine, na te kijken door moedertaalspreker
admin-audit-col-details = Details
# machine, na te kijken door moedertaalspreker
admin-audit-copy = Kopiëren
# machine, na te kijken door moedertaalspreker
admin-audit-live-count = { $count ->
    [one] { $count } gebeurtenis
   *[other] { $count } gebeurtenissen
}
# machine, na te kijken door moedertaalspreker
admin-audit-live-loaded = { $count ->
    [one] { $count } gebeurtenis meer geladen
   *[other] { $count } gebeurtenissen meer geladen
}
# machine, na te kijken door moedertaalspreker
admin-audit-day-today = Vandaag
# machine, na te kijken door moedertaalspreker
admin-audit-day-yesterday = Gisteren
# machine, na te kijken door moedertaalspreker
admin-audit-empty-filtered-title = Geen overeenkomende gebeurtenissen
# machine, na te kijken door moedertaalspreker
admin-audit-empty-filtered-description = Geen gebeurtenissen komen overeen met deze filters. Wis ze of verbreed ze.
admin-audit-load-more = Meer laden
admin-audit-loading-more = Laden…
admin-audit-error-load = Kon auditlogboek niet laden
admin-audit-error-load-more = Kon meer auditvermeldingen niet laden
# MACHINE TRANSLATION, pending native review
admin-audit-tier-all = Alle
admin-audit-tier-app = App
admin-audit-tier-auth = Authenticatie
admin-audit-tier-change = Wijzigingen
admin-audit-filter-event = Gebeurtenistype
admin-audit-filter-event-placeholder = bijv. auth.
admin-audit-filter-severity = Ernst
admin-audit-severity-any = Alle
admin-audit-export = Exporteren als JSON
admin-audit-exporting = Bezig met exporteren…
admin-audit-payload = Inhoud
admin-audit-target = Doel
admin-audit-source-ip = Bron-IP
admin-audit-source-tier1 = App
admin-audit-source-tier2 = Authenticatie
admin-audit-source-tier3 = Wijziging

# Beheer: e-mailsuppressielijst.
admin-suppressions-title = E-mailsuppressielijst
admin-suppressions-description = Adressen waar we niet naartoe proberen te bezorgen. Harde bounces (5xx SMTP / 5.x.x enhanced status) komen hier automatisch terecht; voeg handmatig toe voor naleving of klachten. Zachte bounces (4xx, tijdelijk) worden nooit automatisch onderdrukt.
admin-suppressions-count-singular = suppressie
admin-suppressions-count-plural = suppressies
admin-suppressions-add-title = Suppressie toevoegen
admin-suppressions-add-email-placeholder = gebruiker@voorbeeld.com
admin-suppressions-add-note-placeholder = Optionele notitie (nalevingsverzoek, enz.)
admin-suppressions-adding = Toevoegen…
admin-suppressions-add = Toevoegen
admin-suppressions-empty-title = Geen suppressies
admin-suppressions-empty-description = Hard-bounced ontvangers en handmatig toegevoegde adressen verschijnen hier.
admin-suppressions-bounce-count-title = { $count } keer gebounced
admin-suppressions-remove = Verwijderen
admin-suppressions-confirm-title = Verwijderen van suppressielijst?
admin-suppressions-confirm-message = Toekomstige verzendingen naar dit adres worden normaal geprobeerd. Als de oorspronkelijke fout een harde bounce was, mislukken ze waarschijnlijk en worden ze opnieuw onderdrukt.
admin-suppressions-confirm-keep = Onderdrukt houden
admin-suppressions-load-more = Meer laden
admin-suppressions-show-all = Alles tonen
admin-suppressions-loading-more = Laden…
admin-suppressions-error-load = Kon suppressies niet laden
admin-suppressions-error-load-more = Kon meer niet laden
admin-suppressions-error-add = Kon suppressie niet toevoegen
admin-suppressions-error-remove = Kon niet verwijderen
admin-suppressions-reason-hard-bounce = harde bounce
admin-suppressions-reason-manual = handmatig
admin-suppressions-erased-address = Gewist adres

# Beheer: uitgaande-e-mailwachtrij.
admin-email-queue-title = Uitgaande-e-mailwachtrij
admin-email-queue-description = Duurzame registratie van elke verzendpoging. De worker leegt openstaande rijen elke paar seconden; mislukte verzendingen worden opnieuw geprobeerd met exponentiële backoff. Gebruik deze weergave om te onderzoeken waarom een melding niet is verstuurd.
admin-email-queue-stat-pending = In behandeling
admin-email-queue-stat-oldest = Oudste: { $age }
admin-email-queue-stat-sent = Verzonden
admin-email-queue-stat-failed = Mislukt (opnieuw proberen)
admin-email-queue-stat-dead = Dood (geen herhaling)
admin-email-queue-filter-status = Status
# MACHINE TRANSLATION, pending native review
admin-email-queue-filter-ticket = Ticketnummer
admin-email-queue-filter-ticket-placeholder = 42
admin-email-queue-filter-domain = Domein van ontvanger
admin-email-queue-filter-domain-placeholder = voorbeeld.com
admin-email-queue-clear-filters = Filters wissen
admin-email-queue-status-pending = in behandeling
admin-email-queue-status-sending = verzenden
admin-email-queue-status-sent = verzonden
admin-email-queue-status-failed = mislukt
admin-email-queue-status-dead = dood
admin-email-queue-status-suppressed = onderdrukt
admin-email-queue-empty-title = Geen uitgaande e-mails
admin-email-queue-empty-description = Er zijn recent geen antwoorden verstuurd, of de filters sluiten alle rijen uit.
admin-email-queue-bounced = Bounce
admin-email-queue-bounced-with-diagnostic = Bounce: { $diagnostic }
admin-email-queue-bounced-no-diagnostic = Bounce (geen upstream-diagnose vastgelegd)
admin-email-queue-attempts-title = { $count } poging(en)
admin-email-queue-retry-now = Nu opnieuw proberen
admin-email-queue-cancel = Annuleren
admin-email-queue-details = Details
admin-email-queue-hide = Verbergen
admin-email-queue-field-recipient = Ontvanger
admin-email-queue-field-channel = Kanaal
admin-email-queue-field-ticket = Ticket
admin-email-queue-field-comment = Reactie
admin-email-queue-field-next-attempt = Volgende poging
admin-email-queue-field-sent-at = Verzonden om
admin-email-queue-field-failed-at = Mislukt om
admin-email-queue-field-smtp-code = SMTP-code
admin-email-queue-field-last-error = Laatste fout
admin-email-queue-field-bounced-at = Gebounced om
admin-email-queue-field-bounce-recipient = Bounce-ontvanger
admin-email-queue-field-bounce-reason = Reden van bounce
admin-email-queue-load-more = Meer laden
admin-email-queue-show-all = Alles tonen
admin-email-queue-loading-more = Laden…
admin-email-queue-confirm-title = E-mail in wachtrij annuleren?
admin-email-queue-confirm-message = De e-mail wordt als onderdrukt gemarkeerd en niet verzonden.
admin-email-queue-confirm-yes = Verzending annuleren
admin-email-queue-confirm-no = Behouden
admin-email-queue-error-load = Kon e-mailwachtrij niet laden
admin-email-queue-error-load-more = Kon meer wachtrij-items niet laden
admin-email-queue-error-stats = Kon statistieken niet laden
admin-email-queue-error-retry = Opnieuw proberen mislukt
admin-email-queue-error-cancel = Annuleren mislukt

# Beheer: workflowstatussen.
admin-workflow-states-title = Workflow
admin-workflow-states-description = Voeg ticketstatussen toe binnen de standaard workflowcategorieën. Categorieën liggen vast, zodat SLA, dashboards en automatisering consistent blijven werken tussen teams. Nieuwe tickets komen in de status die als standaard is gemarkeerd.
admin-workflow-states-count-singular = status
admin-workflow-states-count-plural = statussen
admin-workflow-states-default-badge = Standaard
admin-workflow-states-make-default = Standaard maken
admin-workflow-states-archive-title = Status archiveren
admin-workflow-states-archive-disabled-title = Kan standaardstatus niet archiveren
admin-workflow-states-archive-confirm-title = Status archiveren?
admin-workflow-states-archive-confirm-label = Archiveren
admin-workflow-states-archive-confirm = "{ $name }" archiveren? Bestaande tickets behouden deze status.
admin-workflow-states-empty-category = Geen statussen in deze categorie.
admin-workflow-states-add-placeholder = Statusnaam toevoegen
admin-workflow-states-add = Toevoegen
admin-workflow-states-error-name-required = Naam is vereist
admin-workflow-states-error-load = Kon workflowstatussen niet laden
admin-workflow-states-error-save = Kon status niet opslaan
admin-workflow-states-error-default = Kon standaard niet instellen
admin-workflow-states-error-archive = Kon status niet archiveren
admin-workflow-states-error-promote-first = Promoveer eerst een andere status tot standaard voordat u deze archiveert.
admin-workflow-states-error-create = Kon status niet aanmaken
admin-workflow-states-saved = Opgeslagen
admin-workflow-states-default-flash = { $name } is nu de standaardstatus voor nieuwe tickets
admin-workflow-states-archived-flash = { $name } gearchiveerd
# Gearchiveerde statussen (machine, na te kijken door moedertaalspreker).
admin-workflow-states-archived-heading = Gearchiveerd
admin-workflow-states-archived-hint = Tickets die al een gearchiveerde status hebben, houden die, maar niemand kan hem kiezen. Zet een status terug om hem weer beschikbaar te maken.
admin-workflow-states-restore = Terugzetten
admin-workflow-states-restore-label = { $name } terugzetten
admin-workflow-states-restored-flash = { $name } staat weer in { $category }
admin-workflow-states-error-restore = Status terugzetten mislukt
admin-workflow-states-added-flash = { $name } toegevoegd aan { $category }
admin-workflow-states-sla-paused = Pauzeert SLA
admin-workflow-states-sla-running = Laat SLA lopen
admin-workflow-states-sla-paused-title = Tickets in deze status pauzeren de SLA-klok. Klik om de klok te laten lopen.
admin-workflow-states-sla-running-title = Tickets in deze status laten de SLA-klok lopen. Klik om te pauzeren.
admin-workflow-states-sla-now-paused-flash = { $name } pauzeert nu de SLA-klok
admin-workflow-states-sla-now-running-flash = { $name } laat nu de SLA-klok lopen
# Kleuren van workflowstatussen (machine, na te kijken door moedertaalspreker).
admin-workflow-states-color-slate = Leisteen
admin-workflow-states-color-gray = Amber
admin-workflow-states-color-blue = Blauw
admin-workflow-states-color-purple = Paars
admin-workflow-states-color-green = Groen
admin-workflow-states-color-subtle = Gedempt

# DRAFT (needs native-review pass): asset-kinds registry.
admin-asset-kinds-title = Activatypen
admin-asset-kinds-description = Definieer de typen activa die u bijhoudt. Elk type heeft een slug (intern gebruikt), een label en een attribuutschema in de JSON Schema-subset die beschrijft welke velden worden verzameld wanneer een activum van dat type wordt aangemaakt.
admin-asset-kinds-builtin-heading = Ingebouwde typen
admin-asset-kinds-builtin-description = Deze typen worden met Nosdesk meegeleverd. U kunt label, beschrijving en attribuutschema bewerken; de slug blijft vast zodat bestaande activa blijven werken.
admin-asset-kinds-builtin-tag = ingebouwd
admin-asset-kinds-custom-heading = Aangepaste typen
admin-asset-kinds-custom-description = Door beheerders gedefinieerde typen voor alles wat u wilt bijhouden (materialen, voertuigen, licenties). De slug is na aanmaken onveranderlijk.
admin-asset-kinds-custom-empty = Nog geen aangepaste typen. Gebruik het onderstaande formulier om er een toe te voegen.
admin-asset-kinds-create-heading = Een nieuw type aanmaken
admin-asset-kinds-create-button = Type aanmaken
admin-asset-kinds-edit = Bewerken
admin-asset-kinds-edit-schema = Bewerken
admin-asset-kinds-delete = Verwijderen
admin-asset-kinds-save = Opslaan
admin-asset-kinds-cancel = Annuleren
admin-asset-kinds-field-slug = Slug
admin-asset-kinds-field-slug-placeholder = bijv. loodgieter_onderdeel
admin-asset-kinds-field-label = Label
admin-asset-kinds-field-description = Beschrijving
admin-asset-kinds-field-icon = Pictogramnaam
admin-asset-kinds-field-sort-order = Sorteervolgorde
admin-asset-kinds-field-category = Categorie
admin-asset-kinds-field-attribute-schema = Attribuutschema (JSON)
admin-asset-kinds-category-it = IT-apparaat
admin-asset-kinds-category-logical = Logisch (licentie, abonnement)
admin-asset-kinds-category-physical = Fysiek (voertuig, uitrusting)
admin-asset-kinds-category-bulk = Bulk (gemeten op aantal en eenheid)
admin-asset-kinds-category-generic = Algemeen
admin-asset-kinds-saved = Opgeslagen

# Schema-conflict surface when an attribute_schema change would invalidate existing rows.
admin-asset-kinds-conflict-heading = { $count } existing asset(s) would no longer validate against this schema:
admin-asset-kinds-conflict-help = Fix the listed assets first, or click Force save to apply the schema change anyway. Force-saved assets stay in the database with their old attributes; the asset detail page will flag them.
admin-asset-kinds-force-save = Force save
admin-asset-kinds-created = Type aangemaakt
admin-asset-kinds-deleted = { $label } verwijderd
admin-asset-kinds-error-load = Activatypen laden mislukt
admin-asset-kinds-error-save = Type opslaan mislukt
admin-asset-kinds-error-create = Type aanmaken mislukt
admin-asset-kinds-error-delete = Type verwijderen mislukt
admin-asset-kinds-error-slug-required = Slug is verplicht
admin-asset-kinds-error-label-required = Label is verplicht
admin-asset-kinds-error-bad-schema-json = Attribuutschema is geen geldige JSON: { $error }
admin-asset-kinds-delete-confirm-title = Activatype verwijderen?
admin-asset-kinds-delete-confirm = "{ $label }" verwijderen? Bestaande activa behouden deze waarde, maar u kunt er geen nieuwe meer aanmaken totdat u het type opnieuw toevoegt.
admin-asset-kinds-new = Nieuw type
admin-asset-kinds-back-label = Terug naar activatypen
admin-asset-kinds-search-placeholder = Zoeken op label, slug of beschrijving...
admin-asset-kinds-loading = Activatypen laden...
admin-asset-kinds-empty-title = Nog geen activatypen
admin-asset-kinds-empty-description = Maak uw eerste activatype aan om te beschrijven wat uw team bijhoudt.
admin-asset-kinds-no-matches-title = Geen overeenkomende typen
admin-asset-kinds-no-matches-description = Niets komt overeen met "{ $query }". Probeer een ander woord.
admin-asset-kinds-updated = Bijgewerkt { $when }
admin-asset-kinds-delete-aria = Type { $label } verwijderen
admin-asset-kinds-delete-confirm-zero = "{ $label }" verwijderen? Geen activa gebruiken dit type op dit moment.
admin-asset-kinds-delete-confirm-with-count = "{ $label }" verwijderen? { $count } bestaande activa verwijzen naar dit type. Ze behouden de slug-waarde, maar u kunt er geen nieuwe meer aanmaken totdat het type opnieuw is toegevoegd.
admin-asset-kinds-builtin-no-delete = Ingebouwde typen kunnen niet worden verwijderd
admin-asset-kinds-create-title = Nieuw activatype
admin-asset-kinds-edit-title = Activatype bewerken
admin-asset-kinds-edit-not-found = Dit activatype is niet gevonden. Mogelijk is het in een ander tabblad verwijderd.
admin-asset-kinds-prettify = JSON opmaken
admin-asset-kinds-field-slug-hint = Kleine letters, cijfers en underscores. Voor intern gebruik; kan niet meer worden gewijzigd als het type bestaat.
admin-asset-kinds-field-slug-locked = Slug is na aanmaken vergrendeld zodat bestaande activarijen blijven herleiden.
admin-asset-kinds-field-icon-hint = Optionele pictogramnaam (bijv. "monitor", "phone"). Wordt getoond in de activakiezer.
admin-asset-kinds-field-attribute-schema-hint = JSON Schema-subset. De Bouwer-weergave is standaard; schakel naar JSON-weergave voor handmatige bewerkingen.
admin-asset-kinds-view-builder = Bouwer tonen
admin-asset-kinds-view-json = JSON tonen
# MT: pending native review (nl-NL)
asset-access-title = Toegang voor aanvragers
# MT: pending native review (nl-NL)
asset-access-description = Wat mensen met de rol aanvrager zien van de activa van deze werkruimte. Medewerkers zien altijd alle activa.
# MT: pending native review (nl-NL)
asset-access-all = Alle activa
# MT: pending native review (nl-NL)
asset-access-none = Geen
# MT: pending native review (nl-NL)
asset-access-client = Die van hun klant
# MT: pending native review (nl-NL)
asset-access-all-hint = Aanvragers zien alle activa, ook die ze niet in bezit hebben, in hun app en op de activapagina's.
# MT: pending native review (nl-NL)
asset-access-none-hint = Aanvragers zien helemaal geen activa: niet de lijst met activa, niet de activa die aan hun tickets gekoppeld zijn, en niet de apparaten of uitleningen op hun eigen profiel.
# MT: pending native review (nl-NL)
asset-access-client-hint = Aanvragers zien alleen de activa van hun klant: in de lijst met activa, bij hun tickets en op hun eigen profiel. Iemand zonder klant ziet er geen.
# MT: pending native review (nl-NL)
asset-access-saved = Toegang voor aanvragers opgeslagen
# MT: pending native review (nl-NL)
asset-access-save-failed = Toegang voor aanvragers kon niet worden opgeslagen
# MT: pending native review (nl-NL)
asset-currency-title = Valuta
# MT: pending native review (nl-NL)
asset-currency-description = De valuta waarin kosten standaard worden ingevoerd. Elk bedrag houdt de valuta waarin het is ingevoerd, dus een wijziging hier verandert nooit kosten die al zijn vastgelegd.
# MT: pending native review (nl-NL)
asset-currency-not-set = Niet ingesteld
# MT: pending native review (nl-NL)
asset-currency-set-hint = Nieuwe kosten worden standaard in { $code } ingevoerd.
# MT: pending native review (nl-NL)
asset-currency-suggested-hint = Niet ingesteld. Tot je er een kiest, stellen kostenvelden { $code } voor, op basis van de standaardtaal van de werkruimte.
# MT: pending native review (nl-NL)
asset-currency-unset-hint = Niet ingesteld. Kies de valuta waarin je team betaalt.
# MT: pending native review (nl-NL)
asset-currency-search-placeholder = Valuta zoeken
# MT: pending native review (nl-NL)
asset-currency-no-matches = Geen valuta gevonden
# MT: pending native review (nl-NL)
asset-currency-saved = Valuta opgeslagen
# MT: pending native review (nl-NL)
asset-currency-save-failed = Valuta kon niet worden opgeslagen

# Onderhoudsregistraties: namen van de ingebouwde typen, hun velden en
# uitkomsten, en waarom Verwijderen een item met registraties houdt.
# MT: pending native review (nl-NL)
asset-record-type-repair = Reparatie
# MT: pending native review (nl-NL)
asset-record-type-inspection = Inspectie
# MT: pending native review (nl-NL)
asset-record-type-preventative_maintenance = Preventief onderhoud
# MT: pending native review (nl-NL)
asset-record-type-firmware_update = Firmware-update
# MT: pending native review (nl-NL)
asset-record-field-repair-fault = Storing
# MT: pending native review (nl-NL)
asset-record-field-repair-offsite = Extern verzonden
# MT: pending native review (nl-NL)
asset-record-field-repair-expected_return = Verwacht terug
# MT: pending native review (nl-NL)
asset-record-field-repair-serial_received = Ontvangen serienummer
# MT: pending native review (nl-NL)
asset-record-field-inspection-inspector_certificate = Certificaat van de inspecteur
# MT: pending native review (nl-NL)
asset-record-field-inspection-next_due = Volgende keer
# MT: pending native review (nl-NL)
asset-record-field-preventative_maintenance-tasks_done = Uitgevoerde taken
# MT: pending native review (nl-NL)
asset-record-field-firmware_update-from_version = Van versie
# MT: pending native review (nl-NL)
asset-record-field-firmware_update-to_version = Naar versie
# MT: pending native review (nl-NL)
asset-record-outcome-repair-repaired = Gerepareerd
# MT: pending native review (nl-NL)
asset-record-outcome-repair-replaced = Vervangen
# MT: pending native review (nl-NL)
asset-record-outcome-repair-beyond_repair = Niet te repareren
# MT: pending native review (nl-NL)
asset-record-outcome-repair-no_fault_found = Geen storing gevonden
# MT: pending native review (nl-NL)
asset-record-outcome-inspection-passed = Goedgekeurd
# MT: pending native review (nl-NL)
asset-record-outcome-inspection-passed_with_notes = Goedgekeurd met opmerkingen
# MT: pending native review (nl-NL)
asset-record-outcome-inspection-failed = Afgekeurd
# MT: pending native review (nl-NL)
asset-record-outcome-preventative_maintenance-completed = Voltooid
# MT: pending native review (nl-NL)
asset-record-outcome-preventative_maintenance-partially_completed = Gedeeltelijk voltooid
# MT: pending native review (nl-NL)
asset-record-outcome-firmware_update-updated = Bijgewerkt
# MT: pending native review (nl-NL)
asset-record-outcome-firmware_update-failed = Mislukt
# MT: pending native review (nl-NL)
asset-record-outcome-firmware_update-rolled_back = Teruggedraaid
# MT: pending native review (nl-NL)
import-remove-reason-records = { $count ->
    [one] Heeft 1 onderhoudsregistratie
   *[other] Heeft { $count } onderhoudsregistraties
   }
# MT: pending native review (nl-NL)
import-remove-group-records = { $count } met onderhoudsregistraties

# Registratietypen in de instellingen: de lijst, de catalogus van ingebouwde
# typen en de editor (velden, uitkomsten, gedeelde velden, activatypen).
# MT: pending native review (nl-NL)
route-title-admin-asset-record-types = Registratietypen
# MT: pending native review (nl-NL)
route-title-admin-asset-record-types-new = Nieuw registratietype
# MT: pending native review (nl-NL)
route-title-admin-asset-record-types-edit = Registratietype bewerken
# MT: pending native review (nl-NL)
admin-nav-asset-record-types-title = Registratietypen
# MT: pending native review (nl-NL)
admin-nav-asset-record-types-description = Het soort werk dat uw team op activa registreert, met de velden en uitkomsten
# MT: pending native review (nl-NL)
admin-asset-record-types-title = Registratietypen
# MT: pending native review (nl-NL)
admin-asset-record-types-description = Het soort werk dat uw team op activa registreert, zoals reparaties en inspecties. Elk type heeft eigen velden en uitkomsten.
# MT: pending native review (nl-NL)
admin-asset-record-types-back-label = Terug naar beheer
# MT: pending native review (nl-NL)
admin-asset-record-types-back-to-list = Terug naar registratietypen
# MT: pending native review (nl-NL)
admin-asset-record-types-new = Nieuw registratietype
# MT: pending native review (nl-NL)
admin-asset-record-types-workspace-heading = Uw registratietypen
# MT: pending native review (nl-NL)
admin-asset-record-types-none = Nog geen registratietypen. Voeg hieronder een ingebouwd type toe, of maak uw eigen type.
# MT: pending native review (nl-NL)
admin-asset-record-types-show-archived = Gearchiveerde tonen ({ $count })
# MT: pending native review (nl-NL)
admin-asset-record-types-builtin-tag = ingebouwd
# MT: pending native review (nl-NL)
admin-asset-record-types-record-count = { $count ->
    [0] Geen registraties
    [one] 1 registratie
   *[other] { $count } registraties
   }
# MT: pending native review (nl-NL)
admin-asset-record-types-archived-heading = Gearchiveerd
# MT: pending native review (nl-NL)
admin-asset-record-types-archived-hint = Registraties houden een gearchiveerd type, maar niemand kan het kiezen voor nieuw werk. Open er een om het te herstellen.
# MT: pending native review (nl-NL)
admin-asset-record-types-archived-tag = Gearchiveerd
# MT: pending native review (nl-NL)
admin-asset-record-types-catalogue-heading = Toevoegen uit de catalogus
# MT: pending native review (nl-NL)
admin-asset-record-types-catalogue-hint = Ingebouwde typen, klaar voor gebruik. Na het toevoegen kunt u een type hernoemen en aanpassen zoals uw eigen typen; zolang u het niet hernoemt, volgt de naam ieders taal.
# MT: pending native review (nl-NL)
admin-asset-record-types-catalogue-outcomes = Uitkomsten:
# MT: pending native review (nl-NL)
admin-asset-record-types-add = Toevoegen
# MT: pending native review (nl-NL)
admin-asset-record-types-add-aria = { $name } toevoegen
# MT: pending native review (nl-NL)
admin-asset-record-types-added = { $name } toegevoegd
# MT: pending native review (nl-NL)
admin-asset-record-types-error-load = De registratietypen konden niet worden geladen
# MT: pending native review (nl-NL)
admin-asset-record-types-error-add = Het registratietype kon niet worden toegevoegd
# MT: pending native review (nl-NL)
admin-asset-record-types-create-title = Nieuw registratietype
# MT: pending native review (nl-NL)
admin-asset-record-types-edit-title = Registratietype bewerken
# MT: pending native review (nl-NL)
admin-asset-record-types-not-found = Dit registratietype bestaat niet, of is verwijderd.
# MT: pending native review (nl-NL)
admin-asset-record-types-field-name = Naam
# MT: pending native review (nl-NL)
admin-asset-record-types-field-name-builtin-hint = Laat leeg om de ingebouwde naam te gebruiken, getoond in ieders taal.
# MT: pending native review (nl-NL)
admin-asset-record-types-reset-name = De ingebouwde naam gebruiken ({ $name })
# MT: pending native review (nl-NL)
admin-asset-record-types-field-slug = Slug
# MT: pending native review (nl-NL)
admin-asset-record-types-field-slug-hint = Kleine letters, cijfers en underscores. Imports en de API gebruiken deze, en hij kan later niet meer veranderen.
# MT: pending native review (nl-NL)
admin-asset-record-types-field-slug-locked = De slug blijft vast, zodat imports en de API dit type blijven vinden.
# MT: pending native review (nl-NL)
admin-asset-record-types-field-description = Beschrijving
# MT: pending native review (nl-NL)
admin-asset-record-types-look-heading = Pictogram en kleur
# MT: pending native review (nl-NL)
admin-asset-record-types-field-icon = Pictogram
# MT: pending native review (nl-NL)
admin-asset-record-types-field-color = Kleur
# MT: pending native review (nl-NL)
admin-asset-record-types-color-add = Kleur toevoegen
# MT: pending native review (nl-NL)
admin-asset-record-types-color-remove = Kleur verwijderen
# MT: pending native review (nl-NL)
admin-asset-record-types-fields-heading = Velden
# MT: pending native review (nl-NL)
admin-asset-record-types-fields-hint = De gegevens die een registratie van dit type vastlegt. Ze staan in deze volgorde op het registratieformulier en in importsjablonen.
# MT: pending native review (nl-NL)
admin-asset-record-types-fields-empty-title = Nog geen velden
# MT: pending native review (nl-NL)
admin-asset-record-types-fields-empty-description = Voeg een veld toe om nog een gegeven vast te leggen bij elke registratie van dit type.
# MT: pending native review (nl-NL)
admin-asset-record-types-fields-add = Veld toevoegen
# MT: pending native review (nl-NL)
admin-asset-record-types-outcomes-heading = Uitkomsten
# MT: pending native review (nl-NL)
admin-asset-record-types-outcomes-hint = Hoe het werk afliep. Elke uitkomst heeft een categorie, waarop rapporten groeperen en die bepaalt wat de uitkomst doet.
# MT: pending native review (nl-NL)
admin-asset-record-types-outcomes-empty = Geen uitkomsten. Registraties van dit type vragen niet hoe het werk afliep.
# MT: pending native review (nl-NL)
admin-asset-record-types-outcome-name = Naam
# MT: pending native review (nl-NL)
admin-asset-record-types-outcome-name-placeholder = Bijvoorbeeld Goedgekeurd
# MT: pending native review (nl-NL)
admin-asset-record-types-outcome-category = Categorie
# MT: pending native review (nl-NL)
admin-asset-record-types-outcome-move-up = Omhoog
# MT: pending native review (nl-NL)
admin-asset-record-types-outcome-move-down = Omlaag
# MT: pending native review (nl-NL)
admin-asset-record-types-outcome-remove = Uitkomst verwijderen
# MT: pending native review (nl-NL)
admin-asset-record-types-outcome-add = Uitkomst toevoegen
# MT: pending native review (nl-NL)
admin-asset-record-types-category-done = Gedaan
# MT: pending native review (nl-NL)
admin-asset-record-types-category-done-hint = Het werk is gedaan.
# MT: pending native review (nl-NL)
admin-asset-record-types-category-not_done = Niet gedaan
# MT: pending native review (nl-NL)
admin-asset-record-types-category-not_done-hint = Het werk is niet afgemaakt, of het activum is afgekeurd.
# MT: pending native review (nl-NL)
admin-asset-record-types-category-no_fault = Geen storing
# MT: pending native review (nl-NL)
admin-asset-record-types-category-no_fault-hint = Er was niets mis, dus er hoefde niets te gebeuren.
# MT: pending native review (nl-NL)
admin-asset-record-types-category-replaced = Vervangen
# MT: pending native review (nl-NL)
admin-asset-record-types-category-replaced-hint = Het activum is omgeruild voor een ander, waarnaar de registratie kan verwijzen.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-heading = Gedeelde velden
# MT: pending native review (nl-NL)
admin-asset-record-types-core-hint = Elk registratietype heeft deze velden, zodat rapporten ze tussen typen kunnen vergelijken. Verberg de velden die dit type niet gebruikt.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-mode-hidden = Verborgen
# MT: pending native review (nl-NL)
admin-asset-record-types-core-mode-optional = Optioneel
# MT: pending native review (nl-NL)
admin-asset-record-types-core-mode-required = Verplicht
# MT: pending native review (nl-NL)
admin-asset-record-types-core-summary = Samenvatting
# MT: pending native review (nl-NL)
admin-asset-record-types-core-summary-hint = Een korte notitie over wat er is gedaan.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-outcome = Uitkomst
# MT: pending native review (nl-NL)
admin-asset-record-types-core-outcome-hint = Een van de uitkomsten hierboven.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-vendor = Leverancier
# MT: pending native review (nl-NL)
admin-asset-record-types-core-vendor-hint = Wie het werk deed: een bedrijf, of uw eigen technicus.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-reference = Referentie
# MT: pending native review (nl-NL)
admin-asset-record-types-core-reference-hint = Een opdracht-, RMA- of factuurnummer.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-cost = Kosten
# MT: pending native review (nl-NL)
admin-asset-record-types-core-cost-hint = Wat het werk kostte.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-ticket = Ticket
# MT: pending native review (nl-NL)
admin-asset-record-types-core-ticket-hint = Het ticket waarvoor het werk was.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-holder = Houder
# MT: pending native review (nl-NL)
admin-asset-record-types-core-holder-hint = Wie het activum op dat moment had.
# MT: pending native review (nl-NL)
admin-asset-record-types-core-location = Locatie
# MT: pending native review (nl-NL)
admin-asset-record-types-core-location-hint = Waar het activum op dat moment was.
# MT: pending native review (nl-NL)
admin-asset-record-types-kinds-heading = Activatypen
# MT: pending native review (nl-NL)
admin-asset-record-types-kinds-hint = De activa die dit type aanbieden wanneer iemand een registratie toevoegt.
# MT: pending native review (nl-NL)
admin-asset-record-types-kinds-all = Elk activatype
# MT: pending native review (nl-NL)
admin-asset-record-types-kinds-some = Gekozen activatypen
# MT: pending native review (nl-NL)
admin-asset-record-types-conflict-heading = { $count ->
    [one] 1 registratie van dit type zou niet meer bij deze wijziging passen.
   *[other] { $count } registraties van dit type zouden niet meer bij deze wijziging passen.
   }
# MT: pending native review (nl-NL)
admin-asset-record-types-conflict-asset-tagged = { $name } ({ $tag })
# MT: pending native review (nl-NL)
admin-asset-record-types-conflict-help = Sla toch op om de wijziging te houden: de registraties houden wat ze hebben, en u kunt ze daarna corrigeren. Of maak de wijziging ongedaan en sla opnieuw op.
# MT: pending native review (nl-NL)
admin-asset-record-types-force-save = Toch opslaan
# MT: pending native review (nl-NL)
admin-asset-record-types-cancel = Annuleren
# MT: pending native review (nl-NL)
admin-asset-record-types-save = Opslaan
# MT: pending native review (nl-NL)
admin-asset-record-types-create = Registratietype maken
# MT: pending native review (nl-NL)
admin-asset-record-types-created = Registratietype gemaakt
# MT: pending native review (nl-NL)
admin-asset-record-types-saved = Registratietype opgeslagen
# MT: pending native review (nl-NL)
admin-asset-record-types-archive = Archiveren
# MT: pending native review (nl-NL)
admin-asset-record-types-restore = Herstellen
# MT: pending native review (nl-NL)
admin-asset-record-types-archived = { $name } gearchiveerd
# MT: pending native review (nl-NL)
admin-asset-record-types-restored = { $name } hersteld
# MT: pending native review (nl-NL)
admin-asset-record-types-delete = Verwijderen
# MT: pending native review (nl-NL)
admin-asset-record-types-delete-title = Registratietype verwijderen
# MT: pending native review (nl-NL)
admin-asset-record-types-delete-confirm = { $name } verwijderen? Geen enkele registratie gebruikt het.
# MT: pending native review (nl-NL)
admin-asset-record-types-deleted = { $name } verwijderd
# MT: pending native review (nl-NL)
admin-asset-record-types-error-save = Het registratietype kon niet worden opgeslagen
# MT: pending native review (nl-NL)
admin-asset-record-types-error-delete = Het registratietype kon niet worden verwijderd
# MT: pending native review (nl-NL)
admin-asset-record-types-error-name-required = Geef het registratietype een naam.
# MT: pending native review (nl-NL)
admin-asset-record-types-error-slug-required = Geef het registratietype een slug.
# MT: pending native review (nl-NL)
admin-asset-record-types-error-outcome-name = Geef elke uitkomst een naam.
# MT: pending native review (nl-NL)
admin-asset-record-types-error-kinds = Kies ten minste één activatype, of bied het type aan voor elk activatype.
# MT: pending native review (nl-NL)
admin-asset-record-types-error-slug-taken = Een ander registratietype gebruikt die slug al.
# MT: pending native review (nl-NL)
admin-asset-record-types-error-slug-reserved = Die slug hoort bij een ingebouwd type. Voeg dat toe uit de catalogus.
# MT: pending native review (nl-NL)
admin-asset-record-types-error-schema-json = De velden zijn geen geldige JSON: { $error }

# Getypte attribuutbouwer.
asset-kind-attribute-editor-add = Attribuut toevoegen
asset-kind-attribute-editor-empty-title = Nog geen attributen
asset-kind-attribute-editor-empty-description = Klik op "Attribuut toevoegen" om een veld te beschrijven dat het activaformulier moet verzamelen.
asset-kind-attribute-editor-parse-error = Schema kan niet worden geparsed: { $error }. Schakel naar JSON-weergave om dit direct op te lossen.
asset-kind-attribute-row-move = Positie
asset-kind-attribute-row-move-up = Omhoog verplaatsen
asset-kind-attribute-row-move-down = Omlaag verplaatsen
asset-kind-attribute-row-remove = Attribuut verwijderen
asset-kind-attribute-row-name = Naam
asset-kind-attribute-row-name-placeholder = bijv. serial_number
asset-kind-attribute-row-name-hint = Kleine letters, cijfers en underscores. Wordt gebruikt als JSON-sleutel.
asset-kind-attribute-row-name-invalid = Moet bestaan uit kleine letters, cijfers of underscores, en beginnen met een letter.
asset-kind-attribute-row-kind = Type
asset-kind-attribute-row-required = Verplicht
asset-kind-attribute-row-description = Beschrijving
asset-kind-attribute-row-description-placeholder = Optionele hulptekst onder het veld
asset-kind-attribute-row-raw-warning = Niet-herkende eigenschapsvorm. Bewerk dit attribuut via JSON-weergave; de bouwer behoudt het bij opslaan.
asset-kind-attribute-row-max-length = Max lengte
asset-kind-attribute-row-pattern = Patroon (regex)
asset-kind-attribute-row-pattern-hint = Optioneel. POSIX regex; bijv. ^[A-Z0-9-]+$ voor hoofdletters + cijfers.
asset-kind-attribute-row-minimum = Minimum
asset-kind-attribute-row-maximum = Maximum
asset-kind-attribute-row-enum-values = Toegestane waarden
asset-kind-attribute-row-enum-remove = Waarde { $value } verwijderen
asset-kind-attribute-row-enum-add-placeholder = Typ een waarde, druk op Enter
asset-kind-attribute-row-enum-empty = Voeg minstens één toegestane waarde toe.
asset-kind-attribute-kind-text = Tekst
asset-kind-attribute-kind-email = E-mail
asset-kind-attribute-kind-url = URL
asset-kind-attribute-kind-number = Getal (geheel)
asset-kind-attribute-kind-decimal = Decimaal
asset-kind-attribute-kind-boolean = Ja / Nee
asset-kind-attribute-kind-date = Datum
asset-kind-attribute-kind-datetime = Datum en tijd
asset-kind-attribute-kind-select = Eén keuze
asset-kind-attribute-kind-multi_select = Meerdere keuzes
asset-kind-attribute-kind-user = Gebruikersverwijzing
asset-kind-attribute-kind-asset = Activaverwijzing
asset-kind-attribute-kind-raw = Aangepast (alleen-lezen)
asset-kind-attribute-user-loading = Gebruikers laden...
asset-kind-attribute-user-none = Geen gebruiker geselecteerd
asset-kind-attribute-user-load-error = Kan gebruikers niet laden
asset-kind-attribute-row-asset-scope = Beperken tot activatype
asset-kind-attribute-row-asset-scope-any = Elk type
asset-kind-attribute-row-asset-scope-hint = Beperkt de invoerkiezer tot activa van het gekozen type. Laat op "Elk type" om verwijzingen naar elk actief toe te staan.
asset-kind-attribute-asset-loading = Activa laden...
asset-kind-attribute-asset-none = Geen actief geselecteerd
asset-kind-attribute-asset-load-error = Kan activa niet laden
asset-kind-attribute-asset-empty-for-scope = Nog geen activa van type "{ $kind }".

admin-nav-asset-kinds-title = Activatypen
admin-nav-asset-kinds-description = Definieer de activatypen die u bijhoudt en de attributen per type

# Beheer-chrome.
admin-back-to-dashboard = Terug naar dashboard
admin-heading = Beheer
admin-search-placeholder = Zoeken in instellingen...
admin-search-empty = Geen instellingen komen overeen met "{ $query }"
admin-clear-search = Zoekopdracht wissen
admin-index-subtitle = Beheer uw systeeminstellingen, integraties en werkruimteconfiguratie

# Groep "Hulpportaal" (machine, pending native review)

admin-nav-groups-title = Groepen
admin-nav-groups-description = Beheer gebruikersgroepen en lidmaatschappen
admin-nav-categories-title = Categorieën
admin-nav-categories-description = Ticketcategorieën en zichtbaarheid per groep configureren
# MACHINE TRANSLATION, pending native review
admin-nav-rules-title = Regels
admin-nav-rules-description = Stappen die op tickets worden uitgevoerd, vanzelf of wanneer een agent ze toepast
admin-nav-workflow-title = Workflow
admin-nav-workflow-description = Voeg ticketstatussen toe binnen de standaard workflowcategorieën
admin-nav-sla-title = SLA
admin-nav-sla-description = Servicelevel-beleid en kalenders voor werktijden
admin-nav-canned-responses-title = Opgeslagen antwoorden
admin-nav-canned-responses-description = Herbruikbare antwoordsjablonen met variabelen
admin-nav-api-tokens-title = API-tokens
admin-nav-api-tokens-description = Beheer API-tokens voor programmatische toegang
admin-nav-webhooks-title = Webhooks
admin-nav-webhooks-description = Configureer webhooks om gebeurtenissen naar externe services te sturen
admin-nav-plugins-title = Plug-ins
admin-nav-plugins-description = Beheer geïnstalleerde plug-ins en integraties
admin-nav-ldap-title = LDAP / Active Directory
admin-nav-ldap-description = Synchroniseer gebruikers en groepen vanuit een LDAP- of Active Directory-server
admin-nav-data-import-title = Gegevensimport
# MT: pending native review (nl-NL)
admin-nav-data-import-description = Importeer uit spreadsheets, documentatie-exports of een andere Nosdesk, en synchroniseer met een directory
admin-nav-audit-log-title = Auditlogboek
admin-nav-audit-log-description = Forensisch overzicht van wijzigingen, gevoed door triggers per tabel
admin-nav-branding-title = Branding
admin-nav-branding-description = Pas het uiterlijk en de branding van de applicatie aan
# MACHINE TRANSLATION, pending native review (verified sending domain)
admin-nav-workspaces-title = Werkruimtes

# MACHINE TRANSLATION, pending native review (verified sending domain)
route-title-admin-email-sending-domain = Verzenddomein
email-domain-setup-intro = Voer het adres in waarvandaan je helpdesk moet verzenden. Wij geven je één DNS-record om te publiceren.
email-domain-from-name-label = Afzendernaam
email-domain-from-name-placeholder = Acme Support
email-domain-from-email-label = Afzenderadres
email-domain-from-email-placeholder = support@jouwbedrijf.com
email-domain-from-email-help = Wij ondertekenen e-mail voor het domein van dit adres.
email-domain-setup-button = Verzenddomein instellen
email-domain-status-verified = Geverifieerd
email-domain-status-pending = Verificatie in behandeling
email-domain-record-instructions = Voeg dit TXT-record toe bij je DNS-provider en controleer daarna de verificatie.
email-domain-record-name-label = Recordnaam
email-domain-record-value-label = Recordwaarde
email-domain-copy = Kopiëren
email-domain-copied = Gekopieerd naar klembord
email-domain-dns-propagation-note = DNS-wijzigingen kunnen even duren voordat ze zijn doorgevoerd.
email-domain-verify-button = Verificatie controleren
email-domain-test-button = Test-e-mail versturen
email-domain-remove-button = Verwijderen
email-domain-setup-success = Verzenddomein ingesteld. Publiceer het DNS-record en verifieer daarna.
email-domain-verified-success = Je verzenddomein is geverifieerd.
email-domain-pending-still = Nog niet geverifieerd. Het DNS-record wordt mogelijk nog doorgevoerd.
email-domain-removed = Verzenddomein verwijderd.
email-domain-error-load = Kan instellingen voor verzenddomein niet laden.
email-domain-error-setup = Kan het verzenddomein niet instellen.
email-domain-error-verify = Kan het verzenddomein niet verifiëren.
email-domain-error-test = Kan de test-e-mail niet versturen.
email-domain-error-remove = Kan het verzenddomein niet verwijderen.
# MACHINE TRANSLATION, pending native review
email-domain-dns-title = DNS-status
# MACHINE TRANSLATION, pending native review
email-domain-dns-description = Live controle van de e-mailauthenticatierecords van dit domein.
# MACHINE TRANSLATION, pending native review
email-domain-dns-check-button = DNS controleren
email-domain-dns-dkim = DKIM
email-domain-dns-dmarc = DMARC
email-domain-dns-spf = SPF
email-domain-dns-mx = MX
# MACHINE TRANSLATION, pending native review
email-domain-error-dns-check = Kon de DNS-controle niet uitvoeren.

email-mode-heading = Hoe deze werkruimte verzendt
email-mode-subtitle = Kies het adres en de server waarmee de e-mail van je helpdesk wordt verzonden. Elke optie bewaart haar instellingen, dus je kunt altijd terugschakelen.
email-mode-in-use = In gebruik
email-mode-default-title = Serverstandaard
email-mode-default-body = De SMTP-server die in de omgeving van deze server is ingesteld.
email-mode-default-body-managed = Nosdesk verzendt vanaf het ingebouwde adres van je werkruimte.
email-mode-domain-title = Je domein
email-mode-domain-body = Verzend vanaf je eigen adres via de SMTP van de server, ondertekend met DKIM.
email-mode-domain-body-managed = Verzend vanaf je eigen adres via Nosdesk, ondertekend met DKIM.
email-mode-relay-title = Je SMTP-server
email-mode-relay-body = Verzend via Microsoft 365, Google Workspace, Amazon SES of een andere SMTP-server.
email-mode-error-switch = Kon de verzendwijze van deze werkruimte niet wijzigen.
email-mode-cancel = Annuleren
email-default-env-note = Ingesteld door de beheerder van de server in de omgeving. Wijzig ze in het .env-bestand of de Docker-omgeving en herstart.
email-default-managed-note = E-mail wordt verzonden vanaf het ingebouwde adres van je werkruimte en afgeleverd door Nosdesk. Klanten kunnen er rechtstreeks op antwoorden.
email-default-not-configured = De server heeft geen SMTP-instellingen, dus in deze modus wordt niets verzonden. Stel de variabelen hieronder in of kies een andere optie.
email-default-env-vars = Omgevingsvariabelen
# Server default sign-in (machine, pending native review)
email-default-auth-label = Aanmelden
email-default-auth-password = Gebruikersnaam en wachtwoord
email-default-auth-none = Geen authenticatie
email-default-auth-ignored = Inloggegevens genegeerd op een onversleutelde verbinding
email-default-config-error = De SMTP-instellingen van de server zijn niet bruikbaar: { $error }
email-default-use-button = Serverstandaard gebruiken
email-default-now-active = Deze werkruimte verzendt nu met de serverstandaard.
email-domain-setup-intro-self-hosted = Voer het adres in waarvan je helpdesk moet verzenden. E-mail gaat via de SMTP-instellingen van de server, ondertekend voor je domein, en je publiceert één DNS-record.
email-domain-use-button = Verzenden vanaf dit domein
email-domain-now-active = Deze werkruimte verzendt nu vanaf haar domein.
email-domain-pending-fallback-note = Totdat het domein is geverifieerd, wordt e-mail verzonden met de serverstandaard.
email-domain-error-from-moved = Het afzenderadres staat niet meer op dit domein. Stel het domein opnieuw in om ervan te verzenden.
email-domain-remove-confirm-title = Verzenddomein verwijderen?
email-domain-remove-confirm-message = De DKIM-sleutel wordt verwijderd en de werkruimte gaat terug naar de serverstandaard. Het domein opnieuw instellen vereist een nieuw DNS-record.
# MACHINE TRANSLATION, pending native review
email-domain-connect-intro = { $provider } host de DNS van dit domein en kan het record voor u toevoegen.
email-domain-connect-button = { $provider } koppelen
email-domain-connect-manual = Of voeg het record zelf toe:
email-domain-connect-dmarc-intro = Dit domein heeft geen DMARC-record. { $provider } kan er een toevoegen dat alleen controleert (p=none), zodat niets wordt geweigerd.
email-domain-connect-dmarc-button = DMARC toevoegen met { $provider }
email-domain-connect-verified = Het record is toegevoegd en uw verzenddomein is geverifieerd.
email-domain-connect-pending = Het record is toegevoegd. Verificatie kan enkele minuten duren terwijl de DNS wordt bijgewerkt; controleer het straks opnieuw.
email-domain-connect-dmarc-added = Het DMARC-record is toegevoegd. DNS-gezondheid toont het zodra de DNS is bijgewerkt.
email-domain-connect-cancelled = De DNS-instelling is geannuleerd. U kunt het record zelf toevoegen.
email-domain-connect-failed = Uw DNS-provider kon het record niet toevoegen. U kunt het zelf toevoegen.
email-domain-connect-error-start = Kan de DNS-instelling niet starten.
email-domain-connect-error-return = Kan de DNS-instelling niet voltooien.
email-domain-connect-blocked = Er staat al een ander TXT-record onder deze naam. Vervang het bij uw DNS-provider door het record hieronder; het onze ernaast toevoegen zou DKIM breken.
email-domain-dkim-conflict = Er staan meerdere TXT-records onder deze naam, waardoor ontvangers DKIM niet kunnen controleren. Verwijder de andere zodat alleen het record hieronder overblijft.
email-domain-connect-dmarc-conflict = Het domein heeft nu meer dan één DMARC-record. Verwijder het overtollige record bij uw DNS-provider zodat er één overblijft.
email-domain-connect-retry = Opnieuw proberen
email-relay-provider-label = Provider
email-relay-preset-other = Anders
email-relay-preset-m365-help = De mailbox moet SMTP AUTH ingeschakeld hebben. Microsoft schakelt aanmelden met wachtwoord voor SMTP vanaf eind 2026 standaard uit, dus controleer of je tenant het nog toestaat.
email-relay-preset-google-help = Meld je aan met het adres van het account en een app-wachtwoord (vereist verificatie in twee stappen). Gebruik voor Googles relay op basis van IP-toelating smtp-relay.gmail.com en laat de gebruikersnaam leeg.
email-relay-preset-ses-help = Gebruik het endpoint van je regio en de SMTP-gegevens uit de SES-console (niet je AWS-toegangssleutels). Het afzenderdomein moet in SES geverifieerd zijn.
email-relay-preset-mailgun-help = Gebruik de SMTP-gegevens uit de instellingen van je domein. Domeinen in de EU-regio gebruiken smtp.eu.mailgun.org.
email-relay-preset-postmark-help = Gebruik een server-API-token als gebruikersnaam én als wachtwoord.
email-relay-host-label = Server
email-relay-port-label = Poort
email-relay-security-label = Beveiliging
email-relay-security-none = Geen
email-relay-username-label = Gebruikersnaam
email-relay-password-label = Wachtwoord
email-relay-password-stored = Opgeslagen. Laat leeg om het te behouden.
email-relay-password-remove = Opgeslagen wachtwoord verwijderen
email-relay-password-removed = Opgeslagen wachtwoord verwijderd.
email-relay-no-username-warning = Leeg verzendt zonder aan te melden. Je server moet e-mail van het adres van deze server accepteren.
email-relay-from-help = Je SMTP-server moet verzenden als dit adres toestaan.
email-relay-port-465-needs-tls = Poort 465 vereist TLS. Gebruik 587 voor STARTTLS.
email-relay-port-587-needs-starttls = Poort 587 vereist STARTTLS. Gebruik 465 voor TLS.
email-relay-port-25-warning = Poort 25 is voor relay tussen servers en wordt vaak geblokkeerd. Gebruik liever 587 of 465.
email-relay-plaintext-warning = Zonder beveiliging gaan het wachtwoord en de e-mail onversleuteld over het netwerk. Gebruik dit alleen voor een relay op een vertrouwd netwerk.
email-relay-test-and-use = Testen en gebruiken
email-relay-test-and-save = Testen en opslaan
email-relay-test-only = Alleen test verzenden
email-relay-test-note = Tests sturen één bericht naar jou.
email-relay-save-anyway = Toch opslaan
email-relay-saved = SMTP-server opgeslagen.
email-relay-now-active = Deze werkruimte verzendt nu via je SMTP-server.
email-relay-error-save = Kon de SMTP-server niet opslaan.
email-relay-error-host = Voer een servernaam in zoals smtp.example.com, zonder poort of https://.
email-relay-error-port = Voer een poort in tussen 1 en 65535.
email-relay-error-port-security = Deze poort en beveiligingsinstelling werken niet samen.
email-relay-error-from = Voer een geldig afzenderadres in.
email-relay-error-password-required = Voer het wachtwoord in. Het opgeslagen wachtwoord wordt alleen gebruikt voor de opgeslagen server en gebruikersnaam.
email-relay-error-rate-limited = Te veel tests. Wacht een paar minuten en probeer het opnieuw.
email-relay-dns-description = Live controle van het afzenderdomein. Het SPF-record moet je provider bevatten.
email-test-heading = Verzenden testen
email-test-description = Stuurt je een testbericht met wat deze werkruimte nu gebruikt.
email-test-ok-title = Geaccepteerd door de server
email-test-ok-hint = Controleer { $to } op het testbericht. Geaccepteerd betekent dat de server het heeft aangenomen; het kan nog een minuut duren of in spam terechtkomen.
email-test-dns-title = Server niet gevonden
email-test-dns-hint = Controleer de servernaam op typfouten.
email-test-egress-blocked-title = Verbinding niet toegestaan
email-test-egress-blocked-hint = Privé- en interne adressen worden geblokkeerd. De beheerder van de server kan een host toestaan met NOSDESK_OUTBOUND_ALLOWED_HOSTS.
email-test-egress-blocked-hosted-hint = Privé- en interne adressen worden geblokkeerd. Gebruik de openbare servernaam van je provider.
email-test-connect-title = Kon geen verbinding maken
email-test-connect-hint = Controleer de poort en of uitgaande verbindingen daarop zijn toegestaan.
email-test-tls-title = Beveiligde verbinding mislukt
email-test-tls-hint = Controleer of de beveiliging bij de poort past: STARTTLS op 587, TLS op 465.
email-test-auth-title = Aanmelden geweigerd
email-test-auth-hint = Controleer de gebruikersnaam en het wachtwoord. Veel providers vereisen een app-wachtwoord of ingeschakeld SMTP-aanmelden voor de mailbox.
email-test-rejected-title = Bericht geweigerd
email-test-rejected-hint = De server staat verzenden vanaf dit afzenderadres mogelijk niet toe.
email-test-timeout-title = Geen antwoord op tijd
email-test-timeout-hint = Controleer de poort en eventuele firewalls tussen de twee servers.
email-test-incomplete-title = Niets om mee te verzenden
email-test-incomplete-hint = Deze werkruimte heeft nog geen werkende verzendinstelling.
email-test-invalid-title = Instellingen onvolledig
email-test-invalid-hint = Controleer de velden hierboven.
email-test-unknown-title = De test is mislukt
email-test-unknown-hint = Het antwoord van de server staat hieronder.

imap-preset-google-help = Schakel IMAP in bij de Gmail-instellingen en meld je daarna aan met een app-wachtwoord (vereist verificatie in twee stappen).
imap-preset-m365-help = Microsoft 365 accepteert geen wachtwoorden meer via IMAP, dus de mailboxen kunnen zo niet worden opgehaald. Stuur de mailbox in plaats daarvan door naar een werkruimteadres.
imap-preset-m365-forwarding-link = Doorsturen instellen
imap-test-ok-title = Aangemeld
imap-test-ok-hint = De server accepteerde de aanmelding en de mailbox is geopend.
imap-test-dns-title = Server niet gevonden
imap-test-dns-hint = Controleer de servernaam op typfouten.
imap-test-egress-blocked-title = Verbinding niet toegestaan
imap-test-connect-title = Kon geen verbinding maken
imap-test-connect-hint = Controleer de poort (meestal 993) en of uitgaande verbindingen daarop zijn toegestaan.
imap-test-tls-title = Beveiligde verbinding mislukt
imap-test-tls-hint = De server moet TLS aanbieden op deze poort. De meeste gebruiken 993.
imap-test-auth-title = Aanmelden geweigerd
imap-test-auth-hint = Controleer de gebruikersnaam en het wachtwoord. Veel providers vereisen een app-wachtwoord en ingeschakelde IMAP voor de mailbox.
imap-test-mailbox-title = Mailbox niet gevonden
imap-test-mailbox-hint = Controleer de mailboxnaam. De meeste servers gebruiken INBOX.
imap-test-timeout-title = Geen antwoord op tijd
imap-test-timeout-hint = Controleer de poort en eventuele firewalls tussen de twee servers.
imap-test-invalid-title = Instellingen onvolledig
imap-test-invalid-hint = Controleer de velden hierboven.
imap-test-unknown-title = De test is mislukt
imap-test-unknown-hint = Het antwoord van de server staat hieronder.
admin-nav-workspaces-description = Werkruimtes voor tenants aanmaken, archiveren en beheren, samen met hun leden.

# Admin: Workspaces (AdminWorkspacesView). Tenant lifecycle —
# create, rename, archive, restore, hard-delete.
admin-workspaces-title = Werkruimtes
admin-workspaces-description = Beheer werkruimtes voor tenants. Slugs zijn permanente identificatoren; archiveer een werkruimte voor je deze permanent verwijdert.
admin-workspaces-create = Nieuwe werkruimte
# admin-workspaces-community-cap (machine, nog na te kijken door moedertaalspreker).
admin-workspaces-community-cap = Deze zelf-gehoste installatie is beperkt tot { $max } werkruimte. Een licentie heft deze limiet op.
admin-workspaces-include-archived = Gearchiveerde tonen
admin-workspaces-loading = Werkruimtes laden…
admin-workspaces-error-load = Werkruimtes konden niet worden geladen
admin-workspaces-col-slug = Slug
admin-workspaces-col-name = Naam
admin-workspaces-col-plan = Plan
admin-workspaces-col-domain = Aangepast domein
admin-workspaces-col-status = Status
admin-workspaces-col-members = Leden
admin-workspaces-status-active = Actief
admin-workspaces-status-archived = Gearchiveerd
admin-workspaces-domain-none = —
admin-workspaces-members-link = Beheren
admin-workspaces-action-rename = Naam wijzigen
admin-workspaces-archive = Archiveren
admin-workspaces-restore = Herstellen
admin-workspaces-delete = Permanent verwijderen
admin-workspaces-delete-not-archived-hint = Archiveer deze werkruimte voor je deze permanent verwijdert
admin-workspaces-modal-create-title = Werkruimte aanmaken
admin-workspaces-modal-rename-title = Werkruimte hernoemen
admin-workspaces-field-slug = Slug
admin-workspaces-field-slug-placeholder = bijv. acme-corp
admin-workspaces-field-slug-hint = Kleine letters, cijfers en koppeltekens. Kan later niet meer worden gewijzigd.
admin-workspaces-field-name = Weergavenaam
admin-workspaces-field-name-placeholder = Acme Corporation
admin-workspaces-rename-slug-note = Slug { $slug } kan niet worden gewijzigd.
admin-workspaces-rename-submit = Naam opslaan
admin-workspaces-cancel = Annuleren
admin-workspaces-created-success = Werkruimte { $slug } aangemaakt
admin-workspaces-error-create = Werkruimte kon niet worden aangemaakt
admin-workspaces-error-archive = Werkruimte kon niet worden gearchiveerd
admin-workspaces-error-restore = Werkruimte kon niet worden hersteld
admin-workspaces-error-rename = Werkruimte kon niet worden hernoemd
admin-workspaces-error-delete = Werkruimte kon niet permanent worden verwijderd
admin-workspaces-error-slug-required = Slug is vereist
admin-workspaces-error-name-required = Naam is vereist
admin-workspaces-archive-confirm-title = Werkruimte archiveren?
admin-workspaces-archive-confirm-message = { $name } archiveren? Leden verliezen toegang totdat je de werkruimte herstelt. Je kunt deze permanent verwijderen na archivering.
admin-workspaces-archive-confirm-label = Archiveren
admin-workspaces-delete-title = Werkruimte permanent verwijderen?
admin-workspaces-delete-message = { $name } en alle bijbehorende gegevens permanent verwijderen? Deze actie kan niet ongedaan worden gemaakt.
admin-workspaces-delete-confirm = Permanent verwijderen
admin-workspaces-delete-type-label = Typ { $slug } ter bevestiging

empty-workspaces-title = Nog geen werkruimtes
empty-workspaces-description = Maak een werkruimte aan om een nieuwe tenant te onboarden.

# Admin: Workspace members (AdminWorkspaceMembersView).
admin-workspace-members-title = Leden
admin-workspace-members-back = Terug naar werkruimtes
admin-workspace-members-workspace-label = { $name } ({ $slug })
admin-workspace-members-workspace-fallback = Werkruimte #{ $id }
admin-workspace-members-description = Nodig gebruikers uit en beheer hun rollen in deze werkruimte.
admin-workspace-members-loading = Leden laden…
admin-workspace-members-error-load = Leden konden niet worden geladen
admin-workspace-members-archived-notice = Deze werkruimte is gearchiveerd. Herstel deze voor je nieuwe leden toevoegt.
admin-workspace-members-invite-heading = Lid toevoegen
admin-workspace-members-invite-user-label = Gebruiker
admin-workspace-members-invite-user-placeholder = Zoek op naam of e-mailadres…
admin-workspace-members-invite-role-label = Rol
admin-workspace-members-invite-submit = Lid toevoegen
admin-workspace-members-col-user = Gebruiker
admin-workspace-members-col-role = Rol
admin-workspace-members-col-invited = Uitgenodigd
admin-workspace-members-col-accepted = Geaccepteerd
admin-workspace-members-accepted-pending = In afwachting
admin-workspace-members-role-owner = Eigenaar
admin-workspace-members-role-admin = Beheerder
admin-workspace-members-role-agent = Agent
admin-workspace-members-role-member = Lid
admin-workspace-members-remove = Lid verwijderen
admin-workspace-members-remove-confirm-title = Lid verwijderen?
admin-workspace-members-remove-confirm-message = { $name } uit deze werkruimte verwijderen? Toegang wordt onmiddellijk ingetrokken.
admin-workspace-members-remove-confirm-label = Verwijderen
admin-workspace-members-last-owner-hint = Promoveer eerst een ander lid tot eigenaar voor je de enige eigenaar wijzigt of verwijdert.
admin-workspace-members-error-last-owner = De enige eigenaar kan niet worden gewijzigd of verwijderd. Promoveer eerst een ander lid tot eigenaar.
admin-workspace-members-error-archived = Kan geen leden toevoegen aan een gearchiveerde werkruimte.
admin-workspace-members-error-user-required = Selecteer een gebruiker om uit te nodigen.
admin-workspace-members-already-member = Deze gebruiker is al lid van deze werkruimte.
admin-workspace-members-added-success = { $name } toegevoegd aan de werkruimte
admin-workspace-members-error-add = Lid kon niet worden toegevoegd
admin-workspace-members-error-role = Rol kon niet worden bijgewerkt
admin-workspace-members-error-remove = Lid kon niet worden verwijderd

empty-workspace-members-title = No members yet
empty-workspace-members-description = Use the form above to add the first member.

# MACHINE TRANSLATION, pending native review (P1.3 workspace members)
route-title-workspace-members = Team
workspace-members-title = Team
workspace-members-invite = Teamlid uitnodigen
# workspace-members-manage-in-control-plane (machine, door een moedertaalspreker na te kijken).
workspace-members-manage-in-control-plane = Medewerkers beheren in je Nosdesk-account
workspace-members-staff-role-hint = Hun rol is een plek in je Nosdesk-account. Wijzig die daar.
workspace-members-empty-description = Nodig teamleden uit om samen te werken in deze werkruimte.
workspace-members-error-forbidden = Je kunt alleen agents en leden beheren. Het beheren van beheerders of eigenaren vereist de eigenaarsrol.
workspace-members-you = (jij)
workspace-members-search-placeholder = Teamleden zoeken…
workspace-members-col-status = Status
workspace-members-col-joined = Lid sinds
workspace-members-status-active = Actief
workspace-members-invited-label = Uitgenodigd
workspace-members-role-trigger = Rol van { $name } wijzigen (nu { $role })
workspace-members-empty-search-title = Geen overeenkomende teamleden
workspace-members-empty-search-description = Probeer een andere naam of een ander e-mailadres.

admin-nav-guest-access-title = Gasttoegang
admin-nav-guest-access-description = Bepaal wat niet-geauthenticeerde bezoekers kunnen zien en indienen
admin-nav-auth-providers-title = Aanmeldproviders
admin-nav-auth-providers-description = Configureer SSO, Microsoft Entra en lokale authenticatie
admin-nav-search-title = Zoeken
admin-nav-search-description = Beheer de zoekindex en bekijk indexeringsstatistieken
admin-nav-system-settings-title = Systeeminstellingen
admin-nav-system-settings-description = Beheer opslag, ruim oude bestanden op en systeemonderhoud
admin-nav-backup-restore-title = Back-up en herstel
admin-nav-backup-restore-description = Exporteer en herstel systeemgegevens en bijlagen

# Beheer: systeeminstellingen.
admin-system-title = Systeeminstellingen
admin-system-storage-title = Opslagbeheer
admin-system-storage-description = Verwijder oude profielfoto's en avatars die niet meer nodig zijn om schijfruimte vrij te maken.
admin-system-storage-clean = Opschonen
admin-system-storage-cleaning = Opschonen...
admin-system-storage-confirm-title = Verouderde afbeeldingen opschonen?
admin-system-storage-confirm-message = Deze actie kan niet ongedaan worden gemaakt.
admin-system-storage-confirm-label = Opschonen
admin-system-cleanup-success = Opschonen voltooid
admin-system-cleanup-failed = Opschonen mislukt
admin-system-cleanup-stat-avatars = Avatars:
admin-system-cleanup-stat-banners = Banners:
admin-system-cleanup-stat-thumbnails = Miniaturen:
admin-system-cleanup-stat-checked = Gecontroleerd:
admin-system-cleanup-stat-errors = Fouten:
admin-system-cleanup-view-errors = Fouten bekijken ({ $count })
admin-system-cleanup-error-unexpected = Er is een onverwachte fout opgetreden tijdens het opschonen van afbeeldingen
# MACHINE TRANSLATION, pending native review
admin-system-thumbnails-title = Miniaturen van profielfoto's
admin-system-thumbnails-description = Bouwt ontbrekende of verouderde avatarminiaturen opnieuw op. Bij een herstel worden miniaturen weggelaten om ruimte te besparen; voer dit uit als profielfoto's na een herstel kapot lijken. Kan altijd veilig worden uitgevoerd; alleen wat ontbreekt wordt opnieuw gegenereerd.
admin-system-thumbnails-action = Opnieuw genereren
admin-system-thumbnails-running = Bezig met genereren...
admin-system-thumbnails-success = Miniaturen opnieuw gegenereerd
admin-system-thumbnails-failed = Opnieuw genereren mislukt
admin-system-thumbnails-stat-checked = Gecontroleerd:
admin-system-thumbnails-stat-regenerated = Opnieuw gegenereerd:
admin-system-thumbnails-stat-failed = Mislukt:
admin-system-thumbnails-error-unexpected = Er is een onverwachte fout opgetreden bij het opnieuw genereren van miniaturen

# Beheer: zoekindexbeheer.
admin-search-mgmt-title = Beheer zoekindex
admin-search-mgmt-description = Beheer de zoekindex voor tickets, documentatie, activa en gebruikers.
admin-search-mgmt-stats-title = Indexstatistieken
admin-search-mgmt-refresh = Vernieuwen
admin-search-mgmt-stats-loading = Zoekindexstatistieken laden
admin-search-mgmt-total-documents = Totaal documenten
admin-search-mgmt-index-size = Indexgrootte
admin-search-mgmt-status = Status
admin-search-mgmt-status-rebuilding = Opnieuw opbouwen
admin-search-mgmt-status-ready = Gereed
admin-search-mgmt-entity-types = Entiteitstypen
admin-search-mgmt-stats-error = Kon zoekindexstatistieken niet ophalen
admin-search-mgmt-rebuild-title = Zoekindex opnieuw opbouwen
admin-search-mgmt-rebuild-description = Bouwt de volledige zoekindex opnieuw op vanuit de database. Herindexeert alle tickets, opmerkingen, documentatiepagina's, bijlagen, activa en gebruikers. Gebruik dit als zoekresultaten ontbreken of verouderd zijn.
admin-search-mgmt-rebuild = Index opnieuw opbouwen
admin-search-mgmt-rebuilding = Opnieuw opbouwen...
admin-search-mgmt-rebuild-success = Index succesvol opnieuw opgebouwd
admin-search-mgmt-rebuild-failed = Opnieuw opbouwen mislukt
admin-search-mgmt-rebuild-stat-tickets = Tickets:
admin-search-mgmt-rebuild-stat-comments = Reacties:
admin-search-mgmt-rebuild-stat-docs = Documenten:
admin-search-mgmt-rebuild-stat-attachments = Bijlagen:
admin-search-mgmt-rebuild-stat-devices = Activa:
admin-search-mgmt-rebuild-stat-users = Gebruikers:
admin-search-mgmt-rebuild-stat-projects = Projecten:
admin-search-mgmt-rebuild-stat-total = Totaal:
admin-search-mgmt-rebuild-confirm-title = Zoekindex opnieuw opbouwen?
admin-search-mgmt-rebuild-confirm-message = Dit kan even duren, afhankelijk van de hoeveelheid data.
admin-search-mgmt-rebuild-confirm-label = Opnieuw opbouwen
admin-search-mgmt-rebuild-error-unexpected = Er is een onverwachte fout opgetreden tijdens het opnieuw opbouwen van de index

# Beheer: E-mailconfiguratie.
# (machine, na te kijken door moedertaalspreker).
# (machine, na te kijken door moedertaalspreker).
admin-nav-email-delivery-title = E-mailbezorging
admin-nav-email-delivery-description = Afzenderidentiteit, domein en bezorgactiviteit
route-title-admin-email-delivery = E-mailbezorging
admin-email-delivery-title = E-mailbezorging
admin-email-delivery-description = Hoe deze werkruimte e-mail verzendt en hoe de bezorging verloopt.
admin-email-delivery-tab-setup = Instellen
admin-email-delivery-tab-activity = Activiteit
# (machine, na te kijken door moedertaalspreker).
admin-nav-channels-title = Kanalen
admin-nav-channels-description = Inkomende bronnen die tickets worden
route-title-admin-channels = Kanalen
admin-channels-list-title = Kanalen
admin-channels-list-description = Inkomende bronnen die berichten omzetten in tickets.
admin-channels-add = Kanaal toevoegen
admin-channels-add-prompt = Kies een kanaaltype
admin-channels-type-email-imap = E-mail (IMAP)
admin-channels-type-email-imap-description = Een mailbox pollen en berichten omzetten in tickets
# MT: pending native review (nl-NL)
admin-channels-type-email-managed = Werkruimte-e-mailadres
admin-channels-type-email-managed-description = Je ingebouwde supportadres; ontvangt klantmail en verzendt je antwoorden
admin-channels-type-email-forward = E-mail doorsturen
# MT: pending native review (nl-NL)
admin-channels-type-email-forward-description = Stuur je supportmailbox door naar een adres dat wij genereren; geen inloggegevens nodig
# MT: pending native review (nl-NL)
admin-channels-forwarding-title = E-mail doorsturen
# MT: pending native review (nl-NL)
admin-channels-forwarding-description = Stuur je supportmailbox door naar een gegenereerd adres en nieuwe e-mail wordt tickets. Geen mailbox-inloggegevens nodig.
# MT: pending native review (nl-NL)
admin-channels-forwarding-not-enabled = E-mail doorsturen is niet beschikbaar op deze instantie.
# MT: pending native review (nl-NL)
admin-channels-forwarding-create-heading = Doorsturen instellen
# MT: pending native review (nl-NL)
admin-channels-forwarding-create-description = Maak het kanaal aan om je doorstuuradres te genereren.
# MT: pending native review (nl-NL)
admin-channels-forwarding-name-placeholder = Kanaalnaam (optioneel)
# MT: pending native review (nl-NL)
admin-channels-forwarding-default-name = E-mail doorsturen
# MT: pending native review (nl-NL)
admin-channels-forwarding-create-button = Doorstuuradres aanmaken
# MT: pending native review (nl-NL)
admin-channels-forwarding-creating = Aanmaken...
# MT: pending native review (nl-NL)
admin-channels-forwarding-error-create = Kan het doorstuurkanaal niet aanmaken
# MT: pending native review (nl-NL)
admin-channels-forwarding-address-heading = Je doorstuuradres
# MT: pending native review (nl-NL)
admin-channels-forwarding-address-description = Stuur je supportmailbox door naar dit adres.
# MT: pending native review (nl-NL)
admin-channels-forwarding-copy = Kopiëren
# MT: pending native review (nl-NL)
admin-channels-forwarding-copied = Gekopieerd
# MT: pending native review (nl-NL)
admin-channels-forwarding-instructions-heading = Hoe door te sturen
# MT: pending native review (nl-NL)
admin-channels-forwarding-instructions-body = Voeg in je e-mailprovider een regel toe die je supportmailbox doorstuurt naar het bovenstaande adres. Nieuwe berichten komen dan binnen als tickets.
# DRAFT: machine-translated, pending native review.
admin-channels-held-heading = Onze eigen e-mail, teruggestuurd
admin-channels-held-description = Deze berichten kwamen terug op dit kanaal vanaf een adres waarvandaan wij verzenden, of dragen het kenmerk van onze eigen e-mail, dus er is niets voor aangemaakt. Meestal stuurt een mailbox onze e-mail hierheen terug. Verwerk er toch een als het echte e-mail is.
admin-channels-held-process = Toch verwerken
admin-channels-held-no-subject = (geen onderwerp)
admin-channels-held-no-sender = (geen afzender)
admin-channels-held-reason-origin-marker = Verzonden door deze werkruimte
admin-channels-held-reason-own-address = Vanaf ons verzendadres
admin-channels-held-reason-own-address-dmarc-fail = Vervalst vanaf ons verzendadres
admin-channels-held-reason-claims-account = Een doorstuurder noemt een medewerker of geverifieerd account
admin-channels-held-result-ticket = Ticket #{ $number } geopend.
admin-channels-held-result-reply = Toegevoegd als antwoord op ticket #{ $number }.
admin-channels-held-result-nothing = Verwerkt; er is niets aangemaakt.
admin-channels-held-error = Het bericht kon niet worden verwerkt
# MT: pending native review (nl-NL)
admin-nav-unrouted-inbound-title = Niet-gerouteerde inkomende e-mail
# MT: pending native review (nl-NL)
admin-nav-unrouted-inbound-description = Doorgestuurde e-mail die geen adres vond
# MT: pending native review (nl-NL)
admin-unrouted-title = Niet-gerouteerde inkomende e-mail
# MT: pending native review (nl-NL)
admin-unrouted-description = Doorgestuurde e-mail die de spam- en viruscontroles doorstond maar geen actief doorstuuradres vond, meestal een verkeerd getypt of verouderd doorstuuradres.
# MT: pending native review (nl-NL)
admin-unrouted-count-label = in de afgelopen 7 dagen
# MT: pending native review (nl-NL)
admin-unrouted-empty-title = Niets niet-gerouteerd
# MT: pending native review (nl-NL)
admin-unrouted-empty-description = Alle doorgestuurde e-mail vond een adres. Een verkeerd geconfigureerd doorsturen zou hier verschijnen.
# MT: pending native review (nl-NL)
admin-unrouted-col-recipient = Verzonden naar
# MT: pending native review (nl-NL)
admin-unrouted-col-from = Van
# MT: pending native review (nl-NL)
admin-unrouted-col-subject = Onderwerp
# MT: pending native review (nl-NL)
admin-unrouted-col-received = Ontvangen
# MT: pending native review (nl-NL)
admin-unrouted-no-sender = (geen afzender)
# MT: pending native review (nl-NL)
admin-unrouted-no-subject = (geen onderwerp)
# MT: pending native review (nl-NL)
admin-unrouted-error-load = Kan niet-gerouteerde e-mail niet laden
admin-channels-status-active = Actief
admin-channels-status-disabled = Uitgeschakeld
admin-channels-status-error = Fout
admin-channels-empty-title = Nog geen kanalen
admin-channels-empty-description = Voeg een kanaal toe om inkomende berichten in tickets om te zetten.

# Beheer: Gasttoegang.
admin-guest-title = Gasttoegang
admin-guest-description = Bepaal wat niet-geauthenticeerde bezoekers kunnen zien en indienen. Alles staat standaard uit.
admin-guest-loading = Gasttoegangsinstellingen laden...
admin-guest-features-title = Openbare functies
admin-guest-toggle-tickets-label = Gasttickets accepteren
admin-guest-toggle-tickets-description = Toont een openbaar ticketformulier op { $url }.
admin-guest-toggle-public-docs-label = Openbare documentatie
admin-guest-toggle-public-docs-description = Maakt pagina's die als 'openbaar' zijn gemarkeerd zonder inloggen beschikbaar op { $url }.
admin-guest-toggle-kb-search-label = Openbare kennisbankzoekfunctie
admin-guest-toggle-kb-search-description = Zoeken in openbare documentatie. Vereist 'Openbare documentatie' ingeschakeld.
admin-guest-toggle-help-label = Zelfhulppagina
admin-guest-toggle-help-description = Een helppagina op { $url } met links naar wachtwoordherstel en het indienen van tickets.
admin-guest-toggle-share-domain-label = Aanvragen delen binnen een organisatie
admin-guest-toggle-share-domain-description = Aanvragers zien ook, zonder te kunnen reageren, aanvragen van collega's met hetzelfde geverifieerde e-maildomein. Aanvragen van medewerkers worden alleen gedeeld als u ze hieronder meeneemt. Adressen bij gmail.com, outlook.com en andere gratis e-maildiensten worden nooit gedeeld.
admin-guest-toggle-share-staff-label = Aanvragen van medewerkers meenemen
admin-guest-toggle-share-staff-description = Deelt ook aanvragen die agents en beheerders op hun eigen naam hebben ingediend. Standaard uit.
# MACHINE TRANSLATION, pending native review
admin-guest-org-domains-label = E-maildomeinen van de organisatie
admin-guest-org-domains-description = Als iemand van een van deze domeinen een collega van hetzelfde domein in kopie zet, ziet die collega de aanvraag volledig. De domeinen van uw aanmeldprovider tellen ook mee. Persoonlijke e-maildiensten kunnen niet worden toegevoegd.
admin-guest-org-domains-placeholder = voorbeeld.nl
admin-guest-org-domains-hint = Eén domein per regel.
admin-guest-org-domains-sign-in = Al meegeteld via uw aanmeldprovider: { $domains }
admin-guest-submissions-title = Gastticketindieningen
admin-guest-submissions-description = Gedrag voor tickets die via het openbare formulier worden ingediend.
admin-guest-toggle-email-verification-label = E-mailbevestiging vereisen
admin-guest-toggle-email-verification-description = Houdt indieningen vast totdat de aanvrager bevestigt via e-mail. Geeft hen ook toegang tot het portaal.
admin-guest-toggle-attachments-label = Bijlagen toestaan
admin-guest-toggle-attachments-description = Indieners kunnen afbeeldingen, PDF's en tekst/log-bestanden toevoegen (≤10 MB elk, max 5 per ticket).
admin-guest-default-priority-label = Standaardprioriteit
admin-guest-default-priority-hint = Wordt toegepast op elke gastindiening. Agenten kunnen achteraf opnieuw triëren.
admin-guest-intro-message-label = Introductiebericht
admin-guest-intro-message-optional = (optioneel)
admin-guest-intro-message-placeholder = bijv. We reageren binnen één werkdag, maandag tot en met vrijdag. Bel bij dringende storingen 555-1234.
admin-guest-intro-message-hint = Wordt boven het openbare formulier getoond. Een goede plek om te zeggen hoe snel je reageert. Platte tekst, regeleinden blijven behouden.
admin-guest-intro-message-count = { $count } / 500
admin-guest-rate-limit-label = Snelheidslimiet
admin-guest-rate-limit-suffix = per IP / uur
admin-guest-rate-limit-hint = Verlaag dit als u spam ziet vanaf gedeelde IP's.
admin-guest-unsaved = Niet-opgeslagen wijzigingen
admin-guest-save = Instellingen opslaan
admin-guest-saving = Opslaan...
admin-guest-error-load = Kon gastinstellingen niet laden
admin-guest-error-save = Kon gastinstellingen niet opslaan
admin-guest-saved = Gasttoegangsinstellingen opgeslagen

# Beheer: Gegevensimport.
admin-data-import-title = Gegevensimport
# MT: pending native review (nl-NL)
admin-data-import-description = Haal eenmalig gegevens uit een andere tool, of houd ze gesynchroniseerd met een directory.
# MT: pending native review (nl-NL)
admin-data-import-notice = Imports kunnen meldingen sturen naar de mensen die ze raken. Spreadsheetimports en directorysynchronisaties werken overeenkomende records bij; documentatie- en Nosdesk-imports voegen alleen toe.
# MT: pending native review (nl-NL)
admin-data-import-group-once = Eenmalig importeren
# MT: pending native review (nl-NL)
admin-data-import-group-sync = Gesynchroniseerd houden
admin-data-import-status-available = Beschikbaar
admin-data-import-status-coming-soon = Binnenkort beschikbaar
admin-data-import-status-beta = Bèta
# MT: pending native review (nl-NL)
admin-data-import-status-new = Nieuw
# MT: pending native review (nl-NL)
admin-data-import-docs-title = Documentatie
# MT: pending native review (nl-NL)
admin-data-import-docs-description = Markdown-bestanden, of een export uit BookStack, Confluence, Notion, Obsidian, GitBook of Nosdesk.
# MT: pending native review (nl-NL)
admin-data-import-microsoft-title = Microsoft Entra ID
# MT: pending native review (nl-NL)
admin-data-import-microsoft-description = Gebruikers, groepen en apparaten uit Microsoft Entra ID.
# MT: pending native review (nl-NL)
admin-data-import-csv-title = Spreadsheet
# MT: pending native review (nl-NL)
admin-data-import-csv-description = Activa, gebruikers, tickets en locaties uit een .csv- of .xlsx-bestand.
admin-data-import-ad-title = LDAP / Active Directory
# MT: pending native review (nl-NL)
admin-data-import-ad-description = Gebruikers en groepen uit Active Directory of een andere LDAP-directory.

# Beheer: Authenticatieproviders.
admin-auth-providers-title = Aanmeldproviders
admin-auth-providers-env-notice-prefix = Authenticatieproviders worden geconfigureerd via omgevingsvariabelen in uw
admin-auth-providers-env-notice-suffix = bestand. Gebruik de knop "Configuratie valideren" om te controleren of elke provider correct is geconfigureerd.
admin-auth-providers-loading = Providers laden...
admin-auth-providers-default-badge = Standaard
admin-auth-providers-configured = Geconfigureerd
admin-auth-providers-not-configured = Niet geconfigureerd
admin-auth-providers-enabled = Ingeschakeld
admin-auth-providers-client-id = Client-ID
admin-auth-providers-tenant-id = Tenant-ID
admin-auth-providers-redirect-uri = Redirect-URI
admin-auth-providers-secret = Secret
admin-auth-providers-secret-not-set = Niet ingesteld
admin-auth-providers-env-label = Env:
admin-auth-providers-empty-title = Geen authenticatieproviders gevonden
admin-auth-providers-empty-description = Configureer authenticatieproviders in uw omgevingsvariabelen
admin-auth-providers-error-load = Kon authenticatieproviders niet laden
admin-auth-providers-error-validate = Configuratievalidatie mislukt

# Beheer: API-tokens.
admin-api-tokens-title = API-tokens
admin-api-tokens-description = Beheer API-tokens voor programmatische toegang
admin-api-tokens-create = Token aanmaken
admin-api-tokens-create-short = Aanmaken
admin-api-tokens-loading = Tokens laden...
admin-api-tokens-active-heading = Actieve tokens
admin-api-tokens-revoked-heading = Ingetrokken tokens
admin-api-tokens-user-prefix = Gebruiker:
admin-api-tokens-created-prefix = Aangemaakt { $when }
admin-api-tokens-expires-prefix = Verloopt { $when }
admin-api-tokens-no-expiration = Geen vervaldatum
admin-api-tokens-last-used-label = Laatst gebruikt:
admin-api-tokens-last-used-never = Nooit
admin-api-tokens-revoked-prefix = Ingetrokken { $when }
admin-api-tokens-revoke-title = Token intrekken
admin-api-tokens-error-load = Kon API-tokens niet laden
admin-api-tokens-error-create = Kon token niet aanmaken
admin-api-tokens-error-revoke = Kon token niet intrekken
admin-api-tokens-error-name-required = Tokennaam is vereist
admin-api-tokens-error-user-required = Selecteer een gebruiker
admin-api-tokens-revoke-success = Token ingetrokken
admin-api-tokens-modal-create-title = API-token aanmaken
admin-api-tokens-modal-name-label = Tokennaam
admin-api-tokens-modal-name-placeholder = bv. CI/CD-pipeline
admin-api-tokens-modal-name-hint = Een beschrijvende naam om dit token te identificeren
admin-api-tokens-modal-user-label = Gebruiker (handelt als)
admin-api-tokens-modal-user-placeholder = Selecteer een gebruiker...
admin-api-tokens-modal-user-hint = Het token krijgt dezelfde rechten als deze gebruiker
admin-api-tokens-modal-expiration-label = Vervaldatum
admin-api-tokens-modal-no-expiration-label = Geen vervaldatum
admin-api-tokens-modal-expires-days-suffix = dagen
admin-api-tokens-modal-expires-hint = Token vervalt na { $days } dagen
admin-api-tokens-modal-no-expiration-warning = Tokens zonder vervaldatum zijn minder veilig
admin-api-tokens-modal-cancel = Annuleren
admin-api-tokens-modal-creating = Aanmaken...
admin-api-tokens-created-title = Token aangemaakt
admin-api-tokens-created-warning = Kopieer dit token nu, het wordt niet opnieuw getoond!
admin-api-tokens-copied = Gekopieerd!
admin-api-tokens-copy-title = Naar klembord kopiëren
admin-api-tokens-bearer-hint-prefix = Gebruik dit token met de
admin-api-tokens-bearer-hint-suffix = header
admin-api-tokens-workspace-bound = Dit token werkt alleen in { $workspace }. Maak een apart token voor een andere werkruimte.
admin-api-tokens-done = Klaar
admin-api-tokens-revoke-modal-title = Token intrekken
admin-api-tokens-revoke-confirm-message = Weet u zeker dat u het token "{ $name }" wilt intrekken?
admin-api-tokens-revoke-warning = Deze actie kan niet ongedaan worden gemaakt. Systemen die dit token gebruiken verliezen toegang.
admin-api-tokens-revoking = Intrekken...
# API-token-scopes (machine, na te kijken door moedertaalspreker).
admin-api-tokens-modal-scopes-label = Machtigingen
admin-api-tokens-scope-access-full = Volledige toegang
# MACHINE TRANSLATION, pending native review
admin-api-tokens-scope-access-full-desc = Alles wat de geselecteerde gebruiker via de API kan doen.
admin-api-tokens-scope-access-read = Alleen-lezen
# MACHINE TRANSLATION, pending native review
admin-api-tokens-scope-access-read-desc = Lees elk gebied behalve het auditlogboek.
admin-api-tokens-scope-access-custom = Aangepast
admin-api-tokens-scope-access-custom-desc = Verleen alleen specifieke gebieden.
admin-api-tokens-scope-level-none = Geen
admin-api-tokens-scope-level-read = Lezen
admin-api-tokens-scope-level-write = Schrijven
admin-api-tokens-scope-level-manage = Beheren
admin-api-tokens-scope-domain-tickets = Tickets
admin-api-tokens-scope-domain-assets = Activa
admin-api-tokens-scope-domain-docs = Documentatie
admin-api-tokens-scope-domain-projects = Projecten
admin-api-tokens-scope-domain-users = Gebruikers
admin-api-tokens-scope-domain-notifications = Meldingen
# MACHINE TRANSLATION, pending native review
admin-api-tokens-scope-domain-places = Locaties
admin-api-tokens-scope-domain-analytics = Analyse
admin-api-tokens-scope-domain-admin = Beheerinstellingen
admin-api-tokens-scope-domain-audit = Auditlogboek
# MACHINE TRANSLATION, pending native review
admin-api-tokens-mcp-access = MCP-toegang
admin-api-tokens-mcp-endpoint = MCP-eindpunt
admin-api-tokens-mcp-endpoint-hint = Geef een AI-agent dit adres en een token met MCP-toegang. Lezen laat het zoeken en lezen; schrijven laat het ook interne notities toevoegen en tickets wijzigen of openen.
admin-api-tokens-scope-mcp-desc = Laat een AI-agent dit token gebruiken. Niet inbegrepen bij volledige toegang.
admin-api-tokens-scope-custom-empty = Selecteer ten minste één machtiging.
admin-api-tokens-scope-chip-full = Volledige toegang
admin-api-tokens-scope-chip-readonly = Alleen-lezen
admin-api-tokens-error-scopes-required = Selecteer ten minste één machtiging voor een aangepast token.
admin-api-tokens-modal-expires-preset-days = { $days } dagen
admin-api-tokens-modal-expires-preset-custom = Aangepast

# Admin: Standaardantwoorden (CannedResponsesView). Herbruikbare
# antwoordsjablonen die de samensteller-selector op aanvraag
# invoegt. Werkruimtebrede gedeelde bibliotheek; schrijven alleen
# voor beheerders.
admin-canned-responses-title = Opgeslagen antwoorden
admin-canned-responses-description = Herbruikbare antwoordsjablonen die agenten met één klik in de ticketsamensteller kunnen invoegen. {"{{"}variable{"}}"}-tokens worden bij het invoegen vervangen.
admin-canned-responses-loading = Sjablonen laden...
admin-canned-responses-create = Nieuw opgeslagen antwoord
admin-canned-responses-create-title = Nieuw opgeslagen antwoord
admin-canned-responses-edit-title = Opgeslagen antwoord bewerken
admin-canned-responses-create-submit = Aanmaken
admin-canned-responses-save = Wijzigingen opslaan
admin-canned-responses-cancel = Annuleren
admin-canned-responses-search-placeholder = Zoeken op titel of inhoud...
admin-canned-responses-search-aria = Opgeslagen antwoorden zoeken
admin-canned-responses-column-name = Naam
admin-canned-responses-column-updated = Bijgewerkt
admin-canned-responses-column-inserts = Invoegingen
admin-canned-responses-column-inserts-title = Aantal invoegingen in de laatste 30 dagen
admin-canned-responses-delete-title = Sjabloon verwijderen
admin-canned-responses-delete-aria = Sjabloon { $name } verwijderen
admin-canned-responses-delete-confirm-title = Opgeslagen antwoord verwijderen
admin-canned-responses-delete-confirm-message = Definitief "{ $name }" verwijderen? Agenten zien het daarna niet meer in de samensteller.
admin-canned-responses-delete-confirm-button = Verwijderen
admin-canned-responses-empty-title = Nog geen opgeslagen antwoorden
admin-canned-responses-empty-description = Maak uw eerste antwoordsjabloon aan, dan kunnen agenten het met één klik invoegen vanuit de samensteller.
admin-canned-responses-no-matches-title = Geen overeenkomende sjablonen
admin-canned-responses-no-matches-description = Niets komt overeen met "{ $query }". Probeer een ander woord.
admin-canned-responses-field-title = Titel
admin-canned-responses-field-title-placeholder = bv. Wachtwoord opnieuw instellen
admin-canned-responses-field-body = Inhoud
admin-canned-responses-field-body-placeholder = Beste {"{{"}customer_name{"}}"}, ...
admin-canned-responses-field-body-hint = Ondersteunde variabelen: { $variables }
admin-canned-responses-warn-unknown-variables = Onbekende variabelen: { $names }. Ze verschijnen letterlijk in klantenantwoorden; corrigeer of verwijder ze.
admin-canned-responses-error-load = Kan opgeslagen antwoorden niet laden
admin-canned-responses-error-save = Opslaan mislukt
admin-canned-responses-error-delete = Verwijderen mislukt
admin-canned-responses-error-title-required = Titel is verplicht
admin-canned-responses-error-body-required = Inhoud is verplicht
admin-canned-responses-error-unknown-variables = Onbekende variabelen: { $names }. Verwijder of corrigeer ze voor het opslaan.
admin-canned-responses-success-created = Opgeslagen antwoord aangemaakt
admin-canned-responses-success-updated = Opgeslagen antwoord opgeslagen
admin-canned-responses-success-deleted = Opgeslagen antwoord verwijderd
admin-canned-responses-browse-starters = Startantwoorden bekijken
admin-canned-responses-editor-insert-label = Invoegen:
admin-canned-responses-edit-back-label = Terug naar opgeslagen antwoorden
admin-canned-responses-editor-variable-aria = Variabele: { $name }
admin-canned-responses-editor-insert-variable-aria = Variabele { $name } invoegen
admin-canned-responses-edit-not-found = Dit opgeslagen antwoord is niet gevonden. Mogelijk is het in een ander tabblad verwijderd.
admin-canned-responses-preview-heading = Voorbeeld
admin-canned-responses-preview-empty = De inhoud is leeg. Begin met typen in de editor om het voorbeeld te zien.
admin-canned-responses-preview-hint = Weergegeven met voorbeeldwaarden. Echte tickets vervangen de waarden die de selector op het moment van invoegen heeft.
admin-canned-responses-starters-title = Start vanuit een sjabloon
admin-canned-responses-starters-description = Kies een startsjabloon als uitgangspunt. U kunt alles aanpassen voor het opslaan.
admin-canned-responses-starters-loading = Sjablonen laden...
admin-canned-responses-starters-error-load = Kan startsjablonen niet laden
admin-canned-responses-starters-use = Gebruiken

# Beheer: SLA.
admin-sla-title = SLA
admin-sla-no-calendars-hint = Geen kalenders. Voeg er hieronder een toe — elk SLA-beleid heeft een kalender nodig om doelen te berekenen.
admin-sla-no-policies-hint = Geen SLA-beleid. Voeg er hieronder een toe — zonder beleid hebben tickets geen SLA-pil.
admin-sla-description = Werkkalenders en SLA-beleid voeden de SLA-pil per ticket. Nosdesk levert standaard een kalender ma–vr 9–17 UTC en een beleid van 4 u reactie / 24 u oplossing. Bewerk ze hieronder of voeg nieuwe items toe voor specifieke categorieën of prioriteiten.
admin-sla-switch-heading = SLA-meting
admin-sla-switch-label = Tickets meten tegen SLA-doelen
admin-sla-switch-on-desc = Elk nieuw ticket wordt gemeten volgens het beleid hieronder, en medewerkers krijgen bericht als een doel verstrijkt.
admin-sla-switch-off-desc = Er wordt geen ticket gemeten en geen overschrijding gemeld. Je kalenders en beleid blijven bewaard voor als je SLA aanzet.
admin-sla-default-prompt = SLA meet elk ticket tegen de standaarddoelen van 4 u en 24 u, op een kalender van maandag tot vrijdag 9 tot 17 UTC.
admin-sla-default-prompt-action = Uitzetten
admin-sla-turn-on-title = SLA aanzetten?
admin-sla-turn-on-message = SLA meet vanaf nu nieuwe tickets. Bestaande tickets blijven zonder SLA; zet SLA voor een ervan aan vanuit het ticket.
admin-sla-turn-on-confirm = Aanzetten
admin-sla-turn-off-title = SLA uitzetten?
admin-sla-turn-off-message = Tickets worden niet meer gemeten en er worden geen overschrijdingen gemeld. Je kalenders en beleid blijven bewaard. Zet je SLA weer aan, dan worden alleen nieuwe tickets gemeten.
admin-sla-turn-off-confirm = Uitzetten
admin-sla-switch-error = SLA kon niet worden gewijzigd. Probeer het opnieuw.
admin-sla-loading = Laden…
admin-sla-error-load = Kon SLA-configuratie niet laden
admin-sla-error-create = Aanmaken mislukt
admin-sla-error-delete = Verwijderen mislukt
admin-sla-error-update = Bijwerken mislukt
admin-sla-calendars-heading = Werkkalenders
admin-sla-policies-heading = SLA-beleid
admin-sla-col-name = Naam
admin-sla-col-tz = TZ
admin-sla-col-default = Standaard
admin-sla-col-targets = Doelen (werktijd)
admin-sla-col-matches = Overeenkomsten
admin-sla-matches-none = geen
admin-sla-matches-total = { $count } overeen.
admin-sla-matches-at-risk = { $count } risico
admin-sla-matches-breached = { $count } overschr.
admin-sla-matches-at-risk-title = Tickets binnen 25% van het reactiedoel.
admin-sla-matches-breached-title = Tickets die het reactiedoel hebben overschreden.
admin-sla-col-calendar = Kalender
admin-sla-default-badge = Standaard
admin-sla-set-default = Standaard instellen
admin-sla-delete = Verwijderen
admin-sla-edit = Bewerken
admin-sla-save = Opslaan
admin-sla-cancel = Annuleren
admin-sla-delete-confirm-title = Verwijderen?
admin-sla-calendar-delete-confirm = Deze kalender verwijderen? Beleid dat ernaar verwijst heeft een nieuwe kalender nodig.
admin-sla-policy-delete-confirm = Dit beleid verwijderen? Tickets die er momenteel onder vallen verliezen hun SLA-indicator totdat een ander beleid past. Dit kan niet ongedaan worden gemaakt.
admin-sla-new-calendar-heading = Nieuwe kalender
admin-sla-new-policy-heading = Nieuw beleid
admin-sla-new-calendar-button = Nieuwe kalender
admin-sla-new-policy-button = Nieuw beleid
admin-sla-new-calendar-title = Nieuwe werkkalender
admin-sla-new-policy-title = Nieuw SLA-beleid
admin-sla-edit-policy-title = SLA-beleid bewerken
admin-sla-error-save = Opslaan mislukt
admin-sla-form-conditions-heading = Voorwaarden
admin-sla-form-targets-heading = Doelen
admin-sla-field-name = Naam
admin-sla-field-tz = Tijdzone
admin-sla-field-calendar = Kalender
admin-sla-calendar-workspace-default = Standaardkalender van de werkruimte
admin-sla-field-response = Reactie (werkminuten)
admin-sla-field-resolution = Oplossing (werkminuten)
admin-sla-field-priority = Prioriteitsfilter
admin-sla-field-category = Categoriefilter
admin-sla-field-assignee-group = Filter op toegewezen groep
admin-sla-placeholder-name = EU-support-uren
admin-sla-placeholder-tz = Kies een tijdzone
admin-sla-tz-search-placeholder = Tijdzones zoeken...
admin-sla-tz-no-matches = Geen overeenkomende tijdzones
admin-sla-policy-name-placeholder = Kritieke incidenten
admin-sla-edit-calendar-title = Werkkalender bewerken
admin-sla-field-schedule = Werkuren
admin-sla-schedule-day-mon = Ma
admin-sla-schedule-day-tue = Di
admin-sla-schedule-day-wed = Wo
admin-sla-schedule-day-thu = Do
admin-sla-schedule-day-fri = Vr
admin-sla-schedule-day-sat = Za
admin-sla-schedule-day-sun = Zo
admin-sla-schedule-remove-range-aria = Dit bereik verwijderen
admin-sla-schedule-resize-open-aria = Sleep om de openingstijd te wijzigen
admin-sla-schedule-resize-close-aria = Sleep om de sluitingstijd te wijzigen
admin-sla-schedule-timeline-hint = Klik op een lege baan om uren toe te voegen; sleep de randen van een balk om te schalen, of klik op de balk om een precieze tijd te typen.
admin-sla-schedule-edit-range-aria = Tijdsbereik bewerken
admin-sla-field-holidays = Feestdagen
admin-sla-holidays-empty-hint = Nog geen feestdagen. Voeg hieronder een datum toe om die als niet-werkdag te markeren.
admin-sla-holiday-date = Datum
admin-sla-holiday-label = Label
admin-sla-holiday-placeholder = bv. Feestdag
admin-sla-holiday-add = Toevoegen
admin-sla-holiday-remove-aria = Deze feestdag verwijderen
admin-sla-holiday-annual = Jaarlijks herhalend
admin-sla-holiday-annual-hint = Herhaalt dezelfde MM-DD elk jaar (bv. Kerstmis).
admin-sla-holiday-annual-badge = Jaarlijks
admin-sla-holiday-import-label = Voorinstelling importeren:
admin-sla-holiday-import-placeholder = Land kiezen...
admin-sla-holiday-import-summary = { $country }: { $added } toegevoegd, { $skipped } overgeslagen (al aanwezig)

sla-explain-aria = SLA-uitleg
sla-explain-title = Waarom dit SLA?
sla-explain-error = SLA-uitleg kon niet worden geladen.
sla-explain-no-policy = Geen SLA-beleid komt overeen met dit ticket, dus geen doelen van toepassing.
sla-explain-default-badge = Werkruimtestandaard
sla-explain-no-filters = Overeenkomst als werkruimtestandaard (geen filters ingesteld).
sla-explain-filter-priority = Prioriteit is { $value }
sla-explain-filter-category = Categorie is { $name }
sla-explain-filter-group = Toegewezene zit in { $name }
sla-explain-calendar-label = Kalender
sla-explain-targets-label = Doelen
sla-explain-targets = { $response } reactie · { $resolution } oplossing
sla-explain-state-label = Status
sla-explain-state-running = Klok loopt ({ $state })
sla-explain-state-paused = Klok gepauzeerd ({ $state })
sla-explain-state-stopped = Klok gestopt ({ $state })
sla-explain-fmt-minutes = { $n }m
sla-explain-fmt-hours = { $n }u
sla-explain-fmt-days = { $n }d

ticket-detail-sla-explain-aria = Toon waarom dit SLA is gekozen

date-picker-prev-month-aria = Vorige maand
date-picker-next-month-aria = Volgende maand
# MACHINE TRANSLATION, pending native review
date-picker-open-calendar-aria = Kalender openen
date-segment-day = Dag
date-segment-month = Maand
date-segment-year = Jaar
date-segment-hour = Uur
date-segment-minute = Minuut
date-segment-second = Seconde
date-segment-day-period = AM/PM
date-range-start-segment = { $segment } begin
date-range-end-segment = { $segment } einde
admin-sla-priority-any = Alle
admin-sla-category-any = Alle
admin-sla-assignee-group-any = Alle
admin-sla-workspace-default = Werkruimtestandaard
# MACHINE TRANSLATION, pending native review
admin-sla-field-no-sla = Geen SLA
# MACHINE TRANSLATION, pending native review
admin-sla-field-no-sla-hint = Tickets die aan dit beleid voldoen krijgen geen SLA. Beperk het met een filter hierboven om SLA's voor een groep tickets te verwijderen.
# MACHINE TRANSLATION, pending native review
admin-sla-no-sla-label = Geen SLA
# MACHINE TRANSLATION, pending native review
admin-sla-field-clock-start = Klok start
# MACHINE TRANSLATION, pending native review
admin-sla-field-clock-start-hint = Bij activering: de klok start wanneer het ticket voor het eerst actief wordt, wachtrijtijd telt dus niet mee. Bij indiening: de klok loopt vanaf het aanmaken van het ticket.
# MACHINE TRANSLATION, pending native review
admin-sla-clock-start-activated = Bij activering
# MACHINE TRANSLATION, pending native review
admin-sla-clock-start-created = Bij indiening
admin-sla-create = Aanmaken

# Beheer: Branding.
admin-branding-title = Branding
admin-branding-description = Pas het uiterlijk en de branding van de applicatie aan.
admin-branding-loading = Brandingconfiguratie laden...
admin-branding-general-heading = Algemene instellingen
admin-branding-app-name-label = Applicatienaam
admin-branding-app-name-placeholder = Nosdesk
admin-branding-app-name-hint = Deze naam verschijnt in de header en het browsertabblad
admin-branding-primary-color-label = Hoofdkleur
admin-branding-primary-color-hint = Hex-kleurcode voor accentelementen (bv. #2C80FF)
admin-branding-signature-default-label = Standaard e-mailhandtekening
admin-branding-signature-default-placeholder = Met vriendelijke groet, het Supportteam
admin-branding-signature-default-hint = Gebruikt voor medewerkers zonder persoonlijke handtekening. Laat leeg om antwoorden zonder handtekening te versturen.
admin-branding-signature-default-variables-hint = Variabelen (per antwoord ingevuld):
admin-branding-save = Instellingen opslaan
admin-branding-saving = Opslaan...
admin-branding-logo-heading = Logo
admin-branding-logo-dark-label = Logo donker thema
admin-branding-logo-light-label = Logo licht thema (optioneel)
admin-branding-logo-upload = Logo uploaden
admin-branding-logo-uploading = Uploaden...
admin-branding-logo-remove = Verwijderen
admin-branding-logo-formats = PNG, JPEG of WebP. Max 2MB.
admin-branding-logo-light-hint = Wordt gebruikt wanneer het lichte thema actief is. Valt terug op het hoofdlogo.
admin-branding-favicon-heading = Favicon
admin-branding-favicon-upload = Favicon uploaden
admin-branding-favicon-uploading = Uploaden...
admin-branding-favicon-formats = ICO of PNG. Aanbevolen formaat: 32x32 of 64x64 pixels.
admin-branding-preview-heading = Voorbeeld
admin-branding-primary-color-preview = Hoofdkleur
admin-branding-configured = Aangepaste branding geconfigureerd
admin-branding-success-saved = Brandinginstellingen opgeslagen
admin-branding-success-logo = Logo geüpload
admin-branding-success-logo-light = Logo licht thema geüpload
admin-branding-success-favicon = Favicon geüpload
admin-branding-success-removed = { $asset } verwijderd
admin-branding-error-load = Kon brandingconfiguratie niet laden
admin-branding-error-save = Kon brandinginstellingen niet opslaan
admin-branding-error-invalid-file = Ongeldig bestand
admin-branding-error-upload-logo = Kon logo niet uploaden
admin-branding-error-upload-logo-light = Kon logo voor licht thema niet uploaden
admin-branding-error-upload-favicon = Kon favicon niet uploaden
admin-branding-error-delete = Kon { $asset } niet verwijderen
admin-branding-asset-logo = Logo
admin-branding-asset-logo-light = Logo licht thema
admin-branding-asset-favicon = Favicon
admin-branding-confirm-title = { $asset } verwijderen?
admin-branding-confirm-message = Hiermee wordt de geüploade afbeelding verwijderd. U kunt opnieuw uploaden, maar het vorige bestand is niet herstelbaar.
admin-branding-confirm-remove = Verwijderen
# E-mailvoorbeeld op de pagina Branding (machine, nog na te kijken door moedertaalspreker).
admin-branding-email-heading = E-mail
admin-branding-email-description = Het begin van elke e-mail die deze werkruimte verstuurt, en de kleur van de knoppen.
admin-branding-email-paper-label = Kleurmodus
admin-branding-email-light = Licht
admin-branding-email-dark = Donker
admin-branding-email-frame-title = Voorbeeld van de e-mail
admin-branding-email-dark-hint = Mail-apps die de donkere modus volgen, zoals Apple Mail, tonen deze versie. Gmail en Outlook maken de lichte versie zelf donker.
admin-branding-email-test-description = Stuurt deze e-mail naar je via de e-mailinstellingen van deze werkruimte.
admin-branding-email-error-load = Het voorbeeld van de e-mail kon niet worden geladen.

# Beheer: Back-up en herstel.
admin-backup-title = Back-up en herstel
admin-backup-description = Exporteer en herstel systeemgegevens en bijlagen
admin-backup-create-heading = Back-up maken
admin-backup-create-description = Exporteer alle systeemgegevens en bijlagen naar een ZIP-archief
admin-backup-include-sensitive-label = Gevoelige gegevens opnemen
# MACHINE TRANSLATION, pending native review
admin-backup-include-sensitive-description = Wachtwoorden, MFA-secrets, tokens en webhook-secrets, versleuteld met een wachtwoord. Zonder deze vraagt een teruggezette installatie om nieuwe wachtwoorden en opnieuw MFA instellen, en staan de webhooks uit.
admin-backup-encryption-warning = Gevoelige gegevens worden versleuteld. Als u het wachtwoord verliest, zijn de gegevens niet herstelbaar.
admin-backup-encryption-password-label = Versleutelwachtwoord
admin-backup-encryption-password-placeholder = Voer versleutelwachtwoord in
admin-backup-confirm-password-label = Wachtwoord bevestigen
admin-backup-confirm-password-placeholder = Bevestig versleutelwachtwoord
admin-backup-passwords-no-match = Wachtwoorden komen niet overeen
admin-backup-create-button = Back-up maken
admin-backup-creating = Back-up maken...
admin-backup-recent-heading = Recente back-ups
admin-backup-refresh = Vernieuwen
admin-backup-empty = Nog geen back-ups. Maak hierboven uw eerste back-up.
admin-backup-encrypted-badge = Versleuteld
admin-backup-creating-status = Maken...
admin-backup-download-title = Downloaden
admin-backup-delete-title = Verwijderen
admin-backup-docs-heading = Documentatie exporteren naar Markdown
admin-backup-docs-description = Exporteer alle documentatiepagina's als markdown-bestanden in een ZIP-archief
admin-backup-docs-export = Exporteren als Markdown
admin-backup-docs-preparing = Voorbereiden...
admin-backup-docs-error = Kon documentatie niet exporteren. Bekijk de console voor details.
admin-backup-restore-heading = Herstellen vanaf back-up
admin-backup-restore-description = Upload een back-upbestand om systeemgegevens en bijlagen te herstellen
admin-backup-restore-dnd = Sleep een back-upbestand hierheen, of
admin-backup-restore-browse = blader om een bestand te selecteren
admin-backup-details-heading = Back-upgegevens
admin-backup-detail-created = Aangemaakt:
admin-backup-detail-version = Versie:
admin-backup-detail-files = Bestanden:
admin-backup-detail-size = Grootte:
admin-backup-detail-tables = Tabellen:
admin-backup-warnings-heading = Waarschuwingen
admin-backup-restore-upgrade = Deze back-up is gemaakt met Nosdesk { $from }. Bij het herstellen worden de gegevens bijgewerkt naar Nosdesk { $to }.
admin-backup-restore-from-newer = Deze back-up is gemaakt met een nieuwere versie van Nosdesk. Werk deze server bij en herstel de back-up daarna.
admin-backup-restore-schema-unknown = Deze server kan deze back-up niet herstellen. Hij herstelt back-ups van Nosdesk 1.0.0 of later, tot en met zijn eigen versie.
admin-backup-restore-needs-superuser = Bij het herstellen van een back-up van een eerdere versie wordt een tijdelijke database opgebouwd zoals bij een nieuwe installatie, dus de databaserol moet een superuser zijn, net als bij een nieuwe installatie. Er is niets gewijzigd. Raadpleeg de handleiding voor back-up en herstel.
admin-backup-restore-in-progress = Er loopt al een ander herstel van deze server. Wacht tot het klaar is en controleer het resultaat voordat u opnieuw herstelt.
admin-backup-restore-replaced-tables = Deze tabellen zijn na Nosdesk { $from } toegevoegd, dus de back-up bevat er niets voor. Herstellen vervangt hun huidige rijen, en instellingen daarin keren terug naar hun standaardwaarden:
admin-backup-decryption-password-label = Ontsleutelwachtwoord
admin-backup-decryption-password-placeholder = Voer het versleutelwachtwoord van de back-up in
admin-backup-restore-warning = Herstellen vervangt bestaande bestanden. Deze actie kan niet ongedaan worden gemaakt.
# Back-up herstellen (machine, wacht op controle door een moedertaalspreker)
admin-backup-restore-locked = Deze back-up is versleuteld. Voer het wachtwoord in om te zien wat erin staat.
admin-backup-restore-unlock = Ontgrendelen
admin-backup-restore-wrong-password = Met dat wachtwoord gaat deze back-up niet open
admin-backup-restore-unlock-error = De back-up kon niet worden geopend
admin-backup-restore-no-credentials = Deze back-up is gemaakt zonder gevoelige gegevens, dus er staan geen wachtwoorden of MFA in. Herstellen wist alle wachtwoorden en MFA-registraties op deze server, ook die van jou: niemand kan inloggen tot zijn wachtwoord opnieuw is ingesteld. Een beheerder kan er een opnieuw instellen op de server met nosdesk-cli admin reset-password.
admin-backup-restore-no-credentials-confirm = Ik begrijp dat iedereen, ik ook, een nieuw wachtwoord nodig heeft
admin-backup-restore-button = Bestanden herstellen
admin-backup-restoring = Herstellen...
admin-backup-cancel = Annuleren
admin-backup-restore-not-zip = Selecteer een .zip-back-upbestand
admin-backup-upload-error = Kon back-upbestand niet uploaden
admin-backup-restore-success = Herstel voltooid: { $files } bestanden hersteld. { $message }
admin-backup-restore-error = Herstel mislukt. Bekijk de console voor details.
admin-backup-delete-confirm-title = Deze back-up verwijderen?
admin-backup-delete-confirm-message = Het back-upbestand wordt permanent verwijderd.
admin-backup-delete-confirm-label = Verwijderen

# Admin: Categories (CategoriesManagementView).
admin-categories-title = Categorieën
admin-categories-description = Beheer ticketcategorieën en groepszichtbaarheid
admin-categories-new = Nieuwe categorie
admin-categories-info = Categorieën zonder groepsbeperking zijn zichtbaar voor alle gebruikers. Wijs groepen toe om de zichtbaarheid te beperken.
admin-categories-loading = Categorieën laden...
admin-categories-search-placeholder = Categorieën zoeken...
admin-categories-filter-all = Alle categorieën
admin-categories-filter-active = Alleen actief
admin-categories-filter-inactive = Alleen inactief
admin-categories-filter-public = Alleen openbaar
admin-categories-filter-restricted = Alleen beperkt
admin-categories-sort-custom = Aangepaste volgorde
admin-categories-sort-name = Naam
admin-categories-sort-ascending = Oplopend
admin-categories-sort-descending = Aflopend
admin-categories-drag-handle = Sleep om te herordenen
admin-categories-badge-public = Openbaar
admin-categories-badge-groups = { $count ->
    [one] { $count } groep
   *[other] { $count } groepen
    }
admin-categories-badge-inactive = Inactief
admin-categories-groups-more = +{ $count } meer
admin-categories-action-deactivate = Deactiveren
admin-categories-action-activate = Activeren
admin-categories-action-edit = Categorie bewerken
admin-categories-action-delete = Categorie verwijderen
admin-categories-no-search-results = Geen categorieën gevonden voor "{ $query }"
admin-categories-no-filter-results = Geen categorieën komen overeen met het huidige filter
admin-categories-empty-action = Categorie aanmaken
admin-categories-modal-create-title = Categorie aanmaken
admin-categories-modal-edit-title = Categorie bewerken
admin-categories-modal-name-label = Naam
admin-categories-modal-name-placeholder = Voer categorienaam in
admin-categories-modal-description-label = Beschrijving
admin-categories-modal-description-placeholder = Optionele beschrijving
admin-categories-modal-icon-label = Pictogram
admin-categories-modal-color-label = Kleur
admin-categories-modal-active-label = Actief
admin-categories-modal-visibility-label = Zichtbaar voor groepen
admin-categories-modal-visibility-hint = (laat leeg voor openbaar)
admin-categories-modal-visibility-toggle-aria = Zichtbaarheid wisselen voor { $name }
admin-categories-modal-group-members = { $count } leden
admin-categories-modal-no-groups = Geen groepen beschikbaar.
admin-categories-modal-create-groups-link = Groepen aanmaken
admin-categories-modal-create-groups-suffix = eerst.
admin-categories-modal-cancel = Annuleren
admin-categories-modal-save = Wijzigingen opslaan
admin-categories-modal-create = Categorie aanmaken
admin-categories-delete-title = Categorie verwijderen
admin-categories-delete-message = Weet u zeker dat u de categorie "{ $name }" wilt verwijderen? Tickets die deze categorie gebruiken, krijgen hun categorie gewist.
admin-categories-delete-cancel = Annuleren
admin-categories-delete-confirm = Categorie verwijderen
admin-categories-error-name-required = Categorienaam is verplicht
admin-categories-error-load = Kon categorieën niet laden
admin-categories-error-reorder = Kon categorieën niet herordenen
admin-categories-error-save = Kon categorie niet opslaan
admin-categories-error-update = Kon categorie niet bijwerken
admin-categories-error-delete = Kon categorie niet verwijderen
admin-categories-success-create = Categorie succesvol aangemaakt
admin-categories-success-update = Categorie succesvol bijgewerkt
admin-categories-success-delete = Categorie succesvol verwijderd

# Admin: Email channels (ChannelsEmailSettingsView).
admin-channels-email-title = E-mailinname
admin-channels-email-description = Vraag een supportmailbox op via IMAP en zet inkomende berichten om in tickets. Reacties van agenten worden via dezelfde thread teruggestuurd.
admin-channels-email-loading = Kanaal laden...
admin-channels-email-status-heading = Status
admin-channels-email-status-subtitle = Live overzicht van wat de innameworker als laatste deed.
admin-channels-email-status-enabled = Ingeschakeld
admin-channels-email-status-disabled = Uitgeschakeld
admin-channels-email-status-last-polled = Laatst opgevraagd
admin-channels-email-status-never = nooit
admin-channels-email-status-last-uid = Laatst geziene UID
admin-channels-email-status-uid-validity = UIDVALIDITY
admin-channels-email-status-last-error = Laatste fout
admin-channels-email-status-last-error-hint = De worker blijft het opnieuw proberen met exponentiële vertraging. Los het onderliggende probleem op en het wordt bij de volgende geslaagde poll gewist.
admin-channels-email-form-heading-edit = Configuratie
admin-channels-email-form-heading-create = Mailbox koppelen
admin-channels-email-form-subtitle = Alleen IMAP over TLS. Zie de geavanceerde optie hieronder voor zelf-gehoste testservers met een zelfondertekend certificaat.
admin-channels-email-toggle-enabled-label = Ingeschakeld
admin-channels-email-toggle-enabled-description = Uitgeschakeld stopt de worker met pollen, maar de opgeslagen configuratie en inloggegevens blijven bewaard.
admin-channels-email-field-name-label = Weergavenaam
admin-channels-email-field-name-placeholder = bijv. Supportinbox
admin-channels-email-field-name-hint = Alleen zichtbaar in de adminomgeving. Klanten zien dit nooit.
admin-channels-email-field-host-label = IMAP-host
admin-channels-email-field-host-placeholder = imap.example.com
admin-channels-email-field-port-label = Poort
admin-channels-email-field-port-hint = 993 voor IMAPS. 143 vereist STARTTLS (nog niet ondersteund).
admin-channels-email-field-username-label = Gebruikersnaam
admin-channels-email-field-username-placeholder = support@example.com
admin-channels-email-field-mailbox-label = Mailbox
admin-channels-email-field-mailbox-placeholder = INBOX
admin-channels-email-field-mailbox-hint = Gmail-gebruikers willen mogelijk "[Gmail]/All Mail".
admin-channels-email-field-reply-domain-label = Antwoorddomein
admin-channels-email-field-reply-domain-placeholder = example.com
admin-channels-email-field-reply-domain-hint = Gebruikt om Message-ID's op uitgaande antwoorden te stempelen zodat het antwoord van de klant terug threadt in hetzelfde ticket. Meestal hetzelfde domein als de gebruikersnaam.
admin-channels-email-field-password-label = Wachtwoord
admin-channels-email-field-password-keep-existing = (leeg laten om bestaand te behouden)
admin-channels-email-field-password-placeholder-stored = •••••••••• (opgeslagen)
admin-channels-email-field-password-placeholder-new = App-wachtwoord of accountwachtwoord
admin-channels-email-remove-password = Opgeslagen wachtwoord verwijderen
admin-channels-email-removing-password = Verwijderen...
admin-channels-email-advanced = Geavanceerd
admin-channels-email-toggle-insecure-label = TLS-certificaatverificatie overslaan
admin-channels-email-toggle-insecure-description = ALLEEN voor Greenmail of zelf-gehoste testservers met een zelfondertekend certificaat. Laat dit uit staan in productie.
admin-channels-email-test = Verbinding testen
admin-channels-email-testing = Testen...
admin-channels-email-delete = Verwijderen
admin-channels-email-deleting = Verwijderen...
admin-channels-email-save = Wijzigingen opslaan
admin-channels-email-saving = Opslaan...
admin-channels-email-create = Kanaal aanmaken
admin-channels-email-creating = Aanmaken...
admin-channels-email-clear-credential-title = Opgeslagen wachtwoord verwijderen?
admin-channels-email-clear-credential-message = De worker stopt met authenticeren totdat een nieuw wachtwoord is opgeslagen.
admin-channels-email-clear-credential-confirm = Verwijderen
admin-channels-email-delete-title = Dit e-mailkanaal verwijderen?
admin-channels-email-delete-message = Tickets die er al uit zijn voortgekomen blijven intact, maar er worden geen nieuwe berichten meer ingenomen. Dit kan niet ongedaan worden gemaakt.
admin-channels-email-delete-confirm = Kanaal verwijderen
admin-channels-email-error-load = Kon e-mailkanaal niet laden
admin-channels-email-success-update = Kanaal bijgewerkt
admin-channels-email-success-create = Kanaal aangemaakt
admin-channels-email-take-over-title = Dit het adres van de werkruimte maken?
admin-channels-email-take-over-person = Iemand in deze werkruimte gebruikt dit adres. Door het te koppelen wordt het het eigen adres van de werkruimte, en mail ervan wordt vastgehouden als mail van de werkruimte zelf.
admin-channels-email-take-over-staff = Een teamlid gebruikt dit adres. Door het te koppelen wordt het het eigen adres van de werkruimte, en die persoon ontvangt de mail van deze werkruimte daar niet meer.
admin-channels-email-take-over-confirm = Koppelen
admin-channels-email-success-password-removed = Wachtwoord verwijderd
admin-channels-email-success-delete = Kanaal verwijderd
admin-channels-email-auto-ack-heading = Automatische ontvangstbevestiging
admin-channels-email-auto-ack-subtitle = Wanneer een nieuwe e-mail een ticket opent, stuurt u een kort "we hebben uw bericht ontvangen"-antwoord zodat de klant weet dat het is aangekomen.
admin-channels-email-auto-ack-toggle-label = Ontvangstbevestiging verzenden
admin-channels-email-auto-ack-toggle-description = Schakel uit als uw team binnen enkele minuten handmatig wil reageren.
admin-channels-email-auto-ack-template-label = Aangepast sjabloon
admin-channels-email-auto-ack-template-placeholder = Hallo {"{{"}customer_name{"}}"}, we hebben uw bericht ontvangen en komen spoedig bij u terug. (ref #{"{{"}ticket_id{"}}"})
admin-channels-email-auto-ack-template-hint = Laat leeg om de gelokaliseerde standaard te gebruiken. Alleen platte tekst.
admin-channels-email-auto-ack-variables-hint = Variabelen (per ticket ingevuld):
admin-channels-email-auto-ack-saving = Opslaan…
admin-channels-email-auto-ack-save = Ontvangstbevestiging opslaan
admin-channels-email-auto-ack-success-saved = Ontvangstbevestiging bijgewerkt
# Verplaatste ontvangstbevestiging (machine, na te kijken door een moedertaalspreker).
admin-channels-email-auto-ack-elsewhere = De automatische ontvangstbevestiging stel je in op de pagina E-mailbezorging
admin-email-auto-ack-error-save = Opslaan van de automatische ontvangstbevestiging mislukt. Probeer het opnieuw.
# MACHINE TRANSLATION, pending native review
admin-requester-ack-heading = Ontvangstbevestiging van verzoeken
admin-requester-ack-subtitle = Laat de aanvrager per e-mail weten dat een verzoek is aangekomen wanneer het via het portaal, het aanvraagformulier of de API wordt ingediend.
admin-requester-ack-toggle-label = Ontvangstbevestiging versturen
admin-requester-ack-toggle-description = Een integratie kan deze voor één verzoek overslaan door acknowledge op false te zetten.
admin-requester-ack-template-label = Aangepast bericht
admin-requester-ack-template-placeholder = Hallo {"{{"}customer_first_name{"}}"}, we hebben uw verzoek #{"{{"}ticket_id{"}}"} ontvangen en nemen contact met u op.
admin-requester-ack-template-hint = Laat leeg voor het standaardbericht, dat het verzoek bij zijn nummer noemt. Alleen platte tekst.
admin-requester-ack-unproven-hint = Een verzoek via de API, of via het aanvraagformulier zonder e-mailbevestiging, kan van iedereen komen. Zolang de aanvrager het adres niet heeft bevestigd, toont de titel alleen het nummer en wordt de naam weggelaten.
admin-requester-ack-save = Ontvangstbevestiging opslaan
admin-requester-ack-success-saved = Ontvangstbevestiging van verzoeken bijgewerkt
admin-requester-ack-error-save = Opslaan van de ontvangstbevestiging van verzoeken mislukt. Probeer het opnieuw.
# Beveiligingsnotitie (machine, na te kijken door een moedertaalspreker).
admin-email-security-note-heading = Beveiligingsnotitie
# Machine, nog na te kijken door moedertaalspreker.
admin-email-security-note-subtitle = Voeg een anti-phishingregel toe aan het einde van e-mails van deze werkruimte, antwoorden inbegrepen, zodat ontvangers een echt bericht van een vervalsing kunnen onderscheiden.
admin-email-security-note-toggle-label = Beveiligingsnotitie tonen
admin-email-security-note-toggle-description = Standaard uit. Schakel in zodra uw verzenddomein en huisstijl zijn ingesteld.
admin-email-security-note-template-label = Aangepaste notitie
admin-email-security-note-template-placeholder = {"{{"}brand_name{"}}"} stuurt u alleen ooit e-mail vanaf {"{{"}domain{"}}"}. We vragen u nooit om uw wachtwoord per e-mail.
admin-email-security-note-template-hint = Laat leeg om de standaardtekst te gebruiken. Alleen platte tekst.
admin-email-security-note-variables-hint = Variabelen:
admin-email-security-note-saving = Opslaan…
admin-email-security-note-save = Beveiligingsnotitie opslaan
admin-email-security-note-success-saved = Beveiligingsnotitie bijgewerkt
admin-email-security-note-error-save = Opslaan van de beveiligingsnotitie mislukt. Probeer het opnieuw.

# Admin: Microsoft Graph (gegevensimport)
admin-msgraph-back = Terug naar gegevensimport
admin-msgraph-title = Microsoft Graph
admin-msgraph-subtitle = Beheer gegevenssynchronisatie vanuit Microsoft 365-services
admin-msgraph-sync-action = Gegevens synchroniseren
admin-msgraph-syncing = Synchroniseren...
admin-msgraph-api-name = Microsoft Graph API
admin-msgraph-status-connected = Verbonden
admin-msgraph-status-disconnected = Niet verbonden
admin-msgraph-status-connecting = Verbinden...
admin-msgraph-status-error = Fout
admin-msgraph-config-valid = Geconfigureerd
admin-msgraph-config-invalid = Niet geconfigureerd
admin-msgraph-field-client-id = Client ID
admin-msgraph-field-tenant-id = Tenant ID
admin-msgraph-field-secret = Secret
admin-msgraph-field-not-set = Niet ingesteld
admin-msgraph-secret-configured = Geconfigureerd
admin-msgraph-secret-not-set = Niet ingesteld
admin-msgraph-last-synced = Laatst gesynchroniseerd:
admin-msgraph-missing-config = Vereiste configuratie ontbreekt:
admin-msgraph-env-label = Env:
admin-msgraph-progress-title = Synchroniseren
admin-msgraph-progress-step = Stap { $current } van { $total }
admin-msgraph-progress-status-running = bezig
admin-msgraph-progress-status-starting = starten
admin-msgraph-progress-status-completed = voltooid
admin-msgraph-progress-status-completed-with-errors = Voltooid met fouten
admin-msgraph-progress-status-cancelling = annuleren
admin-msgraph-progress-status-cancelled = geannuleerd
admin-msgraph-progress-status-error = fout
admin-msgraph-cancel = Annuleren
admin-msgraph-monitor = Volgen
admin-msgraph-delta-badge = Delta
admin-msgraph-last-sync-title = Laatste synchronisatie
admin-msgraph-last-sync-status-completed = Voltooid
admin-msgraph-last-sync-status-completed-with-errors = Voltooid met fouten
admin-msgraph-last-sync-status-error = Fout
admin-msgraph-last-sync-status-cancelled = Geannuleerd
admin-msgraph-last-sync-type = Type
admin-msgraph-last-sync-type-delta = Delta
admin-msgraph-last-sync-type-full = Volledig
admin-msgraph-last-sync-started = Gestart
admin-msgraph-last-sync-duration = Duur
admin-msgraph-last-sync-items-processed = Items verwerkt
admin-msgraph-last-sync-cancelled-value = Geannuleerd
admin-msgraph-last-sync-failed-value = Mislukt
admin-msgraph-modal-title = Gegevens synchroniseren vanuit Microsoft Graph
admin-msgraph-modal-description = Selecteer de gegevens die u uit Microsoft Graph wilt importeren:
admin-msgraph-entity-users-name = Gebruikers
admin-msgraph-entity-users-description = Importeer gebruikersaccounts en profielen uit Microsoft Entra ID
admin-msgraph-entity-devices-name = Apparaten
# TODO native-review nl-NL for the key below.
admin-msgraph-entity-devices-description = Importeer apparaten die in Microsoft Entra ID zijn geregistreerd
admin-msgraph-entity-groups-name = Groepen
admin-msgraph-entity-groups-description = Importeer beveiligings- en distributiegroepen uit Microsoft Entra ID
admin-msgraph-modal-info = Synchronisatie haalt de nieuwste gegevens op uit Microsoft-services. Dit kan enkele minuten duren afhankelijk van het volume.
admin-msgraph-results-title = Synchronisatieresultaten
admin-msgraph-results-items = { $processed } / { $total } items
admin-msgraph-results-percent = ({ $percent }%)
admin-msgraph-results-more-errors = ... en nog { $count } fouten
admin-msgraph-results-total-processed = Totaal verwerkt:
admin-msgraph-results-total-processed-value = { $count } items
admin-msgraph-results-total-errors = Totaal aantal fouten:
admin-msgraph-full-sync = Volledige synchronisatie
admin-msgraph-start-sync = Synchronisatie starten
admin-msgraph-starting = Starten...
admin-msgraph-sync-type-users = Gebruikersaccounts
admin-msgraph-sync-type-profile-photos = Profielfoto's
admin-msgraph-sync-type-devices = Beheerde apparaten
admin-msgraph-sync-type-groups = Beveiligingsgroepen
admin-msgraph-time-just-now = Zojuist
admin-msgraph-time-minutes = { $count } min geleden
admin-msgraph-time-hours = { $count } u geleden
admin-msgraph-time-days = { $count } d geleden
admin-msgraph-duration-seconds = { $seconds }s
admin-msgraph-duration-minutes = { $minutes }m { $seconds }s
admin-msgraph-duration-hours = { $hours }u { $minutes }m
admin-msgraph-error-validate-config = Configuratie kon niet worden gevalideerd
admin-msgraph-error-fetch-status = Verbindingsstatus kon niet worden opgehaald
admin-msgraph-error-start-sync = Synchronisatie kon niet worden gestart
admin-msgraph-error-cancel-sync = Synchronisatie kon niet worden geannuleerd
admin-msgraph-success-sync-started = Synchronisatie gestart
admin-msgraph-success-cancel-requested = Annulering van synchronisatie aangevraagd

# Admin: Plugin-register (bladeren en installeren)
admin-plugins-registry-back = Geïnstalleerde plugins
admin-plugins-registry-title = Plugin-register
admin-plugins-registry-subtitle-before = Blader en installeer plugins gepubliceerd op
admin-plugins-registry-subtitle-after = . Handtekeningen worden geverifieerd tegen de Nosdesk-hoofdsleutel voordat een bundel wordt uitgevoerd.
admin-plugins-registry-refresh = Vernieuwen
admin-plugins-registry-refreshing = Vernieuwen
admin-plugins-registry-loading = Register laden...
admin-plugins-registry-disabled-title = Register-synchronisatie is uitgeschakeld
admin-plugins-registry-disabled-description-sideload = Deze instantie heeft NOSDESK_REGISTRY_URL leeg ingesteld, dus de gepubliceerde plugincatalogus wordt niet opgehaald. Je kunt nog steeds een ondertekende zip handmatig installeren.
admin-plugins-registry-disabled-description-cli = Deze instantie heeft NOSDESK_REGISTRY_URL leeg ingesteld, dus de gepubliceerde plugincatalogus wordt niet opgehaald. Gebruik de CLI om lokaal-ondertekende plugins te installeren.
admin-plugins-registry-disabled-action = Ondertekende zip handmatig installeren
admin-plugins-registry-pending-title = Register wordt gesynchroniseerd
admin-plugins-registry-pending-description = De instantie haalt de gepubliceerde plugincatalogus op. Dit is meestal binnen enkele seconden na opstarten klaar.
admin-plugins-registry-failed-title = Register-synchronisatie mislukt
admin-plugins-registry-failed-description = { $reason }. Probeer nu opnieuw om opnieuw op te halen, of wacht op de volgende geplande poging.
admin-plugins-registry-retry-now = Nu opnieuw proberen
admin-plugins-registry-search-label = Plugins zoeken
admin-plugins-registry-search-placeholder = Plugins zoeken
admin-plugins-registry-filter-aria = Register filteren
admin-plugins-registry-trust-tier = Vertrouwensniveau
admin-plugins-registry-tier-official = Officieel
admin-plugins-registry-tier-verified = Geverifieerd
admin-plugins-registry-tier-community = Community
admin-plugins-registry-tier-local = Lokaal
admin-plugins-registry-reset-filters = Filters resetten
admin-plugins-registry-snapshot-fetched = Momentopname opgehaald { $relative }
admin-plugins-registry-result-count = { $filtered } van { $total } { $total ->
    [one] plugin
   *[other] plugins
   }
admin-plugins-registry-no-matches = Geen plugins komen overeen met deze filters.
admin-plugins-registry-installed-badge = Geïnstalleerd
admin-plugins-registry-manage = Beheren
admin-plugins-registry-install = Installeren
admin-plugins-registry-installing = Installeren...
admin-plugins-registry-sr-plugin-name = Pluginnaam
admin-plugins-registry-sr-publisher = Uitgever
admin-plugins-registry-sr-homepage = Website
admin-plugins-registry-by-publisher = door { $publisher }
admin-plugins-registry-homepage-link = Website
admin-plugins-registry-publisher-nosdesk = Nosdesk
admin-plugins-registry-publisher-unknown = Onbekende uitgever
admin-plugins-registry-modal-title = { $name } installeren?
admin-plugins-registry-community-warning-strong = Community-plugin.
admin-plugins-registry-community-warning-body = Nosdesk staat niet in voor de veiligheid van community-plugins buiten de verificatie van de handtekening van de uitgever. Bekijk de broncode voordat je je gegevens eraan toevertrouwt.
admin-plugins-registry-field-publisher = Uitgever
admin-plugins-registry-field-fingerprint = Vingerafdruk
admin-plugins-registry-field-version = Versie
admin-plugins-registry-type-to-confirm-before = Typ
admin-plugins-registry-type-to-confirm-after = om te bevestigen
admin-plugins-registry-cancel = Annuleren
admin-plugins-registry-error-load = Register laden mislukt.
admin-plugins-registry-error-refresh = Opnieuw proberen van register-synchronisatie mislukt.
admin-plugins-registry-error-confirm-name = Typ de pluginnaam exact om de installatie te bevestigen.
admin-plugins-registry-error-install = Installatie mislukt.
admin-plugins-registry-success-installed = { $name } v{ $version } geïnstalleerd
admin-plugins-registry-relative-just-now = zojuist
admin-plugins-registry-relative-minutes = { $count } min geleden
admin-plugins-registry-relative-hours = { $count } u geleden
admin-plugins-registry-relative-days = { $count ->
    [one] { $count } dag geleden
   *[other] { $count } dagen geleden
   }

# Admin: Webhooks (beheer uitgaande gebeurteniaflevering)
admin-webhooks-title = Webhooks
admin-webhooks-subtitle = Beheer webhooks voor externe integraties
admin-webhooks-create = Webhook aanmaken
admin-webhooks-create-short = Aanmaken
admin-webhooks-loading = Webhooks laden...
admin-webhooks-section-active = Actieve webhooks
admin-webhooks-section-disabled = Uitgeschakelde webhooks
admin-webhooks-status-active = Actief
admin-webhooks-status-warning = Waarschuwing
admin-webhooks-status-failing = Mislukt
admin-webhooks-status-disabled = Uitgeschakeld
admin-webhooks-failure-count = { $count ->
    [one] { $count } fout
   *[other] { $count } fouten
   }
admin-webhooks-meta-secret = Geheim:
admin-webhooks-meta-events = { $count ->
    [one] { $count } gebeurtenis
   *[other] { $count } gebeurtenissen
   }
admin-webhooks-meta-last-triggered = Laatst geactiveerd: { $when }
admin-webhooks-meta-never = Nooit
admin-webhooks-action-send-test = Testgebeurtenis verzenden
admin-webhooks-action-view-deliveries = Afleveringen bekijken
admin-webhooks-action-edit = Webhook bewerken
admin-webhooks-action-delete = Webhook verwijderen
admin-webhooks-modal-create-title = Webhook aanmaken
admin-webhooks-modal-edit-title = Webhook bewerken
admin-webhooks-modal-secret-title = Webhook aangemaakt
admin-webhooks-modal-regenerate-title = Geheim opnieuw genereren
admin-webhooks-modal-delete-title = Webhook verwijderen
admin-webhooks-modal-deliveries-title = Afleveringsgeschiedenis - { $name }
admin-webhooks-form-name-label = Naam
admin-webhooks-form-name-placeholder = bijv. Slack-meldingen
admin-webhooks-form-url-label = Payload-URL
admin-webhooks-form-url-placeholder = https://example.com/webhook
admin-webhooks-form-url-hint = POST-verzoeken worden naar deze URL gestuurd
admin-webhooks-form-events-label = Gebeurtenissen
admin-webhooks-form-events-hint = Kies welke gebeurtenissen deze webhook activeren
admin-webhooks-form-events-count = { $selected }/{ $total }
admin-webhooks-form-headers-label = Aangepaste headers
admin-webhooks-form-headers-add = + Header toevoegen
admin-webhooks-form-headers-name-placeholder = Headernaam
admin-webhooks-form-headers-value-placeholder = Waarde
admin-webhooks-form-headers-empty = Geen aangepaste headers
admin-webhooks-form-enabled-label = Ingeschakeld
admin-webhooks-form-enabled-description = Webhook ontvangt gebeurtenissen wanneer ingeschakeld
admin-webhooks-form-secret-label = Geheim
admin-webhooks-form-secret-regenerate = Opnieuw genereren
admin-webhooks-form-cancel = Annuleren
admin-webhooks-form-create = Webhook aanmaken
admin-webhooks-form-creating = Aanmaken...
admin-webhooks-form-save = Wijzigingen opslaan
admin-webhooks-form-saving = Opslaan...
admin-webhooks-secret-warning = Kopieer dit geheim nu, het wordt niet opnieuw getoond!
admin-webhooks-secret-helper-before = Gebruik dit geheim om webhook-handtekeningen te verifiëren via de header
admin-webhooks-secret-helper-after = { "" }
admin-webhooks-secret-copy = Naar klembord kopiëren
admin-webhooks-secret-copied = Gekopieerd!
admin-webhooks-secret-done = Klaar
admin-webhooks-regenerate-question = Weet je zeker dat je het geheim voor { $name } opnieuw wilt genereren?
admin-webhooks-regenerate-warning = Het huidige geheim wordt ongeldig. Je moet je integratie bijwerken met het nieuwe geheim.
admin-webhooks-regenerate-confirm = Opnieuw genereren
admin-webhooks-regenerate-running = Opnieuw genereren...
admin-webhooks-delete-question = Weet je zeker dat je de webhook { $name } wilt verwijderen?
admin-webhooks-delete-warning = Deze actie kan niet ongedaan worden gemaakt. Alle afleveringsgeschiedenis gaat verloren.
admin-webhooks-delete-confirm = Webhook verwijderen
admin-webhooks-delete-running = Verwijderen...
admin-webhooks-deliveries-loading = Afleveringen laden...
admin-webhooks-deliveries-empty-title = Nog geen afleveringen
admin-webhooks-deliveries-empty-description = Afleveringen verschijnen hier zodra er gebeurtenissen worden geactiveerd
admin-webhooks-deliveries-status-error = Fout
admin-webhooks-deliveries-status-pending = In behandeling
admin-webhooks-deliveries-attempt = Poging { $number }
admin-webhooks-deliveries-duration = { $ms } ms
admin-webhooks-deliveries-close = Sluiten
admin-webhooks-error-name-required = Webhooknaam is verplicht
admin-webhooks-error-url-required = URL is verplicht
admin-webhooks-error-event-required = Selecteer minstens één gebeurtenis
admin-webhooks-error-load = Webhooks laden mislukt
admin-webhooks-error-create = Webhook aanmaken mislukt
admin-webhooks-error-update = Webhook bijwerken mislukt
admin-webhooks-error-delete = Webhook verwijderen mislukt
admin-webhooks-error-test = Testgebeurtenis verzenden mislukt
admin-webhooks-error-regenerate = Opnieuw genereren van geheim mislukt
admin-webhooks-success-update = Webhook bijgewerkt
admin-webhooks-success-delete = Webhook verwijderd
admin-webhooks-success-test = Testgebeurtenis verzonden naar webhook
admin-webhooks-success-regenerate = Geheim opnieuw gegenereerd, raadpleeg de webhookafleveringen voor de nieuwe handtekening
admin-webhooks-category-tickets = Tickets
admin-webhooks-category-comments = Reacties
admin-webhooks-category-attachments = Bijlagen
admin-webhooks-category-assets = Apparaten
admin-webhooks-category-projects = Projecten
admin-webhooks-category-documentation = Documentatie
admin-webhooks-category-users = Gebruikers
# MT: pending native review (nl-NL)
admin-webhooks-category-places = Plaatsen
admin-webhooks-event-ticket-created = Ticket aangemaakt
admin-webhooks-event-ticket-updated = Ticket bijgewerkt
admin-webhooks-event-ticket-deleted = Ticket verwijderd
admin-webhooks-event-ticket-linked = Ticket gekoppeld
admin-webhooks-event-ticket-unlinked = Ticket ontkoppeld
admin-webhooks-event-comment-added = Reactie toegevoegd
admin-webhooks-event-comment-deleted = Reactie verwijderd
admin-webhooks-event-attachment-added = Bijlage toegevoegd
admin-webhooks-event-attachment-deleted = Bijlage verwijderd
admin-webhooks-event-asset-linked = Apparaat gekoppeld
admin-webhooks-event-asset-unlinked = Apparaat ontkoppeld
admin-webhooks-event-asset-updated = Apparaat bijgewerkt
admin-webhooks-event-project-assigned = Project toegewezen
admin-webhooks-event-project-unassigned = Projecttoewijzing opgeheven
admin-webhooks-event-documentation-updated = Documentatie bijgewerkt
admin-webhooks-event-user-created = Gebruiker aangemaakt
admin-webhooks-event-user-updated = Gebruiker bijgewerkt
admin-webhooks-event-user-deleted = Gebruiker verwijderd
admin-webhooks-event-person-erased = Persoon gewist
# TODO native-review nl-NL for the webhook event keys below.
admin-webhooks-event-ticket-sla-breached = SLA van ticket overschreden
admin-webhooks-event-asset-created = Apparaat aangemaakt
admin-webhooks-event-asset-deleted = Apparaat verwijderd
admin-webhooks-event-documentation-created = Documentatie aangemaakt

# Users list (UsersListView): people directory with role filter,
# bulk role change, and bulk delete.
user-mgmt-search-placeholder = Gebruikers zoeken...
user-mgmt-item-label = gebruiker
user-mgmt-filter-all-roles = Alle rollen
user-mgmt-filter-name-label = Name
user-mgmt-filter-role-label = Role
user-mgmt-filter-deleted-label = Deleted
user-mgmt-filter-deleted-on = Show deleted
# user-mgmt-tab-* (machine translation, pending native review).
user-mgmt-tab-active = Actief
user-mgmt-tab-deleted = Verwijderd
# machine translation, wacht op controle
people-tab-team = Team
# machine translation, wacht op controle
people-tab-requesters = Aanvragers
# machine translation, wacht op controle
people-add-requester-title = Aanvrager toevoegen
# machine translation, wacht op controle
people-add-requester-description = Aanvragers zijn de klanten die tickets aanmaken. Ze gebruiken geen teamplek.
# machine translation, wacht op controle
people-add-requester-name-label = Naam
# machine translation, wacht op controle
people-add-requester-name-placeholder = Jan Jansen (of een bedrijfsnaam)
# machine translation, wacht op controle
people-add-requester-email-label = E-mail
# machine translation, wacht op controle
people-add-requester-email-placeholder = jan@voorbeeld.nl
# machine translation, wacht op controle
people-add-requester-submit = Aanvrager toevoegen
# machine translation, wacht op controle
people-add-requester-invalid = Voer een naam en een geldig e-mailadres in.
# machine translation, wacht op controle
people-add-requester-success = { $name } toegevoegd als aanvrager.
# machine translation, wacht op controle
people-add-requester-error = Kan de aanvrager niet toevoegen.
user-mgmt-grouping-role = Role
user-mgmt-grouping-status = Status
user-mgmt-grouping-status-active = Active
user-mgmt-grouping-status-deleted = Deleted
user-mgmt-grouping-joined = Joined
user-mgmt-grouping-joined-this-month = Last 30 days
user-mgmt-grouping-joined-this-year = This year
user-mgmt-grouping-joined-older = Earlier
# MT: pending native review (nl-NL)
user-mgmt-role-owner = Eigenaar
user-mgmt-role-admin = Beheerder
user-mgmt-role-technician = Agent
# MT: pending native review (nl-NL)
user-mgmt-role-audit_reviewer = Auditbeoordelaar
user-mgmt-role-user = Gebruiker
user-mgmt-column-user = Gebruiker
user-mgmt-column-email = E-mailadres
user-mgmt-no-email = Geen e-mailadres
user-mgmt-column-role = Rol
user-mgmt-column-tickets = Tickets
user-mgmt-column-assets = Activa
user-mgmt-column-joined = Lid sinds
user-mgmt-invite-action = Gebruiker uitnodigen
user-mgmt-mobile-tickets = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
user-mgmt-mobile-assets = { $count ->
    [one] { $count } apparaat
   *[other] { $count } apparaten
   }
user-mgmt-bulk-role = Rol
user-mgmt-bulk-delete = Verwijderen
user-mgmt-bulk-delete-count = { $count } verwijderen
user-mgmt-bulk-delete-title = { $count ->
    [one] Gebruiker verwijderen?
   *[other] { $count } gebruikers verwijderen?
}
user-mgmt-bulk-delete-message = { $count ->
    [one] Eén gebruiker verwijderen? Deze kan 30 dagen worden hersteld voordat de gebruiker permanent wordt verwijderd.
   *[other] { $count } gebruikers verwijderen? Deze kunnen 30 dagen worden hersteld voordat ze permanent worden verwijderd.
}
user-mgmt-bulk-action-error = Bulkactie mislukt. Probeer het opnieuw.
# TODO native-review nl-NL for the bulk delete outcome keys below.
user-mgmt-bulk-deleted = { $count ->
    [one] Eén gebruiker verwijderd. U kunt deze 30 dagen lang herstellen via Verwijderd.
   *[other] { $count } gebruikers verwijderd. U kunt ze 30 dagen lang herstellen via Verwijderd.
}
user-mgmt-bulk-skipped-admin = { $count ->
    [one] Eén beheerder is niet verwijderd. Wijzig eerst de rol en verwijder daarna.
   *[other] { $count } beheerders zijn niet verwijderd. Wijzig eerst hun rol en verwijder daarna.
}
user-mgmt-bulk-skipped-staff = { $count ->
    [one] Eén medewerker wordt beheerd in uw Nosdesk-account en is hier dus niet verwijderd.
   *[other] { $count } medewerkers worden beheerd in uw Nosdesk-account en zijn hier dus niet verwijderd.
}
user-mgmt-bulk-skipped-elsewhere = { $count ->
    [one] Eén persoon hoort ook bij andere werkruimten en is daarom niet verwijderd. Verwijder deze persoon in plaats daarvan uit deze werkruimte.
   *[other] { $count } personen horen ook bij andere werkruimten en zijn daarom niet verwijderd. Verwijder ze in plaats daarvan uit deze werkruimte.
}
user-mgmt-bulk-delete-failed = { $count ->
    [one] Eén gebruiker kon niet worden verwijderd. Probeer het opnieuw.
   *[other] { $count } gebruikers konden niet worden verwijderd. Probeer het opnieuw.
}
# TODO native-review nl-NL for the soft-delete keys below.
user-mgmt-deleted-off = Verwijderde tonen
user-mgmt-deleted-on = Verwijderde verbergen
user-mgmt-deleted-badge = Verwijderd
user-mgmt-deleted-purges-on = Definitief verwijderd op { $date }
user-mgmt-restore = Gebruiker herstellen
user-mgmt-restored = { $name } hersteld
# Automatische vertaling, wacht op controle door een moedertaalspreker.
user-mgmt-hosted-add-in-control-plane = Medewerkers worden toegevoegd in je Nosdesk-account, onder Werkruimten en dan Medewerkers.
user-mgmt-restore-error = Kon die gebruiker niet herstellen.
user-mgmt-purge-now = Permanent verwijderen
user-mgmt-purged = { $name } permanent verwijderd
user-mgmt-purge-error = Kon die gebruiker niet permanent verwijderen.
user-mgmt-purge-title = Gebruiker permanent verwijderen?
user-mgmt-purge-message = { $name } permanent verwijderen? Dit slaat het herstelvenster van 30 dagen over en kan niet ongedaan gemaakt worden.
user-mgmt-purge-confirm = Permanent verwijderen
user-mgmt-role-modal-title = Rol instellen
user-mgmt-role-modal-body = { $count ->
    [one] Rol bijwerken voor { $count } gebruiker
   *[other] Rol bijwerken voor { $count } gebruikers
   }

# Gebruikersprofiel (UserProfileView): gebruikersdetail,
# aanmaakformulier, apparaten- en groepenpanelen en tickets.
user-profile-document-title = Profiel van { $name } | Nosdesk
user-profile-back-to-users = Terug naar gebruikers
user-profile-action-profile-settings = Profielinstellingen
user-profile-action-user-settings = Gebruikersinstellingen
# user-profile-action-manage-in-control-plane (machine, door een moedertaalspreker na te kijken).
user-profile-action-manage-in-control-plane = Beheren in Nosdesk-account
user-profile-create-title = Nieuwe gebruiker aanmaken
user-profile-create-subtitle = Voeg een nieuwe gebruiker toe aan je organisatie
user-profile-section-basic-info = Basisgegevens
user-profile-field-name = Volledige naam
user-profile-field-name-placeholder = Voer volledige naam in
user-profile-field-email = E-mailadres
user-profile-field-email-placeholder = gebruiker@voorbeeld.nl
user-profile-field-role = Rol
user-profile-field-role-placeholder = Selecteer een rol
user-profile-role-user = Gebruiker
user-profile-role-technician = Agent
user-profile-role-admin = Beheerder
user-profile-field-pronouns = Voornaamwoorden
user-profile-field-pronouns-placeholder = bv. hij/hem, zij/haar, die/diens
user-profile-section-account-setup = Accountinstelling
user-profile-smtp-warning-title = E-mail niet geconfigureerd
user-profile-smtp-warning-body = Je moet handmatig een wachtwoord instellen, want e-mailuitnodigingen zijn niet beschikbaar.
user-profile-setup-method = Instelmethode
user-profile-setup-invite-title = Uitnodigingsmail sturen
user-profile-setup-invite-body = Gebruiker ontvangt een e-mail met een beveiligde link om zelf een wachtwoord in te stellen
user-profile-setup-password-title = Wachtwoord handmatig instellen
user-profile-setup-password-body = Maak nu een wachtwoord voor de gebruiker en deel het veilig met hen
user-profile-field-password = Wachtwoord
user-profile-field-password-placeholder = Minimaal 8 tekens
user-profile-field-confirm-password = Bevestig wachtwoord
user-profile-field-confirm-password-placeholder = Voer wachtwoord opnieuw in
user-profile-passwords-match = Wachtwoorden komen overeen
user-profile-passwords-no-match = Wachtwoorden komen niet overeen
user-profile-required-note = Verplichte velden
user-profile-action-cancel = Annuleren
user-profile-action-create = Gebruiker aanmaken
user-profile-action-creating = Aanmaken...
user-profile-assets-title = Activa
user-profile-assets-empty = Geen activa
# Apparaten die aan de persoon zijn uitgeleend (machine, na te kijken door moedertaalspreker).
user-profile-loans-heading = Uitgeleend
user-profile-asset-manufacturer-unknown = Onbekend
user-profile-asset-last-updated = Laatst bijgewerkt { $when }
user-profile-groups-title = Groepen
user-profile-not-found = Gebruiker niet gevonden
user-profile-error-no-create-permission = Je hebt geen toestemming om gebruikers aan te maken
user-profile-error-missing-id = Gebruikers-ID ontbreekt
user-profile-error-password-too-short = Wachtwoord moet minimaal 8 tekens lang zijn
user-profile-error-passwords-mismatch = Wachtwoorden komen niet overeen
user-profile-error-created-no-uuid = Gebruiker aangemaakt, maar navigatie mislukt. Ga naar de gebruikerslijst.
user-profile-error-save-generic = Opslaan van gebruiker mislukt. Probeer het opnieuw.
user-profile-error-load = Laden van gebruikersprofiel mislukt
user-profile-relative-just-now = zojuist
user-profile-relative-minutes-ago = { $count ->
    [one] { $count } minuut geleden
   *[other] { $count } minuten geleden
   }
user-profile-relative-hours-ago = { $count ->
    [one] { $count } uur geleden
   *[other] { $count } uur geleden
   }
user-profile-relative-days-ago = { $count ->
    [one] { $count } dag geleden
   *[other] { $count } dagen geleden
   }

# Groups management (GroupsManagementView): list, search/sort,
# create modal, delete confirm, and member/device/group count chips.
groups-mgmt-title = Groepen
groups-mgmt-subtitle = Gebruikersgroepen en lidmaatschappen beheren
groups-mgmt-action-new = Nieuwe groep
groups-mgmt-action-new-short = Nieuw
groups-mgmt-loading = Groepen laden...
groups-mgmt-search-placeholder = Groepen zoeken...
groups-mgmt-sort-name = Naam
groups-mgmt-sort-members = Leden
groups-mgmt-sort-assets = Activa
groups-mgmt-sort-created = Toegevoegd op
groups-mgmt-sort-ascending = Oplopend
groups-mgmt-sort-descending = Aflopend
groups-mgmt-chip-members = { $count ->
    [one] { $count } lid
   *[other] { $count } leden
   }
groups-mgmt-chip-devices = { $count ->
    [one] { $count } apparaat
   *[other] { $count } apparaten
   }
groups-mgmt-chip-groups = { $count ->
    [one] { $count } groep
   *[other] { $count } groepen
   }
groups-mgmt-action-open-full-page = Volledige pagina openen
groups-mgmt-action-delete = Groep verwijderen
groups-mgmt-no-results = Geen groepen gevonden voor "{ $query }"
groups-mgmt-empty-action = Groep maken
groups-mgmt-modal-create-title = Groep maken
groups-mgmt-field-name = Naam
groups-mgmt-field-name-placeholder = Voer een groepsnaam in
groups-mgmt-field-description = Beschrijving
groups-mgmt-field-description-placeholder = Optionele beschrijving
groups-mgmt-field-color = Kleur
groups-mgmt-action-cancel = Annuleren
groups-mgmt-action-create = Groep maken
groups-mgmt-modal-delete-title = Groep verwijderen
groups-mgmt-delete-confirm-body = Weet je zeker dat je de groep <strong class="text-primary">{ $name }</strong> wilt verwijderen? Hiermee worden alle ledenkoppelingen verwijderd, maar de gebruikers zelf blijven bestaan.
groups-mgmt-action-delete-confirm = Groep verwijderen
groups-mgmt-error-name-required = Groepsnaam is verplicht
groups-mgmt-error-load = Groepen laden mislukt
groups-mgmt-error-create = Groep maken mislukt
groups-mgmt-error-delete = Groep verwijderen mislukt
groups-mgmt-success-created = Groep succesvol aangemaakt
groups-mgmt-success-deleted = Groep succesvol verwijderd

# Group detail (GroupDetailView): per-group page showing
# sync status, members, devices, and creation metadata.
group-detail-error-invalid-id = Ongeldig groeps-ID
group-detail-error-load = Groepsgegevens laden mislukt
group-detail-sync-source-microsoft = Microsoft Entra ID
group-detail-type-security = Beveiliging
group-detail-type-mail-enabled = E-mail ingeschakeld
group-detail-type-standard = Standaard
group-detail-synced-from = Gesynchroniseerd vanuit { $source }
group-detail-action-configure = Configureren
group-detail-section-information = Groepsinformatie
group-detail-field-type = Type
group-detail-field-sync-source = Synchronisatiebron
group-detail-field-last-synced = Laatst gesynchroniseerd
group-detail-field-created = Aangemaakt
group-detail-field-updated = Bijgewerkt
group-detail-section-members = Leden
group-detail-section-devices = Activa
group-detail-no-members = Geen leden
group-detail-no-devices = Geen activa
group-detail-unknown-device = Onbekend activum
group-detail-not-found = Groep niet gevonden

# Devices list (DevicesListView): paginated table with warranty
# filter, sortable columns, bulk delete, and mobile row layout.
assets-list-search-placeholder = Activa zoeken...
assets-list-item-label = activum
assets-list-filter-warranty-active = Actief
assets-list-filter-warranty-warning = Waarschuwing
assets-list-filter-warranty-expired = Verlopen
assets-list-filter-warranty-unknown = Onbekend
assets-list-filter-warranty-all = Alle garanties
assets-list-filter-name-label = Name
assets-list-filter-status-label = Status
assets-list-filter-warranty-label = Warranty
assets-list-filter-low-stock-label = Low stock
# MACHINE TRANSLATION, pending native review
assets-list-filter-location-label = Locatie
assets-list-filter-location-count =
    { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
assets-list-column-device = Activum
assets-list-column-serial = Serienummer
assets-list-column-hostname = Hostnaam
assets-list-column-model = Model
# MACHINE TRANSLATION, pending native review
assets-list-column-location = Locatie
assets-list-column-user = Gebruiker
assets-list-column-status = Status
assets-list-column-warranty = Garantie
# MACHINE TRANSLATION, pending native review
assets-list-columns-attributes = Kenmerken
assets-list-attribute-yes = Ja
assets-list-attribute-no = Nee
# MACHINE TRANSLATION, pending native review
assets-list-column-borrower = Lener
assets-list-column-status-changed = Status gewijzigd
assets-list-status-changed-from = van { $status }
assets-list-status-changed-initial = eerste status
assets-list-borrower-unknown = Uitgeleend
assets-list-borrower-unknown-title = Uitgeleend aan een account dat niet meer bestaat
assets-list-borrower-title = Uitgeleend op { $loaned }
assets-list-borrower-title-due = Uitgeleend op { $loaned }, terug op { $due }
# MT: pending native review
assets-list-user-on-loan-title = Uitgeleend aan { $name }
# MT: pending native review
assets-list-user-assigned-title = Toegewezen aan { $name }
assets-list-status-changed-by = { $when } door { $name }
assets-list-status-changed-reason = Reden: { $reason }

assets-list-column-stock = Stock
assets-list-filter-low-stock-all = All stock
assets-list-filter-low-stock-on = Low stock only
assets-list-add-action = Activum toevoegen
assets-list-export-csv = CSV exporteren
assets-list-export-history = Geschiedenis exporteren
assets-list-export-empty = Geen assets om te exporteren. Voeg assets toe of pas uw filters aan.
assets-list-export-failed = Exporteren van assets mislukt. Probeer het opnieuw.
assets-list-unassigned = Niet toegewezen
assets-list-warranty-unknown = Onbekend
assets-list-bulk-delete = Verwijderen
# Row right-click context menu. Machine-translated, pending native review.
assets-list-context-open = Openen
assets-list-context-open-new-tab = Openen in nieuw tabblad
assets-list-context-copy-link = Link kopiëren
assets-list-context-copy-id = Asset-ID kopiëren
assets-list-context-rollout = Uitrol aanmaken
assets-list-context-delete = Verwijderen
assets-list-bulk-delete-count = { $count } verwijderen
assets-list-bulk-delete-title = { $count ->
    [one] Apparaat verwijderen?
   *[other] { $count } apparaten verwijderen?
}
assets-list-bulk-delete-message = { $count ->
    [one] Hiermee wordt één apparaat permanent verwijderd. Deze actie kan niet ongedaan worden gemaakt.
   *[other] Hiermee worden { $count } apparaten permanent verwijderd. Deze actie kan niet ongedaan worden gemaakt.
}
assets-list-bulk-action-error = Verwijderen van activa mislukt. Probeer het opnieuw.

# Device detail (DeviceView): per-device page covering name, hostname,
# hardware identifiers, warranty fields, primary user, Microsoft Intune
# integration, and the unmanage / create flows.
asset-detail-back-to-ticket = Terug naar ticket #{ $id }
asset-detail-back-to-devices = Terug
asset-detail-readonly = Alleen-lezen
# Machinevertaling, te controleren door moedertaalspreker.
asset-detail-sync-source-intune = Gesynchroniseerd vanuit Intune
asset-detail-sync-source-entra = Gesynchroniseerd vanuit Microsoft Entra
asset-detail-sync-source-generic = Gesynchroniseerd vanuit externe bron
asset-detail-delete-item-name = Activum
asset-detail-error-invalid-id = Ongeldige activum-ID
asset-detail-error-load = Activumgegevens konden niet worden geladen
asset-detail-error-create = Aanmaken van activum mislukt. Probeer het opnieuw.
asset-detail-error-delete = Verwijderen van activum mislukt. Probeer het opnieuw.
asset-detail-error-unmanage = Beheer opheffen mislukt. Probeer het opnieuw.
asset-detail-section-details = Activumgegevens
asset-detail-section-notes = Notities
asset-detail-notes-placeholder = Notities over dit activum toevoegen
asset-detail-section-kind = Activatype
asset-detail-field-kind = Type
# Machinevertaling, te controleren door moedertaalspreker.
assets-list-create-error = Kan geen nieuw asset aanmaken. Probeer het opnieuw.
asset-detail-field-name = Naam
asset-detail-field-name-placeholder-create = Voer activumnaam in
asset-detail-field-name-placeholder-edit = Voer naam in...
asset-detail-field-hostname = Hostnaam
asset-detail-field-hostname-placeholder-create = Voer hostnaam in
asset-detail-field-hostname-placeholder-edit = Voer hostnaam in...
asset-detail-field-serial = Serienummer
asset-detail-field-serial-placeholder-create = Voer serienummer in
asset-detail-field-serial-placeholder-edit = Voer serienummer in...
asset-detail-field-manufacturer = Fabrikant
asset-detail-field-manufacturer-placeholder-create = bijv. Dell, HP, Apple
asset-detail-field-manufacturer-placeholder-edit = Voer fabrikant in...
asset-detail-field-model = Model
asset-detail-field-model-placeholder-create = Voer activumtype in
asset-detail-field-model-placeholder-edit = Voer model in...
asset-detail-field-warranty-status = Garantiestatus
asset-detail-field-warranty-start = Garantie begin
asset-detail-field-warranty-end = Garantie einde
asset-detail-field-purchase-date = Aankoopdatum
# Garantiegroep (machine, na te kijken door moedertaalspreker).
asset-detail-group-warranty = Garantie
asset-detail-field-asset-tag = Inventarisnummer
asset-detail-field-asset-tag-placeholder-create = Voer inventarisnummer in
asset-detail-field-asset-tag-placeholder-edit = Voer inventarisnummer in...
# MACHINE TRANSLATION, pending native review
asset-detail-field-location = Locatie
asset-detail-field-location-placeholder-create = bijv. Magazijn A, rek 3, Utrecht
asset-detail-field-location-placeholder-edit = Voer een locatie in...
asset-detail-location-suggestions = Bekend
asset-detail-warranty-active = Actief
asset-detail-warranty-warning = Waarschuwing
asset-detail-warranty-expired = Verlopen
asset-detail-warranty-unknown = Onbekend
asset-detail-section-primary-user = Primaire gebruiker
asset-detail-section-managed-by = Beheerd door
asset-detail-action-assign-managed-by = Beheerder toewijzen
asset-detail-clear-managed-by = Beheerder wissen
asset-detail-record-card = Recordkaart downloaden
asset-detail-no-user-assigned = Geen gebruiker toegewezen aan dit activum
asset-detail-action-assign-user = Gebruiker toewijzen
# Machinevertaling, te controleren door moedertaalspreker.
asset-detail-add-property = Eigenschap toevoegen
# Asset-modelcatalogus (machinevertaling, te controleren door moedertaalspreker).
asset-model-label = Model
asset-model-change = Wijzigen
asset-model-clear = Model verwijderen
asset-model-choose = Kies een model
asset-model-link = Koppelen aan catalogus
asset-model-none = Geen model
asset-model-search-placeholder = Modellen zoeken...
asset-model-create-new = + Nieuw model
asset-model-create-title = Nieuw model
asset-model-field-manufacturer = Fabrikant
asset-model-field-manufacturer-placeholder = Kies een fabrikant
asset-model-new-manufacturer = + Nieuwe fabrikant
asset-model-new-manufacturer-placeholder = Naam fabrikant
asset-model-field-name = Modelnaam
asset-model-field-name-placeholder = bijv. Latitude 5540
asset-model-create-submit = Model aanmaken
asset-model-set-failed = Kan het model niet instellen. Probeer het opnieuw.
asset-model-clear-failed = Kan het model niet verwijderen. Probeer het opnieuw.
asset-model-create-failed = Kan het model niet aanmaken. Probeer het opnieuw.
asset-detail-clear-user = Eigenaar verwijderen
asset-detail-action-change-user = Gebruiker wijzigen
# asset-detail-action-track-stock (machine translation, pending native review).
asset-detail-action-track-stock = Voorraad bijhouden
asset-detail-section-device-information = Apparaatinformatie
asset-detail-field-device-id = Apparaat-ID
# Machinevertaling, te controleren door moedertaalspreker.
asset-detail-section-record = Record
asset-detail-field-asset-id = Asset-ID
asset-detail-field-created = Aangemaakt
asset-detail-field-last-updated = Laatst bijgewerkt
asset-detail-manually-managed = Handmatig beheerd
asset-detail-manually-managed-description = Dit apparaat is aangemaakt en wordt handmatig beheerd in Nosdesk
# MT: pending native review
asset-detail-external-sync-note = Gesynchroniseerde velden zijn hier alleen-lezen en worden bij elke synchronisatie bijgewerkt.
asset-detail-section-microsoft-integration = Microsoft-integratie
asset-detail-field-last-intune-check-in = Laatste Intune-check-in
asset-detail-action-view-in-intune = Bekijken in Intune
asset-detail-action-view-in-entra = Bekijken in Entra
asset-detail-action-unmanage = Beheer opheffen via Intune/Entra
asset-detail-action-unmanage-processing = Verwerken...
asset-detail-action-unmanage-title = Verwijderen uit Microsoft Intune/Entra-beheer
asset-detail-unmanage-conversion-note = Het apparaat wordt omgezet naar handmatig beheer
asset-detail-tech-details-show = Technische details tonen
asset-detail-tech-details-hide = Technische details verbergen
asset-detail-field-intune-id = Intune-ID
asset-detail-field-entra-id = Entra-ID
asset-detail-not-managed-by-intune = Dit apparaat wordt niet beheerd door Microsoft Intune
asset-detail-action-cancel = Annuleren
asset-detail-action-create = Activum aanmaken
asset-detail-action-create-processing = Aanmaken...
asset-detail-not-found = Activum niet gevonden
asset-detail-unmanage-modal-title = Beheer apparaat opheffen
asset-detail-unmanage-heading = Beheer via Microsoft opheffen
asset-detail-unmanage-confirm-body = Weet je zeker dat je het beheer van <strong class="text-primary">{ $name }</strong> via Microsoft Intune/Entra wilt opheffen?
asset-detail-unmanage-confirm-note = Het apparaat wordt omgezet naar handmatig beheer. Je kunt alle velden bewerken, maar het apparaat synchroniseert niet meer met Microsoft.
asset-detail-unmanage-action-confirm = Beheer opheffen

# Projects list (ProjectsView): workspace-wide grid of projects
# rendered from the sync engine pool, with status pills and a
# short description per card.
projects-list-heading = Projecten
projects-list-subheading = Groepeer gerelateerde tickets en volg ze samen.
projects-list-no-description = Geen beschrijving
# Projecten: lege staat + aanmaken (machine, nog na te kijken door moedertaalspreker).
projects-empty-title = Nog geen projecten
projects-empty-subtitle = Groepeer gerelateerde tickets in een project om ze samen te plannen en te volgen.
projects-empty-cta = Maak je eerste project
projects-create-title = Nieuw project
projects-create-name-label = Naam
projects-create-name-placeholder = bijv. Laptop-uitrol Q3
projects-create-description-label = Beschrijving
projects-create-description-placeholder = Optioneel
projects-create-submit = Project maken
projects-create-cancel = Annuleren
projects-create-error = Kan het project niet maken. Probeer het opnieuw.
projects-filter-status-all = Alle
projects-list-no-results = Geen projecten komen overeen met je filters.

# Projects list enrichment (machine translation, pending native review)
projects-no-active-cycle = Geen actieve cyclus
projects-progress-done = { $done }/{ $total } voltooid
projects-status-summary = { $done } voltooid, { $doing } in uitvoering, { $open } open van { $total }
projects-sort-label = Sorteren
projects-sort-name = Naam
projects-sort-recent = Recent
projects-sort-progress = Voortgang
projects-sort-tickets = Tickets
projects-col-project = Project
projects-col-progress = Voortgang
projects-col-team = Team
projects-col-cycle = Cyclus
projects-col-updated = Bijgewerkt

# Project detail (ProjectDetailView): per-project kanban board
# with a header, status pill, ticket count, and a Group-by
# control on the kanban toolbar.
project-detail-loading-name = Laden…
# Projectbeheer: actiemenu + verwijderen (machine, nog na te kijken door moedertaalspreker).
project-actions-menu-trigger = Projectacties
project-context-open = Openen
project-actions-rename = Hernoemen
project-actions-status-active = Actief
project-actions-status-completed = Voltooid
project-actions-status-archived = Gearchiveerd
project-actions-delete = Project verwijderen
project-delete-confirm-title = Project verwijderen?
project-delete-confirm-message = Hiermee wordt "{ $name }" definitief verwijderd en worden de bijbehorende tickets ontkoppeld. De tickets zelf blijven behouden. Dit kan niet ongedaan worden gemaakt.
project-delete-confirm-button = Verwijderen
project-detail-ticket-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
project-detail-group-by-label = Groeperen op
project-detail-group-by-status = Alleen status
project-detail-group-by-assignee = Status x Toegewezene
project-detail-group-by-priority = Status x Prioriteit
project-detail-loading = Project laden…

# Project Gantt (ProjectGanttView): per-project Gantt timeline
# with a header summary of ticket and dependency-link counts.
project-gantt-fallback-name = Project
# Knop om tickets aan het project toe te voegen (machine, na te kijken door moedertaalspreker).
project-add-tickets = Tickets toevoegen
project-gantt-summary = { $tickets ->
    [one] { $tickets } ticket
   *[other] { $tickets } tickets
   } · { $links ->
    [one] { $links } koppeling
   *[other] { $links } koppelingen
   }

# Project cycles (ProjectCyclesView): full-page cycles surface
# with active-cycle burndown, create form, and a list of every
# cycle for the project (planned / active / completed).
project-cycles-fallback-name = Project
project-cycles-count = { $count ->
    [one] { $count } cyclus
   *[other] { $count } cycli
   }
project-cycles-new-button = Nieuwe cyclus
project-cycles-cancel-button = Annuleren
project-cycles-date-missing = —
project-cycles-confirm-complete-title = Cyclus afronden?
project-cycles-confirm-archive-title = Cyclus archiveren?
project-cycles-confirm-complete = Deze cyclus afronden? De momentopname wordt dan bevroren.
project-cycles-confirm-archive = Deze cyclus archiveren?
project-cycles-create-title = Nieuwe cyclus
project-cycles-field-name = Naam
project-cycles-field-start = Start
project-cycles-field-end = Einde
project-cycles-name-placeholder = bijv. Sprint 14
project-cycles-create-submit = Aanmaken
project-cycles-velocity-hint = Recente snelheid: ~{ $count } tickets per cyclus
# Cycli v2 (machinevertaling, na te kijken door een moedertaalspreker).
project-cycles-upcoming-title = Aankomend
project-cycles-completed-title = Afgerond
project-cycles-empty-title = Nog geen cycli
project-cycles-empty-description = Cycli zijn korte, tijdgebonden iteraties van werk. Maak er een aan om te plannen wat er hierna uitgaat.
project-cycles-no-active-hint = Er loopt geen cyclus. Start { $name } om deze de actieve cyclus te maken.
project-cycles-action-start = Cyclus starten
project-cycles-confirm-complete-carryover = { $count ->
    [one] Deze cyclus afronden? { $count } open ticket wordt verplaatst naar { $target } en de momentopname wordt bevroren.
   *[other] Deze cyclus afronden? { $count } open tickets worden verplaatst naar { $target } en de momentopname wordt bevroren.
}
project-cycles-confirm-complete-backlog = { $count ->
    [one] Deze cyclus afronden? { $count } open ticket keert terug naar de backlog en de momentopname wordt bevroren.
   *[other] Deze cyclus afronden? { $count } open tickets keren terug naar de backlog en de momentopname wordt bevroren.
}
project-cycles-move-to = Verplaatsen naar { $name }
project-cycles-remove-from-cycle = Uit cyclus verwijderen
project-cycles-ticket-menu = Ticketacties
# Koppelen van ticket aan project mislukt (machinevertaling, nog na te kijken).
project-link-ticket-failed = Kan dat ticket niet aan het project toevoegen
project-cycles-promote-blocked-title = Er is al een actieve cyclus
project-cycles-promote-blocked = Per project kan maar één cyclus actief zijn. Rond de huidige cyclus eerst af of archiveer deze.
project-cycles-promote-blocked-ok = Begrepen
project-cycles-active-empty = Nog niets in deze cyclus. Voeg tickets toe vanaf het bord of via het cyclusmenu van een ticket.
# machine, na te kijken door moedertaalspreker
# machine, na te kijken door moedertaalspreker
# machine, na te kijken door moedertaalspreker
# machine, na te kijken door moedertaalspreker
# Actieve-cyclusweergave (machine, nog na te kijken door moedertaalspreker).
project-cycles-active-work-title = Werk in deze cyclus
project-cycles-ended-warning = Deze cyclus eindigde op { $date } maar is nog niet afgerond.
project-cycles-state-planned = gepland
project-cycles-state-active = actief
project-cycles-state-completed = afgerond
project-cycles-action-promote = Activeren
project-cycles-action-complete = Afronden
project-cycles-action-archive = Archiveren
# machine, na te kijken door moedertaalspreker
project-cycles-health-on-track = Op schema
# machine, na te kijken door moedertaalspreker
project-cycles-health-at-risk = Risico
# machine, na te kijken door moedertaalspreker
project-cycles-health-behind = Achter
# machine, na te kijken door moedertaalspreker
project-cycles-health-complete = Voltooid
# machine, na te kijken door moedertaalspreker
project-cycles-health-not-started = Niet gestart
project-cycles-health-empty = Nog geen tickets

# Cycle detail (CycleDetailView): Scrum board scoped to one
# cycle, with a burndown pinned above the kanban toolbar.
cycle-detail-back = ‹ Cycli
cycle-detail-loading-name = Laden…
cycle-detail-loading = Cyclus laden…
cycle-detail-error-fallback = Cyclus kon niet worden geladen
cycle-detail-summary = { $state } · { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
# machine, na te kijken door moedertaalspreker
cycle-detail-edit = Cyclus bewerken
# machine, na te kijken door moedertaalspreker
cycle-detail-edit-save = Opslaan
# machine, na te kijken door moedertaalspreker
cycle-detail-edit-saving = Opslaan…
cycle-detail-group-by-label = Groeperen op
cycle-detail-group-by-status = Alleen status
cycle-detail-group-by-assignee = Status x Toegewezene
cycle-detail-group-by-priority = Status x Prioriteit
cycle-detail-state-planned = Gepland
cycle-detail-state-active = Actief
cycle-detail-state-completed = Afgerond

# Documentation index (DocumentationIndexView): hub page listing
# recently updated, starred, collections, and status chips.
docs-index-title = Documentatie
docs-index-new-page = Nieuwe pagina

# Docs: indexwerkbalk (DocumentationIndexToolbar)
docs-index-toolbar-search = Documentatie doorzoeken
# MACHINE TRANSLATION, pending native review
docs-index-library-heading = Bibliotheek
docs-index-library-count = { $count ->
    [one] { $count } collectie
   *[other] { $count } collecties
  }
docs-index-library-more-pages = { $count } meer
docs-index-library-updated = bijgewerkt { $time }
docs-index-attention-heading = Aandacht nodig
docs-index-attention-verification = Verificatie nodig
docs-index-attention-empty = Er is momenteel niets dat aandacht nodig heeft.
docs-index-attention-gaps-link = Alle kennishiaten
docs-index-attention-totals = { $gaps } hiaten · { $stale } te verifiëren
docs-index-verification-never = nooit geverifieerd
docs-index-drafts-strip-count = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
  }
docs-index-drafts-strip-suffix = { $count ->
    [one] zit nog niet in een collectie
   *[other] zitten nog niet in een collectie
  }
docs-index-drafts-strip-review = Bekijken →
docs-index-toolbar-new-collection = Nieuwe collectie
docs-index-toolbar-more-aria = Documentatie-acties
docs-index-toolbar-scan-gaps = Scannen op kennislacunes
docs-index-toolbar-scan-no-results = Geen nieuwe lacunes gevonden
docs-index-toolbar-scan-success = { $created } nieuwe lacunes · { $updated } bijgewerkt
docs-index-toolbar-scan-error = Scan mislukt. Probeer het opnieuw.
docs-index-toolbar-publish-heading = Publicatie
docs-index-toolbar-admin-heading = Beheer
docs-index-toolbar-public-site = Publieke site bekijken
docs-index-toolbar-guest-settings = Gasttoegang
# MT: pending native review (nl-NL)
docs-index-toolbar-import = Documenten importeren

# Docs: documentatie exporteren (DocumentationExportDialog)
# MT: pending native review (nl-NL)
docs-export-menu = Documentatie exporteren
docs-export-menu-busy = Export voorbereiden…
docs-export-title = Documentatie exporteren
docs-export-intro = Download de documentatie van deze werkruimte als zip met Markdown-bestanden, één per pagina, met een manifest dat hun plaats bewaart.
docs-export-included-heading = Inbegrepen
docs-export-included-pages = { $count ->
    [one] { $count } pagina uit Bibliotheek en Concepten
   *[other] { $count } pagina's uit Bibliotheek en Concepten
  }
docs-export-included-structure = { $count ->
    [0] Nesting en volgorde van pagina's
    [one] { $count } collectie, met nesting en volgorde van pagina's
   *[other] { $count } collecties, met nesting en volgorde van pagina's
  }
docs-export-included-images = Afbeeldingen op die pagina's
docs-export-excluded-heading = Niet inbegrepen
docs-export-excluded-archived = { $count ->
    [one] { $count } gearchiveerde pagina
   *[other] { $count } gearchiveerde pagina's
  }
docs-export-excluded-trash = { $count ->
    [one] { $count } pagina in de Prullenbak
   *[other] { $count } pagina's in de Prullenbak
  }
docs-export-excluded-history = Revisiegeschiedenis en toegangsregels van pagina's
docs-export-round-trip = De zip kan via Documenten importeren terug in elke Nosdesk-werkruimte worden geïmporteerd en opent in elke Markdown-editor.
docs-export-preparing-hint = Een grote bibliotheek kan een minuut duren. U kunt dit venster sluiten; de download start zodra de zip klaar is.
docs-export-download = Zip downloaden
docs-export-preparing = Zip voorbereiden…
docs-export-close = Sluiten
docs-export-done = Documentatie geëxporteerd
docs-export-error = De documentatie kon niet worden geëxporteerd. Probeer het opnieuw.
docs-export-forbidden = Alleen beheerders en eigenaren van de werkruimte kunnen documentatie exporteren.

# Docs: tabbladen en acties in de indexbalk (machine, nog na te kijken door moedertaalspreker)
docs-index-tabs-aria = Documentatieweergaven
docs-index-tab-library = Bibliotheek
docs-index-tab-drafts = Concepten
docs-index-tab-archived = Gearchiveerd
docs-index-tab-trash = Prullenbak
docs-index-toolbar-search-button = Zoeken
docs-index-toolbar-more-actions = Meer acties
docs-index-toolbar-knowledge-heading = Kennis

docs-index-stat-collections = { $count ->
    [one] { $count } collectie
   *[other] { $count } collecties
}
docs-index-stat-pages = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
}
docs-index-stat-starred = { $count ->
    [one] { $count } favoriet
   *[other] { $count } favorieten
}
docs-index-collections-subtitle = Blader door documentatie op onderwerp, team of doelgroep. Elke collectie groepeert gerelateerde pagina's.
docs-index-pages-heading = Pagina's
docs-index-pages-subtitle = Recent bewerkt, favorieten en pagina's die nog niet in een collectie zitten.
docs-index-general-pages = Algemene pagina's
docs-index-general-pages-hint = Actieve pagina's die nog niet aan een collectie zijn toegewezen.
docs-index-general-pages-view-all = Alles bekijken
docs-index-page-children = { $count ->
    [one] 1 subpagina
   *[other] { $count } subpagina's
}
docs-index-recently-updated = Recent bijgewerkt
docs-index-recently-updated-count = Laatste { $count }
docs-index-no-recent-activity = Geen recente activiteit.
docs-index-starred = Favorieten
docs-index-starred-hint = Markeer een pagina als favoriet via het rijmenu voor snelle toegang.
docs-index-browse-all = Alle pagina's bekijken
docs-index-chip-drafts = { $count ->
    [one] { $count } concept
   *[other] { $count } concepten
   }
docs-index-chip-uncollected = { $count ->
    [one] { $count } niet toegewezen
   *[other] { $count } niet toegewezen
}
docs-index-chip-gaps = { $count ->
    [one] { $count } lacune
   *[other] { $count } lacunes
}
docs-index-chip-verification = { $count ->
    [one] { $count } moet worden gecontroleerd
   *[other] { $count } moeten worden gecontroleerd
}
docs-index-gaps-heading = Kennislacunes
docs-index-gaps-view-all = Alles bekijken
docs-index-gaps-loading = Lacunes laden…
docs-index-gaps-empty = Geen open kennislacunes. Markeer een ticket via de zijbalk om er een toe te voegen.
docs-index-gap-evidence = { $count ->
    [one] { $count } signaal
   *[other] { $count } signalen
}
docs-index-gap-impact-searches = { $count } zoekopdrachten
docs-index-gap-impact-tickets = { $count } tickets
docs-index-verification-heading = Verificatie vereist
docs-index-verification-empty = Alle actieve pagina's zijn geverifieerd en actueel.
docs-index-verification-stale-meta = Verouderd · geverifieerd { $time }
docs-index-uncollected-heading = Niet toegewezen
docs-index-uncollected-view-all = Alles bekijken
docs-index-uncollected-empty = Alle actieve pagina's zijn aan een collectie toegewezen.
docs-index-chip-archived = { $count } gearchiveerd
docs-index-chip-trash = { $count } in prullenbak

# Documentation drafts (DocumentationDraftsView): pages not yet
# assigned to a collection.
docs-drafts-title = Niet in een collectie
docs-drafts-heading = Niet in een collectie
docs-drafts-description = Pagina's die nog niet aan een collectie zijn toegewezen
docs-drafts-count = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
   }

# Documentation archived (DocumentationArchivedView): list of
# pages that have been archived, with a restore action.
docs-archived-title = Gearchiveerd
docs-archived-heading = Gearchiveerd
docs-archived-description = Pagina's die zijn gearchiveerd
docs-archived-count = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
   }
docs-archived-loading = Gearchiveerde pagina's laden
docs-archived-archived-at = Gearchiveerd op { $date }
docs-archived-restore = Herstellen

# Documentation trash (DocumentationTrashView): deleted pages,
# with restore and permanent-delete actions.
docs-trash-title = Prullenbak
docs-trash-heading = Prullenbak
docs-trash-description = Verwijderde pagina's kunnen worden hersteld of permanent worden verwijderd
docs-trash-count = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
   }
docs-trash-loading = Verwijderde pagina's laden
docs-trash-deleted-at = Verwijderd op { $date }
docs-trash-restore = Herstellen
docs-trash-delete-forever = Definitief verwijderen
docs-trash-confirm-delete = Verwijderen bevestigen?

# Documentation gaps (DocumentationGapsView): queue of open
# knowledge gaps with a list pane and detail pane.
docs-gaps-title = Kennislacunes
docs-gaps-heading = Kennislacunes
docs-gaps-back-docs = Documentatie
docs-gaps-back-list = Kennislacunes
docs-gaps-refresh = Signalen vernieuwen
docs-gaps-refreshing = Vernieuwen
docs-gaps-detect-no-results = Niets nieuws gevonden
docs-gaps-detect-created = { $count } nieuw
docs-gaps-detect-updated = { $count } bijgewerkt
# Lacunes: negeren vanuit de lijst, getelde zoekopdrachten (machine, na te kijken door moedertaalspreker).
docs-gaps-detect-retired = { $count } opgeruimd
docs-gaps-impact-search-count = { $count ->
    [one] { $count } zoekopdracht
   *[other] { $count } zoekopdrachten
   }
docs-gaps-impact-ticket-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
docs-gaps-impact-recent-ticket-count = { $count ->
    [one] { $count } recent ticket
   *[other] { $count } recente tickets
   }
docs-gaps-failed-search-people = { $count ->
    [one] { $count } persoon
   *[other] { $count } personen
   }
docs-gaps-selected-count = { $count ->
    [one] { $count } lacune geselecteerd
   *[other] { $count } lacunes geselecteerd
   }
docs-gaps-aria-select = { $title } selecteren
docs-gaps-aria-dismiss = { $title } negeren
docs-gaps-dismissed-toast = { $count ->
    [one] Lacune genegeerd
   *[other] { $count } lacunes genegeerd
   }
docs-gaps-dismiss-failed = { $count ->
    [one] Kan de lacune niet negeren
   *[other] Kan de lacunes niet negeren
   }
docs-gaps-loading = Laden
docs-gaps-empty = Geen open kennishiaten. Markeer een ticket vanuit de zijbalk om er een toe te voegen. Groepen vergelijkbare tickets en zoekopdrachten die steeds geen document vinden verschijnen hier vanzelf.
docs-gaps-select-prompt = Selecteer een lacune uit de lijst om het bewijs te bekijken.
docs-gaps-status-label = Status:
docs-gaps-last-evidence = Laatste bewijs: { $time }
docs-gaps-dismiss = Negeren
docs-gaps-evidence-heading = Bewijs
docs-gaps-evidence-empty = Geen bewijsregels.
docs-gaps-signal-manual-flag = Handmatige melding
docs-gaps-signal-ticket-cluster = Ticketcluster
docs-gaps-signal-failed-search = Mislukte zoekopdracht
docs-gaps-signal-stale-doc = Verouderd document
docs-gaps-signal-ai-suggested = AI-suggestie
docs-gaps-cluster-fallback = Cluster
docs-gaps-cluster-via = via { $channel }
docs-gaps-cluster-more = { $count ->
    [one] en nog { $count } meer
   *[other] en nog { $count } meer
   }
docs-gaps-stale-untitled = Naamloos document
docs-gaps-stale-verified = Geverifieerd { $time }
docs-gaps-stale-verified-no-time = Geverifieerd
docs-gaps-stale-days-past-due = { $count ->
    [one] { $count } dag over tijd
   *[other] { $count } dagen over tijd
   }
docs-gaps-stale-recent-tickets = { $count ->
    [one] recent gesloten ticket verwijst nog naar dit document:
   *[other] recent gesloten tickets verwijzen nog naar dit document:
   }
docs-gaps-stale-plus-more = + { $count } meer
docs-gaps-stale-auto-dismiss = Het document opnieuw verifiëren sluit deze lacune automatisch.
docs-gaps-failed-search-count = { $count ->
    [one] { $count } zoekopdracht zonder resultaten
   *[other] { $count } zoekopdrachten zonder resultaten
   }
docs-gaps-failed-search-range = eerste { $first }, laatste { $last }
docs-gaps-flagged-by = Gemarkeerd door { $name }
docs-gaps-status-open = Open
docs-gaps-status-drafting = In concept
docs-gaps-status-resolved = Opgelost
docs-gaps-status-dismissed = Afgewezen
docs-gaps-write-doc = Dit document schrijven
docs-gaps-write-failed = Kon het document niet starten.
docs-gaps-draft-link = Wordt geschreven in ‘{ $title }’
docs-gaps-draft-note = Publiceren lost dit hiaat op en koppelt het aan elk ticket hierboven.
docs-gaps-resolve-existing = Of los het op met een bestaande pagina
docs-gaps-resolve-pick = Kies een gepubliceerde pagina
docs-gaps-resolve-no-pages = Nog geen gepubliceerde pagina's
docs-gaps-resolve-button = Oplossen
docs-gaps-resolved-toast = Hiaat opgelost. De pagina is aan de tickets gekoppeld.
docs-gaps-resolve-failed = Kon het hiaat niet oplossen.
docs-gaps-detect-schedule = Elk uur gecontroleerd. Vernieuw om nu te controleren.
docs-gaps-resolve-heading = Deze lacune oplossen
docs-gaps-resolve-body = Schrijf het document of kies een pagina die het al behandelt. In beide gevallen wordt de pagina gekoppeld als oplossing voor elk ticket hierboven.

# Document view (DocumentView): full-page editor for a single doc
# page (or a ticket note). Covers the header toolbar, metadata
# strip, save indicators, verification chips, panels, and toasts.
doc-detail-back-to-documentation = Terug naar documentatie
doc-detail-saving = Bezig met opslaan
doc-detail-publish = Publiceren
doc-detail-star = Pagina markeren
doc-detail-unstar = Markering opheffen
doc-detail-copy-link = Link kopiëren
doc-detail-copied = Gekopieerd
doc-detail-untitled = Naamloos
doc-detail-status-draft = Concept
doc-detail-status-archived = Gearchiveerd
# Machine translation, pending native review
doc-detail-status-published = Gepubliceerd
doc-detail-draft-strip-title = Concept
doc-detail-draft-strip-body = Alleen medewerkers tot publicatie.
doc-detail-needs-verification = Verificatie nodig
doc-detail-needs-verification-title = Deze pagina verifiëren
doc-detail-verification-stale = Verificatie verouderd
doc-detail-verification-stale-title = Deze pagina opnieuw verifiëren
doc-detail-live-active = Live updates actief
doc-detail-live-connecting = Verbinden
doc-detail-live-disconnected = Verbinding verbroken
doc-detail-history = Geschiedenis
doc-detail-history-title = Revisiegeschiedenis
doc-detail-editor-placeholder = Voer hier de documentatie-inhoud in
doc-detail-not-found-title = Document niet gevonden
doc-detail-not-found-body = Het document dat u zoekt bestaat niet of is verplaatst.
doc-detail-not-found-link = Ga naar documentatie-startpagina
doc-detail-toast-deleting = Document verwijderen
doc-detail-toast-deleted = Document succesvol verwijderd
doc-detail-toast-delete-error = Fout bij verwijderen document
doc-detail-duplicate-suffix = { $title } (kopie)

# apparaat-uitrol, gegroepeerd op OS-familie, garantieperiode of
# nalevingsstatus. Bevat de header, zijbalkfilters, groepkolommen
# en chips op de apparaatkaarten.

# Collection view (CollectionView): documentation collection
# detail page with editable name/icon, an overview editor,
# visibility chips, an expandable list of pages with custom
# permissions, and the collection's page tree.
collection-back-to-documentation = Terug naar documentatie
collection-load-failed-heading = Kon deze collectie niet laden
collection-load-failed-description = Controleer je verbinding en probeer het opnieuw.
collection-load-failed-retry = Opnieuw proberen
collection-not-found-title = Collectie niet gevonden
collection-action-delete = Verwijderen
collection-action-manage-access = Toegang beheren
collection-action-new-page = Nieuwe pagina
collection-new-page-default-title = Nieuwe pagina
collection-not-found-heading = Collectie niet gevonden
collection-not-found-description = Deze collectie is mogelijk verplaatst of verwijderd.
collection-badge-system = Systeem
collection-badge-restricted = Beperkt
collection-badge-public = Iedereen
collection-overview-heading = Overzicht
collection-overview-placeholder = Schrijf een overzicht voor deze collectie...
collection-overrides-summary = { $count ->
    [one] { $count } pagina met aangepaste rechten
   *[other] { $count } pagina's met aangepaste rechten
   }
collection-pages-heading = Pagina's
collection-page-count = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
   }
collection-delete-title = { $name } verwijderen?
collection-delete-title-fallback = Collectie verwijderen?
collection-delete-confirm = Verwijderen

# CSV import (CsvImportView): the back link and the names of the
# import types.
csv-import-back = Terug naar Gegevensimport

csv-import-type-assets = Assets
csv-import-type-users = Users
csv-import-type-tickets = Tickets

# Import wizard (Start, Upload, Map, Review, Done). Field labels
# (import-field-<type>-<id>) name the targets a column maps to; the
# backend sends the key with each field.
# MT: pending native review (nl-NL)
import-title = Gegevens importeren
# MT: pending native review (nl-NL)
import-subtitle = Haal activa, gebruikers, tickets of locaties binnen vanuit een spreadsheet.
# MT: pending native review (nl-NL)
import-stepper-label = Importstappen
# MT: pending native review (nl-NL)
import-step-start = Start
# MT: pending native review (nl-NL)
import-step-map = Kolommen
# MT: pending native review (nl-NL)
import-step-review = Controle
# MT: pending native review (nl-NL)
import-step-done = Klaar
# MT: pending native review (nl-NL)
import-step-values = Waarden
# MT: pending native review (nl-NL)
import-step-progress = Stap { $current } van { $total }: { $name }
# MT: pending native review (nl-NL)
import-resuming = Import openen
# MT: pending native review (nl-NL)
import-resume-failed = Deze import kan niet worden hervat. Begin een nieuwe.
# MT: pending native review (nl-NL)
import-error-generic = De import is mislukt. Controleer het bestand en probeer het opnieuw.
# MT: pending native review (nl-NL)
import-error-commit = Er is niets geïmporteerd. Controleer de rijen en probeer het opnieuw.
# MT: pending native review (nl-NL)
import-review-plan-changed = Er is iets veranderd sinds de controle, dus er is niets geïmporteerd. Hieronder staat het nieuwe plan; controleer het en importeer opnieuw.
# MT: pending native review (nl-NL)
import-commit-still-running = Bezig met importeren. Deze pagina wordt bijgewerkt zodra de import klaar is.
# MT: pending native review (nl-NL)
import-commit-not-finished = De import is niet voltooid en er is niets geïmporteerd. Controleer het plan en importeer opnieuw.
# MT: pending native review (nl-NL)
import-commit-still-running-later = De import duurt langer dan verwacht. Kom later terug naar deze pagina om te zien hoe hij is afgelopen.
# MT: pending native review (nl-NL)
import-error-not-csv = { $name } is geen .csv- of .xlsx-bestand.
# MT: pending native review (nl-NL)
import-refused-file-empty = Het bestand is leeg.
# MT: pending native review (nl-NL)
import-refused-file-too-large = Dit bestand is groter dan { $max } MB. Splits het en importeer het in kleinere delen.
# MT: pending native review (nl-NL)
import-refused-xlsx-protected = Dit lijkt een met een wachtwoord beveiligde werkmap of een oud .xls-bestand. Sla het op als .xlsx en probeer het opnieuw.
# MT: pending native review (nl-NL)
import-refused-xlsx-unreadable = Deze werkmap kan niet worden gelezen. Open hem in Excel, sla hem op als .xlsx en upload hem opnieuw.
# MT: pending native review (nl-NL)
import-refused-xlsx-too-large = Deze werkmap is te groot na het uitpakken. Kopieer het blad dat u nodig hebt naar een nieuwe werkmap en upload die.
# MT: pending native review (nl-NL)
import-refused-xlsx-too-many-parts = Deze werkmap bevat meer dan { $max } onderdelen en kan daarom niet worden geïmporteerd. Kopieer het blad dat u nodig hebt naar een nieuwe werkmap en upload die.
# MT: pending native review (nl-NL)
import-refused-xlsx-no-rows = Deze werkmap heeft geen rijen om te importeren. Controleer of de gegevens op een werkblad staan en zijn opgeslagen.
# MT: pending native review (nl-NL)
import-refused-sheets-hidden = De rijen in deze werkmap staan op verborgen bladen. Maak het blad dat u wilt importeren zichtbaar en upload het bestand opnieuw.
# MT: pending native review (nl-NL)
import-refused-sheet-unknown = Deze werkmap heeft geen blad met die naam.
# MT: pending native review (nl-NL)
import-refused-sheet-hidden = Dat blad is verborgen in de werkmap. Maak het zichtbaar en upload het bestand opnieuw.
# MT: pending native review (nl-NL)
import-refused-sheet-already-imported = Dat blad is al uit dit bestand geïmporteerd.
# MT: pending native review (nl-NL)
import-refused-sheet-empty = Het blad '{ $sheet }' is leeg.
# MT: pending native review (nl-NL)
import-refused-header-row-empty = Rij { $row } van '{ $sheet }' is leeg. Kies de rij met de kolomkoppen.
# MT: pending native review (nl-NL)
import-refused-sheet-too-many-rows = Het blad '{ $sheet }' heeft meer dan { $max } rijen onder de koprij. Splits het in kleinere bladen en importeer ze een voor een.
# MT: pending native review (nl-NL)
import-refused-sheet-no-rows = Er staan geen rijen onder de koprij (rij { $row }) van '{ $sheet }'.
# MT: pending native review (nl-NL)
import-refused-sheet-too-wide = Het blad '{ $sheet }' heeft meer kolommen dan een import aankan. De limiet is { $max }.
# MT: pending native review (nl-NL)
import-refused-header-too-long = De kop in kolom { $column } is langer dan { $max } tekens.
# MT: pending native review (nl-NL)
import-refused-cell-too-long = Rij { $row }, kolom '{ $column }' is langer dan { $max } tekens.
# MT: pending native review (nl-NL)
import-refused-csv-unreadable = Dit bestand kan niet als CSV worden gelezen. Sla het op als CSV of .xlsx en upload het opnieuw.
# MT: pending native review (nl-NL)
import-refused-csv-not-utf8 = Deze CSV is geen UTF-8. Upload in plaats daarvan het .xlsx-bestand, of sla de CSV op als UTF-8.
# MT: pending native review (nl-NL)
import-refused-no-header = Het bestand heeft geen koprij.
# MT: pending native review (nl-NL)
import-refused-header-duplicate = De kolom '{ $name }' komt meer dan eens voor in de koprij. Hernoem of verwijder er een.
# MT: pending native review (nl-NL)
import-refused-header-blank = Kolom { $column } heeft waarden maar geen kop. Geef hem een naam of verwijder de kolom.
# MT: pending native review (nl-NL)
import-refused-too-many-columns = Het bestand heeft { $count } kolommen. De limiet is { $max }.
# MT: pending native review (nl-NL)
import-refused-too-many-rows = Het bestand heeft meer dan { $max } gegevensrijen. Splits het en importeer het in kleinere delen.
# MT: pending native review (nl-NL)
import-refused-no-rows = Het bestand heeft een koprij maar geen gegevens.
# MT: pending native review (nl-NL)
import-refused-timed-out = Het lezen van dit bestand duurde te lang. Kopieer het blad dat u nodig hebt naar een nieuw bestand en upload dat.
# MT: pending native review (nl-NL)
import-start-type-heading = Wat wilt u importeren?
# MT: pending native review (nl-NL)
import-start-type-label = Te importeren gegevens
# MT: pending native review (nl-NL)
import-start-heading = Importeren uit een spreadsheet
# MT: pending native review (nl-NL)
import-start-reading = Bestand lezen
# MT: pending native review (nl-NL)
import-template-heading = Begin met een sjabloon
# MT: pending native review (nl-NL)
import-template-help = De kopteksten in het sjabloon zijn veldnamen zoals asset_tag. Laat ze staan en de koppeling gaat vanzelf. Eigen kopteksten werken ook.
# MT: pending native review (nl-NL)
import-template-download = Sjabloon downloaden
# MT: pending native review (nl-NL)
import-template-kind-label = Soort
# MT: pending native review (nl-NL)
import-template-kind-none = Elke soort (alleen basiskolommen)
# MT: pending native review (nl-NL)
import-template-kind-help = Kies een soort om de kolommen voor de kenmerken ervan toe te voegen. Nieuwe rijen zonder soort krijgen deze soort.
# MT: pending native review (nl-NL)
import-template-format-label = Indeling
# MT: pending native review (nl-NL)
import-template-format-csv = CSV
# MT: pending native review (nl-NL)
import-template-format-excel = Excel
# MT: pending native review (nl-NL)
import-template-format-help = Het Excel-sjabloon voegt keuzelijsten toe en een blad Fields dat elke kolom beschrijft.
# MT: pending native review (nl-NL)
import-template-failed = Het sjabloon kon niet worden gedownload. Probeer het opnieuw.
# MT: pending native review (nl-NL)
import-drop-idle = Sleep een .csv- of .xlsx-bestand hierheen, of tik om er een te kiezen
# MT: pending native review (nl-NL)
import-drop-release = Loslaten om te uploaden
# MT: pending native review (nl-NL)
import-drop-hint = .csv of .xlsx, tot 10 MB en 5.000 rijen
# MT: pending native review (nl-NL)
import-sheet-heading = Werkblad en kopregel
# MT: pending native review (nl-NL)
import-sheet-summary = Werkblad: { $sheet } · kopregel { $row }
# MT: pending native review (nl-NL)
import-sheet-change = Wijzigen
# MT: pending native review (nl-NL)
import-sheet-done = Klaar
# MT: pending native review (nl-NL)
import-sheet-legend = Werkblad om te importeren
# MT: pending native review (nl-NL)
import-sheet-rows = { $count ->
    [one] 1 rij
   *[other] { $count } rijen
   }
# MT: pending native review (nl-NL)
import-sheet-rows-over = Meer dan 5.000 rijen
# MT: pending native review (nl-NL)
import-sheet-hidden = Verborgen
# MT: pending native review (nl-NL)
import-sheet-header-label = Kopregel
# MT: pending native review (nl-NL)
import-sheet-header-help = De rij met de kolomnamen. Rijen erboven worden overgeslagen.
# MT: pending native review (nl-NL)
import-sheet-use-row = Rij { $row } gebruiken
# MT: pending native review (nl-NL)
import-sheet-preview-caption = Het begin van { $sheet }, met de kopregel gemarkeerd. Kies een rijnummer om die rij te gebruiken.
# MT: pending native review (nl-NL)
import-sheet-preview-row = Rij
# MT: pending native review (nl-NL)
import-sheet-preview-use = Rij { $row } als kopregel gebruiken
# MT: pending native review (nl-NL)
import-sheet-reading = Het werkblad wordt gelezen
# MT: pending native review (nl-NL)
import-sheet-help-heading = Hoe een werkmap wordt gelezen
# MT: pending native review (nl-NL)
import-sheet-help-merged = Een samengevoegde cel wordt geïmporteerd als de cel linksboven. De andere cellen die ze beslaat, zijn leeg.
# MT: pending native review (nl-NL)
import-sheet-help-hidden = Verborgen rijen en kolommen worden net als de andere geïmporteerd.
# MT: pending native review (nl-NL)
import-sheet-help-zeros = Excel verwijdert voorloopnullen uit getallen voordat het bestand Nosdesk bereikt. Wil je een tag als 00123 behouden, maak de kolom dan in Excel op als tekst.
# MT: pending native review (nl-NL)
import-sheet-help-formulas = Formules worden geïmporteerd als de waarde die Excel het laatst heeft berekend.
# MT: pending native review (nl-NL)
import-loading-fields = Velden laden
# MT: pending native review (nl-NL)
import-map-caption = Kolomkoppeling: { $count } kolommen uit { $file }
# MT: pending native review (nl-NL)
import-map-col-source = Bronkolom
# MT: pending native review (nl-NL)
import-map-col-target = Importeren als
# MT: pending native review (nl-NL)
import-map-samples-label = Voorbeelden:
# MT: pending native review (nl-NL)
import-map-blank-sample = (leeg)
# MT: pending native review (nl-NL)
import-map-placeholder = Kies een veld
# MT: pending native review (nl-NL)
import-map-select-label = '{ $header }' importeren als
# MT: pending native review (nl-NL)
import-map-group-core = Basis
# MT: pending native review (nl-NL)
import-map-group-links = Koppelingen
# MT: pending native review (nl-NL)
import-map-group-lifecycle = Levenscyclus
# MT: pending native review (nl-NL)
import-map-group-attribute = Kenmerken
# MT: pending native review (nl-NL)
import-map-group-attribute-kinds = Kenmerken: { $kinds }
# MT: pending native review (nl-NL)
import-map-group-ignore = Niet importeren
# MT: pending native review (nl-NL)
import-map-ignore = Niet importeren
# MT: pending native review (nl-NL)
import-map-ignore-description = De kolom buiten de import houden
# MT: pending native review (nl-NL)
import-map-required = Verplicht
# MT: pending native review (nl-NL)
import-map-required-for = Verplicht bij aanmaken voor { $kinds }
# MT: pending native review (nl-NL)
import-map-required-on-create = Verplicht bij aanmaken
# MT: pending native review (nl-NL)
import-map-kind-required = Verplicht bij aanmaken, of stel het hieronder in voor alle rijen
# MT: pending native review (nl-NL)
import-map-mapped-from = Gekoppeld aan '{ $header }'
# MT: pending native review (nl-NL)
import-map-clash = Ook gekoppeld aan { $headers }. Kies er één.
# MT: pending native review (nl-NL)
import-map-summary-mapped = { $mapped } van { $total } kolommen gekoppeld
# MT: pending native review (nl-NL)
import-map-summary-ignored = { $count } niet geïmporteerd
# MT: pending native review (nl-NL)
import-map-summary-problems = { $count ->
    [one] 1 probleem
   *[other] { $count } problemen
   }
# MT: pending native review (nl-NL)
import-map-filter-label = Kolommen tonen
# MT: pending native review (nl-NL)
import-map-filter-all = Alle
# MT: pending native review (nl-NL)
import-map-filter-attention = Aandacht nodig
# MT: pending native review (nl-NL)
import-map-filter-ignored = Niet geïmporteerd
# MT: pending native review (nl-NL)
import-map-next-problem = Volgend probleem
# MT: pending native review (nl-NL)
import-map-problems-heading = { $count ->
    [one] 1 probleem houdt de import tegen
   *[other] { $count } problemen houden de import tegen
   }
# MT: pending native review (nl-NL)
import-map-problem-duplicate = { $count } kolommen zijn gekoppeld aan { $field }: { $headers }.
# MT: pending native review (nl-NL)
import-map-problem-required = Geen kolom is gekoppeld aan { $field }.
# MT: pending native review (nl-NL)
import-map-problem-kind = Niets bepaalt het soort.
# MT: pending native review (nl-NL)
import-map-warnings-heading = Sommige kolommen blijven buiten beschouwing
# MT: pending native review (nl-NL)
import-map-warning-ignored = { $count ->
    [one] 1 kolom wordt niet geïmporteerd.
   *[other] { $count } kolommen worden niet geïmporteerd.
   }
# MT: pending native review (nl-NL)
import-map-required-heading = Sommige soorten hebben kenmerken nodig
# MT: pending native review (nl-NL)
import-map-warning-required-none = Rijen van { $kind } hebben { $needed } nodig. Er is niets aan { $count ->
    [one] gekoppeld
   *[other] gekoppeld
   }, dus nieuwe { $kind }-assets worden gemeld bij Controle.
# MT: pending native review (nl-NL)
import-map-warning-required-some = Rijen van { $kind } hebben { $needed } nodig. Er is niets gekoppeld aan { $missing }, dus nieuwe { $kind }-assets worden gemeld bij Controle.
# MT: pending native review (nl-NL)
import-map-create-heading-assets = Nieuwe assets hebben { $fields } nodig
# MT: pending native review (nl-NL)
import-map-create-heading-users = Nieuwe personen hebben { $fields } nodig
# MT: pending native review (nl-NL)
import-map-create-assets = Niets geeft { $count ->
    [one] dit
   *[other] deze
   } op, dus rijen die bij een bestaande asset horen werken die asset bij, en rijen voor nieuwe assets worden gemeld bij Controle.
# MT: pending native review (nl-NL)
import-map-create-users = Niets geeft { $count ->
    [one] dit
   *[other] deze
   } op, dus rijen voor bestaande leden werken die leden bij, en rijen voor nieuwe personen worden gemeld bij Controle.
# MT: pending native review (nl-NL)
import-map-empty-filter = Geen kolommen voldoen aan dit filter.
# MT: pending native review (nl-NL)
import-map-change-file = Ander bestand
# MT: pending native review (nl-NL)
import-map-change-file-title = Dit bestand verwerpen?
# MT: pending native review (nl-NL)
import-map-change-file-message = Kolommen met dezelfde kopteksten worden opnieuw automatisch gekoppeld.
# MT: pending native review (nl-NL)
import-map-change-file-confirm = Bestand verwerpen
# MT: pending native review (nl-NL)
import-discard = Import verwerpen
# MT: pending native review (nl-NL)
import-discard-title = Deze import verwerpen?
# MT: pending native review (nl-NL)
import-discard-message = Het geüploade bestand en de keuzes die u tot nu toe hebt gemaakt worden verwijderd. Er is niets geïmporteerd.
# MT: pending native review (nl-NL)
import-discard-confirm = Import verwerpen
# MT: pending native review (nl-NL)
import-map-detect-users = Dit bestand heeft de kolommen { $headers } en geen tag of serienummer. Importeert u gebruikers?
# MT: pending native review (nl-NL)
import-map-detect-assets = Dit bestand heeft de kolommen { $headers }. Importeert u assets?
# MT: pending native review (nl-NL)
import-map-switch-users = Overschakelen naar gebruikers
# MT: pending native review (nl-NL)
import-map-switch-assets = Overschakelen naar assets
# MT: pending native review (nl-NL)
import-map-switch-users-help = De kolommen worden opnieuw gekoppeld voor gebruikers.
# MT: pending native review (nl-NL)
import-map-switch-assets-help = De kolommen worden opnieuw gekoppeld voor assets.
# MT: pending native review (nl-NL)
import-map-check = { $count ->
    [one] 1 rij controleren
   *[other] { $count } rijen controleren
   }
# MT: pending native review (nl-NL)
import-map-checking = Rijen controleren
# MT: pending native review (nl-NL)
import-map-pill-guessed = Geraden
# MT: pending native review (nl-NL)
import-map-pill-saved = Opgeslagen koppeling
# MT: pending native review (nl-NL)
import-map-saved-you = Uit je import van { $date }
# MT: pending native review (nl-NL)
import-map-saved-from = Uit de import van { $name } van { $date }
# MT: pending native review (nl-NL)
import-map-saved-unknown = Uit een eerdere import van { $date }
# MT: pending native review (nl-NL)
import-map-collapsed-you = { $count ->
    [one] 1 kolom gekoppeld uit je import van { $date }
   *[other] Alle { $count } kolommen gekoppeld uit je import van { $date }
   }
# MT: pending native review (nl-NL)
import-map-collapsed-from = { $count ->
    [one] 1 kolom gekoppeld uit de import van { $name } van { $date }
   *[other] Alle { $count } kolommen gekoppeld uit de import van { $name } van { $date }
   }
# MT: pending native review (nl-NL)
import-map-collapsed-unknown = { $count ->
    [one] 1 kolom gekoppeld uit een eerdere import van { $date }
   *[other] Alle { $count } kolommen gekoppeld uit een eerdere import van { $date }
   }
# MT: pending native review (nl-NL)
import-map-collapsed-names = { $count ->
    [one] 1 kolom komt overeen met een veldnaam
   *[other] Alle { $count } kolommen komen overeen met veldnamen
   }
# MT: pending native review (nl-NL)
import-map-show-columns = Kolommen tonen
# MT: pending native review (nl-NL)
import-map-change = Wijzigen
# MT: pending native review (nl-NL)
import-map-problem-dates = Staat in deze datums de dag of de maand eerst? Elk voorbeeld kan beide zijn.
# MT: pending native review (nl-NL)
import-map-summary-match-assets = { $key ->
    [serial_number] Koppelen op serienummer
   *[other] Koppelen op activalabel
   }
# MT: pending native review (nl-NL)
import-map-summary-match-users = Koppelen op e-mail
# MT: pending native review (nl-NL)
import-map-summary-match-tickets = Elke rij maakt een ticket
# MT: pending native review (nl-NL)
import-map-summary-dates = { $order ->
    [dmy] Datums dag eerst
    [mdy] Datums maand eerst
   *[other] Datums jaar eerst
   }
# MT: pending native review (nl-NL)
import-map-summary-decimal = { $mark ->
    [comma] Decimaal komma
   *[other] Decimaal punt
   }
# MT: pending native review (nl-NL)
import-map-blocked = { $count ->
    [one] Los 1 probleem op om door te gaan
   *[other] Los { $count } problemen op om door te gaan
   }
# MT: pending native review (nl-NL)
import-options-heading = Importinstellingen
# MT: pending native review (nl-NL)
import-options-match-label = { $type ->
    [users] Bestaande gebruikers zoeken op
    [tickets] Bestaande tickets
    [sites] De locatie van elke rij zoeken op
    [asset_records] De asset van elke rij zoeken op
   *[other] Bestaande activa zoeken op
   }
# MT: pending native review (nl-NL)
import-options-match-asset-tag = Activalabel
# MT: pending native review (nl-NL)
import-options-match-serial = Serienummer
# MT: pending native review (nl-NL)
import-options-match-asset-tag-help = Rijen met een bestaand label werken dat activum bij.
# MT: pending native review (nl-NL)
import-options-match-serial-help = Rijen met een bestaand serienummer werken dat activum bij.
# MT: pending native review (nl-NL)
import-options-match-users = Rijen worden aan bestaande personen gekoppeld op e-mailadres.
# MT: pending native review (nl-NL)
import-options-match-tickets = Elke rij maakt een nieuw ticket.
# MT: pending native review (nl-NL)
import-options-date-label = Datums in het bestand
# MT: pending native review (nl-NL)
import-options-date-iso = ISO 2026-03-14
# MT: pending native review (nl-NL)
import-options-date-dmy = Dag eerst 14/03/2026
# MT: pending native review (nl-NL)
import-options-date-mdy = Maand eerst 03/14/2026
# MT: pending native review (nl-NL)
import-options-decimal-label = Decimaalteken
# MT: pending native review (nl-NL)
import-options-decimal-dot = Punt (12.5)
# MT: pending native review (nl-NL)
import-options-decimal-comma = Komma (12,5)
# MT: pending native review (nl-NL)
import-options-mode-label = Te importeren rijen
# MT: pending native review (nl-NL)
import-options-mode-create-update = Aanmaken en bijwerken
# MT: pending native review (nl-NL)
import-options-mode-create-only = Alleen nieuwe aanmaken
# MT: pending native review (nl-NL)
import-options-mode-update-only = Alleen bestaande bijwerken
# MT: pending native review (nl-NL)
import-options-mode-create-update-help = Rijen die bij een activum horen, werken het bij. De andere maken er een aan.
# MT: pending native review (nl-NL)
import-options-mode-create-only-help = Rijen waarvan het activum al bestaat, worden overgeslagen. De andere maken er een aan.
# MT: pending native review (nl-NL)
import-options-mode-update-only-help = Rijen die bij een activum horen, werken het bij. De andere worden als niet gevonden overgeslagen.
# MT: pending native review (nl-NL)
import-options-date-fact = { $order ->
    [dmy] dag eerst (14/03/2024)
    [mdy] maand eerst (03/14/2024)
   *[other] jaar eerst (2024-03-14)
   }
# MT: pending native review (nl-NL)
import-options-decimal-fact = { $mark ->
    [comma] komma (12,5)
   *[other] punt (12.5)
   }
# MT: pending native review (nl-NL)
import-constants-heading = Voor alle rijen instellen
# MT: pending native review (nl-NL)
import-constants-help = Vult een veld dat in het bestand ontbreekt, op nieuwe rijen. Wordt niet onthouden voor de volgende import.
# MT: pending native review (nl-NL)
import-constants-add = Een waarde voor alle rijen toevoegen
# MT: pending native review (nl-NL)
import-constants-field-label = Veld
# MT: pending native review (nl-NL)
import-constants-field-placeholder = Kies een veld
# MT: pending native review (nl-NL)
import-constants-pick-field = Kies eerst een veld.
# MT: pending native review (nl-NL)
import-constants-value-label = Waarde
# MT: pending native review (nl-NL)
import-constants-value-placeholder = Kies een waarde
# MT: pending native review (nl-NL)
import-constants-apply-assets = Ook op bestaande activa toepassen
# MT: pending native review (nl-NL)
import-constants-remove = Verwijderen
# MT: pending native review (nl-NL)
import-constants-guessed-role = De veiligste rol, vooraf ingevuld.
# MT: pending native review (nl-NL)
import-constants-yes = Ja
# MT: pending native review (nl-NL)
import-constants-no = Nee
# MT: pending native review (nl-NL)
import-constants-kind-label = Soort voor alle rijen
# MT: pending native review (nl-NL)
import-constants-kind-placeholder = Kies een soort
# MT: pending native review (nl-NL)
# MT: pending native review (nl-NL)
import-values-load-failed = De waarden van het bestand konden niet worden gelezen. Ga terug naar Kolommen en controleer opnieuw.
# MT: pending native review (nl-NL)
import-values-loading = Waarden van het bestand lezen
# MT: pending native review (nl-NL)
import-values-card-title = { $header } → { $field }
# MT: pending native review (nl-NL)
import-values-card-title-kind = { $header } → { $field } ({ $kind })
# MT: pending native review (nl-NL)
import-values-group-or = Of
# MT: pending native review (nl-NL)
import-values-replace = Vervangen door
# MT: pending native review (nl-NL)
import-values-leave-as-is = Laten zoals het is
# MT: pending native review (nl-NL)
import-values-leave-as-is-help = Bestaande assets houden hun soort. Nieuwe rijen zonder soort worden overgeslagen.
# MT: pending native review (nl-NL)
import-values-status-leave-help = Bestaande assets houden hun status. Nieuwe beginnen als In gebruik.
# MT: pending native review (nl-NL)
import-values-status-after-import = Ingesteld door een afvoer of een uitlening na de import
# MT: pending native review (nl-NL)
import-values-leave-blank = Leeg laten
# MT: pending native review (nl-NL)
import-values-keep-text = Als tekst behouden
# MT: pending native review (nl-NL)
import-values-leave-off = Weglaten
# MT: pending native review (nl-NL)
import-values-skip = Deze rijen overslaan
# MT: pending native review (nl-NL)
import-values-close-to = lijkt op '{ $label }'
# MT: pending native review (nl-NL)
import-values-consequence-skipped = worden overgeslagen
# MT: pending native review (nl-NL)
import-values-consequence-blank = leeg gelaten
# MT: pending native review (nl-NL)
import-values-consequence-as-is = gelaten zoals het is
# MT: pending native review (nl-NL)
import-values-consequence-text = als tekst behouden
# MT: pending native review (nl-NL)
import-values-consequence-off = weggelaten
# MT: pending native review (nl-NL)
import-values-blank = (leeg)
# MT: pending native review (nl-NL)
import-values-filter-no-match = Geen match { $count }
# MT: pending native review (nl-NL)
import-values-filter-guessed = Geraden { $count }
# MT: pending native review (nl-NL)
import-values-filter-all = Alle
# MT: pending native review (nl-NL)
import-values-filter-label = Waarden filteren
# MT: pending native review (nl-NL)
import-values-bulk-skip = Alle { $count } overslaan
# MT: pending native review (nl-NL)
import-values-bulk-blank = Alle { $count } leeg laten
# MT: pending native review (nl-NL)
import-values-bulk-as-is = Alle { $count } laten zoals ze zijn
# MT: pending native review (nl-NL)
import-values-scale = { $total } verschillende waarden. Exacte overeenkomsten zijn gekoppeld. Kies wat er met de andere { $rest } gebeurt.
# MT: pending native review (nl-NL)
import-values-scale-label = Wat er met de andere waarden gebeurt
# MT: pending native review (nl-NL)
import-values-scale-download = Deze waarden downloaden
# MT: pending native review (nl-NL)
import-values-col-value = Waarde in het bestand
# MT: pending native review (nl-NL)
import-values-col-rows = Rijen
# MT: pending native review (nl-NL)
import-values-col-becomes = Wordt
# MT: pending native review (nl-NL)
import-values-col-status = Overeenkomst en gevolg
# MT: pending native review (nl-NL)
import-values-all-matched = { $headers }: alle waarden gekoppeld.
# MT: pending native review (nl-NL)
import-values-strip-checked = { $count ->
    [one] { $count } rij gecontroleerd
   *[other] { $count } rijen gecontroleerd
}
# MT: pending native review (nl-NL)
import-values-strip-columns = { $count ->
    [one] { $count } kolom wacht op een antwoord
   *[other] { $count } kolommen wachten op antwoorden
}
# MT: pending native review (nl-NL)
import-values-strip-skipped = { $count ->
    [one] { $count } rij zou nu worden overgeslagen
   *[other] { $count } rijen zouden nu worden overgeslagen
}
# MT: pending native review (nl-NL)
import-values-strip-none-skipped = Er worden geen rijen overgeslagen
# MT: pending native review (nl-NL)
import-values-picker-label = Wat '{ $value }' wordt
# MT: pending native review (nl-NL)
import-values-replace-date = Een datum, JJJJ-MM-DD
# MT: pending native review (nl-NL)
import-values-replace-number = Een getal
# MT: pending native review (nl-NL)
import-values-replace-label = Wat '{ $value }' vervangt
# MT: pending native review (nl-NL)
import-values-replace-needed = Typ wat het vervangt.
# MT: pending native review (nl-NL)
import-values-replace-missing = { $count ->
    [one] { $count } waarde mist een vervanging
   *[other] { $count } waarden missen een vervanging
}
# MT: pending native review (nl-NL)
import-values-pill-no-match = Geen match
# MT: pending native review (nl-NL)
import-values-row-count = { $count ->
    [one] { $count } rij
   *[other] { $count } rijen
}
# MT: pending native review (nl-NL)
import-values-empty-filter = Geen waarden passen bij dit filter.
# MT: pending native review (nl-NL)
import-values-show-more = Nog { $count } tonen
# MT: pending native review (nl-NL)
import-values-matched = { $count ->
    [one] { $count } waarde gekoppeld
   *[other] { $count } waarden gekoppeld
}
# MT: pending native review (nl-NL)
import-values-show = Tonen
# MT: pending native review (nl-NL)
import-values-hide = Verbergen
# MT: pending native review (nl-NL)
import-values-back = Terug naar kolommen
# MT: pending native review (nl-NL)
import-values-check-again = Opnieuw controleren
# MT: pending native review (nl-NL)
import-values-create = '{ $value }' aanmaken
# MT: pending native review (nl-NL)
import-values-create-anyway = '{ $value }' toch aanmaken
# MT: pending native review (nl-NL)
import-values-create-under = '{ $value }' aanmaken onder { $manufacturer }
# MT: pending native review (nl-NL)
import-values-needs-maker = Fabrikant nodig
# MT: pending native review (nl-NL)
import-values-leave-unassigned = Niet toewijzen
# MT: pending native review (nl-NL)
import-values-consequence-unassigned = niet toegewezen
# MT: pending native review (nl-NL)
import-values-consequence-created = wordt aangemaakt
# MT: pending native review (nl-NL)
import-values-ambiguous = Komt overeen met meer dan één: { $labels }. Kies er een.
# MT: pending native review (nl-NL)
import-values-both-new = Beide zouden worden aangemaakt. Kies één spelling.
# MT: pending native review (nl-NL)
import-values-recomputed = Opnieuw berekend na je antwoorden voor { $header }
# MT: pending native review (nl-NL)
import-values-preview-failed = De modellen konden niet worden bijgewerkt voor uw antwoorden bij { $header }. Ze zijn mogelijk niet actueel.
# MT: pending native review (nl-NL)
import-values-preview-retry = Opnieuw proberen
# MT: pending native review (nl-NL)
import-values-under = onder { $manufacturer }
# MT: pending native review (nl-NL)
import-values-bulk-keep-text = Alle { $count } als tekst behouden
# MT: pending native review (nl-NL)
import-values-bulk-create-models = Deze { $count } modellen aanmaken
# MT: pending native review (nl-NL)
import-values-bulk-create-manufacturers = Deze { $count } fabrikanten aanmaken
# MT: pending native review (nl-NL)
import-values-bulk-create-groups = Deze { $count } groepen aanmaken
# MT: pending native review (nl-NL)
import-values-bulk-off = Alle { $count } weglaten
# MT: pending native review (nl-NL)
import-values-bulk-unassigned = Alle { $count } niet toewijzen
# MT: pending native review (nl-NL)
import-values-scale-create = Alles aanmaken
# MT: pending native review (nl-NL)
import-values-footer = Antwoorden worden opgeslagen wanneer je op Importeren drukt en gebruikt bij de volgende { $noun }import.
# MT: pending native review (nl-NL)
import-values-footer-link = Opgeslagen koppelingen
# MT: pending native review (nl-NL)
import-matches-noun = { $type ->
    [users] gebruikers
    [tickets] ticket
    [sites] locatie
    [asset_records] onderhoudshistorie
   *[assets] asset
}
# MT: pending native review (nl-NL)
import-matches-nouns = { $type ->
    [users] gebruikers
    [tickets] tickets
    [documentation] documentatie
    [sites] locaties
    [asset_records] onderhoudshistorie
   *[assets] assets
}
# MT: pending native review (nl-NL)
import-matches-title = Opgeslagen koppelingen
# MT: pending native review (nl-NL)
import-matches-subtitle = Wat een spelling in je bestand wordt in de werkruimte. Opgeslagen de eerste keer dat iemand antwoordt bij de stap Waarden, daarna gebruikt bij elke volgende import van hetzelfde type tot je hem verwijdert.
# MT: pending native review (nl-NL)
import-matches-back-hub = Terug naar Gegevensimport
# MT: pending native review (nl-NL)
import-matches-back-values = Terug naar Waarden
# MT: pending native review (nl-NL)
import-matches-type-label = Importtype
# MT: pending native review (nl-NL)
import-matches-type-option = { $type ->
    [users] Gebruikers
    [tickets] Tickets
    [sites] Locaties
    [asset_records] Onderhoudshistorie
   *[assets] Assets
} · { $count }
# MT: pending native review (nl-NL)
import-matches-values-title = Waarden · { $count }
# MT: pending native review (nl-NL)
import-matches-col-file = In je bestand
# MT: pending native review (nl-NL)
import-matches-col-workspace = In de werkruimte
# MT: pending native review (nl-NL)
import-matches-col-saved-by = Opgeslagen door
# MT: pending native review (nl-NL)
import-matches-becomes = wordt
# MT: pending native review (nl-NL)
import-matches-actions = Acties
# MT: pending native review (nl-NL)
import-matches-created = aangemaakt
# MT: pending native review (nl-NL)
import-matches-kept-as-text = Als tekst behouden
# MT: pending native review (nl-NL)
import-matches-left-as-is = Ongewijzigd gelaten
# MT: pending native review (nl-NL)
import-matches-left-off = Weggelaten
# MT: pending native review (nl-NL)
import-matches-left-unassigned = Niet toegewezen
# MT: pending native review (nl-NL)
import-matches-left-blank = Leeg gelaten
# MT: pending native review (nl-NL)
import-matches-no-manufacturer = Geen fabrikant
# MT: pending native review (nl-NL)
import-matches-saved-by = { $name }, { $date }
# MT: pending native review (nl-NL)
import-matches-former-member = Een voormalig lid
# MT: pending native review (nl-NL)
import-matches-open-import = Die import openen
# MT: pending native review (nl-NL)
import-matches-delete = Verwijderen
# MT: pending native review (nl-NL)
import-matches-delete-hint = De volgende import vraagt opnieuw naar deze waarde
# MT: pending native review (nl-NL)
import-matches-search = Zoek in waarden en velden
# MT: pending native review (nl-NL)
import-matches-search-label = Opgeslagen koppelingen doorzoeken
# MT: pending native review (nl-NL)
import-matches-count = { $count } opgeslagen
# MT: pending native review (nl-NL)
import-matches-count-filtered = { $shown } van { $total } getoond
# MT: pending native review (nl-NL)
import-matches-section-filtered = { $shown } van { $total }
# MT: pending native review (nl-NL)
import-matches-no-results = Geen opgeslagen koppeling bevat dat.
# MT: pending native review (nl-NL)
import-matches-delete-all = { $count ->
    [one] De opgeslagen koppeling voor { $nouns } verwijderen
   *[other] Alle { $count } opgeslagen koppelingen voor { $nouns } verwijderen
}
# MT: pending native review (nl-NL)
import-matches-delete-all-hint = De volgende { $noun }import vraagt opnieuw naar elke waarde.
# MT: pending native review (nl-NL)
import-matches-delete-all-title = { $count ->
    [one] De opgeslagen koppeling voor { $nouns } verwijderen?
   *[other] Alle { $count } opgeslagen koppelingen voor { $nouns } verwijderen?
}
# MT: pending native review (nl-NL)
import-matches-delete-all-body = De volgende { $noun }import vraagt opnieuw naar elke waarde. De kolomkoppeling van je laatste import blijft bewaard; de kaart Kolommen hieronder toont die, en de stap Kolommen van de volgende import vervangt die.
# MT: pending native review (nl-NL)
import-matches-delete-all-confirm = Alles verwijderen
# MT: pending native review (nl-NL)
import-matches-deleted-all = Verwijderd. De volgende { $noun }import vraagt opnieuw naar elke waarde.
# MT: pending native review (nl-NL)
import-matches-deleted-one = Verwijderd. De volgende { $noun }import vraagt opnieuw naar '{ $value }'.
# MT: pending native review (nl-NL)
import-matches-delete-failed = Verwijderen is mislukt. Probeer het opnieuw.
# MT: pending native review (nl-NL)
import-matches-empty = Nog niets opgeslagen. Wanneer een import vraagt wat een waarde of kolom in je bestand betekent, wordt het antwoord hier opgeslagen en bij de volgende import gebruikt.
# MT: pending native review (nl-NL)
import-matches-load-failed = Opgeslagen koppelingen konden niet worden geladen.
# MT: pending native review (nl-NL)
import-matches-retry = Opnieuw proberen
# MT: pending native review (nl-NL)
import-matches-columns-title = Kolommen · { $count }
# MT: pending native review (nl-NL)
import-matches-columns-title-empty = Kolommen
# MT: pending native review (nl-NL)
import-matches-columns-from = { $count } kolommen uit { $who }: { $mapped ->
    [one] 1 gaat naar een veld.
   *[other] { $mapped } gaan naar een veld.
}
# MT: pending native review (nl-NL)
import-matches-columns-off = { $count } niet geïmporteerd ({ $list }).
# MT: pending native review (nl-NL)
import-matches-columns-replaces = De stap Kolommen van je volgende { $noun }import vervangt dit.
# MT: pending native review (nl-NL)
import-matches-columns-empty = Er is nog geen { $noun }import gecontroleerd. De laatste bepaalt hoe de kolomkoppen de volgende keer worden gekoppeld.
# MT: pending native review (nl-NL)
import-matches-who = de import van { $name } op { $date }
# MT: pending native review (nl-NL)
import-matches-who-unknown = een eerdere import op { $date }
# MT: pending native review (nl-NL)
import-matches-no-field = Geen veld
# MT: pending native review (nl-NL)
import-matches-show-columns = Kolommen tonen
# MT: pending native review (nl-NL)
import-matches-hide-columns = Kolommen verbergen
# MT: pending native review (nl-NL)
import-matches-manage = Beheren
# MT: pending native review (nl-NL)
import-matches-hub-more = en nog { $count }
# MT: pending native review (nl-NL)
import-matches-hub-line = { $values ->
    [one] 1 waarde
   *[other] { $values } waarden
} en { $columns ->
    [one] 1 kolom
   *[other] { $columns } kolommen
} voor { $nouns }, laatst uit { $who }.
# MT: pending native review (nl-NL)
import-matches-hub-line-values = { $values ->
    [one] 1 waarde
   *[other] { $values } waarden
} voor { $nouns }.
# MT: pending native review (nl-NL)
import-review-values-matched = Alle waarden automatisch gekoppeld
# MT: pending native review (nl-NL)
import-review-values-see = Bekijken
import-review-checked = { $count ->
    [one] 1 rij gecontroleerd.
   *[other] { $count } rijen gecontroleerd.
   }
# MT: pending native review (nl-NL)
import-review-created = { $count } nieuw
# MT: pending native review (nl-NL)
import-review-updated = { $count } bijgewerkt
# MT: pending native review (nl-NL)
import-review-will-import = { $count } worden geïmporteerd: { $parts }.
# MT: pending native review (nl-NL)
import-review-nothing = Er wordt niets geïmporteerd.
# MT: pending native review (nl-NL)
import-review-skipped = { $count } overgeslagen.
# MT: pending native review (nl-NL)
import-review-top-problems = Meest voorkomende problemen
# MT: pending native review (nl-NL)
import-review-problem-rows = { $count ->
    [one] 1 rij
   *[other] { $count } rijen
   }
# MT: pending native review (nl-NL)
import-review-whole-row = Hele rij
# MT: pending native review (nl-NL)
import-review-col-row = Rij
# MT: pending native review (nl-NL)
import-review-unchanged = { $count } ongewijzigd.
# MT: pending native review (nl-NL)
import-review-tile-unchanged = Ongewijzigd
# MT: pending native review (nl-NL)
import-review-notice-no-key = { $count ->
    [one] 1 rij heeft geen activalabel of serienummer. Als u dit bestand opnieuw importeert, wordt deze opnieuw aangemaakt.
   *[other] { $count } rijen hebben geen activalabel of serienummer. Als u dit bestand opnieuw importeert, worden ze opnieuw aangemaakt.
   }
# MT: pending native review (nl-NL)
import-review-notice-restore-changed-since = { $count ->
    [one] 1 waarde is sinds deze import gewijzigd. Die blijft zoals hij is.
   *[other] { $count } waarden zijn sinds deze import gewijzigd. Die blijven zoals ze zijn.
   }
# MT: pending native review (nl-NL)
import-review-notice-location-snapped = { $count ->
    [one] 1 locatie komt overeen met een bestaande spelling.
   *[other] { $count } locaties komen overeen met een bestaande spelling.
   }
# MT: pending native review (nl-NL)
import-review-rows-heading = Rijen
# MT: pending native review (nl-NL)
import-review-download-report = Foutrapport downloaden (.csv)
# MT: pending native review (nl-NL)
import-review-filter-label = Rijen tonen
# MT: pending native review (nl-NL)
import-review-filter-all = Alle ({ $count })
# MT: pending native review (nl-NL)
import-review-filter-skipped = Overgeslagen ({ $count })
# MT: pending native review (nl-NL)
import-review-filter-create = Nieuw ({ $count })
# MT: pending native review (nl-NL)
import-review-filter-update = Bijgewerkt ({ $count })
# MT: pending native review (nl-NL)
import-review-filter-unchanged = Ongewijzigd ({ $count })
# MT: pending native review (nl-NL)
import-review-col-name = Naam
# MT: pending native review (nl-NL)
import-review-outcome-create = Nieuw
# MT: pending native review (nl-NL)
import-review-outcome-update = Bijgewerkt
# MT: pending native review (nl-NL)
import-review-outcome-unchanged = Ongewijzigd
# MT: pending native review (nl-NL)
import-review-outcome-skipped = Overgeslagen
# MT: pending native review (nl-NL)
import-review-rows-range = Rijen { $from } tot { $to } van { $total }
# MT: pending native review (nl-NL)
import-review-rows-previous = Vorige
# MT: pending native review (nl-NL)
import-review-rows-next = Volgende
# MT: pending native review (nl-NL)
import-review-rows-loading = Rijen laden
# MT: pending native review (nl-NL)
import-review-rows-none = Geen rijen om te tonen.
# MT: pending native review (nl-NL)
import-error-report-failed = Het foutrapport kon niet worden gedownload. Probeer het opnieuw.
# MT: pending native review (nl-NL)
import-review-back = Terug naar Kolommen koppelen
# MT: pending native review (nl-NL)
import-review-skip-reason = { $count } worden overgeslagen en in het foutrapport vermeld.
# MT: pending native review (nl-NL)
import-review-nothing-to-import = Niets te importeren
# MT: pending native review (nl-NL)
import-review-import = { $count ->
    [one] 1 rij importeren
   *[other] { $count } rijen importeren
   }
# MT: pending native review (nl-NL)
import-review-importing = Bezig met importeren
# MT: pending native review (nl-NL)
import-review-confirm-title = { $count ->
    [one] 1 rij importeren?
   *[other] { $count } rijen importeren?
   }
# MT: pending native review (nl-NL)
import-review-confirm-skipped = { $count ->
    [one] 1 rij met fouten wordt overgeslagen.
   *[other] { $count } rijen met fouten worden overgeslagen.
   }
# MT: pending native review (nl-NL)
import-review-tile-new = Nieuw
# MT: pending native review (nl-NL)
import-review-tile-updated = Bijgewerkt
# MT: pending native review (nl-NL)
import-review-tile-skipped = Overgeslagen
# MT: pending native review (nl-NL)
import-review-col-outcome = Resultaat
# MT: pending native review (nl-NL)
import-review-col-detail = Details
# MT: pending native review (nl-NL)
import-review-col-tag = Tag
# MT: pending native review (nl-NL)
import-review-col-serial = Serienummer
# MT: pending native review (nl-NL)
import-review-col-email = E-mail
# MT: pending native review (nl-NL)
import-review-row-number = Rij { $row }
# MT: pending native review (nl-NL)
import-review-fix-values = Oplossen bij Waarden koppelen
# MT: pending native review (nl-NL)
import-review-fix-map = Oplossen bij Kolommen koppelen
# MT: pending native review (nl-NL)
import-review-download-rows = Deze rijen downloaden
# MT: pending native review (nl-NL)
import-review-ni-title = Niet geïmporteerd uit dit bestand
# MT: pending native review (nl-NL)
import-review-ni-title-count = { $count ->
    [one] Niet geïmporteerd uit dit bestand (1 kolom)
   *[other] Niet geïmporteerd uit dit bestand ({ $count } kolommen)
   }
# MT: pending native review (nl-NL)
import-review-ni-none = Alles in het bestand krijgt een plek.
# MT: pending native review (nl-NL)
import-review-ni-unmapped = { $count ->
    [one] 1 kolom zonder gekozen veld
   *[other] { $count } kolommen zonder gekozen veld
   }
# MT: pending native review (nl-NL)
import-review-ni-ignored = { $count ->
    [one] 1 waarde · Niet importeren
   *[other] { $count } waarden · Niet importeren
   }
# MT: pending native review (nl-NL)
import-review-ni-attribute-rows = { $count ->
    [one] 1 waarde op { $kind }-rijen
   *[other] { $count } waarden op { $kind }-rijen
   }
# MT: pending native review (nl-NL)
import-review-ni-attribute-reason = { $kind }-assets hebben geen { $header }, weggelaten
# MT: pending native review (nl-NL)
import-review-ni-group-rows = { $count ->
    [one] '{ $value }' op 1 rij
   *[other] '{ $value }' op { $count } rijen
   }
# MT: pending native review (nl-NL)
import-review-ni-group-reason = onbekende groep, weggelaten
# MT: pending native review (nl-NL)
import-review-ni-person-rows = { $values ->
    [one] 1 e-mailadres
   *[other] { $values } e-mailadressen
   } op { $count ->
    [one] 1 rij
   *[other] { $count } rijen
   }
# MT: pending native review (nl-NL)
import-review-ni-person-reason = { $values ->
    [one] geen lid, niet toegewezen
   *[other] geen leden, niet toegewezen
   }
# MT: pending native review (nl-NL)
import-review-new-title = Nieuw in uw werkruimte
# MT: pending native review (nl-NL)
import-review-new-manufacturers = Fabrikanten ({ $count })
# MT: pending native review (nl-NL)
import-review-new-models = Modellen ({ $count })
# MT: pending native review (nl-NL)
import-review-new-groups = Groepen ({ $count })
# MT: pending native review (nl-NL)
import-review-new-not-right = Klopt dit niet?
# MT: pending native review (nl-NL)
import-review-new-change = Wijzig de antwoorden bij Waarden koppelen
# MT: pending native review (nl-NL)
import-review-changes-title = Wat er verandert
# MT: pending native review (nl-NL)
import-review-changes-records = { $type ->
    [users] { $count ->
        [one] 1 gebruiker
       *[other] { $count } gebruikers
       }
    [tickets] { $count ->
        [one] 1 ticket
       *[other] { $count } tickets
       }
    [sites] { $count ->
        [one] 1 plaats
       *[other] { $count } plaatsen
       }
    [asset_records] { $count ->
        [one] 1 registratie
       *[other] { $count } registraties
       }
   *[other] { $count ->
        [one] 1 asset
       *[other] { $count } assets
       }
   }
# MT: pending native review (nl-NL)
import-review-changes-constant = ingesteld voor elke rij
# MT: pending native review (nl-NL)
import-review-changes-others = { $count ->
    [one] (en 1 andere wijziging)
   *[other] (en { $count } andere wijzigingen)
   }
# MT: pending native review (nl-NL)
import-review-changes-new = Nieuw
# MT: pending native review (nl-NL)
import-review-changes-blanks = Lege cellen wijzigen nooit een bestaande waarde. Kolommen ingesteld op Niet importeren blijven ongemoeid.
# MT: pending native review (nl-NL)
import-review-empty-skipped = Geen overgeslagen rijen. Elke rij is in orde.
# MT: pending native review (nl-NL)
import-review-empty-new = { $type ->
    [users] Geen nieuwe gebruikers. Elke rij kwam overeen met een bestaande gebruiker.
    [tickets] Geen nieuwe tickets.
    [sites] Geen nieuwe locaties of plekken.
    [asset_records] Geen nieuwe registraties.
   *[other] Geen nieuwe assets. Elke rij kwam overeen met een bestaande asset.
   }
# MT: pending native review (nl-NL)
import-review-empty-updated = Geen updates. Elke gekoppelde rij blijft ongewijzigd.
# MT: pending native review (nl-NL)
import-review-detail-changes = Wijzigingen:
# MT: pending native review (nl-NL)
import-review-detail-none = Geen wijzigingen
# MT: pending native review (nl-NL)
import-review-detail-skipped = Overgeslagen:
# MT: pending native review (nl-NL)
import-review-detail-left-out = { $fields } weggelaten
# MT: pending native review (nl-NL)
import-review-blank = leeg
# MT: pending native review (nl-NL)
import-review-keyboard = Toetsenbord
# MT: pending native review (nl-NL)
import-review-keyboard-help = j en k verplaatsen de rijmarkering. De pijltjes links en rechts wijzigen het filter. Enter op een veelvoorkomend probleem voert de oplossing uit.
# MT: pending native review (nl-NL)
import-review-confirm-both = { $type ->
    [users] { $created ->
        [one] 1 persoon wordt toegevoegd en { $updated } bijgewerkt.
       *[other] { $created } personen worden toegevoegd en { $updated } bijgewerkt.
       }
    [sites] { $created ->
        [one] 1 plaats wordt aangemaakt en { $updated } bijgewerkt.
       *[other] { $created } plaatsen worden aangemaakt en { $updated } bijgewerkt.
       }
    [asset_records] { $created ->
        [one] 1 registratie wordt aangemaakt en { $updated } bijgewerkt.
       *[other] { $created } registraties worden aangemaakt en { $updated } bijgewerkt.
       }
   *[other] { $created ->
        [one] 1 asset wordt aangemaakt en { $updated } bijgewerkt.
       *[other] { $created } assets worden aangemaakt en { $updated } bijgewerkt.
       }
   }
# MT: pending native review (nl-NL)
import-review-confirm-created = { $type ->
    [users] { $count ->
        [one] 1 persoon wordt toegevoegd.
       *[other] { $count } personen worden toegevoegd.
       }
    [tickets] { $count ->
        [one] 1 ticket wordt aangemaakt.
       *[other] { $count } tickets worden aangemaakt.
       }
    [sites] { $count ->
        [one] 1 plaats wordt aangemaakt.
       *[other] { $count } plaatsen worden aangemaakt.
       }
    [asset_records] { $count ->
        [one] 1 registratie wordt aangemaakt.
       *[other] { $count } registraties worden aangemaakt.
       }
   *[other] { $count ->
        [one] 1 asset wordt aangemaakt.
       *[other] { $count } assets worden aangemaakt.
       }
   }
# MT: pending native review (nl-NL)
import-review-confirm-updated = { $type ->
    [users] { $count ->
        [one] 1 persoon wordt bijgewerkt.
       *[other] { $count } personen worden bijgewerkt.
       }
    [sites] { $count ->
        [one] 1 plaats wordt bijgewerkt.
       *[other] { $count } plaatsen worden bijgewerkt.
       }
    [asset_records] { $count ->
        [one] 1 registratie wordt bijgewerkt.
       *[other] { $count } registraties worden bijgewerkt.
       }
   *[other] { $count ->
        [one] 1 asset wordt bijgewerkt.
       *[other] { $count } assets worden bijgewerkt.
       }
   }
# MT: pending native review (nl-NL)
import-review-confirm-unchanged = { $type ->
    [users] { $count ->
        [one] 1 rij komt overeen met een bestaande gebruiker en blijft ongewijzigd.
       *[other] { $count } rijen komen overeen met bestaande gebruikers en blijven ongewijzigd.
       }
    [sites] { $count ->
        [one] 1 rij komt overeen met een bestaande plaats en blijft ongewijzigd.
       *[other] { $count } rijen komen overeen met bestaande plaatsen en blijven ongewijzigd.
       }
    [asset_records] { $count ->
        [one] 1 rij komt overeen met een bestaande registratie en blijft ongewijzigd.
       *[other] { $count } rijen komen overeen met bestaande registraties en blijven ongewijzigd.
       }
   *[other] { $count ->
        [one] 1 rij komt overeen met een bestaande asset en blijft ongewijzigd.
       *[other] { $count } rijen komen overeen met bestaande assets en blijven ongewijzigd.
       }
   }
# MT: pending native review (nl-NL)
import-review-count-manufacturers = { $count ->
    [one] 1 fabrikant
   *[other] { $count } fabrikanten
   }
# MT: pending native review (nl-NL)
import-review-count-models = { $count ->
    [one] 1 model
   *[other] { $count } modellen
   }
# MT: pending native review (nl-NL)
import-review-count-groups = { $count ->
    [one] 1 groep
   *[other] { $count } groepen
   }
# MT: pending native review (nl-NL)
import-review-confirm-catalog = Worden aangemaakt: { $list }.
# MT: pending native review (nl-NL)
import-review-confirm-columns = { $count ->
    [one] 1 kolom uit het bestand wordt niet geïmporteerd.
   *[other] { $count } kolommen uit het bestand worden niet geïmporteerd.
   }
# MT: pending native review (nl-NL)
import-review-plan-changed-more = { $count ->
    [one] Er is iets veranderd sinds de controle: 1 rij meer zou worden overgeslagen. Bekijk het nieuwe plan.
   *[other] Er is iets veranderd sinds de controle: { $count } rijen meer zouden worden overgeslagen. Bekijk het nieuwe plan.
   }
# MT: pending native review (nl-NL)
import-review-plan-changed-fewer = { $count ->
    [one] Er is iets veranderd sinds de controle: 1 rij minder zou worden overgeslagen. Bekijk het nieuwe plan.
   *[other] Er is iets veranderd sinds de controle: { $count } rijen minder zouden worden overgeslagen. Bekijk het nieuwe plan.
   }
# MT: pending native review (nl-NL)
import-done-heading = Import voltooid
# MT: pending native review (nl-NL)
import-done-headline = { $count ->
    [one] 1 rij geïmporteerd: { $parts }.
   *[other] { $count } rijen geïmporteerd: { $parts }.
   }
# MT: pending native review (nl-NL)
import-done-created = { $type ->
    [users] { $count ->
        [one] 1 persoon toegevoegd
       *[other] { $count } personen toegevoegd
       }
    [tickets] { $count ->
        [one] 1 ticket aangemaakt
       *[other] { $count } tickets aangemaakt
       }
    [sites] { $count ->
        [one] 1 plaats aangemaakt
       *[other] { $count } plaatsen aangemaakt
       }
    [asset_records] { $count ->
        [one] 1 registratie aangemaakt
       *[other] { $count } registraties aangemaakt
       }
   *[other] { $count ->
        [one] 1 asset aangemaakt
       *[other] { $count } assets aangemaakt
       }
   }
# MT: pending native review (nl-NL)
import-done-updated = { $count } bijgewerkt
# MT: pending native review (nl-NL)
import-done-nothing = Er is niets geïmporteerd.
# MT: pending native review (nl-NL)
import-done-fix-hint = Corrigeer de rijen in het rapport en upload het opnieuw. De kolommen Row en Errors worden genegeerd, en kolommen met dezelfde koppen worden automatisch opnieuw gekoppeld.
# MT: pending native review (nl-NL)
import-done-imported-event = Aangemaakte assets tonen 'Geïmporteerd' in hun statusgeschiedenis.
# MT: pending native review (nl-NL)
import-done-created-title = Aangemaakt in uw werkruimte
# MT: pending native review (nl-NL)
import-done-view = { $type ->
    [users] Deze gebruikers bekijken
    [tickets] Deze tickets bekijken
    [sites] Plaatsen bekijken
    [asset_records] Assets bekijken
   *[other] Deze assets bekijken
   }
# MT: pending native review (nl-NL)
import-done-another = Nog een vergelijkbaar bestand importeren
# MT: pending native review (nl-NL)
import-done-next-sheet = Het volgende blad importeren: { $sheet }
# MT: pending native review (nl-NL)
import-done-sign-in-pending =
    { $count ->
        [one] Deze persoon kan nog niet inloggen.
       *[other] Deze { $count } mensen kunnen nog niet inloggen.
    }
# MT: pending native review (nl-NL)
import-done-send-invites =
    { $count ->
        [one] Uitnodiging versturen
       *[other] Uitnodigingen versturen
    }
# MT: pending native review (nl-NL)
import-done-sign-in-sso = Ze loggen in met { $provider } zodra hun accounts daar bestaan.
# MT: pending native review (nl-NL)
import-done-invites-sent =
    { $count ->
        [one] Uitnodiging verstuurd naar 1 persoon.
       *[other] Uitnodigingen verstuurd naar { $count } mensen.
    }
# MT: pending native review (nl-NL)
import-done-invites-email-off = E-mail is niet ingesteld, dus er kunnen geen uitnodigingen worden verstuurd.
# MT: pending native review (nl-NL)
import-done-invites-failed =
    { $count ->
        [one] 1 uitnodiging is niet verstuurd. Probeer het opnieuw.
       *[other] { $count } uitnodigingen zijn niet verstuurd. Probeer het opnieuw.
    }
# MT: pending native review (nl-NL)
import-done-invites-error = Kan de uitnodigingen niet versturen. Probeer het opnieuw.
# MT: pending native review (nl-NL)
import-history-title = Recente imports
# MT: pending native review (nl-NL)
import-history-empty = Nog geen imports. Uw eerste import verschijnt hier met de aantallen, en u kunt er 30 dagen op terugkomen.
# MT: pending native review (nl-NL)
import-history-load-failed = Recente imports zijn niet geladen.
# MT: pending native review (nl-NL)
import-history-state-draft = Concept
# MT: pending native review (nl-NL)
import-history-state-imported = Geïmporteerd
# MT: pending native review (nl-NL)
import-history-state-expired = Verlopen
# MT: pending native review (nl-NL)
import-history-state-removed = Verwijderd
# MT: pending native review (nl-NL)
import-history-count-removed-pages = { $deleted } verwijderd · { $kept } behouden
# MT: pending native review (nl-NL)
import-history-draft-on-map = Concept bij Kolommen
# MT: pending native review (nl-NL)
import-history-draft-on-review = Concept bij Controle
# MT: pending native review (nl-NL)
import-history-draft-on-pages = Concept bij Pagina's
# MT: pending native review (nl-NL)
import-history-docs-importing = Bezig met importeren
# MT: pending native review (nl-NL)
import-history-count-new = { $count } nieuw
# MT: pending native review (nl-NL)
import-history-count-updated = { $count } bijgewerkt
# MT: pending native review (nl-NL)
import-history-count-unchanged = { $count } ongewijzigd
# MT: pending native review (nl-NL)
import-history-count-skipped = { $count } overgeslagen
# MT: pending native review (nl-NL)
import-history-count-none = Niets geïmporteerd
# MT: pending native review (nl-NL)
import-history-resume = Hervatten
# MT: pending native review (nl-NL)
import-history-view = Bekijken
# MT: pending native review (nl-NL)
import-history-cannot-resume = Kan niet worden hervat
# MT: pending native review (nl-NL)
import-history-expired-resume = Dit concept is 30 dagen na de laatste wijziging verlopen en kan niet worden hervat. Upload het bestand opnieuw.
# MT: pending native review (nl-NL)
import-file-missing = Het bestand van deze import is niet meer beschikbaar. Upload het bestand opnieuw.
# MT: pending native review (nl-NL)
import-history-options-constants = { $count ->
    [one] 1 waarde ingesteld voor elke rij
   *[other] { $count } waarden ingesteld voor elke rij
   }
# MT: pending native review (nl-NL)
import-detail-title = Import op { $date }
# MT: pending native review (nl-NL)
import-detail-state = Status
# MT: pending native review (nl-NL)
import-detail-options = Opties
# MT: pending native review (nl-NL)
import-detail-mapping = Koppeling
# MT: pending native review (nl-NL)
import-detail-kept-30-days = Details worden 30 dagen bewaard. Aantallen, opties en de koppeling blijven.
# MT: pending native review (nl-NL)
import-detail-restores = Herstelt
# MT: pending native review (nl-NL)
import-detail-restored-by = Hersteld door
# MT: pending native review (nl-NL)
import-detail-expired = Dit concept is niet geïmporteerd en kan niet worden hervat.
# MT: pending native review (nl-NL)
import-detail-load-failed = Deze import is niet geladen.
# MT: pending native review (nl-NL)
import-review-changes-blank-before = { $count ->
    [one] 1 veld was eerst leeg.
   *[other] { $count } velden waren eerst leeg.
   }
# MT: pending native review (nl-NL)
import-history-count-removed = { $created ->
    [one] { $deleted } van 1 asset verwijderd
   *[other] { $deleted } van { $created } assets verwijderd
   }
# MT: pending native review (nl-NL)
import-detail-state-removed = { $created ->
    [one] Geïmporteerd · { $deleted } van 1 asset verwijderd
   *[other] Geïmporteerd · { $deleted } van { $created } assets verwijderd
   }
# MT: pending native review (nl-NL)
import-remove-button = Geïmporteerde assets verwijderen
# MT: pending native review (nl-NL)
import-remove-window = Alleen assets die sindsdien door niemand zijn gewijzigd. Tot { $date }.
# MT: pending native review (nl-NL)
import-remove-window-closed = Termijn voor verwijderen gesloten op { $date }.
# MT: pending native review (nl-NL)
import-remove-load-failed = De geïmporteerde assets konden niet worden gecontroleerd. Probeer het opnieuw.
# MT: pending native review (nl-NL)
import-remove-failed = Het verwijderen van de geïmporteerde assets is mislukt en er is niets verwijderd.
# MT: pending native review (nl-NL)
import-remove-already-removed = De activa die deze import heeft gemaakt, zijn al verwijderd.
# MT: pending native review (nl-NL)
import-remove-nothing-none-created = Deze import heeft geen assets aangemaakt, dus er is niets te verwijderen.
# MT: pending native review (nl-NL)
import-remove-nothing-all-gone = De assets die deze import heeft aangemaakt, zijn al verwijderd.
# MT: pending native review (nl-NL)
import-remove-nothing-all-changed = Elke asset die deze import heeft aangemaakt, is sindsdien gewijzigd, dus er is niets verwijderd.
# MT: pending native review (nl-NL)
import-remove-not-committed = Deze import is niet doorgevoerd, dus er is niets aangemaakt om te verwijderen.
# MT: pending native review (nl-NL)
import-remove-still-running = Nog bezig met verwijderen. Deze pagina wordt bijgewerkt zodra het klaar is.
# MT: pending native review (nl-NL)
import-remove-still-running-later = Het verwijderen duurt langer dan verwacht. Kom later terug naar deze pagina om te zien hoe het is afgelopen.
# MT: pending native review (nl-NL)
import-remove-title = { $count ->
    [one] 1 asset verwijderen?
   *[other] { $count } assets verwijderen?
   }
# MT: pending native review (nl-NL)
import-remove-title-none = Niets te verwijderen
# MT: pending native review (nl-NL)
import-remove-confirm = { $count ->
    [one] 1 asset verwijderen
   *[other] { $count } assets verwijderen
   }
# MT: pending native review (nl-NL)
import-remove-created = { $count ->
    [one] Deze import heeft 1 asset aangemaakt.
   *[other] Deze import heeft { $count } assets aangemaakt.
   }
# MT: pending native review (nl-NL)
import-remove-deletable = { $count ->
    [one] 1 is sindsdien niet gewijzigd en wordt verwijderd.
   *[other] { $count } zijn sindsdien niet gewijzigd en worden verwijderd.
   }
# MT: pending native review (nl-NL)
import-remove-kept = { $count ->
    [one] 1 is sindsdien gewijzigd en blijft bewaard: { $reasons }.
   *[other] { $count } zijn sindsdien gewijzigd en blijven bewaard: { $reasons }.
   }
# MT: pending native review (nl-NL)
import-remove-gone = { $count ->
    [one] 1 was al verwijderd.
   *[other] { $count } waren al verwijderd.
   }
# MT: pending native review (nl-NL)
import-remove-catalog = { $list } die deze import heeft aangemaakt, worden verwijderd als niets anders ze gebruikt.
# MT: pending native review (nl-NL)
import-remove-which-kept = { $count ->
    [one] Welke blijft bewaard
   *[other] Welke { $count } blijven bewaard
   }
# MT: pending native review (nl-NL)
import-remove-group-edited = { $count } bewerkt
# MT: pending native review (nl-NL)
import-remove-group-photos = { $count } met foto's
# MT: pending native review (nl-NL)
import-remove-group-files = { $count } met bestanden
# MT: pending native review (nl-NL)
import-remove-group-ticket = { $count ->
    [one] 1 gekoppeld aan een ticket
   *[other] { $count } gekoppeld aan tickets
   }
# MT: pending native review (nl-NL)
import-remove-group-status-changed = { $count } met een statuswijziging
# MT: pending native review (nl-NL)
import-remove-group-loan = { $count } met een uitleenregistratie
# MT: pending native review (nl-NL)
import-remove-group-disposed = { $count } afgevoerd
# MT: pending native review (nl-NL)
import-remove-group-audited = { $count } geteld
# MT: pending native review (nl-NL)
import-remove-group-usage = { $count } met geregistreerd verbruik
# MT: pending native review (nl-NL)
import-remove-group-group-added = { $count } aan een groep toegevoegd
# MT: pending native review (nl-NL)
import-remove-group-directory = { $count } in een directorygroep
# MT: pending native review (nl-NL)
import-remove-group-synced = { $count } nu gesynchroniseerd
# MT: pending native review (nl-NL)
import-remove-group-referenced = { $count } waarnaar een andere asset verwijst
# MT: pending native review (nl-NL)
import-remove-reason-edited = Bewerkt op { $date }
# MT: pending native review (nl-NL)
import-remove-reason-edited-by = Bewerkt op { $date } door { $name }
# MT: pending native review (nl-NL)
import-remove-reason-status-changed = Status sindsdien gewijzigd
# MT: pending native review (nl-NL)
import-remove-reason-loan = Heeft een uitleenregistratie
# MT: pending native review (nl-NL)
import-remove-reason-disposed = Afgevoerd
# MT: pending native review (nl-NL)
import-remove-reason-photos = { $count ->
    [one] Heeft 1 foto
   *[other] Heeft { $count } foto's
   }
# MT: pending native review (nl-NL)
import-remove-reason-files = { $count ->
    [one] Heeft 1 bestand
   *[other] Heeft { $count } bestanden
   }
# MT: pending native review (nl-NL)
import-remove-reason-audited = Geteld op { $date }
# MT: pending native review (nl-NL)
import-remove-reason-usage = Verbruik geregistreerd
# MT: pending native review (nl-NL)
import-remove-reason-group-added = Sindsdien aan een groep toegevoegd
# MT: pending native review (nl-NL)
import-remove-reason-ticket = Gekoppeld aan ticket #{ $id }
# MT: pending native review (nl-NL)
import-remove-reason-directory = In een directorygroep
# MT: pending native review (nl-NL)
import-remove-reason-synced-intune = Nu gesynchroniseerd vanuit Intune
# MT: pending native review (nl-NL)
import-remove-reason-synced-entra = Nu gesynchroniseerd vanuit Microsoft Entra
# MT: pending native review (nl-NL)
import-remove-reason-synced-generic = Nu gesynchroniseerd vanuit een externe bron
# MT: pending native review (nl-NL)
import-remove-reason-referenced = Waarnaar '{ $name }' verwijst
# MT: pending native review (nl-NL)
import-remove-result = { $count ->
    [one] 1 asset verwijderd op { $date } door { $name }.
   *[other] { $count } assets verwijderd op { $date } door { $name }.
   }
# MT: pending native review (nl-NL)
import-remove-result-anonymous = { $count ->
    [one] 1 asset verwijderd op { $date }.
   *[other] { $count } assets verwijderd op { $date }.
   }
# MT: pending native review (nl-NL)
import-remove-result-kept = { $count } bewaard.
# MT: pending native review (nl-NL)
import-previous-download = Vorige waarden downloaden (.csv)
# MT: pending native review (nl-NL)
import-previous-help = Importeer dit bestand om de vorige waarden terug te zetten. Een veld dat eerst leeg was, kan zo niet worden hersteld, omdat lege cellen nooit een waarde wijzigen.
# MT: pending native review (nl-NL)
import-previous-help-blank = { $count ->
    [one] Importeer dit bestand om de vorige waarden terug te zetten. Een veld dat eerst leeg was, kan zo niet worden hersteld, omdat lege cellen nooit een waarde wijzigen; 1 zo'n veld staat in de kaart Wat er verandert van de import.
   *[other] Importeer dit bestand om de vorige waarden terug te zetten. Een veld dat eerst leeg was, kan zo niet worden hersteld, omdat lege cellen nooit een waarde wijzigen; { $count } zulke velden staan in de kaart Wat er verandert van de import.
   }
# MT: pending native review (nl-NL)
import-previous-none = Geen updates in deze import
# MT: pending native review (nl-NL)
import-previous-failed = De vorige waarden konden niet worden gedownload.
# MT: pending native review (nl-NL)
import-restore = Vorige waarden herstellen
# MT: pending native review (nl-NL)
import-restore-failed = Het herstel kon niet worden gestart.
# MT: pending native review (nl-NL)
import-restore-nothing = Niets te herstellen. Elke waarde die deze import schreef, is sindsdien gewijzigd of was eerder leeg.
# MT: pending native review (nl-NL)
import-restore-assets-only = Vorige waarden worden alleen bewaard voor imports van activa.
# MT: pending native review (nl-NL)
import-restore-not-committed = Deze import is niet doorgevoerd en heeft dus niets gewijzigd.
# MT: pending native review (nl-NL)
import-restore-busy = Deze import wordt gewijzigd. Probeer het zo opnieuw.
# MT: pending native review (nl-NL)
import-field-assets-name = Naam
# MT: pending native review (nl-NL)
import-field-assets-kind = Soort
# MT: pending native review (nl-NL)
import-field-assets-asset-tag = Activalabel
# MT: pending native review (nl-NL)
import-field-assets-serial-number = Serienummer
# MT: pending native review (nl-NL)
import-field-assets-status = Status
# MT: pending native review (nl-NL)
import-field-assets-status-label = Statusnaam
# MT: pending native review (nl-NL)
import-field-assets-location = Locatie
# MT: pending native review (nl-NL)
import-field-assets-notes = Notities
# MT: pending native review (nl-NL)
import-field-assets-quantity = Aantal
# MT: pending native review (nl-NL)
import-field-assets-unit = Eenheid
# MT: pending native review (nl-NL)
import-field-assets-low-stock-threshold = Drempel lage voorraad
# MT: pending native review (nl-NL)
import-field-assets-purchase-date = Aankoopdatum
# MT: pending native review (nl-NL)
import-field-assets-purchase-cost = Aankoopprijs
# MT: pending native review (nl-NL)
import-field-assets-purchase-currency = Valuta van aankoop
# MT: pending native review (nl-NL)
import-field-assets-site = Locatie
# MT: pending native review (nl-NL)
import-field-assets-site-location = Plek op de locatie
# MT: pending native review (nl-NL)
import-field-assets-usual-site = Vaste locatie
# MT: pending native review (nl-NL)
import-field-assets-usual-site-location = Vaste plek op de locatie
# MT: pending native review (nl-NL)
import-field-assets-primary-user = Primaire gebruiker
# MT: pending native review (nl-NL)
import-field-assets-manufacturer = Fabrikant
# MT: pending native review (nl-NL)
import-field-assets-model = Model
# MT: pending native review (nl-NL)
import-field-assets-groups = Groepen
# MT: pending native review (nl-NL)
import-field-users-email = E-mail
# MT: pending native review (nl-NL)
import-field-users-name = Naam
# MT: pending native review (nl-NL)
import-field-users-first-name = Voornaam
# MT: pending native review (nl-NL)
import-field-users-last-name = Achternaam
# MT: pending native review (nl-NL)
import-field-users-role = Rol
# MT: pending native review (nl-NL)
import-field-users-pronouns = Voornaamwoorden
# MT: pending native review (nl-NL)
import-field-tickets-title = Titel
# MT: pending native review (nl-NL)
import-field-tickets-workflow-state = Status
# MT: pending native review (nl-NL)
import-field-tickets-priority = Prioriteit
# MT: pending native review (nl-NL)
import-field-tickets-due-date = Vervaldatum
# MT: pending native review (nl-NL)
import-field-tickets-requester-email = E-mail aanvrager
# MT: pending native review (nl-NL)
import-field-tickets-assignee-email = E-mail toegewezene
# MT: pending native review (nl-NL)
import-field-tickets-category = Categorie

# Error page (ErrorView)
error-page-default-code = 404
error-page-default-message = Pagina niet gevonden
error-page-description = De pagina die je zoekt bestaat niet, of je hebt er mogelijk geen toegang toe.
error-page-go-back = Terug
error-page-go-home = Naar dashboard
# No workspace access (machine, te controleren door een moedertaalspreker).
# MACHINE TRANSLATION, pending native review
no-workspace-access-title = Nog geen werkruimte
no-workspace-access-message = Je bent ingelogd, maar dit account is nog niet aan een werkruimte op deze server toegevoegd.
no-workspace-access-account-label = Account
no-workspace-access-server-label = Server
no-workspace-access-description = Een beheerder voegt mensen toe aan werkruimten. Zodra je bent toegevoegd, controleer je opnieuw om de jouwe te openen.
no-workspace-access-check-again = Opnieuw controleren
no-workspace-access-wrong-account = Niet jouw account?
no-workspace-access-sign-out = Afmelden
# Waar aanvragers hun aanvragen vinden, vanuit de app (machine, nog na te kijken door moedertaalspreker)
requester-portal-link-toggle = Op zoek naar uw aanvragen?
requester-portal-link-help = Als u uw organisatie om hulp vraagt, staan uw aanvragen op haar supportportaal. Vul het adres in, of de naam op Nosdesk.
requester-portal-link-label = Supportportaal
requester-portal-link-placeholder = acme of support.acme.com
requester-portal-link-invalid = Dat lijkt geen adres.
requester-portal-link-open = Openen in browser
requester-portal-title = Uw aanvragen staan op het portaal
# MACHINE TRANSLATION, pending native review
requester-portal-message = Deze app is voor uw supportteam. Uw aanvragen en antwoorden staan op het supportportaal van uw organisatie, dat in uw browser is geopend, al ingelogd.
requester-portal-open = Portaal openen
# MACHINE TRANSLATION, pending native review
requester-portal-another-account = Ander account gebruiken
requester-portal-open-failed = Het portaal kon niet worden geopend. Probeer het opnieuw.
route-title-requester-portal = Uw aanvragen
route-title-no-workspace-access = Nog geen werkruimte
error-page-debug-title = Debug-instellingen (druk op 'd' om te wisselen)
error-page-debug-master-toggle = Hoofdschakelaar effecten

# PDF viewer (PDFViewerView)
pdf-viewer-default-filename = Document
# PDF-viewer als overlay (machine, nog na te kijken door moedertaalspreker)
pdf-viewer-close = Sluiten
pdf-viewer-copy-link = Link kopiëren
pdf-viewer-link-copied = Link gekopieerd
pdf-viewer-link-copy-failed = Kan de link niet kopiëren
# Fouten en wachtwoord in de PDF-viewer (machine, nog na te kijken door moedertaalspreker)
pdf-viewer-error-title = Kan de PDF niet openen
pdf-viewer-error-body = Er ging iets mis bij het openen. Probeer het opnieuw, of ga terug en download het bestand.
pdf-viewer-error-no-source = Deze link verwijst niet naar een bestand.
pdf-viewer-not-found-title = Deze PDF is niet beschikbaar
pdf-viewer-not-found-body = Misschien is hij verwijderd, of heb je er geen toegang toe.
pdf-viewer-invalid-title = Dit bestand kan niet worden weergegeven
pdf-viewer-invalid-body = Het is geen geldige PDF, of het is beschadigd. Ga terug en download het om het in een andere app te openen.
pdf-viewer-network-title = Kan de PDF niet downloaden
pdf-viewer-network-body = Controleer je verbinding en probeer het opnieuw.
pdf-viewer-try-again = Opnieuw proberen
pdf-viewer-locked-title = Deze PDF is beveiligd met een wachtwoord
pdf-viewer-locked-body = Voer het wachtwoord in om hem te openen.
pdf-viewer-locked-enter-password = Wachtwoord invoeren
pdf-viewer-password-title = Wachtwoord vereist
pdf-viewer-password-description = Voer het wachtwoord voor { $filename } in.
pdf-viewer-password-label = Wachtwoord
pdf-viewer-password-incorrect = Dat wachtwoord klopt niet. Probeer het opnieuw.
pdf-viewer-password-cancel = Annuleren
pdf-viewer-password-open = Openen

# Settings: MFA (MFASettings) - tweefactorauthenticatie instellen, verifiëren, back-upcodes en uitschakelen
settings-mfa-title = Tweefactorauthenticatie
settings-mfa-title-success = Tweefactorauthenticatie is ingesteld
settings-mfa-toggle-label = Tweefactorauthenticatie inschakelen
settings-mfa-toggle-description-enabled = Je account is beveiligd met 2FA
settings-mfa-toggle-description-disabled = Beveilig je account met een authenticator-app
settings-mfa-admin-status-enabled = Ingeschakeld
settings-mfa-admin-status-disabled = Niet ingeschakeld
settings-mfa-admin-backup-codes-generated = · Back-upcodes gegenereerd
settings-mfa-admin-disable = Uitschakelen
settings-mfa-admin-disabling = Uitschakelen...
settings-mfa-admin-note = Voor MFA-installatie is de authenticator-app van de accounthouder vereist.
settings-mfa-admin-disable-success = Tweefactorauthenticatie is uitgeschakeld voor deze gebruiker
settings-mfa-admin-disable-error = Kan MFA niet uitschakelen
settings-mfa-admin-load-error = Kan MFA-status van deze gebruiker niet laden
settings-mfa-setup-init-error = Kan MFA-installatie niet starten
settings-mfa-setup-not-ready = MFA-installatie is niet correct geïnitialiseerd
settings-mfa-manual-toggle = Kun je niet scannen? Voer de code handmatig in
settings-mfa-manual-instructions = Voer deze geheime sleutel in je authenticator-app in:
settings-mfa-copy-button = Kopiëren
settings-mfa-copied-button = Gekopieerd!
settings-mfa-copy-tooltip = Kopiëren naar klembord
settings-mfa-copied-tooltip = Gekopieerd naar klembord!
settings-mfa-copy-error = Kan niet naar klembord kopiëren
settings-mfa-verify-heading = Verificatiecode invoeren
settings-mfa-verify-instructions = Voer de 6-cijferige code uit je authenticator-app in:
settings-mfa-verify-aria-label = MFA-verificatiecode
settings-mfa-verify-button = Verifiëren
settings-mfa-verifying-button = Verifiëren...
settings-mfa-verify-invalid-length = Voer een geldige 6-cijferige code in
settings-mfa-verify-missing-secret = MFA-sleutel ontbreekt. Start het installatieproces opnieuw.
settings-mfa-verify-invalid-code = Ongeldige verificatiecode. Probeer het opnieuw.
settings-mfa-verify-incomplete-login = MFA ingeschakeld, maar de loginreactie was onvolledig
settings-mfa-qr-alt = MFA QR-code
settings-mfa-verifying-heading = Code verifiëren
settings-mfa-verifying-message = Even geduld terwijl we je authenticator-code verifiëren...
settings-mfa-disable-password-prompt = Voer je wachtwoord in om MFA uit te schakelen:
settings-mfa-backup-codes-heading = Back-upcodes
settings-mfa-backup-codes-description = Bewaar deze back-upcodes op een veilige plek. Je kunt ze gebruiken om bij je account te komen als je je authenticator-apparaat verliest.
settings-mfa-backup-codes-download = Downloaden
settings-mfa-backup-codes-download-tooltip = Back-upcodes als tekstbestand downloaden
settings-mfa-backup-codes-download-success = Back-upcodes gedownload
# .txt-export van herstelcodes, gedeeld door MFA- en passkey-installatie (machine, nagekeken door moedertaalspreker vereist).
recovery-codes-file-title = Nosdesk herstelcodes
recovery-codes-file-warning = BELANGRIJK: bewaar deze herstelcodes op een veilige plek.
recovery-codes-file-usage = Elke code kan slechts één keer worden gebruikt om bij je account te komen als je je authenticator-apparaat of passkey verliest.
recovery-codes-file-codes-heading = Herstelcodes:
recovery-codes-file-generated = Gegenereerd op: { $date }
settings-mfa-success-heading = Tweefactorauthenticatie staat aan
settings-mfa-success-message = Je account is nu beveiligd met 2FA. Je moet een code uit je authenticator-app invoeren bij het inloggen.
settings-mfa-success-cta = Aan de slag met Nosdesk!

# Settings: auth methods (AuthMethodsSettings) - gekoppelde aanmeldingsproviders en beheer van actieve sessies
settings-auth-methods-section-title = Aanmeldmethoden
settings-auth-methods-type-local = E-mail / Wachtwoord
settings-auth-methods-type-microsoft = Microsoft
settings-auth-methods-primary-badge = Primair
settings-auth-methods-added-suffix = · Toegevoegd op { $date }
settings-auth-methods-remove = Verwijderen
settings-auth-methods-connect-microsoft = Microsoft-account koppelen
settings-auth-methods-connect-microsoft-already = Al gekoppeld
settings-auth-methods-connect-microsoft-provider = Azure AD / Entra ID
settings-auth-methods-link-success = { $provider }-account gekoppeld
settings-auth-methods-link-error = Kan { $provider }-account niet koppelen
settings-auth-methods-remove-success = Aanmeldingsmethode verwijderd
settings-auth-methods-remove-error = Kan aanmeldingsmethode niet verwijderen

# Gemeenschappelijke onderdelen.
common-modal-close = Venster sluiten
form-textarea-resize-grip-label = Sleep om te schalen

# Editor: werkbalk (CollaborativeEditor)
editor-toolbar-text-style = Tekststijl
editor-toolbar-bold = Vet
editor-toolbar-italic = Cursief
editor-toolbar-bullet-list = Opsomming
editor-toolbar-numbered-list = Genummerde lijst
editor-toolbar-insert = Invoegen
editor-toolbar-undo = Ongedaan maken
editor-toolbar-redo = Opnieuw uitvoeren
# Machine translation, pending native review
editor-toolbar-done = Gereed
editor-toolbar-label = Opmaak
editor-toolbar-revision-history = Revisiegeschiedenis
editor-toolbar-editing-with = Bewerken met:
editor-toolbar-connection-connecting = Verbinden...
# Verbinding weggevallen, opnieuw proberen (machine, na te kijken door moedertaalspreker).
editor-toolbar-connection-reconnecting = Opnieuw verbinden...
editor-toolbar-connection-disconnected = Verbinding verbroken
# Refused collab connection (machine, pending native review)
editor-toolbar-connection-signed-out = Afgemeld. Meld je opnieuw aan om wijzigingen op te slaan.
editor-toolbar-connection-no-access = Geen toegang. Wijzigingen hier worden niet opgeslagen.
editor-toolbar-connection-gone = Verwijderd. Wijzigingen hier worden niet opgeslagen.
# Page refused for an outdated editor (machine, pending native review)
editor-outdated-reload = Deze pagina gebruikt een nieuwere versie van Nosdesk. Laad opnieuw om verder te bewerken.
editor-outdated-reload-button = Opnieuw laden
editor-outdated-update-app = Werk de Nosdesk-app bij om deze pagina te bewerken.
editor-toolbar-user-title = { $name }
editor-toolbar-user-title-uuid = { $name } (UUID: { $uuid })

# Editor: menu voor tekststijl (CollaborativeEditor)
editor-type-menu-plain = Standaard
editor-type-menu-heading-1 = Kop 1
editor-type-menu-heading-2 = Kop 2
editor-type-menu-heading-3 = Kop 3
editor-type-menu-blockquote = Citaat
editor-type-menu-code-block = Codeblok

# Editor: invoegmenu (CollaborativeEditor)
editor-insert-menu-bullet-list = Opsomming
editor-insert-menu-numbered-list = Genummerde lijst
editor-insert-menu-blockquote = Citaat
editor-insert-menu-code-block = Codeblok
editor-insert-menu-link = Link
editor-insert-menu-embed-document = Document insluiten
editor-insert-menu-image = Afbeelding
editor-insert-menu-take-photo = Foto maken

# Editor: tabelbediening (machine, nog na te kijken door moedertaalspreker).
editor-toolbar-table = Tabel
editor-insert-menu-table = Tabel
editor-table-actions = Tabelacties
editor-table-add-row = Rij toevoegen
editor-table-add-column = Kolom toevoegen
editor-table-insert-row-here = Hier een rij invoegen
editor-table-insert-column-here = Hier een kolom invoegen
editor-table-row-actions = Acties voor rij { $row }
editor-table-column-actions = Acties voor kolom { $column }
editor-table-menu-row = Rij { $row }
editor-table-menu-column = Kolom { $column }
editor-table-menu-table = Tabel
editor-table-menu-cells = Geselecteerde cellen
editor-table-insert-row-above = Rij erboven invoegen
editor-table-insert-row-below = Rij eronder invoegen
editor-table-insert-column-left = Kolom links invoegen
editor-table-insert-column-right = Kolom rechts invoegen
editor-table-move-up = Omhoog
editor-table-move-down = Omlaag
editor-table-move-left = Naar links
editor-table-move-right = Naar rechts
editor-table-header-row = Koprij
editor-table-header-column = Kopkolom
editor-table-align-left = Links uitlijnen
editor-table-align-center = Centreren
editor-table-align-right = Rechts uitlijnen
editor-table-reset-width = Breedte herstellen
editor-table-reset-widths = Kolombreedtes herstellen
editor-table-clear = Inhoud wissen
editor-table-delete-row = Rij verwijderen
editor-table-delete-column = Kolom verwijderen
editor-table-delete-table = Tabel verwijderen
editor-table-merge = Cellen samenvoegen
editor-table-split = Cel splitsen
editor-table-copy-markdown = Kopiëren als Markdown
editor-table-bar-merge = Samenvoegen
editor-table-bar-split = Splitsen
editor-table-bar-clear = Wissen
editor-table-bar-clear-title = Inhoud wissen (Backspace)
editor-table-bar-more = Meer
editor-table-deleted = Tabel verwijderd
editor-table-undo = Ongedaan maken
editor-table-copied-markdown = Gekopieerd als Markdown
editor-table-copied-html = Gekopieerd als HTML
editor-table-copied-html-detail = Deze tabel bevat meer dan een Markdown-tabel kan bevatten, zoals samengevoegde cellen of een kopkolom, dus wordt hij als HTML-tabel gekopieerd.
editor-table-copy-failed = Kan de tabel niet naar het klembord kopiëren.

# Editor: prompt voor codeblok-taal (CollaborativeEditor)
editor-code-block-language-prompt = Taal voor syntaxisaccentuering (optioneel):

# Editor: vermeldingenmenu (CollaborativeEditor)
editor-mention-searching = Zoeken naar "{ $query }"
editor-mention-no-results = Geen gebruikers gevonden
editor-mention-hint-navigate = Navigeren
editor-mention-hint-select = Selecteren
editor-mention-hint-close = Sluiten

# Editor: link-tooltip (LinkTooltip)
editor-link-tooltip-placeholder = URL invoeren...
editor-link-tooltip-apply = Toepassen
editor-link-tooltip-cancel = Annuleren
editor-link-tooltip-edit = Link bewerken
editor-link-tooltip-remove = Link verwijderen
# (machine, nog na te kijken door moedertaalspreker)
editor-link-tooltip-refused = Een link kan naar een web-, e-mail- of telefoonadres gaan.

# Editor: documentkiezer (DocumentPicker)
editor-doc-picker-title = Document insluiten
editor-doc-picker-close = Sluiten
editor-doc-picker-search-placeholder = Documenten zoeken...
editor-doc-picker-empty = Geen documenten gevonden.

# Editor: revisiegeschiedenis-paneel (RevisionHistory)
editor-revision-history-title = Revisiegeschiedenis

# Editor: revisielijst (RevisionList)
editor-revisions-empty-title = Nog geen revisies
editor-revisions-empty-hint = Revisies worden aangemaakt wanneer je wijzigingen aanbrengt
editor-revisions-current-version = Huidige versie
editor-revisions-by = Door:
editor-revisions-more-contributors = +{ $count }
editor-revisions-word-count = { $count } { $count ->
    [one] woord
   *[other] woorden
  }
editor-revisions-restore-button = Deze versie herstellen
editor-revisions-restoring = Herstellen...
editor-revisions-unknown-user = Onbekend
editor-revisions-load-error = Kan revisies niet laden
editor-revisions-restore-error = Kan revisie niet herstellen
editor-revisions-just-now = Zojuist
editor-revisions-minutes-ago = { $minutes } min geleden
editor-revisions-hours-ago = { $hours } u geleden
editor-revisions-days-ago = { $days } d geleden
editor-revisions-confirm-title = Revisie herstellen?
editor-revisions-confirm-body = Hiermee wordt het ticket teruggezet naar revisie { $revision }. De huidige inhoud wordt vervangen door de geselecteerde revisie.
editor-revisions-confirm-note = Let op: er wordt een nieuwe revisie aangemaakt, zodat je deze wijziging altijd ongedaan kunt maken.
editor-revisions-confirm-cancel = Annuleren
editor-revisions-confirm-restore = Herstellen
# Ticket media: bijlagevoorvertoning (AttachmentPreview)
ticket-media-attachment-voice-message = Spraakbericht
ticket-media-attachment-file-fallback = Bestand
ticket-media-attachment-pdf-document = PDF-document.{ $ext }
ticket-media-attachment-video = Video.{ $ext }
ticket-media-attachment-audio = Audio.{ $ext }
ticket-media-attachment-image = Afbeelding.{ $ext }
ticket-media-attachment-file = Bestand.{ $ext }
ticket-media-attachment-download = Bijlage downloaden
# Bijlage openen (machine, nog na te kijken door moedertaalspreker)
ticket-media-attachment-open = { $name } openen
ticket-media-attachment-download-image = Afbeelding downloaden
ticket-media-attachment-download-animated = Geanimeerde afbeelding downloaden
ticket-media-attachment-download-pdf = PDF downloaden
ticket-media-attachment-delete-audio = Audio verwijderen
ticket-media-attachment-delete-video = Video verwijderen
ticket-media-attachment-delete-image = Afbeelding verwijderen
ticket-media-attachment-delete-pdf = PDF verwijderen
ticket-media-attachment-delete-file = Bestand verwijderen
ticket-media-attachment-format-unsupported = Dit afbeeldingsformaat wordt niet ondersteund door je browser
ticket-media-attachment-loading-pdf = PDF laden
ticket-media-attachment-animated-badge = GEANIMEERD
ticket-media-attachment-preview-title-animated = Voorvertoning geanimeerde afbeelding
ticket-media-attachment-preview-title-image = Voorvertoning afbeelding
# MT: pending native review (nl-NL)
ticket-media-attachment-preview-title-video = Voorvertoning video

# Ticket media: audiospeler (AudioPlayer)
ticket-media-audio-play = Afspelen
ticket-media-audio-pause = Pauze
ticket-media-audio-loading = Laden...
ticket-media-audio-transcription = Transcriptie

# Ticket media: dictafoon (VoiceRecorder)
ticket-media-voice-recording = Opname
ticket-media-voice-cancel = Annuleren
ticket-media-voice-stop = Opname stoppen
ticket-media-voice-mic-error = Geen toegang tot de microfoon. Controleer je machtigingen.

# Ticket media: videospeler (VideoPlayer)
ticket-media-video-play = Afspelen
ticket-media-video-pause = Pauze
ticket-media-video-mute = Dempen
ticket-media-video-unmute = Dempen opheffen
ticket-media-video-fullscreen-enter = Volledig scherm openen
ticket-media-video-fullscreen-exit = Volledig scherm sluiten

# Ticket media: PDF-viewer (PDFViewer)
ticket-media-pdf-aria = PDF-viewer
ticket-media-pdf-loading = PDF laden...
ticket-media-pdf-zoom-out = Uitzoomen
ticket-media-pdf-zoom-in = Inzoomen
ticket-media-pdf-download = PDF downloaden
# Werkbalk van de PDF-viewer (machine, nog na te kijken door moedertaalspreker)
ticket-media-pdf-toolbar = PDF-bediening
ticket-media-pdf-page-input = Pagina
ticket-media-pdf-page-total = van { $total }
ticket-media-pdf-page-status = Pagina { $page } van { $total }
ticket-media-pdf-zoom = Zoom
ticket-media-pdf-zoom-auto = Automatisch
ticket-media-pdf-zoom-page-width = Paginabreedte
ticket-media-pdf-zoom-page-fit = Hele pagina
ticket-media-pdf-rotate = Draaien
# Zoeken, afdrukken en downloaden van de PDF (machine, nog na te kijken door moedertaalspreker)
ticket-media-pdf-find = Zoeken in document
ticket-media-pdf-find-placeholder = Zoeken
ticket-media-pdf-find-count = { $current } van { $total }
ticket-media-pdf-find-none = Geen resultaten
ticket-media-pdf-find-previous = Vorig resultaat
ticket-media-pdf-find-next = Volgend resultaat
ticket-media-pdf-find-match-case = Hoofdlettergevoelig
ticket-media-pdf-find-close = Zoeken sluiten
ticket-media-pdf-print = Afdrukken
ticket-media-pdf-print-preparing = Afdrukken voorbereiden: pagina { $done } van { $total }
ticket-media-pdf-print-cancel = Annuleren
ticket-media-pdf-print-failed = Kan de PDF niet afdrukken
ticket-media-pdf-downloading-percent = Downloaden: { $percent }%
ticket-media-pdf-downloading-size = Downloaden: { $size } MB
# Labels van PDF-pagina's en annotaties (machine, nog na te kijken door moedertaalspreker)
ticket-media-pdf-page-landmark = Pagina { $page }
ticket-media-pdf-annotation-type = { $type }-annotatie
ticket-media-pdf-show-comment = Opmerking tonen
# PDF delen in de app (machine, nog na te kijken door moedertaalspreker)
ticket-media-pdf-share = Delen of bewaren
ticket-media-pdf-share-failed = Kan het deelmenu niet openen

# Ticket media: bestandsvoorvertoning (FilePreview)
ticket-media-file-fallback = Bestand
ticket-media-file-pdf = PDF-document.{ $ext }
ticket-media-file-word = Word-document.{ $ext }
ticket-media-file-excel = Excel-werkblad.{ $ext }
ticket-media-file-powerpoint = Presentatie.{ $ext }
ticket-media-file-image = Afbeelding.{ $ext }
ticket-media-file-archive = Archief.{ $ext }
ticket-media-file-text = Tekstdocument.{ $ext }
ticket-media-file-generic = Bestand.{ $ext }
ticket-media-file-delete = Bestand verwijderen
ticket-media-file-download = Downloaden
ticket-media-file-image-error = Kon afbeelding niet laden
ticket-media-file-animated-badge = GEANIMEERD

# Ticket picker: gebruikerskiezer (UserPicker)
ticket-picker-user-placeholder-assignee = Toewijzen aan...
ticket-picker-user-placeholder-requester = Gebruiker zoeken...
ticket-picker-user-search-staff = Personeel zoeken...
ticket-picker-user-search-users = Gebruikers zoeken...
ticket-picker-user-sheet-title-assignee = Toewijzen aan
ticket-picker-user-sheet-title-requester = Gebruiker zoeken
ticket-picker-user-listbox-assignees = Toewijsbare gebruikers
ticket-picker-user-listbox-users = Gebruikers
ticket-picker-user-loading-assignee = Toewijzingen laden
ticket-picker-user-loading-requester = Aanvragers laden
ticket-picker-user-view-profile = Profiel van { $name } bekijken
ticket-picker-user-clear = Selectie wissen
ticket-picker-user-empty-assignees = Nog geen toewijsbare gebruikers.
ticket-picker-user-empty-users = Geen gebruikers gevonden.
ticket-picker-user-empty-search = Geen gebruikers gevonden voor "{ $query }"
ticket-picker-user-section-selected-assignee = Momenteel toegewezen
ticket-picker-user-section-selected-requester = Huidige aanvrager
ticket-picker-user-section-you = Jij
ticket-picker-user-section-recent = Recent
ticket-picker-user-section-results = Resultaten
ticket-picker-user-section-staff = Personeel
ticket-picker-user-section-all = Alle gebruikers
ticket-picker-user-you-suffix = (jij)

# Ticket picker: gekoppeld ticket modaal (LinkedTicketModal)
ticket-picker-linked-col-id = ID
ticket-picker-linked-col-title = Titel
ticket-picker-linked-col-status = Status
ticket-picker-linked-col-requester = Aanvrager
ticket-picker-linked-col-updated = Bijgewerkt
ticket-picker-linked-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
}

# Ticket picker: standaardantwoordenkiezer (CannedResponsePicker)
ticket-picker-canned-trigger-aria = Opgeslagen antwoord invoegen
ticket-picker-canned-trigger-title = Opgeslagen antwoord invoegen ({ $shortcut })
ticket-picker-canned-listbox-aria = Opgeslagen antwoorden
ticket-picker-canned-loading = Laden…
ticket-picker-canned-empty-title = Nog geen opgeslagen antwoorden.
ticket-picker-canned-empty-hint = Beheerders kunnen sjablonen toevoegen in het beheergedeelte.
ticket-picker-canned-empty-browse = Startantwoorden bekijken
ticket-picker-canned-load-error = Kan sjablonen niet laden
ticket-picker-canned-search-placeholder = Zoek een opgeslagen antwoord…
ticket-picker-canned-search-aria = Zoek opgeslagen antwoord
ticket-picker-canned-no-matches = Geen resultaten voor "{ $query }"
ticket-picker-canned-missing-vars = Dit sjabloon gebruikt {"{{"}{ $names }{"}}"} waarvoor het huidige ticket geen waarde heeft. Die plekken blijven leeg.

# Ticket picker: apparaat modaal (DeviceModal)
ticket-picker-device-title = Activum toevoegen
ticket-picker-device-name-label = Naam
ticket-picker-device-name-placeholder = Voer activumnaam in
ticket-picker-device-hostname-label = Hostnaam
ticket-picker-device-hostname-placeholder = Voer hostnaam in
ticket-picker-device-serial-label = Serienummer
ticket-picker-device-serial-placeholder = Voer serienummer in
ticket-picker-device-model-label = Model
ticket-picker-device-model-placeholder = Voer model in
ticket-picker-device-warranty-label = Garantiestatus
ticket-picker-device-warranty-active = Actief
ticket-picker-device-warranty-warning = Waarschuwing
ticket-picker-device-warranty-expired = Verlopen
ticket-picker-device-warranty-unknown = Onbekend
ticket-picker-device-cancel = Annuleren
ticket-picker-device-add = Activum toevoegen

# Documentpictogramkiezer (DocumentIconSelector)
doc-icon-selector-trigger-aria = Documentpictogram kiezen
doc-icon-selector-search-placeholder = Pictogrammen zoeken...
doc-icon-selector-empty = Geen pictogrammen gevonden
doc-icon-selector-footer-hint = Klik op een pictogram om te kiezen
doc-icon-selector-random = Willekeurig
doc-icon-selector-scroll-dot-aria = Naar sectie { $index } scrollen
doc-icon-selector-category-suggested = Voorgesteld
doc-icon-selector-category-documents = Documenten
doc-icon-selector-category-objects = Objecten
doc-icon-selector-category-symbols = Symbolen
doc-icon-selector-category-nature = Natuur
doc-icon-selector-category-animals = Dieren
doc-icon-selector-category-people = Mensen
doc-icon-selector-category-travel = Reizen
doc-icon-selector-category-food = Eten
doc-icon-selector-category-activities = Activiteiten
# Instellingen: profiel (UserProfileCard)
settings-profile-banner-alt = Profielbanner
# MACHINE TRANSLATION, pending native review
settings-profile-banner-change = Banner wijzigen
settings-profile-avatar-change = Profielfoto wijzigen
settings-profile-change-photo = Foto wijzigen
settings-profile-name-placeholder = Voer een naam in...
settings-profile-pronouns-label = Voornaamwoorden
settings-profile-pronouns-placeholder = Voornaamwoorden toevoegen (bijv. hij/hem, zij/haar, die/hen)
settings-profile-save = Opslaan
settings-profile-signature-label = E-mailhandtekening
settings-profile-signature-hint = Wordt toegevoegd aan uw uitgaande e-mailantwoorden, onder het standaard handtekeningscheidingsteken:
settings-profile-signature-variables-hint = Variabelen (per antwoord ingevuld):
settings-profile-signature-placeholder = Naam van agent
    IT-ondersteuning
settings-profile-unknown-user = Onbekende gebruiker
settings-profile-role-developer = Ontwikkelaar
# MT: pending native review (nl-NL)
settings-profile-role-owner = Eigenaar
settings-profile-role-admin = Beheerder
settings-profile-role-technician = Agent
settings-profile-role-user = Gebruiker
settings-profile-error-invalid-file = Ongeldig bestand
settings-profile-error-process-image = Kan afbeelding niet verwerken
settings-profile-error-user-uuid-missing = UUID van gebruiker niet gevonden
settings-profile-error-not-authenticated = Gebruiker niet geauthenticeerd
settings-profile-avatar-upload-success = Profielfoto bijgewerkt
settings-profile-banner-upload-success = Omslagafbeelding bijgewerkt
settings-profile-avatar-upload-error = Kan avatar niet uploaden
settings-profile-banner-upload-error = Kan banner niet uploaden
settings-profile-avatar-update-error = Kan avatar niet bijwerken
settings-profile-banner-update-error = Kan banner niet bijwerken
# MT: pending native review (nl-NL)
settings-profile-image-too-large = Deze afbeelding is groter dan { $limit } MB. Kies een kleinere.
# MT: pending native review (nl-NL)
settings-profile-image-type-not-allowed = Gebruik een JPEG-, PNG-, GIF- of WebP-afbeelding.
# MT: pending native review (nl-NL)
upload-file-too-large = Dit bestand is groter dan { $limit } MB. Kies een kleiner bestand.
# MT: pending native review (nl-NL)
upload-file-type-not-allowed = Dit bestandstype wordt hier niet geaccepteerd.
settings-profile-name-update-success = Naam bijgewerkt
settings-profile-name-update-error = Kan naam niet bijwerken
settings-profile-pronouns-update-success = Voornaamwoorden bijgewerkt
settings-profile-pronouns-update-error = Kan voornaamwoorden niet bijwerken
settings-profile-signature-update-success = Handtekening bijgewerkt
settings-profile-signature-update-error = Kan handtekening niet bijwerken

# Instellingen: meldingen (NotificationSettings)
settings-notifications-category-ticket-label = Tickets
settings-notifications-category-ticket-description = Meldingen over tickettoewijzingen en statuswijzigingen
settings-notifications-category-comment-label = Opmerkingen
settings-notifications-category-comment-description = Meldingen wanneer iemand reageert op uw tickets
settings-notifications-category-mention-label = Vermeldingen
settings-notifications-category-mention-description = Meldingen wanneer iemand u vermeldt
settings-notifications-category-documentation-label = Documentatie
settings-notifications-category-documentation-description = Meldingen over wijzigingen aan documentatiepagina's
settings-notifications-channel-in-app-name = In-app
settings-notifications-channel-in-app-description = Toastmeldingen tijdens het gebruik van de app
settings-notifications-channel-email-name = E-mail
settings-notifications-channel-email-description = E-mailmeldingen (snelheidsbeperkt)
settings-notifications-type-ticket-assigned-name = Ticket toegewezen
settings-notifications-type-ticket-assigned-description = Wanneer u aan een ticket wordt toegewezen
settings-notifications-type-ticket-status-changed-name = Status gewijzigd
settings-notifications-type-ticket-status-changed-description = Wanneer een ticket waarbij u betrokken bent van status verandert
settings-notifications-type-comment-added-name = Nieuwe opmerking
settings-notifications-type-comment-added-description = Wanneer iemand reageert op uw ticket
settings-notifications-type-mentioned-name = Vermeld
settings-notifications-type-mentioned-description = Wanneer iemand u in een opmerking vermeldt
settings-notifications-type-ticket-referenced-name = Ticket vermeld
settings-notifications-type-ticket-referenced-description = Wanneer een aan u toegewezen ticket in een opmerking wordt vermeld
settings-notifications-type-ticket-created-requester-name = Ticket aangemaakt
settings-notifications-type-ticket-created-requester-description = Wanneer een ticket namens u wordt aangemaakt
settings-notifications-type-doc-page-updated-name = Pagina bijgewerkt
settings-notifications-type-doc-page-updated-description = Wanneer een documentatiepagina waarop u bent geabonneerd wordt gewijzigd
# Herziene teksten voor standaard meldingsinstellingen (machine, na te kijken door een moedertaalspreker).
settings-notifications-type-asset-low-stock-name = Lage voorraad
settings-notifications-type-asset-low-stock-description = Wanneer de voorraad van een bijgehouden asset op of onder de ingestelde drempel voor lage voorraad komt
settings-notifications-browser-banner-title = Browsermeldingen inschakelen
settings-notifications-browser-banner-description = Sta browsermeldingen toe om waarschuwingen te ontvangen, ook als de app niet actief is.
settings-notifications-browser-banner-enable = Meldingen inschakelen
settings-notifications-browser-enabled-success = Browsermeldingen ingeschakeld
settings-notifications-browser-denied-error = Toestemming voor browsermeldingen geweigerd
settings-notifications-push-banner-title = Pushmeldingen
settings-notifications-push-prompt-description = Ontvang meldingen op dit apparaat wanneer er iets van je nodig is, ook als de app gesloten is.
settings-notifications-push-prompt-enable = Meldingen inschakelen
settings-notifications-push-granted-description = Dit apparaat is ingesteld voor meldingen. Kies hieronder waarvoor je een melding krijgt.
settings-notifications-push-register-error = Meldingen zijn toegestaan, maar dit apparaat kon niet worden geregistreerd. Controleer je verbinding en probeer het opnieuw.
settings-notifications-push-denied-description = Meldingen zijn uitgeschakeld voor Nosdesk in je apparaatinstellingen. Zet ze daar weer aan om meldingen te ontvangen.
settings-notifications-push-denied-open-settings = Apparaatinstellingen openen
settings-notifications-push-enabled-success = Meldingen ingeschakeld op dit apparaat
settings-notifications-push-denied-error = Toestemming voor meldingen is geweigerd
settings-notifications-interrupt-origin-description-native = Waarschuw me alleen voor acties van mensen. Automatische meldingen (SLA-overschrijdingen, te late uitleningen, automatische toewijzing) blijven in de bel staan.
settings-notifications-quick-settings-title = Snelle instellingen
# MACHINE TRANSLATION, pending native review
settings-notifications-interrupt-origin-title = Onderbrekingen
# MACHINE TRANSLATION, pending native review
settings-notifications-interrupt-origin-label = Onderbreek me alleen voor mensen
# MACHINE TRANSLATION, pending native review
settings-notifications-interrupt-origin-description = Toon een pop-up en bureaubladmelding alleen voor acties van mensen. Automatische meldingen (SLA-overschrijdingen, te late uitleningen, automatische toewijzing) blijven zichtbaar in de bel.
settings-notifications-channel-toggle-all-label = Alle { $channel }-meldingen
settings-notifications-column-header = Melding
settings-notifications-load-error = Kan meldingsvoorkeuren niet laden
settings-notifications-preference-update-success = Voorkeur bijgewerkt
settings-notifications-preference-update-error = Kan voorkeur niet bijwerken
settings-notifications-channel-bulk-success = Alle { $channel }-meldingen { $state ->
    [enabled] ingeschakeld
   *[disabled] uitgeschakeld
}
settings-notifications-info-footer = E-mailmeldingen zijn snelheidsbeperkt om uw inbox niet te overspoelen. U ontvangt hoogstens één e-mail per ticket per 5 minuten.

# Meldingsfrequentie, pushkanaal + standaardinstellingen beheerder (2026-07-16)
settings-notifications-frequency-instant = Direct
# MACHINE TRANSLATION, pending native review
settings-notifications-frequency-quiet = Stil (geen pop-up)
settings-notifications-frequency-digest = Dagelijks overzicht
settings-notifications-frequency-off = Uit
settings-notifications-frequency-mixed = Gemengd
settings-notifications-channel-push-name = Push
settings-notifications-channel-push-description = Mobiele pushmeldingen
settings-notifications-channel-bulk-applied = Alle { $channel }-meldingen bijgewerkt
settings-notifications-locked-hint = Ingesteld door de beheerder van uw werkruimte
settings-notifications-push-footer = Pushmeldingen worden naar de Nosdesk-mobiele app gestuurd zodra u op een apparaat bent aangemeld. Stel uw voorkeur nu in, deze wordt automatisch toegepast.
settings-notifications-category-asset-label = Assets
settings-notifications-category-asset-description = Meldingen over assets, voorraadniveaus en apparaatuitleningen
settings-notifications-type-sla-breached-name = SLA overschreden
settings-notifications-type-sla-breached-description = Wanneer de SLA-doelstelling voor reactie of oplossing van een ticket wordt gemist
settings-notifications-type-loan-due-soon-name = Uitlening bijna te laat
settings-notifications-type-loan-due-soon-description = Wanneer een apparaat dat u hebt geleend binnenkort moet worden ingeleverd
settings-notifications-type-loan-overdue-name = Uitlening te laat
settings-notifications-type-loan-overdue-description = Wanneer een apparaat dat u hebt geleend te laat is
# Goedkeuringsmeldingen (machine, na te kijken door een moedertaalspreker).
settings-notifications-type-approval-requested-name = Goedkeuring gevraagd
settings-notifications-type-approval-requested-description = Wanneer een aanvraag op uw goedkeuring wacht
settings-notifications-type-approval-decided-name = Goedkeuringsbesluit
settings-notifications-type-approval-decided-description = Wanneer uw aanvraag is goedgekeurd of afgewezen
# MACHINE TRANSLATION, pending native review
settings-notifications-type-ticket-awaiting-triage-name = Nieuwe aanvraag
# MACHINE TRANSLATION, pending native review
settings-notifications-type-ticket-awaiting-triage-description = Wanneer er een nieuwe aanvraag binnenkomt en nog niemand is toegewezen. Voor eigenaren en beheerders.
admin-notification-defaults-title = Standaard meldingsinstellingen
# Herziene teksten voor standaard meldingsinstellingen (machine, na te kijken door een moedertaalspreker).
admin-notification-defaults-description = Stel in hoe leden van deze werkruimte standaard meldingen krijgen.
admin-notification-defaults-back-label = Terug naar beheer
admin-notification-defaults-lock-explainer-title = Een standaardinstelling vergrendelen
admin-notification-defaults-lock-explainer-body = Leden kunnen elke standaardinstelling wijzigen die u niet vergrendelt. Een vergrendelde standaardinstelling geldt voor iedereen, ook voor leden die deze hebben gewijzigd, en staat alleen-lezen in hun meldingsinstellingen.
admin-notification-defaults-locked-title = Vergrendeld. Leden kunnen dit niet wijzigen. Klik om te ontgrendelen.
admin-notification-defaults-unlocked-title = Ontgrendeld. Leden kunnen dit wijzigen. Klik om te vergrendelen.
admin-notification-defaults-saved = Standaardinstelling bijgewerkt
admin-notification-defaults-error-save = Kan standaardinstelling niet bijwerken
admin-notification-defaults-error-load = Kan standaard meldingsinstellingen niet laden
admin-nav-notification-defaults-title = Standaard meldingsinstellingen
admin-nav-notification-defaults-description = Werkruimtebrede standaard meldingsinstellingen instellen die leden erven
route-title-admin-notification-defaults = Standaard meldingsinstellingen
admin-notification-content-title = Detail van pushmeldingen
admin-notification-content-description = Gedetailleerd toont het ticketonderwerp en wie de actie deed. Privé toont alleen het soort melding, en leden tikken erop voor meer. Geen van beide bevat de berichttekst.
admin-notification-content-detailed = Gedetailleerd
admin-notification-content-private = Privé
admin-notification-content-saved = Meldingsdetail bijgewerkt
admin-notification-content-error = Kan meldingsdetail niet bijwerken

# Instellingen: passkeys (PasskeySettings)
settings-passkey-section-title = Passkeys
settings-passkey-empty-title = Geen passkeys geregistreerd
settings-passkey-empty-admin-description = Deze gebruiker heeft geen passkeys geregistreerd.
settings-passkey-empty-self-description = Log in met biometrie of een beveiligingssleutel in plaats van een wachtwoord
settings-passkey-add-button = Passkey toevoegen
settings-passkey-add-another-button = Nog een passkey toevoegen
settings-passkey-synced-badge = Gesynchroniseerd
settings-passkey-last-used = Laatst gebruikt { $date }
settings-passkey-never-used = Nooit gebruikt
settings-passkey-rename-tooltip = Passkey hernoemen
settings-passkey-delete-tooltip = Passkey verwijderen
settings-passkey-admin-info = Het registreren van een passkey vereist de biometrie of beveiligingssleutel van de accounteigenaar.
settings-passkey-unsupported-title = Browser niet ondersteund
settings-passkey-unsupported-description = Uw browser ondersteunt geen passkeys (WebAuthn). Gebruik een moderne browser zoals Chrome, Safari, Firefox of Edge.
settings-passkey-admin-load-error = Kan passkeys voor deze gebruiker niet laden
settings-passkey-admin-delete-success = Passkey is verwijderd
settings-passkey-admin-delete-error = Kan passkey niet verwijderen
settings-passkey-add-modal-title = Passkey toevoegen
settings-passkey-add-modal-description = Geef uw passkey een naam zodat u hem later kunt herkennen. Uw apparaat vraagt u de passkey aan te maken.
settings-passkey-add-modal-name-label = Naam van passkey (optioneel)
settings-passkey-add-modal-name-placeholder = bijv. MacBook Pro, iPhone
settings-passkey-modal-cancel = Annuleren
settings-passkey-add-modal-create = Passkey aanmaken
settings-passkey-add-modal-creating = Bezig met aanmaken...
settings-passkey-rename-modal-title = Passkey hernoemen
settings-passkey-rename-modal-name-label = Naam van passkey
settings-passkey-rename-modal-placeholder = Voer een nieuwe naam in
settings-passkey-rename-modal-save = Opslaan
settings-passkey-delete-modal-title = Passkey verwijderen
settings-passkey-delete-modal-confirm-prefix = Weet u zeker dat u
settings-passkey-delete-modal-confirm-suffix = wilt verwijderen? U kunt deze passkey dan niet meer gebruiken om in te loggen.
settings-passkey-delete-modal-password-label = Voer uw wachtwoord in om te bevestigen
settings-passkey-delete-modal-password-placeholder = Uw wachtwoord
settings-passkey-delete-modal-confirm = Passkey verwijderen
settings-passkey-admin-delete-modal-confirm-prefix = Weet u zeker dat u
settings-passkey-admin-delete-modal-confirm-suffix = wilt verwijderen? Deze gebruiker kan dan niet meer inloggen met deze passkey.
settings-passkey-admin-delete-modal-deleting = Bezig met verwijderen...

# Instellingen: actieve sessies (SessionsSettings) (machinevertaling, na te lezen door moedertaalspreker).
settings-sessions-section-title = Actieve sessies
settings-sessions-empty = Geen actieve sessies gevonden.
settings-sessions-unknown-device = Onbekend apparaat
settings-sessions-device-label = { $browser } op { $os }
settings-sessions-current-badge = Deze sessie
settings-sessions-native-app-badge = App
settings-sessions-last-active = Actief { $time }
settings-sessions-signed-in = Aangemeld { $date }
settings-sessions-expires-soon = Verloopt { $time }
settings-sessions-revoke = Afmelden
settings-sessions-revoke-aria = { $device } afmelden
settings-sessions-revoke-success = Sessie afgemeld.
settings-sessions-revoke-error = Kan die sessie niet afmelden. Probeer het opnieuw.
settings-sessions-revoke-others-button = Alle andere sessies afmelden
settings-sessions-revoke-others-modal-title = Alle andere sessies afmelden?
settings-sessions-revoke-others-modal-description = Hiermee worden alle apparaten behalve dit apparaat afgemeld.
settings-sessions-modal-cancel = Annuleren
settings-sessions-revoke-others-confirm = Andere afmelden
settings-sessions-revoke-others-success = Alle andere sessies zijn afgemeld.
settings-sessions-revoke-others-success-remembered-kept = Alle andere sessies zijn afgemeld. Browsers die zijn aangemeld bij je Nosdesk-account kunnen nog tot 8 uur opnieuw aanmelden. Meld de andere sessies af in je Nosdesk-account om dit nu te stoppen.
settings-sessions-revoke-others-error = Kan de andere sessies niet afmelden. Probeer het opnieuw.

# Bevestigen dat jij het bent vóór een riskante actie (ConfirmIdentity, /auth/confirmed) (machine, nog na te kijken door moedertaalspreker)
step-up-lead = Bevestig dat jij het bent om door te gaan.
step-up-confirmed = Je hebt een paar minuten geleden bevestigd dat jij het bent.
step-up-password-label = Wachtwoord
step-up-code-label = Authenticator- of back-upcode
step-up-passkey-button = Een passkey gebruiken
step-up-provider-button = Doorgaan met { $name }
step-up-provider-help = Er opent een venster zodat je opnieuw kunt inloggen. Kom hier terug als je klaar bent.
step-up-waiting = Wachten tot je inlogt…
step-up-try-again = Opnieuw proberen
step-up-use-another-way = Een andere manier gebruiken
step-up-choice-password = Je wachtwoord gebruiken
step-up-choice-code = Een authenticator- of back-upcode gebruiken
step-up-result-cancelled = Inloggen is geannuleerd.
step-up-result-wrong-account = Dat was een ander account. Log in als { $email } om door te gaan.
step-up-result-wrong-account-no-email = Dat was een ander account. Log in met het account dat je hier gebruikt om door te gaan.
step-up-result-not-fresh = Je inlogprovider heeft geen recente aanmelding bevestigd. Probeer het opnieuw.
step-up-result-signed-out = Deze browser is uitgelogd. Log opnieuw in en probeer het dan nog eens.
step-up-result-failed = Kan niet bevestigen dat jij het bent. Probeer het opnieuw.
step-up-no-methods = Log uit, log opnieuw in en probeer het daarna binnen { $minutes ->
    [one] { $minutes } minuut
   *[other] { $minutes } minuten
} opnieuw.
step-up-popup-confirmed = Bevestigd. Je kunt dit venster sluiten.
step-up-popup-close = Je kunt dit venster sluiten.

# Instellingen: waarschuwing voor niet-opgeslagen wijzigingen (gedeeld) (machinevertaling, na te lezen door moedertaalspreker).
settings-unsaved-leave-title = Niet-opgeslagen wijzigingen verwerpen?
settings-unsaved-leave-message = Je hebt niet-opgeslagen wijzigingen op deze pagina. Verlaten zonder opslaan?
settings-unsaved-leave-confirm = Verwerpen
settings-unsaved-leave-cancel = Doorgaan met bewerken

# Authenticatie: passkey-instelling (PasskeySetup)
auth-passkey-setup-unsupported-title = Passkeys niet beschikbaar
auth-passkey-setup-unsupported-insecure = Passkeys vereisen een beveiligde verbinding (HTTPS). U bevindt zich op een onbeveiligde verbinding.
auth-passkey-setup-unsupported-browser = Uw browser ondersteunt geen passkeys. Gebruik een moderne browser zoals Chrome, Safari, Firefox of Edge, of kies in plaats daarvan de optie authenticator-app.
auth-passkey-setup-heading = Passkey instellen
auth-passkey-setup-description = Log veilig in met Face ID, Touch ID, Windows Hello of een beveiligingssleutel.
auth-passkey-setup-name-label = Naam van passkey
auth-passkey-setup-name-placeholder = bijv. MacBook Pro, iPhone
auth-passkey-setup-name-hint = Een naam om deze passkey later te herkennen
auth-passkey-setup-create-button = Passkey aanmaken
auth-passkey-setup-creating-button = Passkey aanmaken...
auth-passkey-setup-device-iphone = iPhone
auth-passkey-setup-device-ipad = iPad
auth-passkey-setup-device-mac = Mac
auth-passkey-setup-device-windows = Windows-pc
auth-passkey-setup-device-android = Android-apparaat
auth-passkey-setup-device-linux = Linux-pc
auth-passkey-setup-device-generic = Dit apparaat
auth-passkey-setup-error-session-expired = Sessie verlopen. Log opnieuw in.
auth-passkey-setup-error-cancelled = Registratie is geannuleerd of niet toegestaan
auth-passkey-setup-error-already-registered = Deze passkey is al geregistreerd
auth-passkey-setup-error-cancelled-generic = Registratie is geannuleerd
auth-passkey-setup-error-generic = Kan passkey niet registreren
auth-passkey-setup-success-message = Passkey aangemaakt
auth-passkey-setup-backup-codes-title = Bewaar uw herstelcodes
auth-passkey-setup-backup-codes-description = Als u geen toegang meer hebt tot uw passkey, kunt u een van deze codes gebruiken om in te loggen. Elke code kan slechts één keer worden gebruikt.
auth-passkey-setup-backup-codes-copy = Kopiëren
auth-passkey-setup-backup-codes-copied = Gekopieerd!
auth-passkey-setup-backup-codes-download = Downloaden
auth-passkey-setup-backup-codes-acknowledge = Ik heb mijn herstelcodes opgeslagen
auth-passkey-setup-success-heading = Passkey aangemaakt!
auth-passkey-setup-success-description = Uw passkey "{ $name }" is klaar voor gebruik.
auth-passkey-setup-success-protected-title = Uw account is beschermd
auth-passkey-setup-success-protected-description = De volgende keer dat u inlogt, gebruikt u eenvoudig uw vingerafdruk, gezicht of beveiligingssleutel in plaats van een wachtwoord.
auth-passkey-setup-success-cta = Aan de slag met Nosdesk!

# Instellingen: e-mailadressen (UserEmailsCard)
settings-emails-section-title = E-mailadressen
settings-emails-add-button = E-mail toevoegen
settings-emails-add-form-title = Nieuw e-mailadres toevoegen
settings-emails-add-placeholder = email@voorbeeld.com
settings-emails-add-submit = Toevoegen
settings-emails-add-submitting = Bezig met toevoegen...
settings-emails-add-cancel = Annuleren
settings-emails-empty = Geen e-mailadressen gevonden
settings-emails-primary-badge = Primair
settings-emails-verified-badge = Geverifieerd
settings-emails-unverified-badge = Niet geverifieerd
settings-emails-type-personal = persoonlijk
settings-emails-source-manual = Handmatig toegevoegd
settings-emails-source-microsoft = Microsoft
settings-emails-source-ldap = LDAP
settings-emails-source-sso = Eenmalige aanmelding
settings-emails-set-primary = Instellen als primair
settings-emails-remove = Verwijderen
settings-emails-confirm-title = E-mailadres verwijderen?
settings-emails-confirm-message = { $email } wordt niet meer aan dit account gekoppeld.
settings-emails-confirm-label = Verwijderen
settings-emails-error-required = E-mailadres is vereist
settings-emails-error-invalid-format = Ongeldig e-mailformaat
settings-emails-add-success = E-mailadres toegevoegd
settings-emails-add-error = Kan e-mailadres niet toevoegen
settings-emails-set-primary-success = { $email } ingesteld als primair e-mailadres
settings-emails-set-primary-error = Kan e-mailadres niet instellen als primair
settings-emails-delete-success = E-mailadres verwijderd
settings-emails-delete-error = Kan e-mailadres niet verwijderen
# Docs: artikelkaart (ArticleCard)
docs-article-card-updated = Bijgewerkt op { $date }
docs-article-card-edit = Artikel bewerken

# Docs: collectiebeheer (CollectionManager)
docs-collection-manager-title = Collecties beheren
docs-collection-manager-empty = Geen collecties beschikbaar.
docs-collection-manager-pages = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
}
docs-collection-manager-system-badge = Systeem
docs-collection-manager-cancel = Annuleren
docs-collection-manager-save = Opslaan
docs-collection-manager-saving = Opslaan...

# Docs: collectie-overzicht (CollectionBrowser)
docs-collection-browser-heading = Collecties
docs-collection-browser-name-placeholder = Naam van de collectie...
docs-collection-browser-cancel = Annuleren
docs-collection-browser-create = Aanmaken
docs-collection-browser-pages = { $count ->
    [one] { $count } pagina
   *[other] { $count } pagina's
}
docs-collection-browser-groups-count = { $count ->
    [one] { $count } groep
   *[other] { $count } groepen
}
docs-collection-browser-members-count = { $count ->
    [one] { $count } lid
   *[other] { $count } leden
}
docs-collection-browser-audience-mixed = { $groups } groepen · { $users } leden
docs-collection-browser-system-badge = Systeem
docs-collection-browser-restricted-badge = Beperkt
docs-collection-browser-empty = Nog geen collecties.

# Docs: boomelement (CollectionTreeItem)
docs-collection-tree-item-untitled = Naamloos
docs-collection-tree-item-draft = Concept
docs-collection-tree-item-override-title = Aangepaste rechten

# Docs: boomstructuur (CollectionTreeList)
docs-collection-tree-list-empty = Nog geen pagina's in deze collectie.

# Docs: zichtbaarheid collectie (CollectionVisibilityModal)
docs-collection-visibility-title = Toegang tot collectie
docs-collection-visibility-description = Kies wie deze collectie kan openen.
docs-collection-visibility-public = Openbaar, zichtbaar voor alle gebruikers
docs-collection-visibility-picker-placeholder = Zoek gebruikers en groepen...
docs-collection-visibility-cancel = Annuleren
docs-collection-visibility-save = Opslaan
docs-collection-visibility-saving = Opslaan...
docs-access-label = Wie het kan openen
docs-access-everyone = Iedereen in de werkruimte
docs-access-chosen = Alleen gekozen personen en groepen
docs-access-admins-only = Alleen beheerders kunnen het openen totdat je personen of groepen toevoegt.

# Gedeelde toewijzingskiezer (AssignmentPicker)
assignment-picker-loading = Zoeken…
assignment-picker-no-results = Geen resultaten gevonden
assignment-picker-all-selected = Iedereen die beschikbaar is, is al geselecteerd. Verwijder iemand om een andere toe te voegen.
assignment-picker-empty-none = Geen gebruikers of groepen beschikbaar
assignment-picker-section-groups = Groepen
assignment-picker-section-users = Gebruikers

# Docs: actiemenu document (DocumentActionsMenu)
docs-actions-menu-subscribe = Abonneren
docs-actions-menu-unsubscribe = Afmelden
docs-actions-menu-insights = Inzichten
docs-actions-menu-history = Revisiegeschiedenis
docs-actions-menu-verify = Verificatie…
docs-actions-menu-print = Afdrukken
docs-actions-menu-duplicate = Dupliceren
docs-actions-menu-export = Markdown downloaden
docs-actions-menu-move = Verplaatsen naar...
docs-actions-menu-collections = Collecties
docs-actions-menu-archive = Archiveren
docs-actions-menu-unarchive = Uit archief halen
docs-actions-menu-permissions = Rechten
docs-actions-menu-publish = Publiceren
docs-actions-menu-unpublish = Publicatie intrekken
docs-actions-menu-trash = Verplaatsen naar prullenbak
docs-actions-menu-trash-confirm = Prullenbak bevestigen?
docs-actions-menu-trigger = Pagina-acties

# Docs: kruimelpad (DocumentationBreadcrumb)
docs-breadcrumb-root = Documentatie
docs-breadcrumb-aria = Kruimelpad

# Docs: kaart (DocumentationCard)
docs-card-children-more = +{ $count } meer
docs-card-relative-unknown = Onbekend
docs-card-relative-today = Vandaag
docs-card-relative-yesterday = Gisteren
docs-card-relative-days = { $count }d geleden
docs-card-relative-weeks = { $count }w geleden
docs-card-freshness-fresh = Recent bijgewerkt
docs-card-freshness-recent = Deze week bijgewerkt
docs-card-freshness-stale = Niet recent bijgewerkt

# Docs: kaartskelet (DocumentationCardSkeleton)
docs-card-skeleton-label = Pagina's laden

# Docs: rijskelet (DocumentationRowSkeleton)
docs-row-skeleton-label = Pagina's laden

# Docs: navigatie (DocumentationNav)
docs-nav-starred = Met ster
docs-nav-drafts = Concepten
docs-nav-empty = Nog geen documenten
docs-nav-sort-manual = Handmatig
docs-nav-sort-alpha = Alfabetisch
docs-nav-sort-recent = Recent bijgewerkt
docs-nav-untitled = Naamloos
docs-nav-duplicate-suffix = { $title } (kopie)
docs-nav-confirm-delete-collection-title = { $name } verwijderen?
docs-nav-confirm-delete-collection-fallback = Collectie verwijderen?
docs-nav-confirm-delete-collection-message = Pagina's in deze collectie worden naar de prullenbak verplaatst. Je kunt ze daar herstellen.
docs-nav-confirm-delete = Verwijderen
docs-nav-menu-open-new-tab = Openen in nieuw tabblad
docs-nav-menu-copy-link = Link kopiëren
docs-nav-menu-copy-md = Kopiëren als Markdown
docs-nav-menu-copy-text = Kopiëren als platte tekst
docs-nav-menu-add-child = Onderliggende pagina toevoegen
docs-nav-menu-star = Ster geven
docs-nav-menu-unstar = Ster verwijderen
docs-nav-menu-subscribe = Abonneren
docs-nav-menu-duplicate = Dupliceren
docs-nav-menu-move = Verplaatsen naar...
docs-nav-menu-history = Revisiegeschiedenis
docs-nav-menu-insights = Inzichten
docs-nav-menu-export-md = Markdown downloaden
docs-nav-menu-print = Afdrukken
docs-nav-menu-permissions = Rechten
docs-nav-menu-archive = Archiveren
docs-nav-menu-restore = Herstellen
docs-nav-menu-trash = Verplaatsen naar prullenbak
docs-nav-col-edit = Collectie bewerken
docs-nav-col-sort-heading = Sorteren op
docs-nav-col-permissions = Rechten
docs-nav-col-delete = Verwijderen

# Docs: rij-acties (NavRowActions)
docs-nav-row-more = Meer acties voor { $label }
docs-nav-row-add = Nieuwe pagina toevoegen aan { $label }

# Docs: navigatie-item (DocumentationNavItem)
docs-nav-item-draft = Concept

# Docs: boomelement (DocumentationTreeItem)
docs-tree-item-expand = Uitvouwen
docs-tree-item-collapse = Invouwen

# Docs: inhoudsopgave-item (DocumentationTocItem)
docs-toc-item-untitled = Naamloze pagina

# Docs: inzichtenpaneel (DocumentInsightsPanel)
docs-insights-title = Inzichten
docs-insights-source-heading = Bron
docs-insights-stats-heading = Statistieken
docs-insights-contributors-heading = Bijdragers
docs-insights-created = Aangemaakt { $relative }
docs-insights-updated = Laatst bijgewerkt { $relative }
docs-insights-reading-time = { $minutes ->
    [one] { $minutes } minuut leestijd
   *[other] { $minutes } minuten leestijd
}
docs-insights-word-count = { $count } woorden
docs-insights-char-count = { $count } tekens
docs-insights-emoji-count = { $count } emoji
docs-insights-contributors-loading = Bijdragers laden...
docs-insights-contributors-empty = Nog geen bijdragers.
docs-insights-contributor-role = Bijdrager
docs-insights-unknown-user = Onbekende gebruiker
docs-insights-relative-unknown = onbekend
docs-insights-relative-just-now = zojuist
docs-insights-relative-minutes = { $count } min geleden
docs-insights-relative-hours = { $count } u geleden
docs-insights-relative-days = { $count ->
    [one] { $count } dag geleden
   *[other] { $count } dagen geleden
}
docs-insights-relative-months = { $count ->
    [one] { $count } maand geleden
   *[other] { $count } maanden geleden
}
docs-insights-relative-years = { $count ->
    [one] { $count } jaar geleden
   *[other] { $count } jaar geleden
}

# Docs: collectie aanmaken (CreateCollectionModal)
docs-create-collection-title = Nieuwe collectie
docs-create-collection-access-heading = Toegang
docs-create-collection-submit = Collectie aanmaken
docs-create-collection-creating = Aanmaken…
docs-create-collection-error = Aanmaken mislukt. Probeer het opnieuw.
docs-create-collection-slug-auto-help = Gegenereerd op basis van de naam. Bewerk om aan te passen.
docs-create-collection-slug-required = Verplicht.
docs-create-collection-slug-taken = Deze URL-slug is al in gebruik. Kies een andere.

# Docs: collectie bewerken (EditCollectionModal)
docs-edit-collection-title = Collectie bewerken
docs-edit-collection-name = Naam
docs-edit-collection-slug = Slug
docs-edit-collection-slug-help = URL-fragment voor deze collectie. Alleen kleine letters, cijfers en streepjes.
docs-edit-collection-icon = Pictogram
docs-edit-collection-color = Kleur
docs-collection-appearance-title = Uiterlijk van collectie
docs-collection-appearance-preview = Voorbeeld
docs-collection-appearance-open-aria = Pictogram en kleur van collectie wijzigen
docs-edit-collection-description = Korte omschrijving
docs-edit-collection-description-placeholder = Optionele tagline boven het overzicht van de collectie
docs-edit-collection-description-help = Het volledige overzicht bewerk je rechtstreeks op de landingspagina van de collectie.
docs-edit-collection-require-verification-aria = Verificatie vereisen voor pagina's in deze collectie
docs-edit-collection-require-verification-label = Verificatie vereisen
docs-edit-collection-require-verification-help = Niet-geverifieerde pagina's tonen een "verificatie vereist"-melding. Gebruik voor compliance-inhoud zoals beleid en procedures. Standaard uit, een niet-geverifieerde pagina blijft neutraal.
docs-edit-collection-name-required = Naam is verplicht.
docs-edit-collection-save-error = Opslaan mislukt. Probeer het opnieuw.
docs-edit-collection-cancel = Annuleren
docs-edit-collection-save = Wijzigingen opslaan
docs-edit-collection-saving = Opslaan...

# Docs: document verplaatsen (MoveDocumentModal)
docs-move-title = Document verplaatsen
docs-move-search-placeholder = Pagina's zoeken...
docs-move-root-label = Hoofdniveau (geen bovenliggende)
docs-move-current-badge = Huidig
docs-move-empty-search = Geen overeenkomende pagina's gevonden.
docs-move-empty = Geen pagina's beschikbaar.
docs-move-cancel = Annuleren
docs-move-action = Verplaatsen
docs-move-moving = Verplaatsen...

# Docs: paginarechten (PagePermissionsModal)
docs-page-permissions-title = Paginarechten
docs-page-permissions-mode-inherit = Overnemen van collecties
docs-page-permissions-mode-custom = Aangepaste toegang
docs-page-permissions-inherit-description = Deze pagina erft zichtbaarheid van zijn collecties. Gebruikers met toegang tot een van de collecties zien deze pagina.
docs-page-permissions-no-collections = In geen enkele collectie, zichtbaar voor iedereen.
docs-page-permissions-custom-description = Selecteer welke groepen en gebruikers toegang hebben tot deze pagina. Dit overschrijft de rechten op collectieniveau.
docs-page-permissions-picker-placeholder = Zoek gebruikers en groepen...
docs-page-permissions-no-selection-warning = Geen groepen of gebruikers geselecteerd, niemand behalve beheerders kan deze pagina zien.
# (machine, nog na te kijken door moedertaalspreker)
docs-page-permissions-public-label = Tonen aan gasten
docs-page-permissions-public-description = Als openbare documentatie aan staat, kan iedereen deze pagina lezen onder Help in het portaal, zolang ze gepubliceerd is en voor iedereen open staat.
docs-page-permissions-cancel = Annuleren
docs-page-permissions-save = Opslaan
docs-page-permissions-saving = Opslaan...

# Docs: gekoppelde tickets (PageTicketLinksPanel)
docs-page-tickets-heading = Gekoppelde tickets
docs-page-tickets-add = Ticket koppelen
docs-page-tickets-loading = Laden...
docs-page-tickets-empty = Nog geen tickets gekoppeld aan deze pagina.
docs-page-tickets-resolved-heading = Opgelost
docs-page-tickets-referenced-heading = Verwezen
docs-page-tickets-fallback-title = Ticket #{ $id }
docs-page-tickets-unlink = Ticket #{ $id } ontkoppelen

# Docs: auteursbadge (DocumentAuthorBadge)
docs-author-badge-fallback-name = Onbekend
docs-author-badge-verifier-fallback = Iemand
docs-author-badge-title-verified = Geschreven door { $author } · geverifieerd { $relative }
docs-author-badge-title-basic = Geschreven door { $author }
docs-author-badge-popover-aria = Auteur en verificatie van het document
docs-author-badge-created = Aangemaakt
docs-author-badge-author = Auteur
docs-author-badge-last-edited-by = Laatst bewerkt door
docs-author-badge-verification = Verificatie
docs-author-badge-state-verified = Geverifieerd
docs-author-badge-state-stale = Verouderd
docs-author-badge-state-never = Niet geverifieerd
docs-author-badge-last-verified = Laatst geverifieerd
docs-author-badge-verify-prompt-never = Markeren als geverifieerd, opnieuw verifiëren elke:
docs-author-badge-verify-prompt-again = Opnieuw verifiëren, elke:
docs-author-badge-interval-30d = 30 d
docs-author-badge-interval-90d = 90 d
docs-author-badge-interval-180d = 180 d
docs-author-badge-interval-1y = 1 j
docs-author-badge-interval-never = Nooit
docs-author-badge-clear = Verificatie wissen
# Ticket: zijbalkvelden & afdrukkop (TicketDetails).
ticket-detail-title-label = Titel
ticket-detail-source-label = Bron
ticket-detail-source-tooltip = Geopend via { $provider }. Reacties worden via de thread teruggestuurd.
ticket-detail-source-email = E-mail
# Gehoste e-mailbronnen (machine, na te kijken door moedertaalspreker).
ticket-detail-source-email-forward = E-mail (doorgestuurd)
ticket-detail-source-email-managed = E-mail (supportadres)
ticket-detail-source-slack = Slack
ticket-detail-source-teams = Microsoft Teams
ticket-detail-clear-requester = Aanvrager wissen
ticket-detail-add-requester = Aanvrager toevoegen
ticket-detail-find-user-placeholder = Zoek een gebruiker...
ticket-detail-assign-to-placeholder = Toewijzen aan...
ticket-detail-clear-assignee = Toewijzing wissen
ticket-detail-add-assignee = Toegewezene toevoegen
ticket-detail-claim = Claimen
ticket-detail-claim-title = Ken dit ticket aan jezelf toe
ticket-detail-sla-label = SLA
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-remove = Verwijderen
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-remove-title = De SLA voor dit ticket verwijderen
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-removed = Geen SLA (verwijderd)
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-restore = Herstellen
ticket-detail-sla-untimed = Niet gemeten
ticket-detail-sla-turn-on = Aanzetten
ticket-detail-sla-paused-target = doel { $target }
ticket-detail-scheduling-label = Planning
ticket-detail-scheduling-none = Geen
ticket-detail-scheduling-due-date = Vervaldatum
ticket-detail-scheduling-due-prefix = Vervalt { $date }
ticket-detail-scheduling-clear-due = Vervaldatum wissen
# Startdatum (machinevertaling, na te kijken door een moedertaalspreker).
ticket-detail-scheduling-start-date = Startdatum
ticket-detail-scheduling-start-prefix = Start { $date }
ticket-detail-scheduling-clear-start = Startdatum wissen
ticket-detail-scheduling-recurrence = Herhaling
ticket-detail-recurrence-none = Niet terugkerend
ticket-detail-recurrence-daily = Dagelijks
ticket-detail-recurrence-weekly = Wekelijks
ticket-detail-recurrence-weekdays = Werkdagen
ticket-detail-recurrence-monthly = Maandelijks
ticket-detail-recurrence-yearly = Jaarlijks
ticket-detail-recurrence-recurring = Terugkerend
ticket-detail-recurrence-custom-note = Aangepaste RRULE in gebruik ({ $rule }). Bewerk via de API.
ticket-detail-recurrence-respawn-note = Het sluiten van dit ticket maakt het volgende voorkomen aan.
ticket-detail-category-placeholder = Categorie selecteren...
ticket-detail-cycle-label = Cyclus
ticket-detail-cycle-tooltip = Cyclus { $name } ({ $state })
ticket-detail-resolution-label = Oplossing
ticket-detail-resolution-closed = Gesloten
ticket-detail-resolution-draft-from-notes = Concept op basis van notities
ticket-detail-resolution-draft-from-notes-title = { $count ->
    [one] { $count } interne notitie aan het oplossingsconcept toevoegen
   *[other] { $count } interne notities aan het oplossingsconcept toevoegen
  }
ticket-detail-resolution-placeholder = Wat heeft dit opgelost?
ticket-detail-audit-created = Aangemaakt
ticket-detail-audit-created-by = Aangemaakt door { $name }
ticket-detail-audit-modified = Bijgewerkt
ticket-detail-audit-closed = Gesloten
ticket-detail-audit-closed-by = Gesloten door { $name }
ticket-detail-print-status = Status
ticket-detail-print-priority = Prioriteit
ticket-detail-print-category = Categorie
ticket-detail-print-requester = Aanvrager
ticket-detail-print-assignee = Toegewezen aan
ticket-detail-print-created = Aangemaakt
ticket-detail-print-modified = Gewijzigd
ticket-detail-print-unassigned = Niet toegewezen
ticket-detail-print-unknown = Onbekend
ticket-detail-print-logo-alt = Logo
ticket-detail-print-qr-alt = QR-code van ticket
ticket-detail-print-qr-label = Scan om te openen
# Printlabels voor ticket (machine, na te kijken door een moedertaalspreker).
ticket-detail-print-due = Vervaldatum
ticket-detail-print-closed = Gesloten
ticket-detail-print-sla = SLA
ticket-detail-print-cycle = Cyclus
ticket-detail-print-source = Bron
ticket-detail-print-tags = Labels
ticket-detail-print-watchers = Volgers
ticket-detail-print-resolution = Oplossing
ticket-detail-print-projects = Projecten
ticket-detail-print-assets = Assets
ticket-detail-print-linked = Gekoppelde tickets
ticket-detail-print-docs = Documentatie
ticket-detail-print-asset-fallback = Naamloze asset

# Ticket: reacties en bijlagen (CommentsAndAttachments).
ticket-comments-section-title = Reacties en bijlagen
ticket-comments-drop-files = Bestanden hier neerzetten
ticket-comments-unknown-author = Onbekend
ticket-comments-internal-banner = Alleen zichtbaar voor medewerkers. Niet verzonden via het kanaal van het ticket.
ticket-comments-placeholder-public = Beantwoord de aanvrager... (@ om te vermelden, # voor een ticket)
ticket-comments-placeholder-internal = Voeg een interne notitie toe... (@ om te vermelden, # voor een ticket)
ticket-comments-record-voice = Spraaknotitie opnemen
ticket-comments-upload-file = Bestand uploaden
ticket-comments-visibility-group = Zichtbaarheid van reactie
ticket-comments-public-reply = Openbaar
ticket-comments-public-reply-title = Verzonden naar de aanvrager via het kanaal van het ticket
ticket-comments-internal-note = Intern
ticket-comments-internal-note-title = Alleen zichtbaar voor agenten; niet doorgestuurd via het kanaal van het ticket
ticket-comments-submit-reply = Reactie versturen
# MACHINE TRANSLATION, pending native review
ticket-comments-link-suggestion = { $ticket } als gerelateerd koppelen?
ticket-comments-link-suggestion-accept = Koppelen
ticket-comments-link-suggestion-dismiss = Negeren
ticket-comments-submit-note = Notitie toevoegen
ticket-comments-voice-note-filename = Spraaknotitie { $date }
ticket-comments-filter-group = Filter zichtbaarheid reacties
ticket-comments-filter-all = Alle ({ $count })
ticket-comments-filter-public = Openbaar ({ $count })
ticket-comments-filter-internal = Intern ({ $count })
ticket-comments-badge-internal = Intern
# Antwoord dat nog verzonden wordt of niet verzonden is (machine, na te kijken door moedertaalspreker).
ticket-comments-sending = Verzenden…
ticket-comments-send-failed =
    { $kind ->
        [note] Je notitie is niet verzonden. Probeer het opnieuw.
       *[reply] Je antwoord is niet verzonden. Probeer het opnieuw.
    }
# Antwoord verzonden zonder enkele bestanden (machine, na te kijken door moedertaalspreker).
ticket-comments-attachments-missing =
    { $kind ->
        [note] Je notitie is verzonden, maar enkele bestanden zijn niet bijgevoegd.
       *[reply] Je antwoord is verzonden, maar enkele bestanden zijn niet bijgevoegd.
    }
# Antwoord niet verzonden en niet bewaard na wisselen van werkruimte (machine, na te kijken door moedertaalspreker).
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-too-large =
    { $kind ->
        [note] Je notitie is niet verzonden: de bijlagen zijn te groot. Verwijder er een paar en probeer het opnieuw.
       *[reply] Je antwoord is niet verzonden: de bijlagen zijn te groot. Verwijder er een paar en probeer het opnieuw.
    }
# MACHINE TRANSLATION, pending native review
ticket-comments-attachment-too-large = { $name } is te groot om toe te voegen. Bestanden mogen maximaal { $limit } MB zijn.
# MACHINE TRANSLATION, pending native review
# MACHINE TRANSLATION, pending native review
ticket-comments-attachment-type-not-allowed = { $name } kan niet worden toegevoegd: dit type bestand is niet toegestaan.
# MT: pending native review (nl-NL)
ticket-comments-upload-waiting = Wacht op uploaden
# MT: pending native review (nl-NL)
ticket-comments-upload-uploading = Bezig met uploaden
# MT: pending native review (nl-NL)
ticket-comments-upload-percent = Uploaden { $percent }%
# MT: pending native review (nl-NL)
ticket-comments-upload-progress-label = { $name } uploaden
# MT: pending native review (nl-NL)
ticket-comments-upload-cancel-label = Uploaden van { $name } annuleren
# MT: pending native review (nl-NL)
ticket-comments-upload-retry = Opnieuw proberen
# MT: pending native review (nl-NL)
ticket-comments-upload-too-large = { $name } is te groot om toe te voegen.
# MT: pending native review (nl-NL)
ticket-comments-upload-invalid-name = De naam van { $name } kan niet worden gebruikt. Wijzig de naam en probeer het opnieuw.
# MT: pending native review (nl-NL)
ticket-comments-upload-busy = De server is bezig met andere uploads. Probeer het zo opnieuw.
# MT: pending native review (nl-NL)
ticket-comments-upload-offline = { $name } is niet geüpload: de server is niet bereikbaar. Controleer je verbinding en probeer het opnieuw.
# MT: pending native review (nl-NL)
ticket-comments-upload-failed = { $name } is niet geüpload. Probeer het opnieuw.
# MT: pending native review (nl-NL)
ticket-comments-submit-waiting-uploads = Wachten tot de bestanden zijn geüpload
# MT: pending native review (nl-NL)
ticket-comments-submit-failed-uploads = Probeer de bestanden die niet zijn geüpload opnieuw of verwijder ze
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-file-type =
    { $kind ->
        [note] Je notitie is niet verzonden: { $name } kan niet worden toegevoegd, omdat dit type bestand niet is toegestaan. Verwijder het en probeer het opnieuw.
       *[reply] Je antwoord is niet verzonden: { $name } kan niet worden toegevoegd, omdat dit type bestand niet is toegestaan. Verwijder het en probeer het opnieuw.
    }
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-file-name =
    { $kind ->
        [note] Je notitie is niet verzonden: de naam van { $name } kan niet worden gebruikt. Wijzig de naam en probeer het opnieuw.
       *[reply] Je antwoord is niet verzonden: de naam van { $name } kan niet worden gebruikt. Wijzig de naam en probeer het opnieuw.
    }
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-offline =
    { $kind ->
        [note] Je notitie is niet verzonden: de server is niet bereikbaar. Controleer je verbinding en probeer het opnieuw.
       *[reply] Je antwoord is niet verzonden: de server is niet bereikbaar. Controleer je verbinding en probeer het opnieuw.
    }
ticket-comments-send-failed-not-kept =
    { $kind ->
        [note] Je notitie is niet verzonden. Ze kon niet worden bewaard, omdat je van werkruimte bent gewisseld.
       *[reply] Je antwoord is niet verzonden. Het kon niet worden bewaard, omdat je van werkruimte bent gewisseld.
    }
ticket-comments-badge-forwarded = Doorgestuurd
ticket-comments-badge-forwarded-title = Een agent heeft deze e-mail naar de helpdesk doorgestuurd
# Helpdesk import, auteur bij de bron (machine, pending native review)
ticket-comments-imported-as = als { $name } bij { $source }
ticket-comments-action-download = Downloaden
ticket-comments-action-delete-comment = Reactie verwijderen
ticket-comments-action-delete-voice = Spraakbericht verwijderen
ticket-comments-audio-default = Audio
ticket-comments-audio-voice-message = Spraakbericht
ticket-comments-show-quoted-thread = Geciteerde thread tonen
ticket-comments-show-quoted-reply = { $lines ->
    [one] Geciteerde reactie tonen ({ $lines } regel)
   *[other] Geciteerde reactie tonen ({ $lines } regels)
  }
ticket-comments-show-original = Oorspronkelijk bericht tonen
ticket-comments-show-original-title = Open de ruwe RFC-822-bron in een nieuw tabblad

# Ticket: activiteitenlogboek (TicketActivity).
ticket-activity-section-title = Activiteit
ticket-activity-load-error = Kan activiteit niet laden
ticket-activity-load-more-error = Kan meer activiteit niet laden
ticket-activity-empty = Nog geen activiteit.
ticket-activity-load-more = Oudere activiteit laden
ticket-activity-loading = Laden…
# MT: pending native review
ticket-activity-show-more = Toon { $count } meer
# MT: pending native review
ticket-activity-show-less = Toon minder
ticket-activity-actor-someone = Iemand
ticket-activity-actor-system = Systeem
# MT: pending native review
actor-via-mcp = via MCP
actor-via-mcp-title = Gedaan door een AI-agent die met de toegang van deze persoon met Nosdesk is verbonden
ticket-activity-actor-support = Nosdesk-support
ticket-activity-actor-sender = Afzender
ticket-activity-actor-email-aria = Afzender van e-mail
ticket-activity-actor-portal-aria = Inzending via openbaar portaal
ticket-activity-actor-portal-label = het openbare portaal
ticket-activity-channel-email = e-mail
ticket-activity-channel-slack = Slack
ticket-activity-channel-teams = Microsoft Teams
ticket-activity-channel-discord = Discord
ticket-activity-actor-title-subject = { $name } — Onderwerp: { $subject }
ticket-activity-to-assignee = aan { $name }
# MACHINE TRANSLATION, pending native review
ticket-activity-made-changes = heeft { $count } { $count ->
    [one] wijziging
   *[other] wijzigingen
} aangebracht
ticket-activity-phrase-created = heeft dit ticket aangemaakt
ticket-activity-phrase-opened-via = heeft dit ticket geopend via { $channel }
ticket-activity-phrase-submitted-via = heeft dit ticket ingediend via { $channel }
ticket-activity-phrase-deleted = heeft dit ticket verwijderd
ticket-activity-phrase-status-set = heeft de status ingesteld op { $name }
ticket-activity-phrase-status-changed = heeft de status gewijzigd
ticket-activity-phrase-reassigned = heeft dit ticket opnieuw toegewezen
ticket-activity-phrase-unassigned = heeft de toewijzing van dit ticket opgeheven
ticket-activity-phrase-priority-set = heeft de prioriteit ingesteld op { $priority }
ticket-activity-phrase-priority-changed = heeft de prioriteit gewijzigd
ticket-activity-phrase-renamed = heeft het ticket hernoemd naar "{ $title }"
ticket-activity-phrase-renamed-plain = heeft het ticket hernoemd
ticket-activity-phrase-category-changed = heeft de categorie gewijzigd
ticket-activity-phrase-verification-changed = heeft de verificatiestatus bijgewerkt
ticket-activity-phrase-tags-added = { $count ->
    [one] heeft een label toegevoegd
   *[other] heeft { $count } labels toegevoegd
  }
ticket-activity-phrase-tags-removed = { $count ->
    [one] heeft een label verwijderd
   *[other] heeft { $count } labels verwijderd
  }
ticket-activity-phrase-tags-updated = heeft de labels bijgewerkt
ticket-activity-phrase-resolution-changed = heeft de oplossingsnotities bijgewerkt
ticket-activity-phrase-rated-fixed = heeft aangegeven dat het is opgelost
ticket-activity-phrase-rated-not-fixed = heeft aangegeven nog hulp nodig te hebben
ticket-activity-phrase-watcher-self-start = volgt dit ticket nu
ticket-activity-phrase-watcher-self-auto = volgt dit ticket (automatisch geabonneerd bij eerste reactie)
ticket-activity-phrase-watcher-self-stop = volgt dit ticket niet meer
ticket-activity-phrase-watcher-added-named = heeft { $name } als volger toegevoegd
ticket-activity-phrase-watcher-added = heeft een volger toegevoegd
ticket-activity-phrase-watcher-removed-named = heeft { $name } als volger verwijderd
ticket-activity-phrase-watcher-removed = heeft een volger verwijderd
ticket-activity-phrase-updated = heeft het ticket bijgewerkt
ticket-activity-phrase-internal-note = heeft een interne notitie toegevoegd
ticket-activity-phrase-replied-via = heeft gereageerd via { $channel }
ticket-activity-phrase-comment-via = heeft een reactie toegevoegd via { $channel }
ticket-activity-phrase-commented = heeft op dit ticket gereageerd
ticket-activity-phrase-comment-deleted = heeft een reactie verwijderd
# MT: pending native review
ticket-activity-phrase-loan-issued = heeft een apparaat uitgeleend aan { $borrower }
# MT: pending native review
ticket-activity-phrase-loan-issued-plain = heeft een apparaat uitgeleend
# MT: pending native review
ticket-activity-phrase-loan-returned = heeft een geleend apparaat teruggenomen
ticket-activity-phrase-referenced = heeft dit ticket vermeld in
ticket-activity-phrase-referenced-internal = heeft dit ticket vermeld in een interne notitie op
# MT: pending native review
ticket-activity-phrase-place-set = heeft de plaats ingesteld
# MT: pending native review
ticket-activity-phrase-place-changed = heeft de plaats gewijzigd
# MT: pending native review
ticket-activity-phrase-place-removed = heeft de plaats verwijderd
ticket-activity-phrase-generic = heeft een wijziging aangebracht

# Ticket: labelkiezer (TicketTagsField).
ticket-field-tags-label = Labels
ticket-field-tags-add = Label toevoegen
ticket-field-tags-remove = { $name } verwijderen
ticket-field-tags-picker-placeholder = Zoek of maak een label…
ticket-field-tags-loading = Laden…
ticket-field-tags-no-match = Geen overeenkomende labels.
ticket-field-tags-create = "{ $name }" aanmaken
ticket-field-tags-creating = Aanmaken…
ticket-field-tags-done = Klaar

# Ticket: volgers (TicketWatchersField).
ticket-field-watchers-label = Volgers
ticket-field-watchers-watching = Volgt
ticket-field-watchers-watch = Volgen
ticket-field-watchers-watch-title = Volg dit ticket voor updates
ticket-field-watchers-unwatch-title = Niet meer volgen
ticket-field-watchers-notify-internal = Melden bij interne notities
ticket-field-watchers-notify-internal-hint = Krijg een melding bij privéreacties van medewerkers
ticket-field-watchers-public-only = Alleen openbare reacties
ticket-field-watchers-prefs-title = Meldingsvoorkeuren
ticket-field-watchers-toggle-on = AAN
ticket-field-watchers-toggle-off = UIT
ticket-field-watchers-pref-load-error = Kan voorkeur niet laden
ticket-field-watchers-pref-save-error = Kan voorkeur niet opslaan
ticket-field-watchers-overflow-title = { $count ->
    [one] nog { $count }
   *[other] nog { $count }
  }
ticket-field-watchers-manage = Volgers toevoegen of verwijderen
ticket-field-watchers-add-placeholder = Volger toevoegen…
ticket-field-watchers-remove = Volger verwijderen
ticket-field-watchers-empty = Niemand volgt dit ticket.
ticket-field-watchers-done = Klaar
ticket-field-watchers-add-failed = De volger is niet toegevoegd.
ticket-field-watchers-remove-failed = De volger is niet verwijderd.

# Ticket: apparatenrij (TicketDevicesField).
ticket-field-devices-label = Activa
ticket-field-devices-add = Activum toevoegen
ticket-field-devices-detach = Activum loskoppelen
ticket-field-devices-fallback-name = Activum #{ $id }
ticket-field-devices-title-with-model = { $hostname } · { $model }

ticket-asset-usage-heading = Asset usage
ticket-asset-usage-empty-no-stock = No stock-tracked assets linked to this ticket.
ticket-asset-usage-empty-no-history = No usage recorded yet.
ticket-asset-usage-quantity-placeholder = Used (in { $unit })
ticket-asset-usage-notes-placeholder = Notes (optional)
ticket-asset-usage-load-failed = Failed to load usage history
ticket-asset-usage-record-failed = Failed to record usage
# MACHINE TRANSLATION, pending native review
ticket-asset-usage-record = Gebruik registreren

# Asset detail: usage history panel (AssetUsageHistory).
asset-usage-history-heading = Usage history
asset-usage-history-empty = No usage recorded yet.
asset-usage-history-load-failed = Failed to load usage history
asset-usage-history-load-more = Load more
asset-usage-history-loading = Loading…
asset-usage-history-ticket-link = Ticket #{ $id }
asset-usage-history-ad-hoc = Ad-hoc consumption

# Asset detail: ad-hoc consumption recording (AssetUsageHistory record form).
asset-usage-record-heading = Record consumption
asset-usage-record-on-hand = on hand
asset-usage-record-quantity-placeholder = Quantity ({ $unit })
asset-usage-record-notes-placeholder = Notes (optional)
asset-usage-record-submit = Record

# Phase H — restock affordance on the asset usage panel.
asset-usage-record-submit-usage-title = Record consumption (decrement stock)
asset-usage-record-submit-restock = + Restock

# Stock audit (physical count) on the asset history panel.
asset-audit-record-heading = Audit count
asset-audit-record-hint = enter the physical count, system corrects to match
asset-audit-record-placeholder = Counted ({ $unit })
asset-audit-record-notes-placeholder = Notes (optional)
asset-audit-record-submit = Save audit
asset-audit-record-failed = Failed to record audit
asset-audit-history-label = Audit
asset-audit-history-previous = was { $previous }
asset-usage-record-submit-restock-title = Record restock (increment stock)
asset-usage-record-failed = Failed to record usage

# Asset detail: stock tracking section + low-stock indicator (Phase G).
asset-detail-section-stock = Stock tracking
# MACHINE TRANSLATION, pending native review
asset-detail-stock-not-tracked = Niet bijgehouden
asset-detail-section-physical-context = Fysieke context
asset-detail-physical-context-help = Gebruik de locatie, voorraadvelden en soortspecifieke kenmerken om te beschrijven waar deze asset zich bevindt en hoe deze wordt beheerd.
asset-detail-photo-placeholder-title = Voeg foto's toe na het aanmaken
asset-detail-photo-placeholder-description = Sla de asset eerst op en voeg daarna foto's toe vanaf de detailpagina.
asset-detail-field-quantity = On-hand quantity
asset-detail-field-quantity-placeholder = e.g. 25
asset-detail-field-unit = Unit
asset-detail-field-unit-placeholder = e.g. m, L, pcs
asset-detail-field-low-stock-threshold = Low-stock threshold
asset-detail-field-low-stock-threshold-placeholder = e.g. 5
asset-detail-field-low-stock-threshold-help = Show a warning and broadcast an event when stock falls to or below this value.

# Editable kind / attributes affordance on existing assets.
asset-detail-attributes-save = Save attributes
asset-detail-attributes-discard = Discard
asset-detail-attributes-save-failed = Failed to save attributes
asset-detail-kind-change-confirm = Change kind to { $newKind }? Current attributes will be cleared, you can re-enter them against the new kind schema.
# MACHINE TRANSLATION, pending native review
asset-detail-kind-change-title = Assetsoort wijzigen?
asset-detail-kind-change-confirm-label = Soort wijzigen
asset-detail-kind-change-failed = Failed to change kind
asset-detail-low-stock-warning = Low stock: { $quantity } { $unit } remaining (threshold { $threshold }).
asset-low-stock-toast-title = Low stock: { $name }
asset-low-stock-toast-body = { $quantity } { $unit } remaining (threshold { $threshold }).
# MACHINE TRANSLATION, pending native review
asset-media-heading = Foto's en bestanden
asset-media-description = Foto's worden bij deze asset bewaard en zijn zichtbaar voor leden van de werkruimte.
asset-media-add = Foto's of bestanden toevoegen
asset-media-loading = Foto's laden…
asset-media-empty-title = Geen foto's of bestanden bijgevoegd
asset-media-empty-description = Voeg referentiefoto's toe, of documenten zoals servicerapporten, facturen en handleidingen (PDF, Office, tekst).
asset-media-load-failed = Laden van assetfoto's mislukt
asset-media-upload-failed = Uploaden van assetbestanden mislukt
asset-media-delete-failed = Verwijderen van assetbestand mislukt
asset-media-delete-aria = { $name } verwijderen
asset-media-download-aria = { $name } downloaden
asset-media-files-heading = Bestanden

# Asset lifecycle status labels. DRAFT: machine-translated, pending native review.
asset-status-in-service = In gebruik
asset-status-in-stock = Op voorraad
asset-status-on-order = Besteld
asset-status-in-transit = Onderweg
asset-status-in-repair = In reparatie
asset-status-on-loan = Uitgeleend
asset-status-retired = Buiten gebruik
asset-status-lost = Verloren
asset-status-disposed = Afgevoerd
asset-status-unknown = Onbekend
# MACHINE TRANSLATION, pending native review
asset-move-refused-same-status = Het item heeft de gevraagde status al
asset-move-refused-terminal = Afgevoerde items kunnen niet van status veranderen; afvoeren is definitief
asset-move-refused-loan-owned = Het item is uitgeleend; neem de uitlening in om de status te wijzigen
asset-move-refused-needs-active-loan = De status Uitgeleend wordt gezet door een uitlening; er is geen actieve uitlening om te herstellen
asset-move-refused-not-loanable = Een item met de status { $status } kan niet worden uitgeleend
asset-move-refused-not-on-loan = Het item is niet uitgeleend, dus de uitlening kan niet worden ingenomen
asset-move-refused-needs-disposal = Voor het afvoeren van een item is een afvoerregistratie nodig
asset-move-refused-disposal-not-allowed = Een afvoerregistratie wordt alleen geaccepteerd bij het afvoeren van een item
asset-move-refused-start-only = De status { $status } wordt alleen gezet bij het aanmaken van een item; een item kan er niet naar terug
asset-move-refused-start-on-loan = Een item kan niet worden aangemaakt als uitgeleend; leen het uit nadat het is aangemaakt
asset-move-refused-wrong-category = Die benoemde status hoort niet bij { $status }
asset-move-refused-status-archived = Die benoemde status is gearchiveerd; herstel hem om er items naartoe te verplaatsen
asset-move-refused-status-not-for-kind = Die benoemde status wordt niet aangeboden voor dit soort item

asset-lifecycle-heading = Statusgeschiedenis
asset-lifecycle-description = Volg operationele statuswijzigingen zoals reparaties, uitleningen en buiten gebruikstelling.
asset-lifecycle-current-label = Huidige status
asset-lifecycle-change-status = Status wijzigen
# MT: pending native review
asset-lifecycle-disposed-final = Afvoer is definitief
# MT: pending native review
asset-state-label = Huidige status
# MT: pending native review
asset-state-since = Sinds { $date }
# MT: pending native review
asset-loan-heading = Uitleningen
# MT: pending native review
asset-loan-loan-out = Uitlenen
# MT: pending native review
asset-loan-return = Terugnemen
# MT: pending native review
asset-loan-borrower = Lener
# MT: pending native review
asset-loan-select-borrower = Selecteer een lener
# MT: pending native review
asset-loan-due-back-optional = Terug verwacht (optioneel)
# Uitleendatums (machine, na te kijken door moedertaalspreker).
# Uitleenperiode (machine, na te kijken door moedertaalspreker).
asset-loan-period-label = Uitleenperiode
asset-loan-period-hint = Wanneer het apparaat is uitgereikt en wanneer het terug moet. Laat de retourdatum leeg voor een open uitlening.
# MT: pending native review
asset-loan-ticket-field = Ticket
# MT: pending native review
asset-loan-ticket-field-placeholder = bijv. 1234
# Ticketkiezer (machine, na te kijken door moedertaalspreker).
asset-loan-ticket-link = Ticket koppelen
asset-loan-ticket-clear = Ticket verwijderen
ticket-picker-title = Selecteer een ticket
ticket-picker-search-placeholder = Tickets zoeken…
ticket-picker-create-new = Nieuw ticket maken
ticket-picker-empty = Nog geen tickets
ticket-picker-empty-search = Geen tickets komen overeen met je zoekopdracht
ticket-picker-error = Laden van tickets mislukt
ticket-picker-create-failed = Ticket maken mislukt
ticket-picker-untitled = Naamloos ticket
# MT: pending native review
asset-loan-notes = Notities
# MT: pending native review
asset-loan-issue-title = Apparaat uitlenen
# MT: pending native review
asset-loan-return-title = Apparaat terugnemen
# MT: pending native review
asset-loan-return-body = Dit apparaat terugnemen van { $name }?
# MT: pending native review
asset-loan-return-notes = Notities bij teruggave (optioneel)
# MT: pending native review
asset-loan-cancel = Annuleren
# MT: pending native review
asset-loan-loaned-relative = Uitgeleend { $when }
# MT: pending native review
asset-loan-ticket = Ticket #{ $id }
# MT: pending native review
asset-loan-unknown-borrower = Onbekende lener
# MT: pending native review
asset-loan-deleted-borrower = Verwijderde gebruiker
# MT: pending native review
asset-loan-due-overdue = { $days } { $days ->
    [one] dag
   *[other] dagen
} te laat
# MT: pending native review
asset-loan-due-today = Vandaag terug
# MT: pending native review
asset-loan-due-soon = Terug over { $days } dagen
# MT: pending native review
asset-loan-due-on = Terug op { $date }
# MT: pending native review
asset-loan-range = { $from } tot { $to }
# asset-loan-fact-loaned (machine, nog na te kijken door moedertaalspreker).
asset-loan-fact-loaned = Uitgeleend
# MT: pending native review
asset-loan-failed = Er is iets misgegaan. Probeer het opnieuw.
# MT: pending native review
asset-loan-ticket-heading = Geleende apparaten
# MT: pending native review
asset-loan-device-fallback = Apparaat #{ $id }
# MT: pending native review
asset-loan-returned-on = teruggenomen op { $date }
# MT: pending native review
asset-loan-device = Apparaat
# MT: pending native review
asset-loan-device-search = Apparaten zoeken…
# MT: pending native review
asset-loan-change = Wijzigen
# MT: pending native review
asset-loan-loading = Laden…
# MT: pending native review
asset-loan-no-loanable = Geen beschikbare apparaten
# MT: pending native review
asset-loan-load-error = Kan uitleningen niet laden.
asset-lifecycle-empty-title = Nog geen overgangen
asset-lifecycle-empty-description = Statuswijzigingen verschijnen hier zodra ze zijn vastgelegd.
asset-lifecycle-transition-failed = Wijzigen van activumstatus mislukt

asset-lifecycle-modal-title = Activumstatus wijzigen
asset-lifecycle-modal-to-status = Nieuwe status
asset-lifecycle-modal-reason = Reden
asset-lifecycle-modal-reason-placeholder = Optionele toelichting bij deze wijziging
asset-lifecycle-modal-ticket = Gekoppeld ticket
asset-lifecycle-modal-ticket-placeholder = Ticketnummer (optioneel)
asset-lifecycle-modal-submit = Overgang opslaan
asset-lifecycle-modal-cancel = Annuleren

asset-lifecycle-meta-vendor = Reparatieleverancier
asset-lifecycle-meta-rma = RMA-nummer
asset-lifecycle-meta-offsite = Offsite verzonden
asset-lifecycle-meta-expected-return = Verwachte terugkeer

# Asset disposal fields. DRAFT: machine-translated, pending native review.
asset-disposal-method = Wismethode
asset-disposal-method-clear = Wissen
asset-disposal-method-purge = Zuiveren
asset-disposal-method-destroy = Vernietigen
asset-disposal-method-none = Geen
asset-disposal-data-bearing = Bevat gegevens
asset-disposal-itad-vendor = ITAD-leverancier
asset-disposal-notes = Notities
asset-disposal-record-heading = Afvoergegevens
asset-disposal-data-bearing-yes = Ja
asset-disposal-data-bearing-no = Nee
asset-lifecycle-meta-loaned-to = Uitgeleend aan
asset-lifecycle-meta-due-back = Terug verwacht

asset-lifecycle-timeline-transition = { $from } naar { $to }
asset-lifecycle-timeline-initial = Ingesteld op { $to }
# MT: pending native review (nl-NL)
asset-lifecycle-timeline-imported = Geïmporteerd als { $to }
asset-lifecycle-timeline-actor = door { $name }
asset-lifecycle-timeline-unknown-actor = Onbekend
asset-lifecycle-timeline-ticket = Ticket #{ $id }
asset-lifecycle-timeline-vendor = Leverancier: { $vendor }
asset-lifecycle-timeline-rma = RMA: { $rma }
asset-lifecycle-timeline-offsite = Offsite verzonden
asset-lifecycle-timeline-expected-return = Verwachte terugkeer: { $date }
asset-lifecycle-timeline-loaned-to = Uitgeleend aan: { $name }
asset-lifecycle-timeline-due-back = Terug verwacht: { $date }

asset-media-lightbox-previous = Vorige foto
asset-media-lightbox-next = Volgende foto
asset-media-caption-edit-aria = Bijschrift bewerken voor { $name }
asset-media-caption-placeholder = Bijschrift (optioneel)
asset-media-caption-save = Opslaan
asset-media-caption-cancel = Annuleren
asset-media-caption-failed = Opslaan van bijschrift mislukt
asset-media-reorder-failed = Herschikken van foto's mislukt

# Asset list: low-stock badge surfaced on each row.
assets-list-low-stock-badge = Low stock
assets-list-low-stock-tooltip = { $quantity } { $unit } remaining (threshold { $threshold }).

# Ticket: gekoppelde tickets (TicketLinkedTicketsField).
ticket-field-linked-tickets-label = Gekoppelde tickets
ticket-field-linked-tickets-add = Ticket koppelen
ticket-field-linked-tickets-drop = Sleep hierheen om te koppelen

# Ticket: projecten (TicketProjectsField).
ticket-field-projects-label = Projecten
ticket-field-projects-add = Aan project toevoegen
ticket-field-projects-remove = Uit project verwijderen
ticket-field-projects-fallback = Project #{ $id }

# Ticket: gekoppelde documentatie (TicketLinkedDocs).
ticket-field-docs-label = Documentatie
ticket-field-docs-add = Opslaan als doc
ticket-field-docs-resolves-title = { $title } · lost dit ticket op

# Ticket: chips/badges.
ticket-chip-remove = { $label } verwijderen
ticket-chip-sidebar-remove = Verwijderen
ticket-chip-linked-ticket-fallback = Ticket #{ $id }
ticket-chip-linked-ticket-title = #{ $id } · { $title }
ticket-chip-unlink-ticket = Ticket loskoppelen
ticket-chip-gap-flagged = Gemarkeerd voor documentatie
ticket-chip-gap-view-queue = Bekijk in wachtrij →
ticket-chip-gap-remove-flag = Markering verwijderen
ticket-chip-preview-priority = Prioriteit
ticket-chip-preview-created = Aangemaakt
ticket-chip-preview-requester = Aanvrager
ticket-chip-preview-assignee = Toegewezen aan
ticket-chip-preview-unassigned = Niet toegewezen
ticket-chip-preview-unlink = Ticket loskoppelen
ticket-chip-device-warranty-active = Actief
ticket-chip-device-warranty-warning = Waarschuwing
ticket-chip-device-warranty-expired = Verlopen
ticket-chip-device-remove = Activum verwijderen
ticket-chip-device-view-title = Activum bekijken
ticket-chip-device-unnamed = Naamloos activum
ticket-chip-device-field-serial = Serienummer
ticket-chip-device-field-model = Model
ticket-chip-device-field-manufacturer = Fabrikant
ticket-chip-device-field-hostname = Hostnaam
ticket-chip-device-value-na = N.v.t.
ticket-chip-device-value-unknown = Onbekend
ticket-chip-device-copy-tooltip = Klik om te kopiëren
ticket-chip-device-copied = Gekopieerd!

# Ticket: status/prioriteit/categoriekiezer (CustomDropdown).
ticket-chip-dropdown-select = Selecteer...
ticket-chip-dropdown-status = Status selecteren
ticket-chip-dropdown-priority = Prioriteit selecteren
ticket-chip-dropdown-category = Categorie selecteren
ticket-chip-dropdown-option = Optie selecteren
# Beheer: omgevingsconfiguratie-melding (EnvConfigNotice)
admin-env-notice-title = Configuratie via omgevingsvariabelen
admin-env-notice-prefix = Instellingen worden geconfigureerd via omgevingsvariabelen in uw
admin-env-notice-suffix = bestand of Docker-omgeving.

# Beheer: systeeminformatie-kaart (SystemInfoCard)
admin-system-info-title = Systeeminformatie
admin-system-info-version = Versie
admin-system-info-environment = Omgeving
admin-system-info-uptime = Beschikbaarheid
admin-system-info-update-to = Bijwerken naar { $version }
admin-system-info-uptime-days = { $count } d
admin-system-info-uptime-hours = { $count } u
admin-system-info-uptime-minutes = { $count } m
admin-system-info-uptime-seconds = { $count } s

# Beheer: categorie-editor (CategoryEditPanel)
admin-categories-edit-title-edit = Categorie bewerken
admin-categories-edit-title-create = Categorie aanmaken
admin-categories-edit-delete-tooltip = Categorie verwijderen
admin-categories-edit-close-tooltip = Paneel sluiten
admin-categories-edit-name-label = Naam
admin-categories-edit-name-placeholder = Categorienaam invoeren
admin-categories-edit-description-label = Beschrijving
admin-categories-edit-description-placeholder = Optionele beschrijving
admin-categories-edit-icon-label = Pictogram
admin-categories-edit-icon-folder = Map
admin-categories-edit-icon-tag = Label
admin-categories-edit-icon-bug = Bug
admin-categories-edit-icon-settings = Instellingen
admin-categories-edit-icon-idea = Idee
admin-categories-edit-icon-question = Vraag
admin-categories-edit-icon-alert = Waarschuwing
admin-categories-edit-icon-star = Ster
admin-categories-edit-color-label = Kleur
admin-categories-edit-active-label = Actief
admin-categories-requester-visible-label = Aanbieden als aanvraagtype
admin-categories-requester-visible-hint = Aanvragers kunnen het kiezen wanneer ze een aanvraag openen. De beschrijving helpt ze kiezen.
admin-categories-edit-visibility-label = Zichtbaar voor groepen
admin-categories-edit-visibility-hint = (leeg laten voor openbaar)
admin-categories-edit-visibility-toggle-aria = Zichtbaarheid voor { $name } wisselen
admin-categories-edit-member-count = { $count ->
    [one] { $count } lid
   *[other] { $count } leden
    }
admin-categories-edit-no-groups = Geen groepen beschikbaar. Maak eerst groepen aan.
admin-categories-edit-cancel = Annuleren
admin-categories-edit-save = Wijzigingen opslaan
admin-categories-edit-create = Categorie aanmaken

# Beheer: groepsconfiguratiepaneel (GroupConfigurationPanel)
admin-groups-config-subtitle = Groepsconfiguratie
admin-groups-config-delete-tooltip = Groep verwijderen
admin-groups-config-close-tooltip = Paneel sluiten
admin-groups-config-source-microsoft = Microsoft Entra ID
admin-groups-config-managed-by = Beheerd door { $source }
admin-groups-config-last-synced = Laatst gesynchroniseerd { $date }
admin-groups-config-unmanage = Beheer ontkoppelen
admin-groups-config-unmanage-processing = Bezig...
admin-groups-config-sync-settings = Synchronisatie-instellingen
admin-groups-config-general = Algemene informatie
admin-groups-config-name-label = Naam
admin-groups-config-name-placeholder = Groepsnaam invoeren
admin-groups-config-description-label = Beschrijving
admin-groups-config-description-placeholder = Optionele beschrijving
admin-groups-config-color-label = Kleur
admin-groups-config-save-changes = Wijzigingen opslaan
admin-groups-config-members = Leden
admin-groups-config-no-members = Geen leden
admin-groups-config-devices = Activa
admin-groups-config-device-sn = SN: { $sn }
admin-groups-config-no-devices = Geen activa
admin-groups-config-included-in = Opgenomen in
admin-groups-config-included-groups = Opgenomen groepen
admin-groups-config-includes-hint = Leden van opgenomen groepen worden behandeld als leden van deze groep voor zichtbaarheid, toegang en toewijzing.
admin-groups-config-source-direct = Direct
admin-groups-config-source-via = via
admin-groups-config-source-also-via = ook via
admin-groups-config-section-assigned = Toegewezen
admin-groups-config-section-included-via = Opgenomen via groepen
admin-groups-config-section-not-assigned = Niet toegewezen
admin-groups-config-search-users = Gebruikers zoeken...
admin-groups-config-search-devices = Activa zoeken op naam, hostnaam, serienummer...
admin-groups-config-search-groups = Groepen zoeken...
admin-groups-config-no-users-found = Geen gebruikers gevonden
admin-groups-config-no-devices-found = Geen activa gevonden
admin-groups-config-no-groups-found = Geen groepen gevonden
admin-groups-config-synced-badge = Gesynchroniseerd
# TODO native-review nl-NL for the key below.
admin-groups-config-synced-intune-tooltip = Gesynchroniseerd vanaf Microsoft Entra ID
admin-groups-config-selected-count = { $count } geselecteerd
admin-groups-config-member-count = { $count ->
    [one] { $count } lid
   *[other] { $count } leden
    }
admin-groups-config-save-members = Leden opslaan
admin-groups-config-save-devices = Activa opslaan
admin-groups-config-save-includes = Opgenomen groepen opslaan
admin-groups-config-not-found = Groep niet gevonden
admin-groups-config-cancel = Annuleren
admin-groups-config-delete-title = Groep verwijderen
admin-groups-config-delete-confirm = Groep verwijderen
admin-groups-config-delete-prompt-prefix = Weet je zeker dat je de groep
admin-groups-config-delete-prompt-suffix = wilt verwijderen? Alle lidassociaties worden verwijderd, maar de gebruikers blijven bestaan.
admin-groups-config-unmanage-title = Groep losmaken van beheer?
admin-groups-config-unmanage-title-named = { $name } losmaken van beheer?
admin-groups-config-unmanage-message = De groep wordt niet langer gesynchroniseerd met Microsoft Entra ID. Handmatige bewerkingen worden toegestaan, maar de bestaande synchronisatiegeschiedenis blijft behouden.
admin-groups-config-error-invalid-id = Ongeldige groeps-ID
admin-groups-config-error-load = Kan groepsgegevens niet laden
admin-groups-config-error-name-required = Groepsnaam is verplicht
admin-groups-config-error-save = Kan groep niet opslaan
admin-groups-config-error-members = Kan leden niet bijwerken
admin-groups-config-error-devices = Bijwerken van activa mislukt
admin-groups-config-error-includes = Kan opgenomen groepen niet bijwerken
admin-groups-config-error-delete = Kan groep niet verwijderen
admin-groups-config-error-unmanage = Kan beheer niet ontkoppelen
admin-groups-config-success-updated = Groep bijgewerkt
admin-groups-config-success-members = Leden bijgewerkt
admin-groups-config-success-devices = Activa succesvol bijgewerkt
admin-groups-config-success-includes = Opgenomen groepen bijgewerkt
admin-groups-config-success-unmanage = Groep wordt nu lokaal beheerd

# Ticketstabel-onderdelen (TicketsTable, TicketRow, TicketPreviewPane)
views-tickets-table-select-all-aria = Selecteer alle zichtbare tickets
views-tickets-table-resize-handle-tooltip = Sleep om te wijzigen · dubbelklik om passend te maken
views-ticket-row-select-aria = Ticket #{ $id } selecteren
views-ticket-row-recurring-tooltip = Terugkerend ticket
views-ticket-row-sla-badge = SLA
# MT: pending native review (nl-NL)
views-ticket-row-spam-badge = Spam
# MT: pending native review (nl-NL)
views-ticket-row-spam-tooltip = Gemarkeerd als mogelijke spam door het mailfilter
# MT: pending native review (nl-NL)
ticket-spam-banner-text = Dit ticket is door het mailfilter gemarkeerd als mogelijke spam.
# MT: pending native review (nl-NL)
ticket-spam-not-spam = Geen spam
# MT: pending native review (nl-NL)
ticket-spam-delete = Verwijderen
# MACHINE TRANSLATION, pending native review
ticket-triage-banner-text = Deze aanvraag wacht op triage. Toewijzen of de status wijzigen haalt haar uit triage.
ticket-triage-mark-triaged = Markeren als getrieerd
views-ticket-row-sla-breached-tooltip = SLA overschreden
views-ticket-row-sla-breached = Overschreden
views-ticket-row-sla-paused = Gepauzeerd
views-ticket-row-sla-on-track = Op schema
views-ticket-row-cycle-tooltip = Hoort bij een cyclus
views-ticket-row-cycle-label = cyclus #{ $id }
views-ticket-row-no-due-date = Geen vervaldatum
views-ticket-row-kb-badge = KB
views-ticket-row-kb-gap-tooltip = Kennishiaat-signaal: { $signal }
views-ticket-row-devices-count = { $count ->
    [one] { $count } apparaat
   *[other] { $count } apparaten
    }

# Ticket-voorbeeldpaneel (TicketPreviewPane)
views-ticket-preview-aria = Ticketvoorbeeld
views-ticket-preview-empty-title = Geen ticket geselecteerd
views-ticket-preview-empty-prefix = Klik op een rij of navigeer met
views-ticket-preview-empty-suffix = voor een voorbeeld.
views-ticket-preview-open = Openen
# MACHINE TRANSLATION, pending native review
views-ticket-preview-triage = Triage
views-ticket-preview-status = Status
views-ticket-preview-priority = Prioriteit
views-ticket-preview-title-placeholder = Titel toevoegen…
views-ticket-preview-assignee-placeholder = Toewijzen aan…
views-ticket-preview-close-tooltip = Voorbeeld sluiten (Esc)
views-ticket-preview-close-aria = Voorbeeld sluiten
views-ticket-preview-kb-gap = KB-hiaat
views-ticket-preview-recurring = Terugkerend
views-ticket-preview-properties = Eigenschappen
views-ticket-preview-assignee = Toegewezen aan
views-ticket-preview-requester = Aanvrager
views-ticket-preview-due-date = Vervaldatum
views-ticket-preview-not-set = Niet ingesteld
views-ticket-preview-cycle = Cyclus
views-ticket-preview-cycle-label = Cyclus #{ $id }
views-ticket-preview-category = Categorie
views-ticket-preview-sla = SLA
# MACHINE TRANSLATION, pending native review
views-ticket-preview-sla-response = Reactie
views-ticket-preview-sla-resolution = Oplossing
views-ticket-preview-activity = Activiteit
views-ticket-preview-last-activity = Laatste activiteit
views-ticket-preview-created = Aangemaakt
views-ticket-preview-affected-devices = Betrokken activa
views-ticket-preview-more-devices = { $count ->
    [one] +{ $count } meer
   *[other] +{ $count } meer
    }
views-ticket-preview-view-full = Beschrijving, opmerkingen en activa bekijken

# Ticket-heatmap (TicketHeatmap)
# Afgerond werk: de kaart telt alleen afgeronde tickets, van de gekozen persoon (machine, nog na te kijken door moedertaalspreker).
ticket-heatmap-scope-label = Werk tonen van
ticket-heatmap-scope-mine = Mij
ticket-heatmap-scope-everyone = Iedereen
ticket-heatmap-day-done = { $count ->
    [0] { $date }: geen taken afgerond
    [one] { $date }: 1 taak afgerond
   *[other] { $date }: { $count } taken afgerond
    }
ticket-heatmap-days-with-activity = { $count ->
    [one] { $count } dag met afgerond werk
   *[other] { $count } dagen met afgerond werk
    }
dashboard-widget-activity-heatmap-title = Afgerond werk
dashboard-widget-activity-heatmap-description = Een jaar aan afgeronde taken, elk op de dag dat die klaar was.
dashboard-widget-activity-heatmap-prop-title = Afgerond werk
ticket-heatmap-day-sun = Zo
ticket-heatmap-day-mon = Ma
ticket-heatmap-day-tue = Di
ticket-heatmap-day-wed = Wo
ticket-heatmap-day-thu = Do
ticket-heatmap-day-fri = Vr
ticket-heatmap-day-sat = Za
ticket-heatmap-legend-less = Minder
ticket-heatmap-legend-more = Meer

# Weergaven: filter toevoegen-menu (AddFilterMenu)
views-add-filter-trigger = Filter toevoegen
views-add-filter-back-tooltip = Terug (Backspace)
# MACHINE TRANSLATION, pending native review
views-add-filter-search-title-placeholder = Zoek op titel, nummer of aanvrager…
views-add-filter-no-matches = Geen overeenkomstige waarden
views-add-filter-facet-title = Titel
views-add-filter-facet-status = Status
views-add-filter-facet-priority = Prioriteit
views-add-filter-facet-assignee = Toegewezen aan
# MACHINE TRANSLATION, pending native review
views-add-filter-facet-requester = Aanvrager
views-add-filter-facet-sla = SLA
views-add-filter-facet-cycle = Cyclus

# Weergaven: filterwaardenlijst (FilterValueList)
views-filter-value-search-placeholder = Zoeken…
views-filter-value-no-matches = Geen resultaten
views-filter-value-no-options = Geen opties
views-filter-value-clear = Wissen

# Weergaven: weergavemenu (DisplayMenu)
views-display-menu-trigger = Weergave
views-display-menu-trigger-tooltip = Weergaveopties
views-display-menu-grouping = Groepering
views-display-menu-density = Dichtheid
views-display-menu-density-aria = Rijdichtheid
views-display-menu-density-compact = Compact
views-display-menu-density-cosy = Knus
views-display-menu-density-comfortable = Comfortabel
views-display-menu-group-none = Geen
views-display-menu-group-status = Status
views-display-menu-group-priority = Prioriteit
views-display-menu-group-assignee = Toegewezen aan
views-display-menu-group-sla = SLA
views-display-menu-group-cycle = Cyclus
views-display-menu-properties = Eigenschappen
views-display-menu-column-ticket-id = Ticket-nr.
views-display-menu-reset = Kolommen resetten
views-display-menu-reset-tooltip = Standaardvolgorde, breedte en zichtbaarheid van kolommen herstellen
views-display-menu-save-to-view = Opslaan in weergave

# Weergaven: tabbalken
views-tab-bar-aria = Weergave
views-project-tab-aria = Projectweergave
views-project-tab-board = Bord
views-project-tab-gantt = Gantt
views-project-tab-cycles = Cycli

# Weergaven: editor voor opgeslagen weergave (SavedViewEditorModal)
views-saved-editor-title = Weergave bewerken
views-save-as-title = Save view as
views-save-as-name-label = Name
views-save-as-save = Save
views-save-as-saving = Saving
views-save-as-cancel = Cancel
views-save-trigger = Save view as
views-save-default-suffix = (copy)
views-save-as-success = Saved view "{ $name }"
views-save-as-error = Could not save view
views-saved-editor-rename-error = Could not rename view
views-saved-editor-delete-error = Could not delete view
views-asset-switcher-placeholder = Asset views
views-user-switcher-placeholder = User views
views-saved-editor-name-label = Naam
views-saved-editor-delete = Weergave verwijderen
views-saved-editor-cancel = Annuleren
views-saved-editor-save = Opslaan
views-saved-editor-saving = Opslaan
views-saved-editor-confirm-title = Weergave verwijderen?
views-saved-editor-confirm-message = "{ $name }" verwijderen? Deze actie is onomkeerbaar, maak de weergave opnieuw aan als je hem nog nodig hebt.

# Weergaven: filterpil (FilterPill)
views-filter-pill-remove-tooltip = Filter { $label } verwijderen
views-filter-pill-search-title-placeholder = Titel zoeken…

# Weergaven: weergaveschakelaar (ViewSwitcher)
views-view-switcher-placeholder = Weergave
views-view-switcher-edit-view = Weergave bewerken…

# Dashboard: widget toegewezen tickets (UserAssignedTickets)
user-assigned-tickets-title-assigned = Toegewezen tickets
user-assigned-tickets-title-requested = Aangevraagde tickets
user-assigned-tickets-empty-title-assigned = Geen toegewezen tickets
user-assigned-tickets-empty-title-requested = Geen aangevraagde tickets
user-assigned-tickets-empty-current = Je bent helemaal bij!
user-assigned-tickets-error-assigned = Kan toegewezen tickets niet laden
user-assigned-tickets-error-requested = Kan aangevraagde tickets niet laden
user-assigned-tickets-status-active = Actief
user-assigned-tickets-status-active-desc = Open + In behandeling
user-assigned-tickets-status-open = Open
user-assigned-tickets-status-in-progress = In behandeling
user-assigned-tickets-status-closed = Afgesloten
user-assigned-tickets-status-all = Alle
user-assigned-tickets-status-all-desc = Elke status
user-assigned-tickets-status-filter-aria = Statusfilter { $title }
user-assigned-tickets-sort-priority = Prioriteit
user-assigned-tickets-sort-priority-desc = Prioriteit, daarna recent
user-assigned-tickets-sort-recent = Recent
user-assigned-tickets-sort-recent-desc = Recent gewijzigd
user-assigned-tickets-sort-oldest = Oudste
user-assigned-tickets-sort-oldest-desc = Oudste eerst, voor triage
user-assigned-tickets-filter-high-priority = Alleen hoge prioriteit
user-assigned-tickets-filter-new-activity = Alleen nieuwe activiteit

# Dashboard: widget recente tickets (RecentTickets)
recent-tickets-empty = Geen recente tickets
recent-tickets-context-open-new-tab = Openen in nieuw tabblad
recent-tickets-context-copy-link = Link kopiëren
recent-tickets-context-remove = Verwijderen uit recent
# Machine-translated, pending native review.
recent-tickets-context-clear-done = Voltooid en geannuleerd wissen ({ $count })

# Plugin admin: lifecycle state pills (PluginStateBadge)
plugin-state-active = Actief
plugin-state-disabled = Uitgeschakeld
plugin-state-quarantined = In quarantaine
plugin-state-uninstalled = Verwijderd
# MACHINE TRANSLATION, pending native review
plugin-state-awaiting-consent = Wacht op goedkeuring

# Plugin admin: trust tier pills (PluginTrustBadge)
plugin-trust-official = Officieel
plugin-trust-verified = Geverifieerd
plugin-trust-community = Community
plugin-trust-local = Lokaal

# Plugin admin: row card (PluginCard)
plugin-card-installed-on = Geïnstalleerd { $date }
plugin-card-permissions = { $count ->
    [one] { $count } machtiging
   *[other] { $count } machtigingen
  }
plugin-card-sr-plugin-name = Pluginnaam
plugin-card-sr-installed = Geïnstalleerd
plugin-card-sr-permission-count = Aantal machtigingen

# Plugin admin: detail view (PluginDetailView)
plugin-detail-back = Terug naar plugins
plugin-detail-loading = Plugin laden...
plugin-detail-loading-settings = Instellingen laden...
plugin-detail-lifecycle-heading = Levenscyclus
plugin-detail-settings-heading = Instellingen
# machine, door een moedertaalspreker te controleren
plugin-detail-integration-page-heading = Configuratie
# machine, door een moedertaalspreker te controleren
plugin-modal-title = Plug-in
# Host-drawn plugin dialogs (PluginDialogHost). { $plugin } is the plugin's name.
plugin-dialog-attribution = Van de plug-in { $plugin }
plugin-dialog-pick-user-title = { $plugin } vraagt u een gebruiker te kiezen
plugin-dialog-pick-asset-title = { $plugin } vraagt u een activum te kiezen
plugin-dialog-pick-ticket-title = { $plugin } vraagt u een ticket te kiezen
plugin-dialog-pick-date-title = { $plugin } vraagt u een datum te kiezen
plugin-dialog-date-label = Datum
plugin-dialog-choose = Kiezen
# MACHINE TRANSLATION, pending native review
plugin-dialog-open-link-title = { $plugin } wil een link openen
# MACHINE TRANSLATION, pending native review
plugin-dialog-open-link-message = Er wordt een pagina op { $host } geopend in een nieuw tabblad.
# MACHINE TRANSLATION, pending native review
plugin-dialog-open-link-open = Openen
plugin-detail-metadata-heading = Metadata
plugin-detail-metadata-source = Bron
plugin-detail-metadata-permissions = Machtigingen
plugin-detail-metadata-permissions-count = { $count ->
    [one] { $count } gedeclareerd
   *[other] { $count } gedeclareerd
  }
plugin-detail-metadata-repository = Repository
plugin-detail-required-aria = verplicht
plugin-detail-secret-configured = Geconfigureerd
plugin-detail-secret-update = Bijwerken
plugin-detail-secret-cancel = Annuleren
plugin-detail-secret-placeholder = Waarde invoeren
plugin-detail-secret-placeholder-new = Nieuwe waarde invoeren
plugin-detail-boolean-enabled = Ingeschakeld
plugin-detail-action-enable = Inschakelen
plugin-detail-action-disable = Uitschakelen
plugin-detail-action-uninstall = Verwijderen
plugin-detail-action-discard = Verwerpen
plugin-detail-action-save = Wijzigingen opslaan
plugin-detail-action-saving = Opslaan...
plugin-detail-status-missing-required = { $count ->
    [one] { $count } verplicht veld ontbreekt
   *[other] { $count } verplichte velden ontbreken
  }
plugin-detail-status-unsaved = { $count ->
    [one] { $count } niet-opgeslagen wijziging
   *[other] { $count } niet-opgeslagen wijzigingen
  }
plugin-detail-status-all-saved = Alle wijzigingen opgeslagen
plugin-detail-toast-saved = { $count ->
    [one] Instelling opgeslagen
   *[other] Instellingen opgeslagen
  }
plugin-detail-toast-enabled = Plugin ingeschakeld
plugin-detail-toast-disabled = Plugin uitgeschakeld
plugin-detail-error-load = Plugin laden mislukt
plugin-detail-error-save = Instellingen opslaan mislukt. Probeer het opnieuw.
plugin-detail-error-toggle = Plugin schakelen mislukt
plugin-detail-error-uninstall = Plugin verwijderen mislukt
plugin-detail-uninstall-title = Plugin verwijderen
plugin-detail-uninstall-prompt-prefix = Verwijderen
plugin-detail-uninstall-prompt-mid = ? Het
plugin-detail-uninstall-prompt-suffix = -beleid van de plugin bepaalt of de gegevens behouden of verwijderd worden.
plugin-detail-uninstall-cancel = Annuleren
plugin-detail-uninstall-confirm = Verwijderen

# Plugin admin: sideload view (PluginSideloadView)
plugin-sideload-back = Terug naar plugins
plugin-sideload-title = Ondertekende zip handmatig laden
plugin-sideload-intro-prefix = Voor plugins die nog niet in het register staan. Het bundel moet ondertekend zijn door een geregistreerde uitgever of door de lokale ondertekensleutel van deze instantie; niet-ondertekende uploads worden geweigerd. Op zoek naar een officiële plugin? Bekijk eerst het
plugin-sideload-intro-link = register
plugin-sideload-intro-suffix = .
plugin-sideload-dropzone-aria = Kies pluginzipbestand
plugin-sideload-choose-different = Kies een ander bestand
plugin-sideload-drop-here = Sleep hier je pluginzip
plugin-sideload-or-browse = of klik om te bladeren
plugin-sideload-warning-title = Laad alleen plugins van bronnen die je vertrouwt.
plugin-sideload-warning-prefix = Een handtekening bevestigt dat het bundel na ondertekening niet is gewijzigd, maar staat niet in voor de bedoelingen van de uitgever. Een geïnstalleerde plugin draait in de beheerinterface met toegang tot je sessie. Geef de voorkeur aan het
plugin-sideload-warning-link = register
plugin-sideload-warning-suffix = voor gecontroleerde uitgevers, en controleer de broncode van alles wat je handmatig laadt.
plugin-sideload-cancel = Annuleren
plugin-sideload-install = Plugin installeren
plugin-sideload-installing = Installeren...
plugin-sideload-error-not-zip = Selecteer een .zip-bestand
plugin-sideload-error-too-large = Bestand moet kleiner zijn dan 2 MB
plugin-sideload-error-install-failed = Plugin installeren mislukt
# Gast- en publieke weergaven (GuestTicketSubmitView,
# PublicDocsView, PublicDocView, HelpView, PublicLayout,
# FeatureDisabledNotice). Tekst voor niet-aangemelde bezoekers.

# Gedeeld: melding uitgeschakelde functie en publieke layout
feature-disabled-sign-in = Inloggen
public-layout-home-aria = { $appName } home
public-layout-logo-aria = { $appName }-logo
public-layout-nav-aria = Publieke navigatie
public-layout-docs-link = Documentatie
public-layout-help-link = Hulp

# Ticket indienen als gast
guest-submit-disabled-title = Ticket indienen is niet beschikbaar
guest-submit-disabled-message = Tickets indienen als gast is momenteel uitgeschakeld. Log in als je een account hebt.
guest-submit-verify-title = Controleer je inbox
# MACHINE TRANSLATION, pending native review
guest-submit-verify-next-prefix = Kijk in je e-mail op
guest-submit-verify-next-suffix = voor de volgende stap.
guest-submit-verify-spam-hint = Niet ontvangen? Controleer je spam en probeer het over een paar minuten opnieuw.
guest-submit-another = Nog een ticket indienen
# MACHINE TRANSLATION, pending native review
guest-submit-received-title = Bedankt voor je aanvraag
guest-submit-received-message = We nemen per e-mail contact met je op.
guest-submit-have-account-hint = Heb je al een account bij ons? Log dan in en dien je aanvraag daar in.
guest-submit-answer-verify = Kijk in je e-mail voor de volgende stap.
guest-submit-another-short = Nog een indienen
guest-submit-heading = Ticket indienen
guest-submit-tagline = We nemen per e-mail contact op.
guest-submit-honeypot-label = Website
guest-submit-field-name = Je naam
guest-submit-field-name-placeholder = Jan Jansen
guest-submit-field-email = E-mailadres
guest-submit-field-email-placeholder = jij@voorbeeld.nl
guest-submit-field-title = Onderwerp
guest-submit-field-title-placeholder = Een korte samenvatting van wat je nodig hebt
guest-submit-field-description = Omschrijving
guest-submit-field-description-placeholder = Vertel ons wat er aan de hand is en hoe we kunnen helpen.
guest-submit-description-counter = { $count } / 10000
guest-submit-privacy-note = We gebruiken je e-mailadres alleen om op deze aanvraag te reageren. Niets wat je hier verstuurt wordt openbaar gemaakt.
guest-submit-title-counter = { $count } / { $max }
guest-submit-attachments-label = Bijlagen
guest-submit-attachments-optional = (optioneel)
guest-submit-attachments-counter = { $count } / { $max }
guest-submit-attachments-uploading = Uploaden...
guest-submit-attachments-pick = Klik om een bestand toe te voegen
guest-submit-attachments-hint = Afbeeldingen, PDF of tekst. Maximaal { $size } MB per stuk.
guest-submit-attachments-remove-aria = { $name } verwijderen
guest-submit-submitting = Versturen...
guest-submit-submit = Ticket indienen
guest-submit-have-account = Heb je al een account?
guest-submit-sign-in = Inloggen
guest-submit-error-name = Vul je naam in.
guest-submit-error-email = Vul een geldig e-mailadres in.
guest-submit-error-title = Vul een onderwerp in.
guest-submit-error-title-short = Voeg nog een paar woorden toe zodat we weten waar het over gaat.
guest-submit-error-description = Beschrijf het probleem.
guest-submit-error-uploads-pending = Wacht tot het uploaden van bestanden klaar is.
guest-submit-error-rate-limited = Te veel inzendingen vanuit je netwerk. Probeer het later opnieuw.
guest-submit-error-disabled = Tickets indienen is uitgeschakeld.
guest-submit-error-generic = Indienen van het ticket is mislukt. Probeer het opnieuw.
guest-submit-error-network = Netwerkfout. Probeer het opnieuw.
guest-submit-attach-error-max = Maximaal { $max } bijlagen.
guest-submit-attach-error-too-large = { $name } is groter dan { $size } MB.
guest-submit-attach-error-rate-limited = Te veel uploads vanuit je netwerk. Probeer het later opnieuw.
guest-submit-attach-error-too-large-server = { $name } is te groot.
guest-submit-attach-error-disabled = Bijlagen worden op dit moment niet geaccepteerd.
guest-submit-attach-error-generic = Upload mislukt. Probeer het opnieuw.
guest-submit-attach-error-network = Netwerkfout bij het uploaden van het bestand.
guest-submit-size-bytes = { $bytes } B
guest-submit-size-kb = { $value } kB
guest-submit-size-mb = { $value } MB

# Lijst met publieke documentatie
public-docs-loading-aria = Documentatie laden
public-docs-disabled-title = Documentatie is niet beschikbaar
public-docs-disabled-message = Publieke documentatie is momenteel uitgeschakeld.
public-docs-heading = Documentatie
public-docs-tagline = Bekijk hulpartikelen en handleidingen.
public-docs-search-placeholder = Documentatie doorzoeken...
public-docs-search-aria = Documentatie doorzoeken
public-docs-no-results = Geen artikelen gevonden voor je zoekopdracht.
public-docs-empty = Er is nog geen documentatie beschikbaar.
public-docs-updated = Bijgewerkt { $date }

# Detail van publiek artikel
public-doc-loading-aria = Artikel laden
public-doc-back = Alle documenten
public-doc-last-updated = Laatst bijgewerkt op { $date }
public-doc-rich-text-prefix = Deze pagina kan hier niet worden weergegeven.
public-doc-rich-text-link = Meld je aan
public-doc-rich-text-suffix = { " " }om haar te lezen.
public-doc-empty = Deze pagina heeft nog geen inhoud.
public-doc-not-found-title = Document niet gevonden
public-doc-not-found-message = Het is mogelijk verplaatst of privé gemaakt.
public-doc-back-to-docs = Terug naar documenten

# Hulppagina
help-disabled-title = Hulppagina is niet beschikbaar
help-disabled-message = De zelfbediening-hulppagina is momenteel uitgeschakeld.
help-heading = Waarmee kunnen we helpen?
help-tagline = Hier zijn een paar dingen die je zonder account kunt doen.
help-card-submit-title = Ticket indienen
help-card-submit-desc = Meld een probleem en we nemen per e-mail contact op.
help-card-docs-title = Documentatie bekijken
help-card-docs-desc = Publieke artikelen, handleidingen en how-tos.
help-card-reset-title = Wachtwoord opnieuw instellen
help-card-reset-desc = Geen toegang meer tot je account? Begin hier.
help-card-signin-title = Inloggen
help-card-signin-desc = Heb je al een account?
help-card-signin-desc-portal = Bekijk je verzoeken. We mailen je een inloglink.

# Settings: appearance pane (AppearanceSettings).
settings-appearance-title = Weergave
settings-appearance-theme-heading = Thema
settings-appearance-theme-description = Kies je voorkeurskleurenschema
settings-appearance-device-local-label = Thema alleen voor dit apparaat
settings-appearance-device-local-description = Synchroniseer het thema niet tussen apparaten (gebruik bijvoorbeeld het E-Paper-thema op je tablet en houd de donkere modus op je laptop)
settings-appearance-section-automatic = Automatisch
settings-appearance-section-light = Lichte thema's
settings-appearance-section-dark = Donkere thema's
settings-appearance-red-horizon-easter-egg = Waarom zou je ze dit aandoen 😭
settings-appearance-accessibility-heading = Toegankelijkheid
settings-appearance-accessibility-description = Verbeter de leesbaarheid en het visuele onderscheid
settings-appearance-colorblind-label = Kleurenblindvriendelijke modus
settings-appearance-colorblind-description-monochrome = Altijd ingeschakeld voor monochromatische thema's zoals E-Paper en Red Horizon
settings-appearance-colorblind-description-default = Gebruik onderscheidende vormen voor statusindicatoren in plaats van alleen op kleur te vertrouwen
settings-appearance-theme-changed = Thema gewijzigd naar { $name }
settings-appearance-theme-changed-device-only = Thema gewijzigd naar { $name } (alleen op dit apparaat)
settings-appearance-theme-save-failed = Kan themavoorkeur niet opslaan
settings-appearance-colorblind-toggled = Kleurenblindvriendelijke modus { $state ->
    [enabled] ingeschakeld
   *[disabled] uitgeschakeld
}
settings-appearance-device-local-toggled = Thema alleen voor dit apparaat { $state ->
    [enabled] ingeschakeld
   *[disabled] uitgeschakeld
}
settings-appearance-system-theme-name = Systeem

# Settings: ThemeCard.
settings-appearance-card-system-name = Systeem

# Settings: security pane (SecuritySettings).
settings-security-title = Wachtwoord
settings-security-label-current = Huidig wachtwoord
settings-security-label-new = Nieuw wachtwoord
settings-security-label-confirm = Bevestig nieuw wachtwoord
settings-security-placeholder-current = Voer je huidige wachtwoord in
settings-security-placeholder-new = Voer je nieuwe wachtwoord in
settings-security-placeholder-confirm = Bevestig je nieuwe wachtwoord
settings-security-placeholder-admin-new = Voer nieuw wachtwoord in
settings-security-placeholder-admin-confirm = Bevestig nieuw wachtwoord
settings-security-hint-length = Het wachtwoord moet minimaal 8 tekens lang zijn
settings-security-error-mismatch = Wachtwoorden komen niet overeen
settings-security-submit-change = Wachtwoord wijzigen
settings-security-submit-reset = Wachtwoord opnieuw instellen
settings-security-error-form-invalid = Vul alle velden correct in
settings-security-success-changed = Wachtwoord succesvol gewijzigd
settings-security-error-change-failed = Wachtwoord wijzigen mislukt. Controleer je huidige wachtwoord.
settings-security-success-reset = Wachtwoord opnieuw ingesteld voor deze gebruiker
settings-security-error-reset-failed = Wachtwoord opnieuw instellen mislukt

# OAuth callback view + card.
auth-callback-loading-default = Aanmelding voltooien...
auth-callback-loading-subtitle = Even geduld terwijl we de authenticatie voltooien

# Dashboard-widgets
dashboard-widget-shell-action-view-all = Alles tonen
dashboard-widget-shell-empty-title-default = Nog niets om te tonen.
# DRAFT
dashboard-widget-shell-empty-never-had-data-title = Nog niets om te tonen.
dashboard-widget-shell-empty-never-had-data-description = Nieuwe activiteit verschijnt vanzelf.
dashboard-widget-shell-empty-filtered-title = Geen resultaten.
dashboard-widget-shell-empty-filtered-description = Versoepel het filter om meer te zien.
dashboard-widget-shell-empty-unconfigured-title = Nog niet ingesteld.
dashboard-widget-shell-empty-unconfigured-description = Een beheerder stelt dit één keer in en de widget vult zich vanzelf.
dashboard-widget-shell-empty-cta-default = Instellen
dashboard-widget-shell-drag-label = { $title } verslepen
dashboard-widget-shell-size-group-label = Grootte van { $title }
dashboard-widget-shell-size-option-title = Grootte { $size } van 3
dashboard-widget-shell-hide-label = { $title } verbergen
dashboard-widget-shell-loading-label = { $title } wordt geladen

dashboard-edit-bar-editing = Dashboard bewerken
# MACHINE TRANSLATION, pending native review
dashboard-edit-bar-unsaved = Niet-opgeslagen wijzigingen
dashboard-edit-bar-add-widget = Widget toevoegen
dashboard-edit-bar-reset = Herstellen
dashboard-edit-bar-done = Klaar
# MACHINE TRANSLATION, pending native review
dashboard-edit-bar-close = Sluiten
dashboard-edit-bar-discard = Verwerpen
dashboard-edit-bar-undo = Ongedaan maken
dashboard-edit-bar-redo = Opnieuw uitvoeren
dashboard-edit-bar-undo-tooltip = Laatste wijziging ongedaan maken (Cmd-Z)
dashboard-edit-bar-redo-tooltip = Opnieuw uitvoeren (Cmd-Shift-Z)
dashboard-edit-bar-reset-confirm-title = Dashboardindeling herstellen?
dashboard-edit-bar-reset-confirm-message = Je aangepaste indeling wordt vervangen door de standaardindeling voor jouw rol.
dashboard-edit-bar-reset-confirm-label = Herstellen
# Bevestiging bij verlaten met niet-opgeslagen wijzigingen (machinevertaling, na te lezen door moedertaalspreker).
dashboard-leave-confirm-title = Dashboardwijzigingen verwerpen?
dashboard-leave-confirm-message = Je hebt niet-opgeslagen wijzigingen in je dashboardindeling. Toch verlaten?
dashboard-leave-confirm-label = Verwerpen
# MACHINE TRANSLATION, pending native review
dashboard-edit-bar-save-error-title = Dashboard kon niet worden opgeslagen
dashboard-edit-bar-save-error-message = Uw wijzigingen zijn nog aanwezig. Probeer het opnieuw of controleer uw verbinding.

dashboard-add-widget-title = Widget toevoegen
dashboard-add-widget-all-added = Alle beschikbare widgets staan al op je dashboard.
# MACHINE TRANSLATION, pending native review
dashboard-add-widget-tab-system = Systeemwidgets
dashboard-add-widget-tab-saved-views = Uw opgeslagen weergaven
# machine, door een moedertaalspreker te controleren
dashboard-add-widget-tab-plugins = Plug-ins
# MACHINE TRANSLATION, pending native review
dashboard-add-widget-saved-views-loading = Opgeslagen weergaven laden...
dashboard-add-widget-saved-views-empty = Nog geen opgeslagen weergaven met een grafiek. Maak er een vanuit de ticketlijst om deze hier vast te zetten.
dashboard-widget-saved-view-title = Opgeslagen weergave
dashboard-widget-saved-view-description = Een opgeslagen weergave met grafiek, vastgezet op uw dashboard.
dashboard-widget-plugin-title = Plug-inwidget
dashboard-widget-plugin-description = Een widget van een geïnstalleerde plug-in.
dashboard-widget-plugin-unavailable = Deze plug-in is niet meer beschikbaar.
# MACHINE TRANSLATION, pending native review
dashboard-saved-view-loading-title = Opgeslagen weergave
dashboard-saved-view-error = Laden van opgeslagen weergave mislukt.
dashboard-saved-view-placeholder = De grafiekweergave volgt in een latere versie.
dashboard-saved-view-misconfigured = De grafiekconfiguratie van deze weergave mist verplichte velden.
dashboard-kpi-error = KPI niet beschikbaar
dashboard-line-chart-loading = Laden...
dashboard-line-chart-error = Grafiek niet beschikbaar
dashboard-line-chart-empty = Geen gegevens in deze periode
dashboard-line-chart-aria-label = Dagelijkse tijdreeks
dashboard-bar-uncategorised = Zonder categorie
dashboard-bar-unassigned = Niet toegewezen
dashboard-saved-view-viz-label-list = Lijst
dashboard-saved-view-viz-label-line = Lijngrafiek
dashboard-saved-view-viz-label-heatmap = Heatmap
dashboard-saved-view-viz-label-leaderboard = Ranglijst
dashboard-saved-view-viz-label-table = Tabel

dashboard-staff-queue-title = Wachtrij
dashboard-staff-queue-configure-aria = Wachtrijstatistieken configureren
dashboard-staff-queue-configure-title = Statistieken configureren
dashboard-staff-queue-error = Kan wachtrijstatistieken niet laden
dashboard-staff-queue-metric-unassigned-label = Niet toegewezen
dashboard-staff-queue-metric-unassigned-desc = Open, zonder behandelaar
dashboard-staff-queue-metric-all-label = Alle tickets
dashboard-staff-queue-metric-all-desc = Alle statussen
dashboard-staff-queue-metric-open-label = Open
dashboard-staff-queue-metric-open-desc = Status: open
dashboard-staff-queue-metric-in-progress-label = In behandeling
dashboard-staff-queue-metric-in-progress-desc = Wordt nu opgepakt
dashboard-staff-queue-metric-high-priority-label = Hoge prioriteit
dashboard-staff-queue-metric-high-priority-desc = Hoge prioriteit, nog open
dashboard-staff-queue-metric-closed-today-label = Vandaag gesloten
dashboard-staff-queue-metric-closed-today-desc = Gesloten in de laatste 24 uur

dashboard-staff-yours-title = Van jou
dashboard-staff-yours-error = Kan tellingen niet laden
dashboard-staff-yours-assigned = Toegewezen
dashboard-staff-yours-open = Open
dashboard-staff-yours-in-progress = In behandeling
dashboard-staff-yours-closed = Gesloten

dashboard-user-summary-title = Overzicht
dashboard-user-summary-error = Kan overzicht niet laden
dashboard-user-summary-requests = Aanvragen
dashboard-user-summary-open = Open
dashboard-user-summary-in-progress = In behandeling
dashboard-user-summary-resolved = Opgelost

dashboard-queue-metrics-picker-title = Wachtrijstatistieken configureren
dashboard-queue-metrics-picker-hint = Kies maximaal { $max } statistieken voor de wachtrijkaart.
dashboard-queue-metrics-picker-count = ({ $count } / { $max } gekozen)
dashboard-queue-metrics-picker-toggle-aria = { $label } omschakelen
dashboard-queue-metrics-picker-cancel = Annuleren
dashboard-queue-metrics-picker-save = Opslaan

dashboard-knowledge-gaps-title = Kennislacunes
dashboard-knowledge-gaps-title-with-count = Kennislacunes ({ $count })
dashboard-knowledge-gaps-action = Wachtrij bekijken
dashboard-knowledge-gaps-error = Kan lacunes niet laden
dashboard-knowledge-gaps-empty-title = Geen openstaande lacunes
dashboard-knowledge-gaps-empty-description = Tickets die zijn gemarkeerd voor documentatie verschijnen hier.
dashboard-knowledge-gaps-impact-tickets = { $count } tickets
dashboard-knowledge-gaps-impact-searches = { $count } zoekopdrachten
dashboard-knowledge-gaps-impact-tooltip-tickets = { $count } tickets die vraag naar dit document tonen
dashboard-knowledge-gaps-impact-tooltip-searches = { $count } zoekopdrachten die vraag naar dit document tonen

dashboard-channel-health-title = Kanaalstatus
dashboard-channel-health-action = Beheren
dashboard-channel-health-error = Kan kanalen niet laden
dashboard-channel-health-empty-title = Geen kanalen geconfigureerd
dashboard-channel-health-empty-description = Voeg een e-mailkanaal toe om tickets binnen te halen.
dashboard-channel-health-status-disabled = Uitgeschakeld
dashboard-channel-health-status-error = Fout
dashboard-channel-health-status-healthy = In orde
dashboard-channel-health-polled = opgehaald { $time }
dashboard-channel-health-never-polled = nog niet opgehaald

dashboard-my-assets-title = Mijn activa
dashboard-my-assets-error = Activa konden niet worden geladen
dashboard-my-assets-empty-title = Geen activa toegewezen
dashboard-my-assets-empty-description = Activa die aan je account zijn gekoppeld, verschijnen hier.
dashboard-my-assets-unknown-model = Onbekend model

dashboard-recently-viewed-title = Recent bekeken
dashboard-recently-viewed-error = Kan recent bekeken niet laden
dashboard-recently-viewed-empty-title = Nog niets om te tonen
dashboard-recently-viewed-empty-description = Tickets die je opent, verschijnen hier.

dashboard-starred-docs-title = Favoriete documenten
dashboard-starred-docs-error = Kan favoriete documenten niet laden
dashboard-starred-docs-empty-title = Geen favoriete pagina's
dashboard-starred-docs-empty-description = Markeer een document met een ster om het bij de hand te houden.

dashboard-unassigned-queue-title = Niet-toegewezen wachtrij
dashboard-unassigned-queue-error = Kan wachtrij niet laden
dashboard-unassigned-queue-empty-title = Lege inbox
dashboard-unassigned-queue-empty-description = Niets staat in de wachtrij.

# Basis-UI-laag
ui-site-header-untitled-ticket = Ticket zonder titel
ui-site-header-untitled = Zonder titel
ui-site-header-unknown-device = Onbekend apparaat
ui-site-header-ticket-title-placeholder = Tickettitel invoeren...
# Koptekst asset-titel (machine, na te kijken door moedertaalspreker).
ui-site-header-untitled-asset = Naamloos asset
ui-site-header-asset-title-placeholder = Assetnaam invoeren...
ui-site-header-document-title-placeholder = Documenttitel invoeren...
ui-site-header-create-aria = { $action } aanmaken
ui-site-header-inbox-tooltip = Postvak
ui-site-header-inbox-aria = Postvak openen
ui-user-selection-modal-title = Gebruiker toewijzen
ui-user-selection-modal-search-placeholder = Zoek op naam of e-mail...
ui-user-selection-modal-unassign = Gebruiker ontkoppelen
ui-user-selection-modal-error = Gebruikers laden mislukt
ui-user-selection-modal-empty-no-match = Geen gebruikers gevonden
ui-user-selection-modal-empty-no-users = Geen gebruikers beschikbaar
ui-user-selection-modal-role-admin = Beheerder
ui-user-selection-modal-role-technician = Agent
ui-user-selection-modal-role-user = Gebruiker
ui-user-card-role-admin = Beheerder
ui-user-card-role-technician = Agent
ui-user-card-role-user = Gebruiker
ui-quick-tooltip-unassigned = Niet toegewezen
ui-quick-tooltip-status-label = Status:
ui-quick-tooltip-requester-label = Aanvrager:
ui-quick-tooltip-assignee-label = Toegewezen aan:
ui-presence-stack-fallback-name = Iemand
ui-presence-stack-aria =
    { $count ->
        [one] { $count } persoon bekijkt
       *[other] { $count } personen bekijken
    }
ui-presence-stack-overflow-title =
    { $count ->
        [one] { $count } andere bekijkt
       *[other] { $count } anderen bekijken
    }
ui-status-badge-status-open = open
ui-status-badge-status-in-progress = in behandeling
ui-status-badge-status-closed = gesloten
ui-status-badge-priority-low = laag
ui-status-badge-priority-medium = gemiddeld
ui-status-badge-priority-high = hoog
ui-status-badge-priority-low-full = lage prioriteit
ui-status-badge-priority-medium-full = gemiddelde prioriteit
ui-status-badge-priority-high-full = hoge prioriteit
ui-heatmap-tooltip-more = ...en nog { $count ->
        [one] { $count } meer
       *[other] { $count } meer
    }
ui-device-groups-title = Directorygroepen
ui-header-title-placeholder = Titel invoeren...

# Search + ticket remnants
search-global-filter-documentation = Documentatie
search-global-filter-tickets = Tickets
search-global-filter-devices = Activa
search-global-filter-users = Gebruikers
search-global-filter-projects = Projecten
search-global-scope-heading = Zoeken in
search-global-scope-row = Zoeken in { $type }
search-global-hint-scope = Filteren
search-global-group-scope-title = Alleen zoeken in { $type }
search-global-group-scope-hint = alles bekijken
search-global-placeholder = Zoek tickets, documenten, activa, gebruikers
search-global-placeholder-filtered = Zoek in { $filter }
search-global-aria-label = Zoeken
search-global-prompt-title = Doorzoek je helpdesk
search-global-prompt-subtitle = Vind tickets, documentatie, activa en meer
search-global-empty-prefix = Geen resultaten voor
search-global-empty-hint = Probeer andere zoektermen of controleer de spelling
search-global-hint-navigate = Navigeren
search-global-hint-open = Openen
search-global-hint-close = Sluiten
search-global-results-count =
    { $count ->
        [one] { $count } resultaat
       *[other] { $count } resultaten
    }
search-global-results-took = { $ms } ms
search-global-sort-label = Resultaten sorteren
search-global-sort-relevance = Beste match
search-global-sort-updated = Nieuwste
search-global-from-heading = Personen
search-global-from-hint = Typ een naam om op auteur te filteren
search-global-from-chip = Van { $name }
search-result-item-today = Vandaag
search-result-item-yesterday = Gisteren
search-result-item-days-ago = { $count } d geleden
search-result-item-weeks-ago = { $count } w geleden
search-result-item-months-ago = { $count } mnd geleden
search-result-item-years-ago = { $count } j geleden
search-result-item-internal-title = Interne notitie, alleen zichtbaar voor medewerkers
search-result-item-internal-badge = Intern
search-result-group-ticket = Tickets
search-result-group-comment = Reacties
search-result-group-documentation = Documentatie
search-result-group-attachment = Bijlagen
search-result-group-device = Activa
search-result-group-user = Gebruikers
# MACHINE TRANSLATION, pending native review
search-result-group-project = Projecten
tickets-cycle-burndown-load-error = Kan statistieken niet laden
tickets-cycle-burndown-cat-triage = Triage
tickets-cycle-burndown-cat-backlog = Backlog
tickets-cycle-burndown-cat-active = Actief
tickets-cycle-burndown-cat-in-review = In review
tickets-cycle-burndown-cat-done = Klaar
tickets-cycle-burndown-cat-cancelled = Geannuleerd
tickets-cycle-burndown-frozen = Bevroren
tickets-cycle-burndown-live = Live
tickets-cycle-burndown-loading = Laden...
tickets-cycle-burndown-tickets-done = Tickets klaar
tickets-cycle-burndown-complete = Voltooid
tickets-cycle-burndown-days-remaining =
    { $count ->
        [one] Dag te gaan
       *[other] Dagen te gaan
    }
tickets-cycle-burndown-snapshot-frozen = Snapshot bevroren { $date }
# tickets-cycle-burndown-carried-over (machine, pending native review)
tickets-cycle-burndown-carried-over =
    { $count ->
        [one] { $count } ticket doorgeschoven
       *[other] { $count } tickets doorgeschoven
    }
# Burnup-grafiek van de cyclus (machine, nog na te kijken door moedertaalspreker).
cycle-burnup-title = Burnup
cycle-burnup-legend-scope = Omvang
cycle-burnup-legend-completed = Voltooid
cycle-burnup-legend-ideal = Ideaal
# Cyclusomvang (machine, nog na te kijken door moedertaalspreker).
cycle-burnup-legend-start-scope = Beginomvang
cycle-burnup-needs-dates = Voeg start- en einddatums toe om de burnup te zien.
cycle-burnup-view = Burn-up bekijken
# machine, na te kijken door moedertaalspreker
cycle-burnup-today = Vandaag
# machine, na te kijken door moedertaalspreker
cycle-burnup-label-pace = Tempo
# machine, na te kijken door moedertaalspreker
cycle-burnup-label-forecast = Prognose
# machine, na te kijken door moedertaalspreker
cycle-burnup-summary = Cyclus-burnup: { $completed } van { $scope } items voltooid.
# machine, na te kijken door moedertaalspreker
cycle-burnup-table-caption = Cyclus-burnupgegevens per dag
# machine, na te kijken door moedertaalspreker
cycle-burnup-col-day = Dag
tickets-cycle-scope-added = { $count } toegevoegd na de start
tickets-collaborative-article-title = Ticketnotities
tickets-collaborative-article-doc-title = Documentatie: ticket #{ $id }
tickets-collaborative-article-revision-history = Versiegeschiedenis
tickets-collaborative-article-convert-doc = Omzetten naar documentatiepagina
# Machine-translated, pending native review.
tickets-collaborative-article-open-doc = Gekoppeld document openen
# Machine-translated, pending native review.
tickets-collaborative-article-promote-confirm-title = Notitie promoveren naar document?
tickets-collaborative-article-promote-confirm-message = Hiermee wordt de inhoud van de notitie naar een nieuw document verplaatst en wordt de notitie vervangen door een insluiting ervan. Het document opent in volledig scherm en het ticket blijft het inline tonen.
tickets-collaborative-article-promote-confirm-label = Promoveren
# Notitie behouden (machine, nog na te kijken door moedertaalspreker).
tickets-collaborative-article-promote-note-kept = Je notitie is op het ticket gebleven, omdat het document de laatste wijzigingen miste.
tickets-project-info-remove = Uit project verwijderen
tickets-project-info-description = Beschrijving
tickets-project-info-project-id = Project-ID
tickets-project-info-status = Status
tickets-project-info-tickets = Tickets
tickets-project-info-print-tickets =
    { $count ->
        [one] { $count } ticket
       *[other] { $count } tickets
    }
tickets-project-info-status-active = actief
tickets-project-info-status-completed = voltooid
tickets-project-info-status-archived = gearchiveerd
tickets-email-html-iframe-title = E-mailinhoud
tickets-email-html-show-less = Minder weergeven
tickets-email-html-show-full = Volledige e-mail weergeven

# Header + nav polish
nav-logo-alt = Nosdesk-logo
nav-logo-alt-collapsed = Nosdesk
nav-section-recent-tickets = Recente tickets
nav-section-documentation = Documentatie
nav-more-heading = Meer navigatie
common-search-placeholder = Zoeken...
header-create-ticket = Nieuw ticket
header-create-project = Project aanmaken
header-add-ticket = Ticket toevoegen
header-create-user = Gebruiker aanmaken
header-create-asset = Activum aanmaken
header-create-document = Document aanmaken
nav-route-announcement = Genavigeerd naar { $title }
common-dropdown-select-placeholder = Selecteer een optie
common-dropdown-empty-message = Geen overeenkomsten

# Inbox + notifications polish
inbox-group-today = Vandaag
inbox-group-yesterday = Gisteren
inbox-group-this-week = Deze week
inbox-group-earlier = Eerder
inbox-mark-mentions-read = Vermeldingen als gelezen markeren
inbox-mark-all-read = Alles als gelezen markeren
inbox-empty-caught-up-title = Je bent helemaal bij
inbox-empty-caught-up-subtitle = Niets ongelezen op dit moment. Nieuwe meldingen verschijnen hier zodra ze binnenkomen.
inbox-empty-mentions-title = Nog geen vermeldingen
inbox-empty-mentions-subtitle = Als iemand je @vermeldt in een reactie, zie je dat hier.
inbox-empty-default-title = Nog geen meldingen
inbox-empty-default-subtitle = Updates van tickets, reacties, vermeldingen en documenten die je volgt komen hier binnen.
inbox-footer-loading-more = Meer laden...
inbox-footer-end-of-feed = Einde van de lijst
notifications-bell-header = Meldingen
notifications-bell-open-inbox = Inbox openen
notifications-bell-loading = Laden...
notifications-bell-load-more = Meer laden
notifications-bell-mark-mentions-read = Vermeldingen als gelezen markeren
notifications-bell-mark-all-read = Alles als gelezen markeren
notifications-bell-settings = Instellingen
notifications-filter-tabs-all = Alles
notifications-filter-tabs-unread = Ongelezen
notifications-filter-tabs-mentions = Vermeldingen
notifications-toast-new-with-title = Nieuwe melding: { $title } ({ $seq })
notifications-toast-new = Nieuwe melding ({ $seq })
# Route meta titles
route-title-login = Inloggen
route-title-reset-password = Wachtwoord herstellen
route-title-mfa-setup = MFA-instelling vereist
route-title-accept-invitation = Uitnodiging accepteren
route-title-onboarding = Instellen
route-title-guest-submit-ticket = Ticket indienen
route-title-documentation = Documentatie
route-title-help = Hulp
route-title-dashboard = Dashboard
route-title-inbox = Inbox
route-title-tickets = Tickets
# machine, door een moedertaalspreker te controleren
route-title-plugin-page = Plug-in
plugin-page-unavailable = Deze plug-inpagina is niet beschikbaar.
route-title-ticket-view = Ticket bekijken
route-title-user-profile = Gebruikersprofiel
route-title-user-settings = Gebruikersinstellingen
route-title-user-settings-profile = Instellingen gebruikersprofiel
route-title-user-settings-appearance = Instellingen weergave gebruiker
route-title-user-settings-language = Taalinstellingen gebruiker
route-title-user-settings-notifications = Meldingsinstellingen gebruiker
route-title-user-settings-security = Beveiligingsinstellingen gebruiker
route-title-projects = Projecten
route-title-cycles = Cycli
route-title-cycle-detail = Cyclus
route-title-project-gantt = Gantt
route-title-assets = Middelen
route-title-asset-create = Activum aanmaken
route-title-asset-view = Activumdetails
route-title-project-detail = Projectdetails
route-title-error = Fout
route-title-users = Personen
route-title-documentation-drafts = Niet in een collectie
route-title-collection = Collectie
route-title-documentation-archived = Gearchiveerd
route-title-documentation-trash = Prullenbak
route-title-knowledge-gaps = Kennishiaten
route-title-profile = Profiel
route-title-profile-settings = Instellingen
route-title-profile-settings-profile = Profielinstellingen
route-title-profile-settings-appearance = Weergave-instellingen
route-title-profile-settings-language = Taalinstellingen
route-title-profile-settings-notifications = Meldingsinstellingen
route-title-profile-settings-security = Beveiligingsinstellingen
route-title-administration = Beheer
route-title-admin-groups = Groepen
route-title-group-configuration = Groepsconfiguratie
route-title-admin-categories = Categorieën
route-title-admin-workflow = Werkstroom
route-title-admin-asset-kinds = Activatypen
# Asset-catalogus (machinevertaling, te controleren door moedertaalspreker).
route-title-asset-catalog = Asset-catalogus
common-edit = Bewerken
common-delete = Verwijderen
common-save = Opslaan
common-cancel = Annuleren
# MACHINE TRANSLATION, pending native review
common-remove = Verwijderen
common-clear-search = Zoekopdracht wissen
# MACHINE TRANSLATION, pending native review
common-remove-item-aria = { $name } verwijderen
common-expand-section = Sectie uitvouwen
common-collapse-section = Sectie samenvouwen
asset-catalog-title = Asset-catalogus
asset-catalog-description = Fabrikanten en de modellen waaruit assets worden gestempeld.
asset-catalog-manufacturers-heading = Fabrikanten
asset-catalog-add-manufacturer = Fabrikant toevoegen
asset-catalog-edit-manufacturer = Fabrikant bewerken
asset-catalog-manufacturers-empty = Nog geen fabrikanten
asset-catalog-models-heading = Modellen
asset-catalog-add-model = Model toevoegen
asset-catalog-edit-model = Model bewerken
asset-catalog-models-empty = Nog geen modellen
asset-catalog-need-manufacturer = Voeg eerst een fabrikant toe
asset-catalog-manufacturer-name = Naam
asset-catalog-manufacturer-name-placeholder = bijv. Apple
asset-catalog-part-number = Onderdeelnummer
asset-catalog-part-number-placeholder = Optioneel
# Standaardspecificaties van model (machine, na te kijken door moedertaalspreker).
asset-catalog-default-specs = Standaardspecificaties
asset-catalog-default-specs-hint = Vooraf ingevuld op elk asset dat van dit model wordt afgeleid. Laat leeg om over te slaan.
asset-catalog-notes = Notities
asset-catalog-delete-title = Verwijderen
asset-catalog-manufacturer-delete-confirm = Fabrikant "{ $name }" verwijderen?
asset-catalog-model-delete-confirm = Model "{ $name }" verwijderen? Assets die ervan zijn gestempeld behouden hun gegevens.
asset-catalog-manufacturer-save-failed = Kan de fabrikant niet opslaan. Probeer het opnieuw.
asset-catalog-model-save-failed = Kan het model niet opslaan. Probeer het opnieuw.
asset-catalog-delete-failed = Verwijderen mislukt. Het wordt mogelijk nog gebruikt.
asset-catalog-model-count = { $count ->
    [0] Geen modellen
    [one] 1 model
   *[other] { $count } modellen
}
route-title-admin-asset-kinds-new = Nieuw activatype
route-title-admin-asset-kinds-edit = Activatype bewerken
route-title-admin-api-tokens = API-tokens
route-title-admin-workspaces = Werkruimtes
route-title-admin-workspace-members = Leden van werkruimte
route-title-admin-canned-responses = Opgeslagen antwoorden
route-title-admin-canned-responses-new = Nieuw opgeslagen antwoord
route-title-admin-canned-responses-edit = Opgeslagen antwoord bewerken
route-title-admin-webhooks = Webhooks
route-title-admin-sla = SLA
route-title-admin-plugins = Plug-ins
route-title-admin-plugin-registry = Plug-in-register
route-title-admin-plugin-sideload = Plug-in zijladen
route-title-admin-plugin-detail = Plug-indetails
route-title-admin-auth-providers = Authenticatieaanbieders
route-title-admin-search = Beheer zoekindex
route-title-admin-system-settings = Systeeminstellingen
route-title-admin-branding = Huisstijl
route-title-admin-audit-log = Auditlogboek
route-title-admin-email-queue = E-mailwachtrij
route-title-admin-email-suppressions = E-mailonderdrukkingen
route-title-admin-guest-access = Gasttoegang
route-title-admin-email-settings = E-mailconfiguratie
route-title-admin-channels-email = E-mailontvangst
# MT: pending native review (nl-NL)
route-title-admin-channels-forwarding = E-mail doorsturen
# MT: pending native review (nl-NL)
route-title-admin-unrouted-inbound = Niet-gerouteerde inkomende e-mail
route-title-admin-data-import = Gegevensimport
route-title-admin-microsoft-graph = Microsoft Graph-verbinding
route-title-admin-ldap = LDAP / Active Directory

# MACHINE TRANSLATION (nl-NL) — pending native review
admin-ldap-title = LDAP / Active Directory
admin-ldap-subtitle = Verbind een directory om gebruikers en groepen naar deze werkruimte te synchroniseren.
admin-ldap-status-enabled = Ingeschakeld
admin-ldap-status-disabled = Uitgeschakeld
admin-ldap-section-general = Integratie
admin-ldap-section-connection = Verbinding
admin-ldap-section-auth = Authenticatie
admin-ldap-section-users = Gebruikerstoewijzing
admin-ldap-enabled-label = Directorysynchronisatie inschakelen
admin-ldap-enabled-desc = Indien ingeschakeld kunnen gebruikers inloggen met hun directory-inloggegevens en worden geplande synchronisaties uitgevoerd.
admin-ldap-preset-label = Provider-voorinstelling
admin-ldap-preset-desc = Vul verstandige standaardwaarden in voor een bekend directorytype.
admin-ldap-preset-placeholder = Kies een provider…
admin-ldap-host-label = Host
admin-ldap-host-placeholder = dc01.corp.example.com
admin-ldap-host-desc = De hostnaam van de directoryserver. On-premises hosts moeten op de allowlist staan via NOSDESK_OUTBOUND_ALLOWED_HOSTS.
admin-ldap-port-label = Poort
admin-ldap-tls-label = Versleuteling
admin-ldap-tls-desc = LDAPS gebruikt TLS vanaf het begin; StartTLS waardeert een platte verbinding op vóór het binden.
admin-ldap-tls-ldaps = LDAPS
admin-ldap-tls-starttls = StartTLS
admin-ldap-timeout-label = Verbindingstime-out (seconden)
admin-ldap-timeout-desc = Hoelang er wordt gewacht op de verbinding en elke bewerking.
admin-ldap-verify-label = TLS-certificaat verifiëren
admin-ldap-verify-desc = Vereist in productie. Schakel alleen uit voor een zelfondertekende ontwikkeldirectory.
admin-ldap-cacert-label = CA-certificaat (optioneel)
admin-ldap-cacert-desc = Plak een PEM-certificaat om een privé-CA te vertrouwen.
admin-ldap-binddn-label = Bind-DN
admin-ldap-binddn-placeholder = CN=svc-nosdesk,OU=Service Accounts,DC=corp,DC=example,DC=com
admin-ldap-binddn-desc = Het serviceaccount dat de directory doorzoekt. Laat leeg voor een anonieme bind.
admin-ldap-bindpw-label = Bind-wachtwoord
admin-ldap-bindpw-placeholder = Wachtwoord serviceaccount
admin-ldap-bindpw-keep = Laat leeg om het opgeslagen wachtwoord te behouden
admin-ldap-bindpw-stored = Er is een wachtwoord opgeslagen. Voer een nieuw wachtwoord in om het te wijzigen.
admin-ldap-bindpw-desc = Vereist wanneer een Bind-DN is ingesteld.
admin-ldap-bindpw-clear = Opgeslagen wachtwoord verwijderen
admin-ldap-bindpw-clear-undo = Opgeslagen wachtwoord behouden
admin-ldap-userbase-label = Basis-DN gebruikers
admin-ldap-userbase-placeholder = OU=People,DC=corp,DC=example,DC=com
admin-ldap-userbase-desc = De substructuur om gebruikers in te zoeken.
admin-ldap-userattr-label = Gebruikersnaamattribuut
admin-ldap-userattr-desc = Het attribuut waarmee gebruikers inloggen (sAMAccountName, uid…).
admin-ldap-pagesize-label = Paginagrootte
admin-ldap-pagesize-desc = Resultaten per pagina voor grote directory's.
admin-ldap-filter-label = Gebruikersfilter
admin-ldap-filter-desc = Een LDAP-filter met de tijdelijke aanduiding { "{" }username{ "}" }.
admin-ldap-filter-error = Het filter moet de tijdelijke aanduiding { "{" }username{ "}" } bevatten.
admin-ldap-test = Verbinding testen
admin-ldap-testing = Testen…
admin-ldap-test-ok = Verbonden
admin-ldap-test-failed = Verbinding mislukt
admin-ldap-test-save-first = Sla je wijzigingen op om ze te testen
admin-ldap-sync = Nu synchroniseren
admin-ldap-syncing = Synchroniseren…
admin-ldap-sync-done = { $synced } van { $seen } gebruikers gesynchroniseerd ({ $errors } fouten)
admin-ldap-sync-save-first = Sla je wijzigingen op voordat je synchroniseert
admin-ldap-sync-enable-first = Schakel de integratie in om te synchroniseren
admin-ldap-save = Wijzigingen opslaan
admin-ldap-saving = Opslaan…
admin-ldap-saved = LDAP-instellingen opgeslagen
admin-ldap-error-load = Laden van LDAP-instellingen mislukt
admin-ldap-error-save = Opslaan van LDAP-instellingen mislukt
admin-ldap-save-needs-numbers = Vul de poort, time-out en paginagrootte in om op te slaan.
admin-ldap-save-needs-host = Voeg een host toe om op te slaan terwijl de integratie aan staat.
admin-ldap-save-needs-base-dn = Voeg een basis-DN voor gebruikers toe om op te slaan terwijl de integratie aan staat.
admin-ldap-error-sync = Synchronisatie mislukt; raadpleeg de serverlogboeken
admin-ldap-section-status = Synchronisatie en status
admin-ldap-mode-incremental = Incrementele synchronisatie actief
admin-ldap-mode-full = Volledige synchronisatie
admin-ldap-last-reconcile = Laatste volledige afstemming { $when }
admin-ldap-last-run = Laatste uitvoering
admin-ldap-run-started = Gestart
admin-ldap-run-duration = Duur
admin-ldap-run-synced = Gesynchroniseerd
admin-ldap-run-errors = Fouten
admin-ldap-no-runs = Nog geen synchronisaties. Schakel de integratie in en klik op Nu synchroniseren.
admin-ldap-history = Geschiedenis
admin-ldap-run-sync = Handmatige synchronisatie
admin-ldap-run-reconcile = Nachtelijke afstemming
admin-ldap-run-counts = { $synced } gesynchroniseerd · { $errors } fouten
admin-ldap-run-status-completed = Voltooid
admin-ldap-run-status-completed_with_errors = Voltooid met fouten
admin-ldap-run-status-failed = Mislukt
admin-ldap-run-status-running = Bezig
admin-ldap-run-status-error = Mislukt
admin-ldap-run-status-cancelled = Geannuleerd
admin-ldap-section-groups = Groepen en rollen
admin-ldap-groupbase-label = Basis-DN groepen
admin-ldap-groupbase-placeholder = OU=Groups,DC=corp,DC=example,DC=com
admin-ldap-groupbase-desc = De substructuur om groepen in te zoeken. Laat leeg om groepssynchronisatie over te slaan.
admin-ldap-group-objectclass-label = Groepsobjectklasse
admin-ldap-group-member-label = Lidattribuut
admin-ldap-group-name-label = Naamattribuut
admin-ldap-roles-heading = Groepen aan rollen koppelen
admin-ldap-roles-help = Leden van een gekoppelde groep krijgen die rol. Een gebruiker in meerdere gekoppelde groepen krijgt de hoogste.
admin-ldap-discover = Groepen ontdekken
admin-ldap-discovering = Ontdekken…
admin-ldap-discover-found = { $count } groepen gevonden
admin-ldap-discover-failed = Kan groepen niet doorbladeren
admin-ldap-discover-save-first = Sla je wijzigingen op om groepen te doorbladeren
admin-ldap-discover-hint = Ontdek groepen om uit je directory te kiezen
admin-ldap-role-group-label = Directorygroep
admin-ldap-role-group-placeholder = Selecteer een groep…
admin-ldap-role-role-label = Werkruimterol
admin-ldap-role-member = Lid
admin-ldap-role-agent = Agent
admin-ldap-role-admin = Beheerder
admin-ldap-role-add = Koppeling toevoegen
admin-ldap-role-remove = Koppeling verwijderen
admin-ldap-role-default-note = Iedereen anders → Lid
admin-ldap-role-admin-warning = Leden van een aan Beheerder gekoppelde groep kunnen werkruimte-instellingen en leden beheren. Koppel zorgvuldig.
admin-ldap-section-attrs = Attribuuttoewijzing
admin-ldap-attrs-help = Koppel werkruimtevelden aan directory-attributen. Laat een veld leeg om de getoonde standaardwaarde te gebruiken.
admin-ldap-attrs-more = Meer velden tonen
admin-ldap-attrs-less = Minder velden tonen
admin-ldap-attr-external_id = Stabiele ID
admin-ldap-attr-email = E-mail
admin-ldap-attr-display_name = Weergavenaam
admin-ldap-attr-first_name = Voornaam
admin-ldap-attr-last_name = Achternaam
admin-ldap-attr-title = Functie
admin-ldap-attr-department = Afdeling
admin-ldap-attr-organization = Organisatie
admin-ldap-attr-office_location = Kantoor
admin-ldap-attr-phone = Telefoon
admin-ldap-attr-mobile = Mobiel
admin-ldap-attr-street = Straat
admin-ldap-attr-city = Plaats
admin-ldap-attr-region = Staat / regio
admin-ldap-attr-postal_code = Postcode
admin-ldap-attr-country = Land
admin-ldap-preview = Impact bekijken
admin-ldap-previewing = Bekijken…
admin-ldap-preview-failed = Voorbeeld mislukt
admin-ldap-preview-save-first = Sla je wijzigingen op om een voorbeeld te bekijken
admin-ldap-preview-users = { $count } gebruikers zouden worden gesynchroniseerd
admin-ldap-preview-members = { $count } leden
admin-ldap-preview-not-found = groep niet gevonden in directory
admin-ldap-preview-default = Iedereen anders → Lid
route-title-admin-csv-import = CSV-import
# MT: pending native review (nl-NL)
route-title-admin-docs-import = Documentatie importeren
# MT: pending native review (nl-NL)
route-title-admin-import-saved-matches = Opgeslagen koppelingen
# MT: pending native review (nl-NL)
route-title-admin-import-detail = Import
route-title-admin-backup-restore = Back-up en herstel
route-title-group-detail = Groepsdetails
route-title-authenticating = Bezig met authenticeren...
route-title-auth-confirmed = Bevestigen dat jij het bent

# Loading modals + scattered polish
common-loading-projects = Projecten laden...
common-loading-devices = Activa laden...
common-loading-generic = Laden...
common-loading-groups = Groepen laden...
common-delete-item-aria = { $name } verwijderen
admin-branding-aria-logo = Logo
admin-branding-aria-logo-light = Logo voor licht thema
admin-branding-aria-favicon = Favicon

# Store error messages
error-store-workflow-states-load = Workflowstatussen konden niet worden geladen.
error-store-public-settings-load = Openbare instellingen konden niet worden geladen.
error-store-feature-flags-load = Functievlaggen konden niet worden geladen.
error-store-recent-tickets-load = Recente tickets konden niet worden opgehaald.
error-store-saved-views-load = Opgeslagen weergaven konden niet worden geladen.
error-store-saved-view-save = Weergave kon niet worden opgeslagen.
error-store-saved-view-update = Weergave kon niet worden bijgewerkt.
error-store-saved-view-delete = Weergave kon niet worden verwijderd.
error-store-cycles-load = Cycli konden niet worden geladen.
error-store-cycle-create = Cyclus kon niet worden aangemaakt.
error-store-cycle-update = Cyclus kon niet worden bijgewerkt.
error-store-cycle-complete = Cyclus kon niet worden voltooid.
error-store-cycle-archive = Cyclus kon niet worden gearchiveerd.
error-store-auth-profile-load = Je profiel kon niet worden geladen. Probeer het opnieuw.
error-store-auth-mfa-setup-start = MFA-instelling kon niet worden gestart. Probeer het opnieuw.
error-store-auth-mfa-setup-complete = MFA-instelling kon niet worden voltooid. Probeer het opnieuw.

# Q2 polish: helpers + registries + errors
priority-urgent = Urgent
priority-high = Hoog
priority-medium = Gemiddeld
priority-low = Laag
priority-none = Geen prioriteit
sla-breached = Overschreden
sla-at-risk = Risico
sla-on-track = Op schema
sla-paused = Gepauzeerd
sla-none = Geen SLA
status-open = Open
status-in-progress = In behandeling
status-closed = Gesloten
status-cancelled = Geannuleerd
status-unknown = Onbekend
color-red = Rood
color-orange = Oranje
color-yellow = Geel
color-green = Groen
color-cyan = Cyaan
color-blue = Blauw
color-purple = Paars
color-pink = Roze
# MACHINE TRANSLATION, pending native review
color-slider-hue = Tint
color-slider-saturation = Verzadiging
color-slider-lightness = Helderheid
color-slider-hue-value = { $name }, { $degrees } graden
color-slider-percent-value = { $value }%
color-hex-label = Hexwaarde
color-picker-expand = Meer kleuropties
color-picker-collapse = Minder kleuropties
color-picker-reset = Standaardwaarden herstellen
color-presets-label = Vooraf ingestelde kleuren
priority-indicator-low-aria = Lage prioriteit
priority-indicator-medium-aria = Gemiddelde prioriteit
priority-indicator-high-aria = Hoge prioriteit
priority-indicator-unknown-aria = Onbekende prioriteit
search-entity-type-tickets = Tickets
search-entity-type-comments = Reacties
search-entity-type-documentation = Documentatie
search-entity-type-attachments = Bijlagen
search-entity-type-devices = Activa
search-entity-type-users = Gebruikers
search-entity-type-projects = Projecten
plugin-permission-ticket-read-label = Tickets lezen
plugin-permission-ticket-read-description = Ticketgegevens lezen
plugin-permission-ticket-write-label = Tickets schrijven
plugin-permission-ticket-write-description = Tickets aanmaken en bijwerken
plugin-permission-ticket-comment-label = Op tickets reageren
plugin-permission-ticket-comment-description = Reacties toevoegen aan tickets
plugin-permission-ticket-delete-label = Tickets verwijderen
plugin-permission-ticket-delete-description = Tickets verwijderen
plugin-permission-asset-read-label = Activa lezen
plugin-permission-asset-read-description = Activumgegevens lezen
plugin-permission-asset-write-label = Activa schrijven
plugin-permission-asset-write-description = Activa aanmaken en bijwerken
plugin-permission-user-read-label = Gebruikers lezen
plugin-permission-user-read-description = Profielgegevens van gebruikers lezen
plugin-permission-storage-plugin-label = Plugin-opslag
plugin-permission-storage-plugin-description = Sleutel-waarde-gegevens binnen de plugin opslaan
plugin-permission-collection-read-label = Collecties lezen
plugin-permission-collection-read-description = Records uit getypeerde collecties lezen
plugin-permission-collection-write-label = Collecties schrijven
plugin-permission-collection-write-description = Records in getypeerde collecties aanmaken en bijwerken
# MACHINE TRANSLATION, pending native review
plugin-permission-network-label = Netwerktoegang
plugin-permission-network-description = Netwerkverzoeken doen naar { $host }
# MACHINE TRANSLATION, pending native review
plugin-permission-resource-label = { $kind }-bronnen laden
# MACHINE TRANSLATION, pending native review
plugin-permission-resource-description = { $kind } laden vanaf { $host } in de eigen weergave van de plug-in. Een goedgekeurde oorsprong kan gegevens ontvangen via de bron-URL, sta daarom alleen vertrouwde hosts toe.
# MACHINE TRANSLATION, pending native review
plugin-permission-link-label = Links openen
# MACHINE TRANSLATION, pending native review
plugin-permission-link-description = Pagina's op { $host } openen in een nieuw tabblad
# MACHINE TRANSLATION, pending native review
plugin-permission-reason-prefix = Reden van de auteur:
plugin-permission-unknown-label = { $permission }
plugin-permission-unknown-description = Een niet-herkende machtiging
plugin-permission-destructive-badge = Kan gegevens wijzigen
plugin-detail-consent-heading = Gevraagde machtigingen
plugin-detail-consent-pending-title = Wacht op uw goedkeuring
plugin-detail-consent-pending-body = Deze plugin wordt pas uitgevoerd nadat u de gevraagde machtigingen hebt bekeken en goedgekeurd.
plugin-detail-consent-approve = Goedkeuren en inschakelen
plugin-detail-consent-approving = Goedkeuren…
error-resource-not-found = De gevraagde bron is niet gevonden.
error-network = Kan de server niet bereiken. Mogelijk is deze offline of onbereikbaar.
error-timeout = De aanvraag is verlopen. De server verwerkt deze mogelijk nog.
error-session-expired = Je sessie is verlopen. Log opnieuw in.
error-forbidden = Je hebt geen toestemming om deze actie uit te voeren.
plugin-error-load-failed = Plugin kon niet worden geladen
plugin-error-pending-review = Deze plugin wacht op beoordeling
plugin-error-not-installed = Plugin-component is niet geïnstalleerd
plugin-error-component-not-found = Component niet gevonden in plugin
plugin-error-timeout = De plugin deed er te lang over om te laden
plugin-error-failed = Plugin kon niet worden geladen
bulk-action-undo = Ongedaan maken
bulk-action-undone = Ongedaan gemaakt
bulk-action-undo-failed = Ongedaan maken mislukt
passkey-last-used-never = Nooit

# Dashboard widget registry
dashboard-widget-assigned-tickets-title = Toegewezen tickets
dashboard-widget-assigned-tickets-description = Je huidige werkwachtrij met status en prioriteit.
dashboard-widget-stats-yours-title = Jouw tellers
dashboard-widget-stats-yours-description = Snelle tellers van aan jou toegewezen tickets per status.
dashboard-widget-stats-queue-title = Wachtrijtellers
dashboard-widget-stats-queue-description = Niet-toegewezen en totale ticketaantallen in de wachtrij.

# DRAFT — systeemwidgets (chart-backed standaard)
dashboard-widget-ticket-volume-title = Ticketvolume
dashboard-widget-ticket-volume-description = Aangemaakte, opgeloste en open tickets in één overzicht met trends en vergelijkingsdelta's.
dashboard-ticket-volume-created = Aangemaakt
dashboard-ticket-volume-resolved = Opgelost
dashboard-ticket-volume-open = Open
dashboard-ticket-volume-created-hint = Tickets aangemaakt in de geselecteerde periode
dashboard-ticket-volume-resolved-hint = Tickets opgelost in de geselecteerde periode
dashboard-ticket-volume-open-hint = Tickets nog niet afgesloten
dashboard-ticket-volume-view-all = Tickets bekijken
dashboard-system-tickets-created-title = Aangemaakt
dashboard-system-tickets-created-description = Tickets aangemaakt binnen de huidige tijdsperiode.
dashboard-system-tickets-resolved-title = Opgelost
dashboard-system-tickets-resolved-description = Tickets opgelost binnen de huidige tijdsperiode.
dashboard-system-tickets-open-title = Open
dashboard-system-tickets-open-description = Tickets momenteel in een open status.
dashboard-system-tickets-over-time-title = Netto ticketstroom
dashboard-system-tickets-over-time-description = Aangemaakt min opgelost per periode. Boven de as groeide de achterstand; eronder kromp die.
dashboard-flow-chart-aria-label = Netto ticketstroom, aangemaakt min opgelost per periode
dashboard-flow-net-grew = Achterstand groeide
dashboard-flow-net-shrank = Achterstand kromp
dashboard-flow-net-balanced = In balans
dashboard-system-volume-by-category-title = Volume per categorie
dashboard-system-volume-by-category-description = Belangrijkste categorieën op aantal tickets in het actieve venster.
dashboard-system-volume-by-priority-title = Volume per prioriteit
dashboard-system-volume-by-priority-description = Tickettellingen uitgesplitst per prioriteit.

dashboard-widget-unassigned-queue-title = Niet-toegewezen wachtrij
dashboard-widget-unassigned-queue-description = Oudste open tickets zonder verantwoordelijke. Pak de volgende.
dashboard-widget-recently-viewed-title = Onlangs bekeken
dashboard-widget-recently-viewed-description = Tickets die je recent hebt bekeken.
dashboard-widget-starred-docs-title = Favoriete documenten
dashboard-widget-starred-docs-description = Documentatiepagina's die je als favoriet hebt gemarkeerd.
dashboard-widget-my-devices-title = Mijn activa
dashboard-widget-my-devices-description = Activa waaraan je als primaire gebruiker bent toegewezen.
dashboard-widget-channel-health-title = Kanaalstatus
dashboard-widget-channel-health-description = Status van inkomende e-mailkanalen, laatste poll, actief, fouten.
dashboard-widget-requested-tickets-title = Jouw verzoeken
dashboard-widget-requested-tickets-description = Tickets die je hebt geopend met huidige status.
dashboard-widget-requested-tickets-prop-title = Jouw verzoeken
dashboard-widget-stats-summary-title = Verzoeksamenvatting
dashboard-widget-stats-summary-description = Telling van jouw verzoeken per status.
dashboard-widget-knowledge-gaps-title = Kennisleemtes
dashboard-widget-knowledge-gaps-description = Belangrijkste documenten om te schrijven, gerangschikt op ticketbewijs.

dashboard-widget-sla-health-title = SLA-gezondheid
dashboard-widget-sla-health-description = Overzicht van tickets gedekt door een SLA-beleid.

# MACHINE TRANSLATION, pending native review (dashboard widget arrangement)
dashboard-widget-context-menu-width-heading = Breedte
dashboard-widget-context-menu-width-1 = 1 kolom
dashboard-widget-context-menu-width-2 = 2 kolommen
dashboard-widget-context-menu-width-3 = 3 kolommen
dashboard-widget-context-menu-height-heading = Hoogte
dashboard-widget-context-menu-height-1 = Laag
dashboard-widget-context-menu-height-2 = Gemiddeld
dashboard-widget-context-menu-height-3 = Hoog
dashboard-widget-context-menu-hide = Widget verbergen
dashboard-widget-resize-badge = { $cols } × { $rows }
dashboard-widget-resize-width-label = Breedte aanpassen
dashboard-widget-resize-height-label = Hoogte aanpassen
dashboard-widget-resize-corner-label = Widget vergroten of verkleinen
dashboard-widget-a11y-moved = Verplaatst naar positie { $position } van { $total }
dashboard-widget-a11y-moved-cell = Verplaatst naar kolom { $col } van { $cols }, rij { $row }
dashboard-widget-a11y-resized = Formaat gewijzigd naar { $cols } bij { $rows }

dashboard-sla-health-title = SLA-gezondheid
dashboard-sla-health-action = SLA-beheer
dashboard-sla-health-tracked = Gevolgd
dashboard-sla-health-breached = Overschreden
dashboard-sla-health-at-risk = Risico
dashboard-sla-health-paused = Gepauzeerd
dashboard-sla-health-error = SLA-gezondheid kon niet worden geladen
dashboard-sla-health-empty-title = Geen tickets gevolgd
dashboard-sla-health-empty-description = Geen open tickets komen momenteel overeen met een SLA-beleid.
# Q1 polish: template attributes + static text
tickets-row-new-activity-tooltip = Nieuwe activiteit sinds je laatste bezoek
tickets-row-new-activity-aria = Nieuwe activiteit
common-confirm-delete-title = Verwijderen bevestigen
common-toast-dismiss = Sluiten
# Een bestand bewaren (machine, nog na te kijken door moedertaalspreker)
common-file-save-failed = Kan het bestand niet opslaan
common-error-banner-dismiss = Foutmelding sluiten
common-route-progress-aria = Laden
common-bulk-actions-aria = Bulkacties
common-loading-more-aria = Meer laden
ptr-refreshing = Vernieuwen…
ptr-updated = Bijgewerkt
pagination-controls-per-page = per pagina
pagination-controls-of-total = van { $total }
pagination-controls-items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
pagination-controls-page = Pagina
pagination-controls-show = Toon
# MACHINE TRANSLATION, pending native review
pagination-controls-previous = Vorige pagina
pagination-controls-next = Volgende pagina
asset-modal-title = Selecteer een activum
asset-modal-search-placeholder = Activa zoeken op naam, hostnaam, serienummer, fabrikant of gebruiker...
asset-modal-owner = Eigenaar
asset-modal-unassigned = Niet toegewezen
asset-modal-col-device = Activum
asset-modal-col-status = Status
asset-modal-col-serial = Serie
asset-modal-col-user = Gebruiker
project-modal-title = Aan project toevoegen
project-modal-search-placeholder = Zoek projecten op naam of beschrijving...
project-modal-col-name = Projectnaam
project-modal-col-description = Beschrijving
project-modal-col-status = Status
project-modal-col-tickets = Tickets
project-modal-col-action = Actie
# Projectkiezer (machine, nog na te kijken door moedertaalspreker).
project-modal-already-added = Al toegevoegd
project-modal-select = Selecteren
project-modal-added = Toegevoegd
project-modal-no-description = Geen beschrijving
project-modal-cancel = Annuleren
project-modal-count = { $count } beschikbaar
# Ticketkiezer om aan project toe te voegen (machine, nog na te kijken door moedertaalspreker).
project-ticket-picker-title = Tickets toevoegen
project-ticket-picker-search-placeholder = Zoek tickets op titel of #id...
project-ticket-picker-empty = Geen tickets om toe te voegen
project-ticket-picker-empty-search = Geen tickets komen overeen met je zoekopdracht
project-ticket-picker-add = Toevoegen
project-ticket-picker-count = { $count } weergegeven
project-ticket-picker-done = Klaar
kanban-recurring-tooltip = Terugkerend ticket
kanban-recurring-aria = Terugkerend
kanban-sla-aria = SLA-status
# Snel toevoegen in kanban-kolom (machine, nog na te kijken door moedertaalspreker).
kanban-quick-add-placeholder = Titel van nieuw ticket...
kanban-quick-add-aria = Ticket toevoegen aan { $column }
# Kanban-kolomsamensteller (machine, nog na te kijken door moedertaalspreker).
kanban-composer-placeholder = Ticket maken of toevoegen...
kanban-composer-create = "{ $title }" maken
kanban-composer-existing = Bestaand ticket toevoegen
kanban-composer-recent = Recente tickets
kanban-add-ticket = Ticket toevoegen
kanban-drop-here = Hier neerzetten
calendar-today = Vandaag
# MT: pending native review (nl-NL)
calendar-previous-month = Vorige maand
# MT: pending native review (nl-NL)
calendar-next-month = Volgende maand
# MT: pending native review (nl-NL)
calendar-range-label = Bereik
# MT: pending native review (nl-NL)
calendar-range-month = Maand
# MT: pending native review (nl-NL)
calendar-range-agenda = Lijst
# MT: pending native review (nl-NL)
calendar-month-empty = Niets gepland deze maand
# MT: pending native review (nl-NL)
calendar-agenda-load =
    { $count ->
        [one] 1 taak vanaf vandaag
       *[other] { $count } taken vanaf vandaag
    }
# MT: pending native review (nl-NL)
calendar-agenda-empty = Niets gepland vanaf vandaag
# MT: pending native review (nl-NL)
calendar-agenda-start = Niets gepland vóór { $day }.
# MT: pending native review (nl-NL)
calendar-agenda-end = Niets gepland na { $day }.
# MT: pending native review (nl-NL)
calendar-overdue-count = { $count } te laat
# MT: pending native review (nl-NL)
calendar-overdue-jump = { $count } te laat, ga naar de vroegste
# MT: pending native review (nl-NL)
calendar-more = nog { $count }
# MT: pending native review (nl-NL)
calendar-job-overdue = te laat
# MT: pending native review (nl-NL)
calendar-undated-button = Geen datum, { $count }
# MT: pending native review (nl-NL)
calendar-undated-title = Geen datum
# MT: pending native review (nl-NL)
calendar-overlay-count =
    { $count ->
        [one] 1 andere datum
       *[other] { $count } andere datums
    }
# MT: pending native review (nl-NL)
calendar-sla-breached = SLA overschreden: { $title }
# MT: pending native review (nl-NL)
calendar-sla-target = SLA-doel: { $title }
# MT: pending native review (nl-NL)
calendar-warranty-ends = Garantie loopt af: { $device }
# MT: pending native review (nl-NL)
calendar-show-more = Nog { $count } tonen
gantt-today = Vandaag
gantt-title = Gantt
# Gantt: zoom, passend maken, niet-geplande tickets (machine, nog na te kijken door moedertaalspreker).
gantt-zoom-week = Week
gantt-zoom-month = Maand
gantt-zoom-quarter = Kwartaal
gantt-fit = Passend
gantt-pan-previous = Naar links schuiven
gantt-pan-next = Naar rechts schuiven
# Overloopknop werkbalk (machine, na te kijken door moedertaalspreker).
gantt-more-controls = Meer instellingen
gantt-unscheduled = Niet gepland ({ $count })
gantt-unscheduled-drag-hint = Sleep naar de tijdlijn om te plannen.
gantt-nothing-scheduled = Nog niets gepland. Open een ticket om het een vervaldatum te geven.
gantt-nothing-scheduled-desktop = Nog niets gepland. Sleep een ticket vanuit Niet gepland naar de tijdlijn, of geef het een vervaldatum.
# Datumregel op een verticaal tijdlijnblok (machinevertaling, nog na te kijken door een moedertaalspreker).
gantt-due-short = Deadline { $date }
# Lege staat van de tijdlijn (machine, na te kijken door moedertaalspreker).
gantt-empty-title = Nog geen tickets op de tijdlijn
gantt-empty-description = Tickets met een vervaldatum verschijnen hier, uitgezet in de tijd. Voeg er een toe vanuit het bord om te beginnen.
# Gantt-zweefkaart (machinevertaling, na te kijken door een moedertaalspreker).
gantt-hover-dates = Datums
gantt-hover-assignee = Toegewezene
gantt-hover-cycle = Cyclus
gantt-hover-dependencies = Afhankelijkheden
gantt-hover-blocks = Blokkeert { $count }
gantt-hover-blocked-by = Geblokkeerd door { $count }
gantt-hover-reschedule-hint = Sleep de rechterrand om de vervaldatum te wijzigen
# Gantt-groepering (machinevertaling, na te kijken door een moedertaalspreker).
gantt-group-by = Groeperen op
# MACHINE TRANSLATION, pending native review
gantt-sort-by = Rijen sorteren op
gantt-sort-start = Startdatum
gantt-sort-due = Vervaldatum
gantt-sort-priority = Prioriteit
gantt-group-cycle = Cyclus
gantt-group-state = Status
gantt-group-assignee = Toegewezene
gantt-group-no-cycle = Geen cyclus
gantt-group-unassigned = Niet toegewezen
gantt-group-span-label = Groep in- of uitklappen
gantt-board-label = Tijdlijn. Toetsenbord: T vandaag, F passend, haakjestoetsen om te verschuiven, min en is-teken om te zoomen.
gantt-nudge-announce = { $title } vervalt { $date }
gantt-dependencies-failed = Afhankelijkheden konden niet worden geladen; pijlen zijn verborgen.
gantt-retry = Opnieuw proberen
user-cell-missing-tooltip = Deze gebruiker bestaat niet meer
user-cell-unknown = Onbekend
# $name and $email are placed by the page, which styles them.
user-settings-managing = Instellingen beheren voor { $name } ({ $email })
user-settings-managing-no-email = Instellingen beheren voor { $name }
user-settings-groups-title = Groepen
user-settings-role-management-title = Rolbeheer
# user-settings-cp-managed-* (machine, door een moedertaalspreker na te kijken).
user-settings-account-setup-title = Accountinstelling
user-settings-account-setup-pending = In afwachting
user-settings-invitation-pending = Uitnodiging in afwachting
user-settings-resend-invitation-title = Uitnodigingsmail opnieuw sturen
user-settings-danger-zone-title = Gevarenzone
# TODO native-review nl-NL for the account-deletion keys below.
user-settings-danger-zone-subtitle = Acties die toegang of gegevens verwijderen
user-settings-delete-modal-title = Accountverwijdering bevestigen
user-settings-delete-item-profile = Profielinformatie en instellingen
user-settings-delete-item-tickets = Alle tickets gemaakt door of toegewezen aan deze gebruiker
user-settings-delete-item-comments = Reacties en activiteitengeschiedenis
user-settings-delete-item-access = Toegang tot alle systemen en bronnen
user-settings-delete-user-title = Gebruikersaccount verwijderen
user-settings-delete-user-description = Meldt { $name } af en blokkeert de toegang direct. Het account wordt na 30 dagen definitief verwijderd, tenzij een beheerder het herstelt.
user-settings-delete-button = Account verwijderen
user-settings-delete-self-hint = Vraag de beheerder van je werkruimte om je account te verwijderen.
user-settings-delete-modal-warning = { $name } verliest direct de toegang. Het account wordt na 30 dagen definitief verwijderd en een beheerder kan het tot die tijd herstellen.
user-settings-delete-modal-removes = Na 30 dagen wordt het volgende definitief verwijderd:
user-settings-delete-cancel = Annuleren
user-settings-delete-confirm = Account verwijderen
user-settings-delete-error = Kan het account niet verwijderen. Probeer het opnieuw.
user-settings-delete-member-elsewhere = Deze persoon hoort ook bij andere werkruimten, dus het account kan hier niet worden verwijderd. Verwijder deze persoon in plaats daarvan uit deze werkruimte.
user-settings-delete-admin-hint = Beheerders kunnen niet worden verwijderd. Wijzig eerst de rol om dit account te verwijderen.
user-settings-account-member-elsewhere = { $name } hoort ook bij andere werkruimten, dus alleen deze persoon kan de naam, foto, e-mailadressen en taal wijzigen. De groepen hier beheert u zelf.
user-settings-account-administrator = { $name } is beheerder, dus alleen deze persoon of een eigenaar kan de naam, foto, e-mailadressen, taal en aanmelding wijzigen. De groepen hier beheert u zelf.
admin-plugins-list-title = Plug-ins
admin-plugins-list-aria-filter = Plug-ins filteren
admin-plugins-list-search-placeholder = Plug-ins zoeken
admin-plugins-list-uninstall-title = Plug-in verwijderen
inbox-title = Postvak in
inbox-aria-filter = Notificaties filteren
inbox-aria-bulk-actions = Bulkacties
inbox-aria-clear-selection = Selectie wissen
inbox-aria-select-all = Alle notificaties selecteren
# MACHINE TRANSLATION, pending native review
inbox-aria-select-item = Selecteren: { $title }
inbox-selected-count = { $count ->
    [one] { $count } geselecteerd
   *[other] { $count } geselecteerd
}
inbox-action-mark-read = Markeren als gelezen
inbox-action-delete = Verwijderen
inbox-aria-mark-read = Markeren als gelezen: { $title }
inbox-aria-mark-unread = Markeren als ongelezen: { $title }
inbox-aria-archive = Archiveren: { $title }
# MACHINE TRANSLATION, pending native review (inbox snooze)
inbox-snooze-trigger = Uitstellen: { $title }
inbox-snooze-heading = Uitstellen tot…
inbox-snooze-later-today = Later vandaag
inbox-snooze-tomorrow = Morgen
inbox-snooze-next-week = Volgende week
notifications-bell-aria-trigger = Notificaties
notifications-bell-aria-filter = Notificaties filteren
editor-mentions-hint-select = Selecteren
editor-mentions-hint-close = Sluiten
editor-mentions-helper-type = Typ
editor-mentions-helper-suffix = om iemand te vermelden
editor-ticket-picker-prompt = Typ een ticketnummer of titel
editor-ticket-picker-empty = Geen tickets gevonden

# R1 auth UX errors
auth-mfa-check-failed = Kon MFA-status niet controleren
auth-mfa-setup-failed = Kon MFA niet instellen
auth-mfa-setup-failed-retry = MFA-instelling mislukt. Probeer het opnieuw.
auth-mfa-code-invalid = Voer een geldige code van 6 cijfers in
auth-mfa-secret-missing = MFA-geheim ontbreekt. Start de installatie opnieuw.
auth-mfa-verify-failed = Ongeldige verificatiecode. Probeer het opnieuw.
auth-mfa-enable-failed = Kon MFA niet inschakelen
auth-mfa-disable-failed = Kon MFA niet uitschakelen
auth-mfa-backup-codes-failed = Kon back-upcodes niet opnieuw genereren
auth-passkey-load-failed = Kon passkeys niet laden
auth-passkey-not-supported-browser = Passkeys worden niet ondersteund in deze browser
auth-passkey-not-supported-device = Passkeys worden niet ondersteund op dit apparaat
auth-passkey-max-reached = Maximaal aantal passkeys bereikt (10)
auth-passkey-registered = Passkey "{ $name }" geregistreerd
auth-passkey-registration-not-allowed = Registratie is geannuleerd of niet toegestaan
auth-passkey-already-registered = Deze passkey is al geregistreerd
auth-passkey-registration-cancelled = Registratie is geannuleerd
auth-passkey-register-failed = Kon passkey niet registreren
auth-passkey-login-success = Aangemeld met passkey
auth-passkey-auth-not-allowed = Authenticatie is geannuleerd of niet toegestaan
auth-passkey-none-registered = Geen passkeys geregistreerd voor dit account
auth-passkey-auth-cancelled = Authenticatie is geannuleerd
auth-passkey-login-failed = Kon niet aanmelden met passkey
auth-passkey-name-required = Naam voor de passkey is verplicht
auth-passkey-name-too-long = Naam van de passkey mag maximaal 100 tekens bevatten
auth-passkey-renamed = Passkey hernoemd
auth-passkey-rename-failed = Kon passkey niet hernoemen
auth-passkey-delete-password-required = Wachtwoord vereist om een passkey te verwijderen
auth-passkey-deleted = Passkey verwijderd
auth-passkey-incorrect-password = Onjuist wachtwoord
auth-passkey-delete-failed = Kon passkey niet verwijderen
ticket-data-load-failed = Ticket kon niet worden geladen. Probeer het later opnieuw.
plugins-load-failed = Kon plug-ins niet laden
search-failed = Zoeken is mislukt. Probeer het opnieuw.
auth-autologin-prompt = Meld je aan met je inloggegevens.
auth-login-rate-limited = Te veel verzoeken. Wacht even.
# MACHINE TRANSLATION, pending native review
auth-mfa-rate-limited = Te veel MFA-pogingen. Probeer het later opnieuw.
auth-mfa-rate-limited-retry = Te veel MFA-pogingen. Probeer het over { $seconds } seconden opnieuw.
auth-mfa-failed = MFA-verificatie mislukt. Probeer het opnieuw.
auth-login-network-error = Netwerkfout. Controleer je verbinding.
auth-login-backup-codes-low = Aanmelding gelukt. Genereer je back-upcodes binnenkort opnieuw, je hebt er nog 2 of minder.
ticket-audio-play-failed = Audio kon niet worden afgespeeld
asset-modal-load-failed = Activa konden niet worden geladen. Probeer het opnieuw.
project-modal-load-failed = Projecten konden niet worden geladen. Probeer het later opnieuw.
user-profile-load-failed = Gebruikersinformatie kon niet worden geladen
# R2 filter facets + ticket columns
filter-facet-title = Titel
filter-facet-status = Status
filter-facet-priority = Prioriteit
filter-facet-assignee = Toegewezen aan
# MACHINE TRANSLATION, pending native review
filter-facet-requester = Aanvrager
filter-facet-sla = SLA
filter-facet-cycle = Cyclus
filter-assignee-unassigned = Niet toegewezen
filter-assignee-loading = Laden…
filter-cycle-option = Cyclus #{ $id }
filter-summary-n-selected = { $count } geselecteerd
tickets-column-id = #
tickets-column-id-description = Ticketnummer
tickets-column-title = Titel
tickets-column-title-description = Ticketonderwerp
tickets-column-status = Status
tickets-column-status-description = Workflowstatus
tickets-column-priority = Prioriteit
tickets-column-priority-description = Prioriteit
tickets-column-assignee = Toegewezen aan
tickets-column-assignee-description = Wie het ticket bezit
tickets-column-requester = Aanvrager
tickets-column-requester-description = Wie het ticket meldde
tickets-column-category = Categorie
tickets-column-category-description = Categorie van het ticket
tickets-column-cycle = Cyclus
tickets-column-cycle-description = Cyclus-lidmaatschap
tickets-column-due-date = Vervaldatum
tickets-column-due-date-description = Kalender-deadline
tickets-column-last-activity = Bijgewerkt
tickets-column-last-activity-description = Wanneer het ticket voor het laatst veranderde
tickets-column-created-at = Aangemaakt
tickets-column-created-at-description = Wanneer het ticket werd geopend
tickets-column-sla = SLA
tickets-column-sla-description = SLA-pil (groen / amber / rood)
tickets-column-kb-gap = KB
tickets-column-kb-gap-description = Kennislacune-signaal
tickets-column-devices = Activa
tickets-column-devices-description = Aantal betrokken activa
tickets-column-recurrence = Herh.
tickets-column-recurrence-description = Markering voor terugkerend ticket

# Backend HTTP error responses (R3)
backend-error-auth-required = Authenticatie vereist.
backend-error-user-not-found = Gebruikersaccount niet gevonden.
backend-error-comment-fetch-failed = Reacties laden mislukt.
backend-error-comment-create-failed = Reactie maken mislukt.
backend-error-comment-not-found = Reactie niet gevonden.
backend-error-internal-note-forbidden = Alleen medewerkers kunnen interne notities toevoegen.
backend-error-attachment-not-found = Bijlage niet gevonden.
backend-error-attachment-delete-failed = Bijlage verwijderen mislukt.

# S2 backend handler error sweep
backend-error-validation = Validatiefout.
backend-error-passkey-max-reached = Maximaal aantal passkeys bereikt.
backend-error-bad-request = Ongeldig verzoek.
backend-error-search-failed = Zoeken is mislukt.
backend-error-search-rebuild-failed = Index opnieuw opbouwen is mislukt.

# S1 frontend registries + defaults
builtin-view-my-open-name = Mijn openstaande
builtin-view-my-open-description = Aan jou toegewezen openstaande tickets
builtin-view-all-active-name = Alle actieve
builtin-view-all-active-description = Elk ticket dat niet is opgelost of geannuleerd
builtin-view-all-tickets-name = Alle tickets
# MACHINE TRANSLATION, pending native review
builtin-view-all-tickets-description = Elk ticket behalve samengevoegde, opgeloste en geannuleerde inbegrepen
builtin-view-unassigned-name = Niet toegewezen
builtin-view-unassigned-description = Actieve tickets zonder toegewezen persoon
builtin-view-overdue-name = Te laat
builtin-view-overdue-description = Actieve tickets waarvan de vervaldatum is verstreken
# Machinevertaling, te controleren door moedertaalspreker.
builtin-view-my-day-name = Mijn dag
builtin-view-my-day-description = Je openstaande tickets die voor de dag gepland zijn
views-display-menu-sort = Sorteren
views-display-menu-sort-due = Vervaldatum
views-display-menu-sort-priority = Prioriteit
views-display-menu-sort-updated = Bijgewerkt
views-display-menu-sort-created = Aangemaakt
views-display-menu-sort-asc = Oplopend
views-display-menu-sort-desc = Aflopend
views-display-menu-sort-direction-aria = Sorteerrichting
views-display-menu-group-due = Vervaldatum
tickets-due-overdue = Te laat
tickets-due-today = Vandaag
tickets-due-tomorrow = Morgen
tickets-due-this-week = Deze week
tickets-due-later = Later
tickets-due-none = Geen datum
ticket-list-my-day-nothing-today = Niets gepland voor vandaag. Geef een ticket een vervaldatum om je dag te plannen.
builtin-view-triage-name = Triage
# MACHINE TRANSLATION, pending native review
builtin-view-triage-description = Nieuwe aanvragen die nog niemand heeft opgepakt
builtin-view-calendar-name = Agenda
# MT: pending native review (nl-NL)
builtin-view-calendar-description = Tickets op de dag waarvoor ze gepland zijn
builtin-view-dashboard-created-name = Aangemaakt
builtin-view-dashboard-created-description = Tickets aangemaakt binnen het dashboardtijdsvenster
builtin-view-dashboard-resolved-name = Opgelost
builtin-view-dashboard-resolved-description = Tickets opgelost binnen het dashboardtijdsvenster
builtin-view-dashboard-open-name = Open
builtin-view-dashboard-open-description = Tickets die nog niet zijn gesloten
workflow-category-triage = Triage
workflow-category-backlog = Wachtrij
workflow-category-active = Actief
workflow-category-in-review = In review
workflow-category-done = Klaar
workflow-category-cancelled = Geannuleerd
workflow-category-merged = Samengevoegd
tickets-category-none = Geen categorie
tickets-menu-flag-for-docs = Markeren voor documentatie
tickets-menu-delete = Ticket verwijderen
docs-author-system = Systeem
docs-untitled-page = Zonder titel
profile-role-user-label = Gebruiker
profile-role-user-description = Kan tickets aanmaken en toegewezen middelen bekijken
profile-role-technician-label = Agent
profile-role-technician-description = Kan tickets en activa beheren en andere gebruikers helpen
profile-role-admin-label = Beheerder
profile-role-admin-description = Volledige toegang tot alle systeemfuncties en gebruikersbeheer
tickets-grouping-no-cycle = Geen cyclus
list-grouping-none = No grouping
list-grouping-trigger = Group by
views-column-picker-trigger = Columns
views-column-picker-reset = Reset columns
views-column-resize-handle-tooltip = Drag to resize
assets-list-grouping-status = Status
assets-list-grouping-warranty = Warranty
assets-list-grouping-kind = Type
assets-list-grouping-manufacturer = Manufacturer
assets-list-grouping-manufacturer-none = No manufacturer
assets-list-grouping-location = Location
assets-list-grouping-location-none = No location
assets-list-grouping-primary-user = Primary user
# Vlootplanning-lenzen (machine, na te kijken door moedertaalspreker).
assets-list-grouping-os = OS-familie
assets-list-grouping-warranty-window = Garantievenster
assets-list-grouping-compliance = Naleving
assets-list-os-windows = Windows
assets-list-os-macos = macOS
assets-list-os-linux = Linux
assets-list-os-ios = iOS / iPadOS
assets-list-os-android = Android
assets-list-os-other = Overig
assets-list-warranty-window-expired = Verlopen
assets-list-warranty-window-expiring-30d = Verloopt binnen 30 dagen
assets-list-warranty-window-expiring-90d = Verloopt binnen 90 dagen
assets-list-warranty-window-active = Onder garantie
assets-list-warranty-window-unknown = Geen garantiedatum
assets-list-compliance-unknown = Onbekend
# Uitrol aanmaken (machine, na te kijken door moedertaalspreker).
asset-rollout-bulk-action = {$count ->
    [one] Uitrol aanmaken (1)
   *[other] Uitrol aanmaken ({$count})
  }
asset-rollout-title = Uitrol aanmaken
asset-rollout-summary = {$count ->
    [one] 1 apparaat krijgt een ticket in een nieuw project.
   *[other] {$count} apparaten krijgen elk een ticket in een nieuw project.
  }
asset-rollout-name-label = Naam van uitrol
asset-rollout-name-placeholder = bijv. Windows 10-vernieuwing
asset-rollout-state-label = Beginstatus
asset-rollout-priority-label = Prioriteit
asset-rollout-create-action = {$count ->
    [one] Uitrol aanmaken (1 ticket)
   *[other] Uitrol aanmaken ({$count} tickets)
  }
asset-rollout-created = {$count ->
    [one] Uitrol aangemaakt met 1 ticket
   *[other] Uitrol aangemaakt met {$count} tickets
  }
asset-rollout-create-failed = Uitrol aanmaken mislukt
# Mobiele planning (machine, na te kijken door moedertaalspreker).
asset-planning-mobile-hint = Tik op een { $axis }-groep om de apparaten te bekijken en uit te rollen.
asset-planning-mobile-back = Terug
# Mobiele lijst filter/groepeer-sheet (machine, na te kijken door moedertaalspreker).
list-mobile-filter-group-title = Filteren en groeperen
list-mobile-group-by = Groeperen op
list-mobile-filters = Filters
list-mobile-filter-done = Klaar
tickets-grouping-all = Alle

# T batch: final sweep
error-api-server = Er is een serverfout opgetreden. Probeer het later opnieuw.
error-api-validation = De opgegeven gegevens zijn ongeldig.
error-api-generic = Er is een fout opgetreden bij het verwerken van uw verzoek.
plugin-loader-error = Plugins laden is mislukt.
seed-welcome-page-title = Welkom bij Nosdesk
email-notice-security = Beveiligingsmelding
email-notice-security-critical = Kritieke beveiligingsmelding
email-notice-getting-started = Aan de slag
email-notice-success = Geslaagd
email-link-fallback-prompt = Of kopieer en plak deze link in uw browser:
email-footer-rights = Alle rechten voorbehouden.
email-footer-automated = Dit is een geautomatiseerd bericht. Reageer hier niet rechtstreeks op.
# TODO: translate
email-footer-help = Help
# Testmail (machine, nog na te kijken door moedertaalspreker).
email-test-message-subject = [{ $app }] Testmail
email-test-message-headline = Een testmail van { $app }
email-test-message-body = Zo ziet e-mail van { $app } eruit, met je huisstijl bovenaan en je kleur op de knoppen.
email-test-message-delivered = Hij is bij je aangekomen, dus versturen werkt.
email-test-message-server = Verstuurd via { $server } als { $from }.
email-test-message-cta = { $app } openen
# Anti-phishing trust line in the email footer. Carries inline markup
# (emphasis span + mailto link); preserve the tags and the literal
# Standaard anti-phishingnotitie in de e-mailvoettekst (machine, na te
# kijken door een moedertaalspreker). { $brand_name } en { $domain }
# worden ingevuld.
email-security-note-default = { $brand_name } stuurt u alleen ooit e-mail vanaf { $domain }. We vragen u nooit om uw wachtwoord of inlogcode per e-mail. Als een bericht verdacht lijkt, klik dan op geen enkele link en meld het bij uw IT-afdeling.
markdown-embed-depth-limit = [Limiet voor insluitdiepte bereikt]
markdown-embed-circular = [Circulaire insluiting gedetecteerd]
markdown-embed-reference = Ingesloten: { $title }
markdown-embed-reference-fallback = [Ingesloten: { $title }]

# V batch: editor plugins + SSE
editor-embed-empty-document = Leeg document
editor-embed-load-failed = Document laden is mislukt
editor-embed-render-failed = Kan deze pagina niet weergeven
editor-embed-open-document = Document openen
editor-loading = Laden…
sse-connection-failed = Verbinding mislukt.
sse-no-auth-token = Niet aangemeld.
auth-microsoft-logout-failed = Microsoft afmelden is mislukt.
editor-ticket-link-not-found = Ticket #{ $id } niet gevonden
# MACHINE TRANSLATION, pending native review
editor-ticket-link-unavailable = Ticket niet gevonden

# W batch: pluralization fixes
notifications-inbox-unread-count =
    { $count ->
        [one] { $count } ongelezen melding
       *[other] { $count } ongelezen meldingen
    }
gantt-tickets-in-view =
    { $count ->
        [one] { $count } ticket zichtbaar
       *[other] { $count } tickets zichtbaar
    }
bulk-bar-select-all-matching = Alle { $count } selecteren
bulk-bar-clear = Wissen
bulk-bar-selected-generic =
    { $count ->
        [one] { $count } geselecteerd
       *[other] { $count } geselecteerd
    }
bulk-bar-all-selected-generic = Alle { $count } geselecteerd
bulk-bar-tickets-selected =
    { $count ->
        [one] { $count } ticket geselecteerd
       *[other] { $count } tickets geselecteerd
    }
bulk-bar-tickets-all-selected = Alle { $count } tickets geselecteerd
bulk-bar-users-selected =
    { $count ->
        [one] { $count } gebruiker geselecteerd
       *[other] { $count } gebruikers geselecteerd
    }
bulk-bar-users-all-selected = Alle { $count } gebruikers geselecteerd
bulk-bar-devices-selected =
    { $count ->
        [one] { $count } apparaat geselecteerd
       *[other] { $count } apparaten geselecteerd
    }
bulk-bar-devices-all-selected = Alle { $count } activa geselecteerd
inbox-no-unread = U hebt geen ongelezen meldingen.
gantt-tickets-of-total-in-view =
    { $count ->
        [one] { $visible } van { $count } ticket zichtbaar
       *[other] { $visible } van { $count } tickets zichtbaar
    }
# Eenvoudig totaal voor de verticale tijdlijn (machinevertaling, nog na te kijken).
gantt-tickets-total =
    { $count ->
        [one] { $count } ticket
       *[other] { $count } tickets
    }
saved-view-name-this = Geef deze weergave een naam
saved-view-copy-suffix = Kopie van { $name }

# Tickets samenvoegen.
merge-notification-customer-template = We voegen uw verzoek samen met een gerelateerd ticket zodat ons team in één keer kan reageren. We houden u op de hoogte in dit gesprek.
ticket-merge-dialog-title = { $count ->
    [one] 1 ticket samenvoegen
   *[other] { $count } tickets samenvoegen
  }
ticket-merge-destination-label = Doelticket
ticket-merge-reason-label = Reden (optioneel)
ticket-merge-reason-placeholder = Wat verbindt deze tickets?
ticket-merge-notify-customer-label = De klant laten weten dat hun ticket is samengevoegd
ticket-merge-notify-customer-help = Stuurt een opgeslagen antwoord op het bestaande gesprek van elk bronticket. Standaard uit.
ticket-merge-submit-button = { $count } tickets samenvoegen
ticket-merge-cancel-button = Annuleren
ticket-merge-conflict-toast = Sommige van deze tickets zijn gewijzigd sinds u dit venster opende. Vernieuw en probeer opnieuw.
ticket-merge-error-toast = Kan de tickets niet samenvoegen. Probeer het opnieuw.
# Toast, samenvoegnotitie en banner (machine, na te kijken door moedertaalspreker).
ticket-merge-success-toast = { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  } samengevoegd in #{ $target_id }
ticket-merge-marker-comment-header = { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  } samengevoegd in dit ticket
ticket-merge-marker-incoming-from = Afkomstig van:
ticket-merge-banner-merged-into-no-actor = Dit ticket is op { $when } samengevoegd in #{ $target_id }.
ticket-merge-banner-merged-into-another-no-actor = Dit ticket is op { $when } samengevoegd met een ander ticket.
ticket-merge-banner-merged-into = Dit ticket is samengevoegd in #{ $target_id } door { $actor } op { $when }.
# MACHINE TRANSLATION, pending native review
ticket-merge-banner-merged-into-another = Dit ticket is door { $actor } op { $when } samengevoegd met een ander ticket.
ticket-merge-banner-open-destination = Doelticket openen
ticket-merge-sidebar-merged-in = Samengevoegd in
ticket-merge-toast-just-merged = Dit ticket is zojuist samengevoegd in #{ $target_id }.
ticket-list-bulk-merge = Samenvoegen
ticket-activity-phrase-merged = heeft { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  } samengevoegd in dit ticket
ticket-activity-phrase-merged-into = heeft dit ticket samengevoegd in #{ $target_id }
# Merge notice sent (machine, pending native review)
ticket-activity-phrase-merge-notice-sent = heeft een samenvoegingsmelding verstuurd

# Regels-engine (docs/rules-and-actions-plan.md).

route-title-admin-rules = Regels
route-title-admin-rules-activity = Regelactiviteit
route-title-admin-rules-new = Nieuwe regel
route-title-admin-rules-edit = Regel bewerken

# Regels en het dialoogvenster Acties op tickets, herziene teksten (machine, na te kijken door een moedertaalspreker).
admin-rules-title = Regels
admin-rules-help-intro = Een regel is een reeks stappen, zoals een antwoord en een prioriteitswijziging. De regel kan vanzelf worden uitgevoerd wanneer er iets met een ticket gebeurt, of een agent kan hem met de hand toepassen.
admin-rules-new-cta = Nieuwe regel
admin-rules-activity-cta = Recente activiteit
admin-rules-search-placeholder = Zoek regels op naam
admin-rules-filter-trigger-all = Alle triggers
admin-rules-filter-state-all = Alle statussen
admin-rules-trigger-manual = Handmatig
admin-rules-trigger-ticket-created = Bij aanmaken ticket
admin-rules-trigger-ticket-updated = Bij wijzigen ticket
admin-rules-trigger-ticket-replied = Bij antwoord
admin-rules-trigger-time-elapsed = Tijd verstreken
admin-rules-state-draft = Concept
# MACHINE TRANSLATION, pending native review
admin-rules-state-dry-run = Testrun
admin-rules-state-live = Actief
admin-rules-state-archived = Gearchiveerd
admin-rules-col-name = Naam
admin-rules-col-trigger = Trigger
admin-rules-col-state = Status
admin-rules-col-last-fired = Laatst uitgevoerd
admin-rules-col-fire-count = Uitvoeringen
admin-rules-last-fired-never = Nooit
admin-rules-empty-title = Nog geen regels
admin-rules-empty-archived = Geen gearchiveerde regels.
admin-rules-empty-hint = Regels kunnen verzoeken bij binnenkomst beantwoorden, taggen en verdelen, of met de hand worden toegepast via de knop Acties van een ticket. Begin met een kant-en-klare regel of maak je eigen regel en kies daarna wanneer die wordt uitgevoerd.
admin-rules-error-load = Kan de regelslijst niet laden.
admin-rules-error-archive = Kan deze regel niet archiveren.
admin-rules-error-restore = Kan deze regel niet herstellen.
admin-rules-error-transition = Kan de regel niet bijwerken.
admin-rules-toast-archived = { $name } gearchiveerd.
admin-rules-toast-restored = { $name } is terug als concept.
admin-rules-action-archive-tooltip = Archiveren
admin-rules-archive-confirm-title = Regel archiveren?
admin-rules-archive-confirm-body = { $name } staat niet meer onder Acties op tickets. De activiteit blijft in het logboek.
admin-rules-archive-confirm-button = Archiveren

admin-rules-activity-title = Regelactiviteit
admin-rules-activity-help = Elke keer dat een regel wordt uitgevoerd, komt er hier een rij bij. Open een rij om te zien wat de regel deed.
admin-rules-activity-back = Terug naar regels
admin-rules-activity-error-load = Kan het activiteitenlogboek niet laden.
admin-rules-activity-empty-title = Nog geen activiteit
admin-rules-activity-empty-hint = Uitvoeringen verschijnen hier zodra er een regel is uitgevoerd.
admin-rules-activity-filter-all = Alle statussen
admin-rules-activity-limit = Laatste { $n }
admin-rules-activity-inspector-empty = Er is niets vastgelegd voor deze uitvoering.
admin-rules-activity-status-succeeded = Geslaagd
admin-rules-activity-status-dry-run = Testrun
admin-rules-activity-status-skipped-preflight = Overgeslagen vóór uitvoering
admin-rules-activity-status-skipped-condition-unmet = Overgeslagen: niet aan de voorwaarden voldaan
admin-rules-activity-status-suppressed-recursion-budget = Gestopt: te veel regels achter elkaar
admin-rules-activity-status-suppressed-loop-guard = Gestopt: zou in een lus draaien
admin-rules-activity-status-failed = Mislukt
admin-rules-toast-created = { $name } aangemaakt.
admin-rules-toast-saved = { $name } opgeslagen.
admin-rules-toast-live = { $name } is actief.
admin-rules-toast-paused = { $name } is gepauzeerd.
admin-rules-go-live = Activeren
admin-rules-pause = Pauzeren
admin-rules-restore = Herstellen
admin-rules-activity-row-by-agent = Op ticket #{ $ticket_id } toegepast door een agent
admin-rules-activity-row-automatic = Automatisch uitgevoerd op ticket #{ $ticket_id }
admin-rules-starters-cta = Kant-en-klare regels bekijken
admin-rules-starters-title = Kant-en-klare regels
admin-rules-starters-description = Kant-en-klare regels die je als concept toevoegt en aanpast voordat ze actief worden.
admin-rules-starters-add = Toevoegen
admin-rules-starters-added = Toegevoegd
admin-rules-starters-toast = { $name } toegevoegd als concept.
admin-rules-starters-error = Kan die regel niet toevoegen.
admin-rules-starters-error-load = Kan de kant-en-klare regels niet laden.
# Machine, pending native review
backend-error-starter-status-missing = Deze kant-en-klare regel zet tickets op een status in de categorie { $category }, en je werkruimte heeft er geen. Voeg er een toe in Workflow en probeer het opnieuw.
admin-rules-activity-rule-unknown = Verwijderde regel
admin-rules-activity-row-by-person = Op ticket #{ $ticket_id } toegepast door { $name }
admin-rules-activity-what-it-did = Wat de regel deed
admin-rules-activity-open-ticket = Ticket openen
admin-rules-activity-open-rule = Regel openen
admin-rules-activity-skipped = Overgeslagen door de agent: { $step }
admin-rules-activity-did-status = Status op { $status } gezet
admin-rules-activity-did-status-unknown = Status gewijzigd
admin-rules-activity-did-assign = Toegewezen aan { $name }
admin-rules-activity-did-assign-unknown = Ticket toegewezen
admin-rules-activity-did-unassign = Toewijzing verwijderd
admin-rules-activity-did-add-tags =
    { $count ->
        [one] Tag { $tags } toegevoegd
       *[other] Tags { $tags } toegevoegd
    }
admin-rules-activity-did-add-tags-unknown =
    { $count ->
        [one] Een tag toegevoegd
       *[other] { $count } tags toegevoegd
    }
admin-rules-activity-did-remove-tags =
    { $count ->
        [one] Tag { $tags } verwijderd
       *[other] Tags { $tags } verwijderd
    }
admin-rules-activity-did-remove-tags-unknown =
    { $count ->
        [one] Een tag verwijderd
       *[other] { $count } tags verwijderd
    }
admin-rules-activity-did-priority = Prioriteit op { $priority } gezet
admin-rules-activity-did-reply = De aanvrager geantwoord
admin-rules-activity-did-note = Interne notitie toegevoegd
admin-rules-activity-did-message = Antwoord of notitie geplaatst

ticket-activity-phrase-rule-applied = heeft regel "{ $rule }" toegepast
ticket-activity-phrase-rule-applied-dry-run = heeft regel "{ $rule }" als testrun bekeken

# Regels en het dialoogvenster Acties op tickets, herziene teksten (machine, na te kijken door een moedertaalspreker).
ticket-actions-button = Acties
ticket-actions-dialog-title = Een actie toepassen
ticket-actions-dialog-empty = Er zijn nog geen acties beschikbaar.
ticket-actions-dialog-cancel = Annuleren
ticket-actions-dialog-apply = Toepassen
ticket-actions-success-toast = "{ $rule }" toegepast.
ticket-actions-dialog-description = Bekijk wat een actie met dit ticket doet voordat je hem toepast.
ticket-actions-dialog-list-label = Beschikbare acties
ticket-actions-dialog-search-placeholder = Zoek een actie
ticket-actions-dialog-no-match = Geen acties gevonden.
ticket-actions-dialog-steps-label = Deze actie gaat:
ticket-actions-error = Kan deze actie niet toepassen.
ticket-actions-step-reply = De aanvrager antwoorden
ticket-actions-step-note = Een interne notitie toevoegen
ticket-actions-step-status = De status op { $status } zetten
ticket-actions-step-status-unknown = De status wijzigen
ticket-actions-step-assign = Toewijzen aan { $name }
ticket-actions-step-assign-unknown = Toewijzen aan een bepaalde persoon
ticket-actions-step-unassign = De toegewezen persoon verwijderen
# A name inside a sentence, such as a tag a rule step adds (machine, pending native review)
rule-step-quoted-name = ‘{ $name }’
ticket-actions-step-add-tags =
    { $count ->
        [one] De tag { $tags } toevoegen
       *[other] De tags { $tags } toevoegen
    }
ticket-actions-step-add-tags-unknown =
    { $count ->
        [one] Een tag toevoegen
       *[other] { $count } tags toevoegen
    }
ticket-actions-step-remove-tags =
    { $count ->
        [one] De tag { $tags } verwijderen
       *[other] De tags { $tags } verwijderen
    }
ticket-actions-step-remove-tags-unknown =
    { $count ->
        [one] Een tag verwijderen
       *[other] { $count } tags verwijderen
    }
ticket-actions-step-priority = De prioriteit op { $priority } zetten
ticket-actions-reply-edit = Antwoord bewerken
ticket-actions-reply-edit-label = Antwoord
ticket-actions-reply-edit-hint = Variabelen zoals {"{{"}customer_name{"}}"} worden ingevuld bij het verzenden.
ticket-actions-reply-empty = Schrijf een antwoord of vink deze stap uit.
ticket-actions-step-assign-team = Toewijzen aan het lid van { $team } met de minste open tickets
ticket-actions-step-assign-team-unknown = Toewijzen aan iemand in een team
ticket-actions-note-edit = Notitie bewerken
ticket-actions-note-edit-label = Notitie
ticket-actions-note-empty = Schrijf een notitie of vink deze stap uit.


# Regels en het dialoogvenster Acties op tickets, herziene teksten (machine, na te kijken door een moedertaalspreker).
admin-rule-editor-title-new = Nieuwe regel
admin-rule-editor-title-edit = "{ $name }" bewerken
admin-rule-editor-back = Terug naar regels
admin-rule-editor-save = Opslaan
admin-rule-editor-section-name = Wat
admin-rule-editor-section-trigger = Wanneer
admin-rule-editor-section-actions = Dan doe je
admin-rule-editor-section-state = Status
admin-rule-editor-name-label = Naam
admin-rule-editor-name-placeholder = Bevestigen en escaleren naar het netwerkteam
admin-rule-editor-description-label = Beschrijving (optioneel)
admin-rule-editor-description-placeholder = Een korte notitie over wanneer je deze regel gebruikt.
admin-rule-editor-trigger-label = Trigger
admin-rule-editor-actions-add = Stap toevoegen
admin-rule-editor-actions-empty = Deze regel heeft minstens één stap nodig.
admin-rule-editor-action-remove = Stap verwijderen
admin-rule-editor-error-save = Kan de regel niet opslaan.
admin-rule-editor-override-self-ref = Opslaan, ook al wijzigt deze regel een veld dat hij ook controleert
admin-rule-editor-priority-label = Uitvoeringsvolgorde (laagste eerst)
admin-rule-editor-trigger-manual-summary = Wanneer een agent hem toepast via de knop Acties op een ticket.
admin-rule-editor-state-new = Nieuwe regels beginnen als concept. Sla deze op en klik dan op Activeren.
admin-rule-editor-state-draft = Concept. Agents zien hem nog niet.
admin-rule-editor-state-paused = Gepauzeerd. Agents zien hem niet.
admin-rule-editor-state-live = Actief. Agents kunnen hem op elk ticket toepassen via de knop Acties.
admin-rule-editor-state-archived = Gearchiveerd. Agents zien hem niet, en hij kan pas worden bewerkt als je hem herstelt.
admin-rule-editor-action-reply = Antwoorden
admin-rule-editor-action-set-status = Status instellen
admin-rule-editor-action-assign = Toewijzen
admin-rule-editor-action-unassign = Toewijzing verwijderen
admin-rule-editor-action-add-tags = Tags toevoegen
admin-rule-editor-action-remove-tags = Tags verwijderen
admin-rule-editor-action-set-priority = Prioriteit instellen
admin-rule-editor-action-stop-processing = Hier stoppen
admin-rule-editor-reply-public = Openbaar antwoord aan de aanvrager
admin-rule-editor-reply-internal = Interne notitie
admin-rule-editor-reply-placeholder = Hallo {"{{"}customer_name{"}}"}, ...
admin-rule-editor-status-placeholder = Kies een status
admin-rule-editor-assign-to = Toewijzen aan
admin-rule-editor-assign-person = Een persoon
admin-rule-editor-assign-team = Een team: wie de minste open tickets heeft
admin-rule-editor-person-placeholder = Kies een persoon
admin-rule-editor-team-placeholder = Kies een team
admin-rule-editor-team-hint = Het ticket gaat naar het teamlid met de minste open tickets.
admin-rule-editor-tags-placeholder = Kies tags
admin-rule-editor-steps-incomplete = Maak de gemarkeerde stappen hieronder af en sla opnieuw op.
admin-rule-editor-step-needs-reply = Schrijf het antwoord.
admin-rule-editor-step-needs-status = Kies een status.
admin-rule-editor-step-needs-person = Kies wie je wilt toewijzen.
admin-rule-editor-step-needs-team = Kies een team.
admin-rule-editor-step-needs-tags = Kies minstens één tag.
asset-catalog-col-model = Model
asset-catalog-col-type = Type
asset-catalog-col-part-number = Onderdeelnummer
asset-catalog-filter-all = Alle
asset-catalog-manage-manufacturers = Fabrikanten

# MACHINE TRANSLATION, pending native review (user contact fields)
admin-nav-user-fields-title = Gebruikersvelden
admin-nav-user-fields-description = Definieer aangepaste contactvelden die op elk gebruikersprofiel verschijnen
route-title-admin-user-fields = Gebruikersvelden
admin-user-fields-title = Gebruikersvelden
admin-user-fields-description = Definieer de aangepaste contactvelden op elk gebruikersprofiel. Standaardvelden (naam, e-mail, telefoon, adres, functie, afdeling) zijn altijd beschikbaar; voeg hier je eigen velden toe. Velden die door directorysynchronisatie worden gevuld, zijn alleen-lezen.
admin-user-fields-back-label = Terug naar beheer
admin-user-fields-saved = Gebruikersvelden opgeslagen
admin-user-fields-error-load = Laden van gebruikersvelden mislukt
admin-user-fields-error-save = Opslaan van gebruikersvelden mislukt
admin-user-fields-conflict-title = Bestaande waarden beïnvloed
admin-user-fields-conflict-message = { $count } gebruikersprofiel(en) hebben waarden die niet meer bij dit schema passen. Toch opslaan? Je kunt de betreffende waarden daarna corrigeren of wissen.
admin-user-fields-conflict-confirm = Toch opslaan
user-contact-title = Contactgegevens
user-contact-synced-badge = Gesynchroniseerd vanuit directory
user-contact-field-job-title = Functie
user-contact-field-organization = Organisatie
user-contact-field-department = Afdeling
user-contact-no-custom-fields = Geen aangepaste velden gedefinieerd. Beheerders kunnen ze toevoegen onder Gebruikersvelden.
user-contact-saved = Contactgegevens opgeslagen
user-contact-error-load = Laden van contactgegevens mislukt
user-contact-error-save = Opslaan van contactgegevens mislukt

# MACHINE TRANSLATION, pending native review (user phones + addresses)
user-phones-title = Telefoonnummers
user-phones-add = Telefoon toevoegen
user-phones-add-placeholder = Telefoonnummer
user-phones-primary = Primair
user-phones-set-primary = Primair maken
user-phones-empty = Geen telefoonnummers.
user-phones-type-work = Werk
user-phones-type-mobile = Mobiel
user-phones-type-other = Overig
user-phones-confirm-title = Telefoonnummer verwijderen
user-phones-confirm-message = { $phone } verwijderen?
user-phones-error-load = Laden van telefoonnummers mislukt
user-phones-error-save = Opslaan van telefoonnummer mislukt
user-phones-error-delete = Verwijderen van telefoonnummer mislukt
user-addresses-title = Adressen
user-addresses-add = Adres toevoegen
user-addresses-primary = Primair
user-addresses-set-primary = Primair maken
user-addresses-empty = Geen adressen.
user-addresses-type-work = Werk
user-addresses-type-home = Thuis
user-addresses-type-other = Overig
user-addresses-field-street = Straat
user-addresses-field-city = Plaats
user-addresses-field-region = Staat / regio
user-addresses-field-postal = Postcode
user-addresses-field-country = Land
user-addresses-confirm-title = Adres verwijderen
user-addresses-confirm-message = Dit adres verwijderen?
user-addresses-error-load = Laden van adressen mislukt
user-addresses-error-save = Opslaan van adres mislukt
user-addresses-error-delete = Verwijderen van adres mislukt
# MACHINE TRANSLATION, pending native review (native asset groups)
assets-list-filter-groups-label = Groep
# MT: pending native review (nl-NL)
assets-list-filter-import-label = Import
# MT: pending native review (nl-NL)
assets-list-filter-import-fallback = Een import
assets-list-filter-groups-count =
    { $count ->
        [one] 1 activum
       *[other] { $count } activa
    }
asset-detail-groups-title = Activagroepen
asset-detail-groups-empty = In geen enkele groep.
asset-detail-groups-add-placeholder = Aan een groep toevoegen
asset-detail-groups-remove = Verwijderen uit { $name }
asset-detail-groups-save-error = Bijwerken van activagroepen mislukt
error-store-asset-groups-load = Laden van activagroepen mislukt.

# MACHINE TRANSLATION, pending native review (asset groups admin)
route-title-asset-groups = Activagroepen
admin-asset-groups-new = Nieuwe groep
admin-asset-groups-error-load = Laden van activagroepen mislukt
admin-asset-groups-error-save = Opslaan van activagroep mislukt
admin-asset-groups-error-archive = Archiveren van activagroep mislukt
admin-asset-groups-error-restore = Herstellen van activagroep mislukt
admin-asset-groups-empty-title = Nog geen activagroepen
admin-asset-groups-empty-description = Maak een groep om activa te ordenen en wijs er vervolgens activa aan toe vanaf hun detailpagina's.
admin-asset-groups-member-count =
    { $count ->
        [one] 1 activum
       *[other] { $count } activa
    }
admin-asset-groups-action-edit = Groep bewerken
admin-asset-groups-action-archive = Groep archiveren
admin-asset-groups-action-restore = Herstellen
admin-asset-groups-modal-create-title = Nieuwe activagroep
admin-asset-groups-modal-edit-title = Activagroep bewerken
admin-asset-groups-field-name = Naam
admin-asset-groups-field-name-placeholder = bijv. Uitleenpool
admin-asset-groups-field-description = Beschrijving
admin-asset-groups-field-description-placeholder = Optioneel
admin-asset-groups-field-color = Kleur

# MACHINE TRANSLATION, pending native review (asset groups agent surface)
asset-tabs-groups = Groepen
# MACHINE TRANSLATION, pending native review
asset-tabs-aria = Weergaven van de assetsectie
asset-detail-groups-create-new = Nieuwe groep
asset-detail-groups-create-placeholder = Groepsnaam
asset-detail-groups-create-confirm = Aanmaken
asset-detail-groups-create-error = Aanmaken van groep mislukt

# MACHINE TRANSLATION, pending native review (asset groups layout)
admin-asset-groups-filter-all = Alle
admin-asset-groups-filter-active = Actief
admin-asset-groups-filter-archived = Gearchiveerd
admin-asset-groups-filter-empty = Geen groepen komen overeen met dit filter.
admin-asset-groups-col-members = Activa

# Editor: image upload (imageUploadPlugin / CollaborativeEditor)
editor-image-uploading = { $name } wordt geüpload
# MACHINE TRANSLATION, pending native review
editor-image-align-left = Links uitlijnen
editor-image-align-center = Centreren
editor-image-align-right = Rechts uitlijnen
editor-image-size-half = Halve breedte
editor-image-size-full = Volledige breedte
editor-image-size-reset = Grootte herstellen
editor-image-upload-failed = Uploaden van afbeelding mislukt
editor-image-upload-failed-detail = { $name } kon niet worden geüpload. Probeer het opnieuw.
editor-image-upload-no-target = Sla deze pagina op voordat je afbeeldingen toevoegt
editor-image-upload-no-target-detail = Afbeeldingen horen bij een opgeslagen pagina. Sla deze pagina op en plak de afbeelding opnieuw.
editor-image-upload-invalid = Afbeelding kan niet worden toegevoegd
editor-image-upload-invalid-detail = { $name } is geen ondersteunde afbeelding, of is groter dan 10 MB.
editor-image-upload-anchor-lost = Afbeelding kon niet worden geplaatst
editor-image-upload-anchor-lost-detail = { $name } is geüpload, maar de plek waar je hem plakte is inmiddels gewijzigd. Plak hem opnieuw.
editor-revision-view-aria = Revisie { $revision } wordt getoond, alleen-lezen
editor-revision-viewing-label = Revisie { $revision } wordt getoond
editor-revision-back-to-current = Terug naar huidige versie

# Settings: workspace data export (WorkspaceDataExportCard). Machine-translated, pending native review.
settings-export-title = Werkruimtegegevens exporteren
settings-export-description = Download een volledig archief van de gegevens van deze werkruimte: tickets, reacties, bijlagen, contacten en meer. Handig voordat je het account sluit of voor je eigen administratie.
settings-export-action = Export aanvragen
settings-export-action-new = Nieuwe export aanvragen
settings-export-preparing = Voorbereiden…
settings-export-password-label = Wachtwoord (optioneel)
settings-export-password-hint = Versleutel het archief met een wachtwoord. Je hebt het nodig om het bestand te openen.
settings-export-status-processing = Je export wordt voorbereid. Dit kan enkele minuten duren voor een grote werkruimte.
settings-export-status-ready = Je export is klaar.
settings-export-status-ready-until = Beschikbaar tot { $date }.
settings-export-download = Downloaden
settings-export-status-expired = Je laatste export is verlopen. Vraag een nieuwe aan.
settings-export-status-failed = De export kon niet worden voltooid. Probeer het opnieuw.
settings-export-rate-limited = Je kunt één export per dag aanvragen. Probeer het later opnieuw.
settings-export-in-progress = Er is al een export bezig.
settings-export-success = Je export is klaar om te downloaden.
settings-export-error = Kan de export niet starten. Probeer het opnieuw.

# MACHINE TRANSLATION, pending native review
filter-toggle-clear-hint = { $label }. Klik om te wissen.
# MACHINE TRANSLATION, pending native review
inline-edit-hint = Klik om te bewerken
# MACHINE TRANSLATION, pending native review
form-number-increment = Verhogen
form-number-decrement = Verlagen
# MACHINE TRANSLATION, pending native review
otp-digit-aria = Cijfer { $index } van { $count }
# MACHINE TRANSLATION, pending native review
pagination-controls-nav-aria = Pagina's
pagination-controls-page-n = Pagina { $page }
# MACHINE TRANSLATION, pending native review
toast-region-label = Meldingen ({ $hotkey })
toast-label = Melding
toast-action-alt = { $label }. Druk op { $hotkey } om naar het meldingengebied te gaan.
toast-notification-view = Klik om te bekijken
# MACHINE TRANSLATION, pending native review
common-confirm = Bevestigen
common-n-selected = { $count } geselecteerd
common-actions-menu-aria = Acties
common-sheet-aria = Paneel
common-panel-close = { $title } sluiten
pagination-controls-page-size-all = Alles
pagination-controls-page-input-aria = Paginanummer
inline-edit-placeholder = Tekst invoeren
assignment-picker-search-placeholder = Gebruikers en groepen zoeken
docs-collection-tree-aria = Pagina's
date-picker-calendar-aria = Kalender

# Beheer: Licentie (LicenseCloudView).
# MACHINE TRANSLATION, pending native review
admin-nav-license-title = Licentie
admin-nav-license-description = Licentiestatus, de pushrelay van Nosdesk Cloud en abonnementen.
# MACHINE TRANSLATION, pending native review
admin-nav-plan-billing-title = Abonnement en facturering
admin-nav-plan-billing-description = Proefperiode, betaalmethode en facturen. Opent je Nosdesk-account.
admin-nav-staff-seats-title = Personeelsplaatsen
admin-nav-staff-seats-description = Voeg medewerkers toe en beheer hun plaatsen. Opent je Nosdesk-account.
route-title-admin-license = Licentie
admin-license-title = Licentie
admin-license-description = Waarvoor deze server een licentie heeft, en hoe pushmeldingen de mobiele app bereiken.
admin-license-error-load = Licentiestatus kon niet worden geladen
admin-license-community-title = Community-editie
admin-license-community-body = Alles op deze server werkt zonder licentie: e-mail in en uit, push met je eigen inloggegevens, en één werkruimte.
admin-license-licensed-subtitle = Zelf-gehoste licentie
admin-license-pill-none = Geen licentie
admin-license-pill-active = Actief
admin-license-pill-expired = Verlopen
admin-license-pill-invalid = Ongeldig
admin-license-pill-expiring = { $days ->
    [0] Verloopt vandaag
    [one] Verloopt over 1 dag
   *[other] Verloopt over { $days } dagen
}
admin-license-fact-workspaces = Werkruimtes
admin-license-fact-workspaces-value = { $used } van { $max }
admin-license-fact-expires = Verloopt
admin-license-fact-expired = Verlopen
admin-license-fact-source = Geïnstalleerd
admin-license-source-env = Uit NOSDESK_LICENSE_KEY
admin-license-source-pasted = Geplakt door een beheerder
admin-license-source-linked = Gekoppeld aan Nosdesk Cloud
admin-license-expired-body = Deze licentie is verlopen. Bestaande werkruimtes blijven werken, nieuwe zijn beperkt tot één, en push via Nosdesk Cloud stopt. Verlengen levert een nieuwe sleutel op om hier te plakken.
admin-license-expiring-body = Verlengingen installeren zichzelf zolang deze server Nosdesk Cloud kan bereiken. Lukt dat niet, plak dan de nieuwe sleutel uit je account voordat deze verloopt.
admin-license-open-account = Open je Nosdesk-account
admin-license-env-managed = Ingesteld via NOSDESK_LICENSE_KEY. Wijzig het in de omgeving en herstart.
admin-license-replace = Sleutel vervangen
admin-license-remove = Licentie verwijderen
admin-license-remove-confirm-title = Licentie verwijderen?
admin-license-remove-confirm-body = Deze server keert terug naar de Community-editie. Bestaande werkruimtes blijven werken, maar na de eerste kunnen er geen nieuwe worden aangemaakt, en push via Nosdesk Cloud stopt. Je kunt de sleutel altijd opnieuw plakken.
admin-license-installed = Licentie geïnstalleerd.
admin-license-removed = Licentie verwijderd.
admin-license-error-install = De licentie kon niet worden geïnstalleerd. Probeer het opnieuw.
admin-license-error-remove = De licentie kon niet worden verwijderd. Probeer het opnieuw.
admin-license-reason-malformed = Dit is geen licentiesleutel. Sleutels beginnen met nsk_lic_ en staan op één lange regel.
admin-license-reason-unknown-key = Deze sleutel is ondertekend met een sleutel die deze versie van Nosdesk niet kent. Werk Nosdesk bij en probeer het opnieuw.
admin-license-reason-bad-signature = De handtekening van deze sleutel klopt niet. Kopieer hem opnieuw uit je Nosdesk-account; één gewijzigd teken maakt hem ongeldig.
admin-license-reason-wrong-issuer = Deze sleutel is niet door Nosdesk uitgegeven.
admin-license-reason-invalid-claims = Deze sleutel mist gegevens die een licentie nodig heeft. Geef een nieuwe uit vanuit je Nosdesk-account.
admin-license-reason-expired = Deze sleutel is verlopen. Je Nosdesk-account bevat de huidige.
admin-license-reason-unreadable = Er is een licentiesleutel opgeslagen, maar deze server kan hem niet meer ontsleutelen, meestal omdat de versleutelingssleutel is gewijzigd. Plak de sleutel opnieuw.
admin-license-compare-title = Wat een licentie toevoegt
admin-license-compare-feature = Functie
admin-license-compare-now = Deze server nu
admin-license-compare-licensed = Met een licentie
admin-license-compare-email = E-mail in en uit
admin-license-compare-email-both = Je eigen SMTP en IMAP
admin-license-compare-workspaces = Werkruimtes
admin-license-compare-workspaces-licensed = Zoveel als je abonnement bevat
admin-license-compare-push = Push naar de mobiele app
admin-license-compare-push-now = Je eigen build van de app en inloggegevens
admin-license-compare-push-licensed = De Nosdesk-app, via Nosdesk Cloud
admin-license-compare-support = Ondersteuning
admin-license-compare-support-now = Community
admin-license-compare-support-licensed = Ondersteuning per e-mail
admin-license-pricing = Abonnementen en prijzen
admin-license-paste-title = Licentiesleutel installeren
admin-license-paste-title-replace = Licentiesleutel vervangen
admin-license-paste-label = Licentiesleutel
admin-license-paste-help = Sleutels beginnen met nsk_lic_. Deze server controleert de handtekening zelf voordat hij wordt opgeslagen.
admin-license-paste-submit = Installeren
admin-license-paste-where = Waar vind ik mijn sleutel?
admin-license-cancel = Annuleren
admin-license-push-title = Mobiele push
admin-license-push-body = Hoe meldingen de mobiele Nosdesk-app bereiken. Je eigen inloggegevens bereiken alleen je eigen build van de app; de app uit de App Store en Google Play wordt via Nosdesk Cloud bereikt.
admin-license-push-mode-default = Automatisch
admin-license-push-mode-native = Je inloggegevens
admin-license-push-mode-relay = Nosdesk Cloud
admin-license-push-mode-off = Uit
admin-license-push-env-managed = Ingesteld via NOSDESK_PUSH_MODE ({ $mode }). Wijzig het in de omgeving en herstart.
admin-license-push-error-unavailable = Push kon niet naar die modus overschakelen. Het serverlog vermeldt waarom.
admin-license-push-error-save = De pushmodus kon niet worden opgeslagen. Probeer het opnieuw.
admin-license-push-native-ok = Verstuurt met de inloggegevens van deze server
admin-license-push-native-missing = Er zijn geen APNs- of FCM-inloggegevens ingesteld op deze server, dus in deze modus wordt niets verstuurd.
admin-license-push-off = Push staat uit
admin-license-push-none = Geen push-inloggegevens op deze server
admin-license-push-none-hint = Kies Nosdesk Cloud (vereist een licentie), of stel APNs- en FCM-inloggegevens in voor je eigen build van de app.
admin-license-push-relay-disclosure = In deze modus stuurt de server zijn licentie, zijn instantie-ID, apparaattokens en elke melding zoals die op de telefoon verschijnt naar Nosdesk Cloud, dat ze doorgeeft aan Apple en Google zonder de apparaattokens te bewaren.
admin-license-relay-ok = Verbonden met Nosdesk Cloud
admin-license-relay-idle = Nog niet gebruikt
admin-license-relay-no-license = Licentie vereist
admin-license-relay-no-license-hint = Installeer hierboven een licentie om push via Nosdesk Cloud te versturen.
admin-license-relay-dpa = Verwerkersovereenkomst niet geaccepteerd
admin-license-relay-dpa-hint = Accepteer die in je Nosdesk-account en controleer daarna opnieuw.
admin-license-relay-rejected = Nosdesk Cloud heeft deze licentie niet geaccepteerd
admin-license-relay-rejected-hint = Mogelijk is hij vervangen of opgezegd. Plak de huidige sleutel uit je account.
admin-license-relay-cap = Gebruik voor deze periode overschreden
admin-license-relay-cap-hint = Push gaat verder zodra de volgende periode begint.
admin-license-relay-throttled = Tijdelijk beperkt
admin-license-relay-unreachable = Nosdesk Cloud is niet bereikbaar
admin-license-relay-unreachable-hint = Controleer of deze server uitgaande HTTPS-verzoeken naar api.nosdesk.com kan doen.
admin-license-relay-unexpected = Onverwacht antwoord van Nosdesk Cloud
admin-license-relay-last-success = Laatst gelukt { $when }
admin-license-relay-retry = Opnieuw controleren
admin-license-docs = Lees de installatiehandleiding
admin-license-offline-title = Server zonder internettoegang
admin-license-offline-body = Een licentie wordt op deze server gecontroleerd en hoeft Nosdesk nooit te bereiken: koop er een via je Nosdesk-account op elke willekeurige computer en plak de sleutel hierboven. Vermeld deze instantie-ID als je contact opneemt met ondersteuning.
admin-license-connect = Verbinden met Nosdesk Cloud
admin-license-paste-instead = Heb je een sleutel? Plak die in plaats daarvan
admin-license-connect-code-label = Je code
admin-license-connect-open = Open Nosdesk om goed te keuren
admin-license-connect-help = Of ga op een willekeurig apparaat naar { $url } en voer de code in. Log in, kies een abonnement als je er geen hebt, en keur deze server goed.
admin-license-connect-waiting = Wachten op goedkeuring. De code verloopt over { $time }.
admin-license-connect-denied = De code is geweigerd in je Nosdesk-account. Er is niets geïnstalleerd.
admin-license-connect-expired = De code is verlopen voordat hij werd goedgekeurd.
admin-license-connect-failed = Nosdesk Cloud stuurde een licentie die deze server niet kon installeren. Probeer het opnieuw, of plak de sleutel.
admin-license-connect-again = Opnieuw proberen
admin-license-connect-done = Verbonden. De licentie is geïnstalleerd.
admin-license-connect-error-unreachable = Deze server kon Nosdesk Cloud niet bereiken. Controleer uitgaand HTTPS naar api.nosdesk.com, of plak in plaats daarvan een sleutel.
admin-license-connect-error-unavailable = Nosdesk Cloud is druk. Probeer het over een minuut opnieuw.
admin-license-connect-error-unexpected = Verbinden is mislukt. Probeer het opnieuw, of plak in plaats daarvan een sleutel.
# Verbinden nog niet beschikbaar (machine, na te kijken door moedertaalspreker).
admin-license-connect-not-available = Verbinden met Nosdesk Cloud is nog niet beschikbaar. Plak in plaats daarvan een licentiesleutel.
admin-license-sync-now = Nu synchroniseren
admin-license-sync-last = Verlengingen gecontroleerd { $when }
admin-license-sync-rejected = Nosdesk Cloud heeft deze licentie niet verlengd. Hij blijft werken tot hij verloopt.
admin-license-sync-unreachable = Kon niet controleren op verlengingen. Deze licentie blijft werken tot hij verloopt.
admin-license-sync-updated = Er is een verlengde licentie geïnstalleerd.
admin-license-sync-current = Deze licentie is actueel.
admin-workspaces-community-cap-link = Licentie beheren

# Customer portal (machine, pending native review)
portal-sign-in-title = Inloggen bij { $app }
portal-sign-in-intro = Vul je e-mailadres in en we sturen je een inloglink.
# Machinevertaling, te controleren door moedertaalspreker.
portal-sign-in-intro-sso = Gebruik je { $provider }-account of ontvang een aanmeldlink per e-mail.
portal-sign-in-email-label = E-mail
portal-sign-in-submit = Inloglink sturen
portal-sign-in-sent = Als we je e-mailadres kennen, is er een inloglink onderweg. Kijk in je inbox.
portal-sign-in-use-another = Een ander e-mailadres gebruiken
# MACHINE TRANSLATION, pending native review
portal-sign-in-password = Inloggen met een wachtwoord
portal-sign-in-error = Die inloglink werkte niet. Hij is misschien verlopen of al gebruikt. Vul je e-mailadres in voor een nieuwe.
# MACHINE TRANSLATION, pending native review
portal-sign-in-link-title = Inloggen bij { $app }
portal-sign-in-link-intro = Druk op Doorgaan om het inloggen af te ronden. De link werkt één keer.
portal-sign-in-link-continue = Doorgaan
# Machinevertaling, te controleren door moedertaalspreker.
portal-sso-button = Aanmelden met { $provider }
portal-sso-or = of
portal-sso-error = Aanmelden is niet gelukt. Probeer het opnieuw of vul hieronder je e-mailadres in.
portal-sso-error-domain = Met dat account kun je hier niet aanmelden. Vul hieronder je e-mailadres in.
portal-nav-requests = Mijn verzoeken
portal-nav-help = Help
portal-nav-new = Nieuw verzoek
# (machine, nog na te kijken door moedertaalspreker)
portal-link-session-notice = U hebt deze aanvraag geopend via een link in een e-mail.
portal-link-session-sign-in = Meld u aan om al uw aanvragen te zien
portal-sign-out = Uitloggen
portal-filter-open = Open
portal-filter-closed = Gesloten
portal-requests-empty-title = Nog geen verzoeken
portal-requests-empty-closed = Geen gesloten verzoeken
portal-requests-empty-description = Als je het team om hulp vraagt, verschijnen je verzoeken hier.
portal-requests-load-failed = We konden je verzoeken niet laden. Probeer het zo opnieuw.
portal-updated = Bijgewerkt { $when }
portal-request-number = Verzoek #{ $id }
portal-opened = Geopend { $when }
portal-thread-staff = Supportteam
portal-thread-you = Jij
portal-reply-label = Antwoorden
portal-reply-placeholder = Voeg een antwoord toe voor het team
portal-reply-send = Antwoord sturen
portal-reply-failed = Je antwoord is niet verstuurd. Probeer het opnieuw.
portal-reply-reopens = Als je reageert, wordt deze aanvraag heropend.
portal-merged-into = Deze aanvraag is samengevoegd met aanvraag #{ $number }, waar het gesprek verdergaat.
portal-merged-open = Naar aanvraag #{ $number }
portal-merged-hidden = Deze aanvraag is samengevoegd met een andere en kan hier geen reacties meer ontvangen. Heb je nog hulp nodig? Maak dan een nieuwe aanvraag.
portal-new-reply = Nieuwe reactie
portal-resolve-hint-open = Als het is opgelost, laat het team het weten, dan sluiten zij de aanvraag.
portal-resolve-question = Is het opgelost?
portal-resolve-yes = Ja, het is opgelost
portal-resolve-no = Nee, ik heb nog hulp nodig
portal-resolve-thanks = Bedankt voor het laten weten. Deze aanvraag is gesloten.
portal-resolve-note-label = Nog iets toe te voegen? (optioneel)
portal-resolve-note-send = Versturen
portal-resolve-noted = Bedankt, het team ziet je notitie.
portal-resolve-rated-good = Je hebt aangegeven dat het is opgelost.
portal-resolve-failed = Dat is niet gelukt. Probeer het opnieuw.
portal-still-label = Wat is er nog mis?
portal-still-placeholder = Vertel het team wat er nog gebeurt
requester-type-label = Waarmee heb je hulp nodig?
requester-type-other = Iets anders
requester-articles-heading = Deze artikelen kunnen helpen
portal-people-title = Mensen bij deze aanvraag
portal-people-requester = aanvrager
portal-people-remove = Verwijderen
portal-people-leave = Verlaten
portal-people-add-label = Iemand toevoegen
portal-people-add-placeholder = collega@voorbeeld.nl
portal-people-add = Toevoegen
portal-people-hint = Zij zien deze aanvraag en ontvangen de antwoorden van het team per e-mail.
portal-people-add-failed = Toevoegen is niet gelukt. Controleer het adres en probeer het opnieuw.
portal-people-remove-failed = Dat is niet gelukt. Probeer het opnieuw.
portal-requested-by = Aangevraagd door { $name }
portal-shared-read-only = Gedeeld met je organisatie. Alleen { $name } en de mensen die diegene toevoegt kunnen reageren.
portal-request-load-failed = We konden dit verzoek niet laden.
portal-back-to-requests = Alle verzoeken
portal-new-subject-label = Onderwerp
portal-new-subject-placeholder = Een korte samenvatting van wat je nodig hebt
portal-new-description-label = Beschrijving
portal-new-description-placeholder = Vertel ons wat er aan de hand is en hoe we kunnen helpen.
portal-new-submit = Verzoek sturen
portal-new-failed = Je verzoek is niet verstuurd. Probeer het opnieuw.
# MT: pending native review (nl-NL)
portal-new-place-gone = Die plek kan niet meer gekozen worden. Kies een andere, of Geen van deze.
# MT: pending native review (nl-NL)
portal-where-label = Waar
# MT: pending native review (nl-NL)
portal-where-at = In { $place }
# MT: pending native review (nl-NL)
portal-where-change = Wijzigen
# MT: pending native review (nl-NL)
portal-where-none = Geen van deze
# MT: pending native review (nl-NL)
portal-where-find = Plek zoeken
# MT: pending native review (nl-NL)
portal-where-no-match = Geen plek gevonden
portal-attachments = Bijlagen
portal-attach-files = Bestanden bijvoegen
portal-attach-hint = Afbeeldingen, pdf of tekst, max. 10 MB per bestand, hooguit 5 bestanden.
portal-attach-remove = { $name } verwijderen
portal-attach-failed = { $name } kon niet worden bijgevoegd.
# MT: pending native review (nl-NL)
portal-attach-too-large = { $name } is groter dan de limiet van { $limit } MB.

# Identity owned by the Nosdesk account (hosted staff) (machine, pending native review)
nosdesk-account-title = Nosdesk-account
nosdesk-account-profile-self = Je naam, foto en e-mailadres worden beheerd in je Nosdesk-account.
nosdesk-account-profile-other = Hun naam, foto en e-mailadres worden beheerd in hun Nosdesk-account.
nosdesk-account-security-self = Je wachtwoord, verificatie in twee stappen en passkeys worden beheerd in je Nosdesk-account.
nosdesk-account-security-other = Hun inloggen wordt beheerd in hun Nosdesk-account.
nosdesk-account-name = Naam
nosdesk-account-email = E-mail
nosdesk-account-open-self = Bewerken in je Nosdesk-account
nosdesk-account-open-other = Beheren in Nosdesk-account
nosdesk-account-chip = Nosdesk-account
nosdesk-account-chip-tooltip = Naam, foto, e-mail en inloggen worden beheerd in het Nosdesk-account.
workspace-name-title = Naam in deze werkruimte
workspace-name-description = Wordt in deze werkruimte getoond in plaats van je accountnaam. Laat leeg om je accountnaam te gebruiken.
workspace-name-label = Naam
workspace-name-save = Opslaan
workspace-name-saved = Naam in deze werkruimte opgeslagen.
workspace-name-error = Je naam in deze werkruimte kon niet worden opgeslagen.
portal-code-label = Of vul de 6-cijferige code uit de e-mail in
portal-code-submit = Inloggen
portal-code-invalid = Die code werkte niet. Controleer hem of vraag een nieuwe aan.

# Known-issue notices (machine, pending native review)
tickets-menu-known-issue = Melding bekend probleem…
notice-dialog-title = Melding over een bekend probleem plaatsen
notice-dialog-edit-title = Melding bekend probleem
notice-dialog-description = Bovenaan de portal en het aanvraagformulier, zodat mensen weten dat jullie ermee bezig zijn.
notice-title-label = Kop
notice-body-label = Details (optioneel)
notice-body-placeholder = Wat er is getroffen en wat mensen intussen kunnen doen
notice-severity-label = Ernst
notice-severity-info = Info
notice-severity-degraded = Verstoord
notice-severity-outage = Storing
notice-duration-label = Tonen gedurende
notice-duration = { $hours ->
    [1] 1 uur
   *[other] { $hours } uur
}
notice-follow-hint = Aanvragers kunnen dit ticket vanuit de melding volgen in plaats van zelf een ticket te openen.
# Machinevertaling, te controleren door moedertaalspreker.
notice-link-existing = Er staat al een melding online: { $title }. Koppel dit ticket zodat aanvragers het kunnen volgen.
notice-link-existing-action = Dit ticket koppelen
notice-incident-label = Incidentticket
notice-incident-hint = Optioneel. Aanvragers kunnen dit ticket vanuit de melding volgen.
# MACHINE TRANSLATION, pending native review
notice-incident-not-found = Geen ticket heeft dat nummer.
notice-end-now = Nu beëindigen
notice-cancel = Annuleren
notice-post = Melding plaatsen
notice-update = Melding bijwerken
notice-save-failed = Opslaan is niet gelukt. Probeer het opnieuw.
notice-saved-live = Melding staat live
notice-saved-ended = Melding beëindigd
notice-follow = Dit probleem volgen
notice-following = Je volgt dit probleem. Updates verschijnen bij je aanvragen.
notice-dismiss = Sluiten
notices-title = Bekende problemen
notices-description = Meldingen op de portal en het formulier tijdens een storing of gepland werk. Plaats ze vanuit het incidentticket zodat aanvragers het kunnen volgen.
notices-new = Nieuwe melding
notices-load-failed = Meldingen konden niet worden geladen.
notices-empty = Nog geen meldingen.
notices-status-live = Live
notices-status-scheduled = Gepland
notices-status-ended = Beëindigd
notices-ends = eindigt { $when }
notices-ended = beëindigd { $when }
notices-edit = Bewerken
admin-nav-notices-title = Bekende problemen
admin-nav-notices-description = Aanvragers informeren over storingen en gepland werk
route-title-admin-notices = Bekende problemen

# Requester sign-in (SSO) (machine, pending native review)
admin-nav-requester-sso-title = Aanmelden voor aanvragers
admin-nav-requester-sso-description = Aanvragers laten aanmelden bij de portal met hun werkaccount
route-title-admin-requester-sign-in = Aanmelden voor aanvragers
requester-sso-title = Aanmelden voor aanvragers
requester-sso-description = Laat mensen aanmelden bij de portal met hun werkaccount. Aanmeldlinks per e-mail blijven werken voor iedereen.
requester-sso-kind-label = Provider
requester-sso-kind-entra = Microsoft Entra ID
requester-sso-kind-google = Google Workspace
requester-sso-kind-oidc = Anders (OpenID Connect)
requester-sso-tenant-label = Tenant-ID
requester-sso-tenant-hint = Je directory-ID (tenant) of een geverifieerd domein. Registreer een single-tenant-app in je eigen tenant.
requester-sso-issuer-label = Issuer-URL
requester-sso-client-id-label = Client-ID
requester-sso-client-secret-label = Clientgeheim
requester-sso-client-secret-kept = Opgeslagen. Vul een nieuwe in om het te vervangen.
requester-sso-domains-label = E-maildomeinen
requester-sso-domains-hint = Alleen mensen met een adres op deze domeinen kunnen zo aanmelden. Persoonlijke diensten zoals gmail.com zijn niet toegestaan.
requester-sso-button-label = Knoptekst
requester-sso-redirect-label = Redirect-URI
requester-sso-redirect-hint = Voeg dit toe als redirect-URI bij de provider.
requester-sso-copy = Kopiëren
requester-sso-copied = Gekopieerd
requester-sso-enabled-label = Tonen bij aanmelden op de portal
requester-sso-enabled-hint = Voegt een aanmeldknop toe boven de e-mailoptie.
requester-sso-save = Opslaan
requester-sso-remove = Verwijderen
requester-sso-saved = Aanmeldprovider opgeslagen
requester-sso-removed = Aanmeldprovider verwijderd
requester-sso-save-failed = Opslaan is niet gelukt. Probeer het opnieuw.

## Goedkeuringen
# Machinevertaling, te controleren door moedertaalspreker.

admin-categories-approval-label = Goedkeuring nodig
admin-categories-approval-hint = Aanvragen van dit type wachten op goedkeuring voordat het team ze uitvoert. Het gesprek gaat intussen door.
admin-categories-approval-manager-label = De manager van de aanvrager keurt goed
admin-categories-approval-manager-hint = Stel managers in op de profielen van mensen.
admin-categories-approval-approvers-label = Goedkeurders
admin-categories-approval-remove = { $name } verwijderen
admin-categories-approval-add-placeholder = Goedkeurder toevoegen
admin-categories-approval-rule-label = Benodigde goedkeuringen
admin-categories-approval-rule-any = Eén goedkeurder
admin-categories-approval-rule-all = Alle goedkeurders
admin-categories-approval-no-fallback = Voeg ook een vaste goedkeurder toe, zodat mensen zonder manager niet blijven wachten.
admin-categories-approval-none = Voeg een goedkeurder toe, of vraag het de manager van de aanvrager.
admin-nav-approvals-title = Goedkeuringen
admin-nav-approvals-description = Hoe aanvragen die goedkeuring nodig hebben zich gedragen
route-title-admin-approvals = Goedkeuringen
approval-settings-title = Goedkeuringen
approval-settings-description = Hoe aanvragen die goedkeuring nodig hebben zich in deze werkruimte gedragen.
approval-settings-types-link = Kies welke aanvraagtypes goedkeuring nodig hebben.
approval-settings-display-label = Tijdens het wachten
approval-settings-display-badge = Tonen met een label
approval-settings-display-held = Achterhouden
approval-settings-display-badge-hint = Wachtende aanvragen blijven in de wachtrijen, gemarkeerd als "Wacht op goedkeuring". Het team kan met de aanvrager praten, maar kan de aanvraag pas afronden na goedkeuring.
approval-settings-display-held-hint = Wachtende aanvragen blijven buiten de werkwachtrijen en worden pas toegewezen na goedkeuring. Een weergave "Wacht op goedkeuring" toont ze.
approval-settings-skip-label = Wie een goedkeuring mag overslaan
approval-settings-skip-nobody = Niemand
approval-settings-skip-admins = Beheerders
approval-settings-skip-agents = Elke agent
approval-settings-skip-hint = Elke overgeslagen goedkeuring wordt vastgelegd in het auditlogboek. Beheerders kunnen altijd overslaan als er geen goedkeurder gevonden is.
approval-settings-auto-label = Automatisch goedkeuren als niemand antwoordt
approval-settings-auto-hint = Standaard uit. De goedkeuring wordt als automatisch vastgelegd.
approval-settings-auto-days-label = Na (dagen)
approval-settings-save = Opslaan
approval-settings-saved = Goedkeuringsinstellingen opgeslagen
approval-settings-save-failed = Kan de goedkeuringsinstellingen niet opslaan
user-contact-field-manager = Manager
user-contact-manager-placeholder = Kies een manager
user-contact-manager-saved = Manager opgeslagen

# Machinevertaling, te controleren door moedertaalspreker.
approval-banner-title = Wacht op goedkeuring
approval-banner-no-approver = Er is geen goedkeurder gevonden voor deze aanvraag. Sla de goedkeuring over om de aanvraag door te laten gaan.
approval-banner-status-waiting = wacht
approval-banner-status-approved = goedgekeurd
approval-banner-status-declined = afgewezen
approval-banner-status-skipped = overgeslagen
approval-banner-approve = Goedkeuren
approval-banner-decline = Afwijzen
approval-banner-skip = Goedkeuring overslaan
approval-banner-decline-reason = Waarom wijs je af? De aanvrager ziet dit.
approval-banner-skip-reason = Waarom overslaan? (optioneel, vastgelegd in het auditlogboek)
approval-banner-confirm-decline = Aanvraag afwijzen
approval-banner-confirm-skip = Goedkeuring overslaan
approval-banner-cancel = Annuleren
approval-banner-failed = Kan dat niet vastleggen
approval-banner-done-approved = Goedgekeurd
approval-banner-done-declined = Afgewezen
approval-banner-done-skipped = Goedkeuring overgeslagen
approval-banner-approved = Goedgekeurd
approval-banner-approved-by = Goedgekeurd door { $names }
approval-banner-declined-by = Afgewezen door { $names }: { $reason }
approval-banner-skipped = Goedkeuring overgeslagen
approval-banner-skipped-reason = Goedkeuring overgeslagen: { $reason }
ticket-activity-phrase-approval-requested = vroeg om goedkeuring
ticket-activity-phrase-approval-requested-none = vroeg om goedkeuring, maar er is niemand gevonden om die te geven
ticket-activity-phrase-approval-self = keurde de eigen aanvraag goed
ticket-activity-phrase-approval-approved = keurde de aanvraag goed
ticket-activity-phrase-approval-declined = wees de aanvraag af
ticket-activity-phrase-approval-skipped = sloeg de goedkeuring over
notif-approval-requested = [{ $app }] Goedkeuring nodig: { $title }
notif-approval-decided = [{ $app }] { $title }
# MACHINE TRANSLATION, pending native review
notif-ticket-awaiting-triage = [{ $app }] Nieuwe aanvraag: { $title }
notif-approval-review = Aanvraag bekijken
portal-approval-waiting = Deze aanvraag wacht op goedkeuring. Het team begint zodra die is goedgekeurd.
portal-approvals-title = Wacht op jouw goedkeuring
portal-approvals-load-failed = Kan je goedkeuringen niet laden.
portal-approvals-empty = Er wacht niets op jouw goedkeuring.
portal-approvals-from = Van { $name }
portal-approval-back = Alle goedkeuringen
portal-approval-not-found = Deze goedkeuring is niet beschikbaar.
portal-approval-status-waiting = wacht
portal-approval-status-approved = goedgekeurd
portal-approval-status-declined = afgewezen
portal-approval-status-skipped = niet meer nodig
portal-approval-approve = Goedkeuren
portal-approval-decline = Afwijzen
portal-approval-decline-reason = Waarom wijs je af?
portal-approval-decline-hint = De aanvrager ziet dit.
portal-approval-confirm-decline = Aanvraag afwijzen
portal-approval-cancel = Annuleren
portal-approval-failed = Kan je beslissing niet vastleggen.
portal-approval-you-approved = Je hebt deze aanvraag goedgekeurd.
portal-approval-you-declined = Je hebt deze aanvraag afgewezen.
portal-approval-already-approved = Deze aanvraag is al goedgekeurd.
portal-approval-already-declined = Deze aanvraag is al afgewezen.
portal-approval-no-longer-needed = Deze aanvraag heeft je goedkeuring niet meer nodig.
# Machinevertaling, te controleren door moedertaalspreker.
builtin-view-awaiting-approval-name = Wacht op goedkeuring
builtin-view-awaiting-approval-description = Aanvragen die op een goedkeurder wachten
views-ticket-row-approval-badge = Wacht op goedkeuring
views-ticket-row-approval-tooltip = Wacht op goedkeuring voordat de aanvraag afgerond kan worden

## Widget
# Machinevertaling, te controleren door moedertaalspreker.

widget-back = Terug
widget-close = Sluiten
widget-title = Waarmee kunnen we helpen?
widget-sign-in-needed = Meld je aan bij het hulpportaal om hulp te vragen.
widget-help-articles = Hulpartikelen
widget-help-articles-hint = Antwoorden op veelgestelde vragen
widget-new-request = Hulp vragen
widget-new-request-hint = Stuur een aanvraag naar het team
widget-your-requests = Je aanvragen
widget-your-requests-hint = Antwoorden en updates op wat je hebt gevraagd
widget-open-portal = Het volledige hulpportaal openen
admin-nav-widget-title = Hulpwidget
admin-nav-widget-description = Een hulpknop voor je website of intranet
route-title-admin-widget = Hulpwidget
widget-admin-title = Hulpwidget
widget-admin-description = Zet een hulpknop op je website of intranet. Bezoekers lezen hulpartikelen en sturen aanvragen zonder de pagina te verlaten.
widget-admin-enabled-label = De widget tonen
widget-admin-origins-label = Sites die hem tonen
widget-admin-origins-hint = Eén adres per regel, zoals https://www.acme.com of https://*.acme.com. Andere sites kunnen hem niet insluiten.
widget-admin-anonymous-hint = Bezoekers die niet zijn aangemeld krijgen de hulpartikelen en het aanvraagformulier die je onder Gasttoegang aanbiedt.
widget-admin-save = Opslaan
widget-admin-saved = Widgetinstellingen opgeslagen
widget-admin-save-failed = Kan de widgetinstellingen niet opslaan
widget-admin-install-title = Toevoegen aan je site
widget-admin-install-hint = Plak dit vóór de afsluitende body-tag op elke pagina die de hulpknop moet tonen.
widget-admin-copy = Kopiëren
widget-admin-copied = Gekopieerd
widget-admin-signing-title = Bezoekers aanmelden
widget-admin-signing-page = Geef de widget op pagina's waar mensen zijn aangemeld een manier om je server om een token te vragen:
widget-admin-signing-rules = sub is je eigen id voor de persoon en is verplicht. Een adres dat hier al een account heeft, wordt alleen gekoppeld als je email_verified op true zet, en accounts van medewerkers kunnen niet zo worden aangemeld.
widget-admin-signing-server = Je server ondertekent een kortlevend token (HS256, maximaal 10 minuten) met het geheim, met het geheim in de kid-header en dit hulpportaal als audience. Elk token werkt één keer, dus geef elk een willekeurige jti.
widget-admin-secret-title = Ondertekeningsgeheim
widget-admin-secret-hint = De server van je site gebruikt dit om bezoekers aan te melden, zodat ze hun eigen aanvragen zien. Wie het heeft, kan zich in dit hulpportaal als elke aanvrager aanmelden: bewaar het op je server en vernieuw het als het uitlekt. Na het vernieuwen werkt het oude geheim nog een dag.
widget-admin-secret-once = Kopieer het nu. Het wordt niet opnieuw getoond.
widget-admin-secret-set = Er is een geheim ingesteld.
widget-admin-secret-none = Nog geen geheim.
widget-admin-secret-generate = Geheim genereren
widget-admin-secret-rotate = Geheim vernieuwen

## Microsoft Teams-app (machine, nog na te kijken door moedertaalspreker)
admin-nav-teams-title = Microsoft Teams
admin-nav-teams-description = Het hulpportaal als app in Teams
route-title-admin-teams = Microsoft Teams
teams-admin-title = Microsoft Teams
teams-admin-description = Zet het hulpportaal in Microsoft Teams, waar mensen verzoeken indienen en volgen zonder opnieuw in te loggen. Het verschijnt ook in Outlook en de Microsoft 365-app.
teams-admin-needs-entra = De Teams-app meldt mensen aan met uw Microsoft Entra ID. Stel eerst aanmelden voor aanvragers in met Microsoft Entra ID.
teams-admin-needs-entra-other = De Teams-app meldt mensen aan met Microsoft Entra ID, en uw aanmelding voor aanvragers gebruikt een andere provider. Schakel over naar Microsoft Entra ID om Teams te gebruiken.
teams-admin-needs-entra-link = Naar aanmelden voor aanvragers
teams-admin-entra-title = 1. Bereid uw Entra-app voor
teams-admin-entra-hint = Open in het Microsoft Entra-beheercentrum de app-registratie die u gebruikt voor aanmelden voor aanvragers ({ $clientId }).
teams-admin-entra-redirect = Voeg onder Verificatie een platform Toepassing met één pagina toe met deze omleidings-URI:
teams-admin-entra-expose = Stel onder Een API beschikbaar maken de URI van de toepassings-id in op de eerste waarde en voeg dan een bereik toe met de tweede als naam (toestemming: beheerders en gebruikers):
teams-admin-entra-consent = Voeg onder API-machtigingen dat bereik toe (Mijn API's) en verleen beheerderstoestemming, zodat niemand hoeft in te stemmen bij het openen van de app.
teams-admin-enable-title = 2. Zet het aan
teams-admin-enable-label = Mensen aanmelden bij de Teams-app
teams-admin-domains = Mensen doen mee met een Microsoft-account bij { $domains }, zoals bij aanmelden voor aanvragers.
teams-admin-no-domains = Aanmelden voor aanvragers noemt geen e-maildomeinen, dus alleen mensen die zich al met Microsoft bij het portaal hebben aangemeld, kunnen de Teams-app gebruiken.
teams-admin-turned-on = De Teams-app staat aan
teams-admin-turned-off = De Teams-app staat uit
teams-admin-save-failed = Kan de Teams-instellingen niet opslaan
teams-admin-package-title = 3. Voeg het toe aan Teams
teams-admin-package-hint = Download het app-pakket en geef het aan uw Teams-beheerder.
teams-admin-package-upload = Open in het Teams-beheercentrum Teams-apps, dan Apps beheren, en kies Nieuwe app uploaden. Binnen enkele uren bereikt het iedereen.
teams-admin-package-pin = Voeg het toe aan een app-instellingsbeleid om het voor iedereen vast te maken.
teams-admin-package-updates = Dit is versie { $version }. Verschijnt hier een nieuwere versie, download die dan opnieuw en upload hem over de oude.
teams-admin-package-download = App-pakket downloaden
teams-admin-download-failed = Kan het app-pakket niet maken
teams-tab-not-in-teams-title = Open dit in Microsoft Teams
teams-tab-not-in-teams-body = Deze pagina is de Teams-app van het hulpportaal. Gebruik in een browser het hulpportaal zelf.
teams-tab-off-title = De Teams-app staat uit
teams-tab-off-body = Vraag uw IT-team om hem aan te zetten.
teams-tab-unsupported-title = Teams kan u hier niet aanmelden
teams-tab-unsupported-body = Werk Teams bij, of gebruik het hulpportaal in uw browser.
teams-tab-consent-title = Meld u aan om door te gaan
teams-tab-consent-body = Microsoft vraagt u één keer akkoord te gaan voordat het hulpportaal u kan aanmelden.
teams-tab-consent-action = Aanmelden
teams-tab-not-set-up-title = Uw account is hier niet ingesteld
teams-tab-not-set-up-body = Uw Microsoft-account kan zich niet aanmelden bij dit hulpportaal. Vraag het uw IT-team.
# MT: pending native review (nl-NL)
portal-sso-error-staff-elsewhere = Dit account hoort bij een supportteam elders in Nosdesk en kan hier dus niet op deze manier aanmelden. Vul hieronder je e-mailadres in.
# MT: pending native review (nl-NL)
teams-tab-staff-elsewhere-title = Meld u op een andere manier aan
# MT: pending native review (nl-NL)
teams-tab-staff-elsewhere-body = Uw account hoort bij een supportteam elders in Nosdesk en kan zich daarom niet vanuit Teams aanmelden bij dit hulpportaal. Open het portaal in uw browser.
# MT: pending native review (nl-NL)
portal-sso-error-platform-role = Dit account kan zich niet op deze manier aanmelden bij het hulpportaal. Meld je aan zoals je gewend bent.
# MT: pending native review (nl-NL)
teams-tab-platform-role-title = Meld u op een andere manier aan
# MT: pending native review (nl-NL)
teams-tab-platform-role-body = Dit account kan zich niet vanuit Teams aanmelden bij dit hulpportaal. Meld u aan zoals u gewend bent.
teams-tab-failed-title = We konden u niet aanmelden
teams-tab-failed-body = Probeer het zo opnieuw.
teams-tab-retry = Opnieuw proberen
teams-tab-open-in-browser = Het hulpportaal openen in uw browser
requester-sso-client-secret-hint = Nodig om de aanmeldknop op het portaal te tonen. De Microsoft Teams-app gebruikt het niet.

## Indeling aanvragersportaal (machine, nog na te kijken door moedertaalspreker)
portal-nav-label = Hulpportaal
portal-nav-approvals-short = Goedkeuringen
portal-account-menu = Account
# Accountpagina van het portaal (machine, nog na te kijken door moedertaalspreker)
portal-account-settings = Uw account
portal-account-title = Uw account
portal-account-intro = Uw profiel, hoe u inlogt en de apparaten waarop u bent ingelogd.
portal-account-profile-title = Profiel
portal-account-name-label = Naam
portal-account-email = U logt in met { $email }.
portal-account-saved = Uw account is opgeslagen.
portal-account-save-failed = Uw wijzigingen konden niet worden opgeslagen. Probeer het opnieuw.
portal-account-load-failed = Uw account kon niet worden geladen. Probeer het opnieuw.
portal-account-elsewhere = U bent ingelogd via deze werkruimte, dus uw account kan hier niet worden gewijzigd. Log in met uw eigen wachtwoord of toegangssleutel om het te beheren.
portal-account-authenticator-set-up = Instellen
portal-account-authenticator-on = Tweestapsverificatie staat aan.
portal-account-authenticator-off = Tweestapsverificatie staat uit.
portal-account-authenticator-failed = Dat is niet gelukt. Controleer uw wachtwoord en probeer het opnieuw.
portal-account-authenticator-new-codes = Nieuwe herstelcodes
portal-account-authenticator-turn-off = Uitschakelen
portal-track-sent = Verstuurd
portal-track-approval = Wacht op goedkeuring
portal-track-approved = Goedgekeurd
portal-track-declined = Afgewezen
portal-track-working = Wordt aan gewerkt
portal-track-resolved = Opgelost
portal-track-closed = Gesloten
portal-track-merged = Samengevoegd
portal-track-label = Voortgang: { $step }
portal-requests-search = Zoek in uw verzoeken
portal-requests-filter = Toon
portal-filter-open-count = Open ({ $count })
portal-requests-new-reply = Nieuw antwoord
portal-requests-awaiting-approval = Wacht op goedkeuring
portal-requests-no-match = Geen verzoeken gevonden voor die zoekopdracht
portal-thread-title = Gesprek
portal-details-title = Details
portal-details-number = Verzoek
portal-details-opened = Geopend
portal-details-updated = Bijgewerkt
portal-details-requester = Aangevraagd door
# MT: pending native review (nl-NL)
portal-details-where = Waar
portal-resolve-open-title = Al opgelost?
portal-people-cancel = Annuleren
portal-new-intro = Vertel het team wat u nodig hebt. U krijgt antwoord hier en per e-mail.
portal-new-cancel = Annuleren
portal-new-next-title = Wat er nu gebeurt
portal-new-next-1 = Het team krijgt uw verzoek meteen.
portal-new-next-2 = Ze antwoorden hier, en elk antwoord krijgt u ook per e-mail.
portal-new-next-3 = Is het geregeld, dan bevestigt u dat het opgelost is.
portal-approvals-intro = Verzoeken die uw akkoord nodig hebben voordat het team begint.
portal-approval-ask = Keurt u dit verzoek goed?

# Documentatie importeren (Gegevens importeren > Documentatie), machine, nog na te kijken door moedertaalspreker
# MT: pending native review (nl-NL)
docs-import-title = Documentatie importeren
# MT: pending native review (nl-NL)
docs-import-subtitle = Haal pagina's binnen uit Markdown-bestanden of een export uit een andere tool.
# MT: pending native review (nl-NL)
docs-import-step-pages = Pagina's
# MT: pending native review (nl-NL)
docs-import-nothing-changes = Er verandert niets in uw werkruimte totdat u op de stap Controle op Importeren klikt.
# MT: pending native review (nl-NL)
docs-import-error-generic = Het importeren is mislukt. Probeer het opnieuw of start een nieuwe import.
# MT: pending native review (nl-NL)
docs-import-check-failed = De controle stopte voordat deze klaar was. Er is niets geïmporteerd. Controleer de pagina's opnieuw.
# MT: pending native review (nl-NL)
docs-import-commit-failed = Er is niets geïmporteerd. Klik opnieuw op Importeren.
# MT: pending native review (nl-NL)
docs-import-report-failed = Het conversierapport kon niet worden gedownload. Probeer het opnieuw.
# MT: pending native review (nl-NL)
docs-import-untitled = Naamloos
# MT: pending native review (nl-NL)
docs-import-start-heading = Documentatie importeren
# MT: pending native review (nl-NL)
docs-import-drop-idle = Sleep een .zip of .md-bestanden hierheen, of klik om te kiezen
# MT: pending native review (nl-NL)
docs-import-drop-release = Loslaten om te uploaden
# MT: pending native review (nl-NL)
docs-import-drop-hint = .zip of .md, tot 200 MB en 2.000 pagina's
# MT: pending native review (nl-NL)
docs-import-files-count = { $count ->
    [one] 1 bestand
   *[other] { $count } bestanden
}
# MT: pending native review (nl-NL)
docs-import-uploading = { $name } uploaden
# MT: pending native review (nl-NL)
docs-import-uploading-progress = { $loaded } van { $total } · u kunt dit tabblad op de achtergrond laten staan
# MT: pending native review (nl-NL)
docs-import-reading = Pagina's lezen
# MT: pending native review (nl-NL)
docs-import-start-sources = Markdown-bestanden, een BookStack Portable ZIP, een HTML-export van een Confluence-ruimte, of een export uit Notion, Obsidian, GitBook, MkDocs, Docusaurus, Outline of Nosdesk. De bron wordt herkend; u kunt deze in de volgende stap wijzigen.
# MT: pending native review (nl-NL)
docs-import-start-images = Afbeeldingen in het archief komen mee. Afbeeldingen die naar het web linken worden gedownload, tenzij u anders aangeeft.
# MT: pending native review (nl-NL)
docs-import-start-attachments = PDF- en Office-bijlagen blijven voorlopig buiten; elke pagina die er een linkt wordt vermeld, met de bestandsnaam.
# MT: pending native review (nl-NL)
docs-import-comes-across-heading = Wat er meekomt
# MT: pending native review (nl-NL)
docs-import-comes-across-1 = Koppen, tekstopmaak, links, lijsten, citaten, code, tabellen en afbeeldingen, voor zover de editor ze ondersteunt. Pagina's behouden hun structuur en volgorde. Links tussen pagina's verwijzen naar de nieuwe pagina's.
# MT: pending native review (nl-NL)
docs-import-comes-across-2 = Callouts worden citaten met een vetgedrukt label, takenlijsten worden opsommingen met ☐ en ☑, en alles wat verandert staat per pagina vermeld bij Controle, voordat u importeert.
# MT: pending native review (nl-NL)
docs-import-refused-not-a-zip = Dit bestand is geen zip die we kunnen lezen.
# MT: pending native review (nl-NL)
docs-import-refused-inner-zip = De zip erin, { $part }, is geen zip die we kunnen lezen.
# MT: pending native review (nl-NL)
docs-import-refused-encrypted = Deze zip is met een wachtwoord beveiligd. Exporteer hem opnieuw zonder wachtwoord.
# MT: pending native review (nl-NL)
docs-import-refused-too-many-pages = De import bevat { $count } pagina's. De limiet is { $max }. Exporteer één deel tegelijk.
# MT: pending native review (nl-NL)
docs-import-refused-too-many-files = De zip bevat meer dan { $max } bestanden. Exporteer één deel tegelijk.
# MT: pending native review (nl-NL)
docs-import-refused-no-markdown = Deze zip bevat geen Markdown-bestanden.
# MT: pending native review (nl-NL)
docs-import-refused-mixed-files = Kies één .zip, of alleen .md-bestanden.
# MT: pending native review (nl-NL)
docs-import-html-bookstack = Dit is één BookStack-pagina, opgeslagen als HTML. Exporteer het boek of de pagina in plaats daarvan als Portable ZIP.
# MT: pending native review (nl-NL)
docs-import-html-other = Eén HTML-bestand kan niet worden geïmporteerd. Exporteer het boek als Portable ZIP om uit BookStack te importeren. Exporteer de ruimte als HTML om uit Confluence te importeren.
# MT: pending native review (nl-NL)
docs-import-refused-too-large = { $name } is { $size }. De limiet is { $max }. Exporteer één deel tegelijk.
# MT: pending native review (nl-NL)
docs-import-refused-unsafe-path = De zip bevat een bestandsnaam die we niet kunnen accepteren: { $name }
# MT: pending native review (nl-NL)
docs-import-refused-duplicate-entry = De zip bevat { $name } meer dan eens.
# MT: pending native review (nl-NL)
docs-import-refused-compression-ratio = { $name } pakt uit tot veel meer dan de gecomprimeerde grootte, daarom wordt de zip niet gelezen.
# MT: pending native review (nl-NL)
docs-import-refused-entry-too-large = { $name } is groter dan { $max }.
# MT: pending native review (nl-NL)
docs-import-refused-unpacked-too-large = De zip pakt uit tot meer dan { $max }. Exporteer één deel tegelijk.
# MT: pending native review (nl-NL)
docs-import-refused-entry-damaged = { $name } is beschadigd in de zip. Exporteer opnieuw.
# MT: pending native review (nl-NL)
docs-import-refused-unreadable-upload = De upload kon niet worden gelezen. Probeer het opnieuw.
# MT: pending native review (nl-NL)
docs-import-refused-no-file = Kies een bestand om te importeren.
# MT: pending native review (nl-NL)
docs-import-refused-unreadable = Dit bestand kon niet als documentatie worden gelezen.
# MT: pending native review (nl-NL)
docs-import-refused-timed-out = Het lezen van de pagina's duurde te lang. Importeer een kleiner deel tegelijk.
# MT: pending native review (nl-NL)
docs-import-refused-collection-missing = De collectie om in te importeren bestaat niet meer. Kies een andere.
# MT: pending native review (nl-NL)
docs-import-refused-bookstack-unreadable = Het data.json-bestand van deze BookStack-export kan niet worden gelezen.
# MT: pending native review (nl-NL)
docs-import-refused-bookstack-too-large = Deze BookStack-export is te groot om in één keer te lezen. Exporteer één hoofdstuk tegelijk.
# MT: pending native review (nl-NL)
docs-import-refused-bookstack-unsupported = Deze BookStack-export bevat meer dan deze versie kan lezen. Exporteer één boek tegelijk.
# MT: pending native review (nl-NL)
docs-import-refused-confluence-xml = Dit is een XML-export van Confluence. Exporteer de ruimte in plaats daarvan als HTML.
# MT: pending native review (nl-NL)
docs-import-refused-confluence-no-index = Dit lijkt een Confluence-export, maar het bestand index.html ontbreekt. Exporteer de ruimte opnieuw met de HTML-optie.
# MT: pending native review (nl-NL)
docs-import-refused-busy = Deze import wordt gecontroleerd of vastgelegd. Probeer het zo opnieuw.
# MT: pending native review (nl-NL)
docs-import-refused-check-running = Deze import wordt gecontroleerd.
# MT: pending native review (nl-NL)
docs-import-refused-commit-running = Deze import wordt vastgelegd.
# MT: pending native review (nl-NL)
docs-import-refused-type-busy = Er wordt al een andere documentatie-import vastgelegd. Probeer het opnieuw zodra die klaar is.
# MT: pending native review (nl-NL)
docs-import-refused-committed = Deze import is vastgelegd; de opties kunnen niet meer wijzigen.
# MT: pending native review (nl-NL)
docs-import-refused-not-checked = Deze import is nog niet gecontroleerd. Controleer eerst de pagina's.
# MT: pending native review (nl-NL)
docs-import-refused-expired = Deze import kan niet worden hervat. Start een nieuwe.
# MT: pending native review (nl-NL)
docs-import-source-looks-like = Lijkt op { $profile } · { $pages ->
    [one] 1 pagina
   *[other] { $pages } pagina's
}, { $images ->
    [one] 1 afbeelding
   *[other] { $images } afbeeldingen
}
# MT: pending native review (nl-NL)
docs-import-source-read-as = Gelezen als { $profile } · { $pages ->
    [one] 1 pagina
   *[other] { $pages } pagina's
}, { $images ->
    [one] 1 afbeelding
   *[other] { $images } afbeeldingen
}
# MT: pending native review (nl-NL)
docs-import-source-rereading = Pagina's opnieuw lezen
# MT: pending native review (nl-NL)
docs-import-source-change = Wijzigen
# MT: pending native review (nl-NL)
docs-import-source-change-label = Dit archief lezen als
# MT: pending native review (nl-NL)
docs-import-profile-detected = { $profile } (herkend)
# MT: pending native review (nl-NL)
docs-import-profile-notion = een Notion-export
# MT: pending native review (nl-NL)
docs-import-profile-nosdesk-v2 = een Nosdesk-export
# MT: pending native review (nl-NL)
docs-import-profile-nosdesk-v1 = een oudere Nosdesk-export
# MT: pending native review (nl-NL)
docs-import-profile-obsidian = een Obsidian-vault
# MT: pending native review (nl-NL)
docs-import-profile-gitbook = een GitBook-export
# MT: pending native review (nl-NL)
docs-import-profile-mkdocs = een MkDocs-site
# MT: pending native review (nl-NL)
docs-import-profile-docusaurus = een Docusaurus-site
# MT: pending native review (nl-NL)
docs-import-profile-outline = een Outline-export
# MT: pending native review (nl-NL)
docs-import-profile-plain = een gewone map
# MT: pending native review (nl-NL)
docs-import-profile-bookstack = een BookStack-export
# MT: pending native review (nl-NL)
docs-import-profile-confluence = een Confluence-export
# MT: pending native review (nl-NL)
docs-import-profile-option-notion = Notion-export
# MT: pending native review (nl-NL)
docs-import-profile-option-nosdesk-v2 = Nosdesk-export
# MT: pending native review (nl-NL)
docs-import-profile-option-nosdesk-v1 = Oudere Nosdesk-export
# MT: pending native review (nl-NL)
docs-import-profile-option-obsidian = Obsidian-vault
# MT: pending native review (nl-NL)
docs-import-profile-option-gitbook = GitBook
# MT: pending native review (nl-NL)
docs-import-profile-option-mkdocs = MkDocs
# MT: pending native review (nl-NL)
docs-import-profile-option-docusaurus = Docusaurus
# MT: pending native review (nl-NL)
docs-import-profile-option-outline = Outline-export
# MT: pending native review (nl-NL)
docs-import-profile-option-plain = Gewone map
# MT: pending native review (nl-NL)
docs-import-profile-option-bookstack = BookStack Portable ZIP
# MT: pending native review (nl-NL)
docs-import-profile-option-confluence = Confluence HTML-export
# MT: pending native review (nl-NL)
docs-import-tree-title = Pagina's zoals ze in Nosdesk verschijnen
# MT: pending native review (nl-NL)
docs-import-tree-expand-all = Alles uitklappen
# MT: pending native review (nl-NL)
docs-import-tree-collapse-all = Alles inklappen
# MT: pending native review (nl-NL)
docs-import-tree-expand = { $title } uitklappen
# MT: pending native review (nl-NL)
docs-import-tree-collapse = { $title } inklappen
# MT: pending native review (nl-NL)
docs-import-tree-tick = { $title } importeren
# MT: pending native review (nl-NL)
docs-import-tree-tick-with-children = { $count ->
    [one] { $title } en de bijbehorende pagina importeren
   *[other] { $title } en de { $count } bijbehorende pagina's importeren
}
# MT: pending native review (nl-NL)
docs-import-tree-left-out = Uitgesloten
# MT: pending native review (nl-NL)
docs-import-tree-no-content = Geen inhoud
# MT: pending native review (nl-NL)
docs-import-tree-database = Database
# MT: pending native review (nl-NL)
docs-import-tree-chapter = Hoofdstuk
# MT: pending native review (nl-NL)
docs-import-tree-image-count = { $count ->
    [one] 1 afbeelding
   *[other] { $count } afbeeldingen
}
# MT: pending native review (nl-NL)
docs-import-tree-page-count = { $count ->
    [one] 1 pagina
   *[other] { $count } pagina's
}
# MT: pending native review (nl-NL)
docs-import-tree-note-count = { $count ->
    [one] 1 opmerking
   *[other] { $count } opmerkingen
}
# MT: pending native review (nl-NL)
docs-import-tree-head-new = nieuwe collectie
# MT: pending native review (nl-NL)
docs-import-tree-head-existing = bestaande collectie
# MT: pending native review (nl-NL)
docs-import-tree-head-none = geen collectie
# MT: pending native review (nl-NL)
docs-import-tree-no-collection = Concepten
# MT: pending native review (nl-NL)
docs-import-tree-count = { $ticked } van { $total } pagina's worden geïmporteerd
# MT: pending native review (nl-NL)
docs-import-tree-count-unticked = { $count } uitgevinkt
# MT: pending native review (nl-NL)
docs-import-tree-count-left-out = { $count } uitgesloten door een patroon
# MT: pending native review (nl-NL)
docs-import-tree-follow = Vink een sectie uit en de pagina's eronder volgen
# MT: pending native review (nl-NL)
docs-import-where-title = Bestemming
# MT: pending native review (nl-NL)
docs-import-where-collection = Collectie
# MT: pending native review (nl-NL)
docs-import-where-suggested = { $name } bestaat al in Documentatie met { $count ->
    [one] 1 pagina
   *[other] { $count } pagina's
}, daarom is deze geselecteerd. Kies Nieuwe collectie om deze import apart te houden.
# MT: pending native review (nl-NL)
docs-import-where-existing = Bestaande collectie
# MT: pending native review (nl-NL)
docs-import-where-existing-desc = Nieuwe pagina's komen na de bestaande pagina's.
# MT: pending native review (nl-NL)
docs-import-where-existing-none = Er zijn nog geen collecties.
# MT: pending native review (nl-NL)
docs-import-where-collection-option = { $name } ({ $count ->
    [one] 1 pagina
   *[other] { $count } pagina's
})
# MT: pending native review (nl-NL)
docs-import-where-under = Onder pagina
# MT: pending native review (nl-NL)
docs-import-where-top-level = Bovenste niveau van de collectie
# MT: pending native review (nl-NL)
docs-import-where-under-option = Onder { $title }
# MT: pending native review (nl-NL)
docs-import-where-new = Nieuwe collectie
# MT: pending native review (nl-NL)
docs-import-where-name = Naam van de collectie
# MT: pending native review (nl-NL)
docs-import-where-new-clash = Er bestaat al een collectie met de naam { $name }. Beide worden getoond in Documentatie.
# MT: pending native review (nl-NL)
docs-import-where-per-folder = Eén collectie per map op het bovenste niveau
# MT: pending native review (nl-NL)
docs-import-where-per-folder-desc = { $count ->
    [one] 1 collectie: { $names }.
   *[other] { $count } collecties: { $names }.
} De eigen pagina van een map wordt de eerste pagina van de collectie.
# MT: pending native review (nl-NL)
docs-import-where-as-source = Zoals in de export
# MT: pending native review (nl-NL)
docs-import-where-as-source-desc = { $count ->
    [one] 1 collectie, zoals die in Nosdesk was.
   *[other] { $count } collecties, zoals ze in Nosdesk waren.
}
# MT: pending native review (nl-NL)
docs-import-where-as-source-bookstack-desc = { $count ->
    [one] 1 collectie, genoemd naar het boek, het hoofdstuk of de pagina.
   *[other] { $count } collecties, een per export.
}
# MT: pending native review (nl-NL)
docs-import-where-as-source-confluence-desc = { $count ->
    [one] 1 collectie, genoemd naar de ruimte.
   *[other] { $count } collecties, een per ruimte.
}
# MT: pending native review (nl-NL)
docs-import-status-label = Status
# MT: pending native review (nl-NL)
docs-import-status-drafts = Concepten
# MT: pending native review (nl-NL)
docs-import-status-published = Gepubliceerd
# MT: pending native review (nl-NL)
docs-import-status-as-files = Zoals de bestanden aangeven
# MT: pending native review (nl-NL)
docs-import-status-drafts-help = Alleen medewerkers kunnen ze zien totdat u ze publiceert.
# MT: pending native review (nl-NL)
docs-import-status-published-help = Iedereen die de collectie kan zien, ziet ze meteen, inclusief de conversie-opmerkingen.
# MT: pending native review (nl-NL)
docs-import-status-as-files-help = Pagina's die de bestanden als concept markeren blijven concepten; de rest wordt gepubliceerd.
# MT: pending native review (nl-NL)
docs-import-status-as-files-notion = Notion-exports bevatten geen status, dus elke pagina zou een concept worden.
# MT: pending native review (nl-NL)
docs-import-web-label = Afbeeldingen gelinkt vanaf het web
# MT: pending native review (nl-NL)
docs-import-web-download = Downloaden
# MT: pending native review (nl-NL)
docs-import-web-links = Als links behouden
# MT: pending native review (nl-NL)
docs-import-web-download-help = { $count ->
    [0] Geen enkele pagina linkt een afbeelding vanaf het web.
    [one] 1 afbeelding linkt naar het web. Deze wordt bij de controle in Nosdesk gedownload, zodat Controle laat zien of hij is overgekomen.
   *[other] { $count } afbeeldingen linken naar het web. Ze worden bij de controle in Nosdesk gedownload, zodat Controle laat zien welke zijn overgekomen.
}
# MT: pending native review (nl-NL)
docs-import-web-links-help = { $count ->
    [0] Geen enkele pagina linkt een afbeelding vanaf het web.
   *[other] Behouden links worden niet getoond in Nosdesk: pagina's kunnen alleen afbeeldingen tonen die hier zijn opgeslagen. Gelinkte afbeeldingen zouden als hun alt-tekst verschijnen.
}
# MT: pending native review (nl-NL)
docs-import-leave-out-label = Bestanden uitsluiten die overeenkomen met
# MT: pending native review (nl-NL)
docs-import-leave-out-placeholder = bijv. **/archive/**
# MT: pending native review (nl-NL)
docs-import-leave-out-add = Toevoegen
# MT: pending native review (nl-NL)
docs-import-leave-out-remove = { $pattern } verwijderen
# MT: pending native review (nl-NL)
docs-import-leave-out-help = Paden in het archief, vergeleken met de bestandsnamen. Druk op Enter om toe te voegen.
# MT: pending native review (nl-NL)
docs-import-leave-out-matches = { $count ->
    [one] 1 pagina komt overeen.
   *[other] { $count } pagina's komen overeen.
}
# MT: pending native review (nl-NL)
docs-import-too-many-typed-patterns = Uitsluiten accepteert maximaal 100 patronen. Verwijder er een paar.
# MT: pending native review (nl-NL)
docs-import-pattern-too-long = Een patroon is langer dan 500 tekens. Maak het korter.
# MT: pending native review (nl-NL)
docs-import-choose-collection = Kies de collectie om in te importeren.
# MT: pending native review (nl-NL)
docs-import-change-file = Ander bestand
# MT: pending native review (nl-NL)
docs-import-change-file-title = Dit bestand verwerpen?
# MT: pending native review (nl-NL)
docs-import-change-file-message = Er is niets geïmporteerd. Uw keuzes onder Bestemming blijven bewaard voor het volgende bestand.
# MT: pending native review (nl-NL)
docs-import-change-file-confirm = Bestand verwerpen
# MT: pending native review (nl-NL)
docs-import-tick-one = Vink minstens één pagina aan
# MT: pending native review (nl-NL)
docs-import-check = { $count ->
    [one] 1 pagina controleren
   *[other] { $count } pagina's controleren
}
# MT: pending native review (nl-NL)
docs-import-checking = Pagina's controleren
# MT: pending native review (nl-NL)
docs-import-checking-line = { $count ->
    [one] 1 pagina
   *[other] { $count } pagina's
} controleren: converteren, { $images ->
    [one] 1 afbeelding
   *[other] { $images } afbeeldingen
} lezen, zoeken naar pagina's die al in Nosdesk staan. Er wordt niets geschreven.
# MT: pending native review (nl-NL)
docs-import-checking-line-web = { $count ->
    [one] 1 pagina
   *[other] { $count } pagina's
} controleren: converteren, { $images ->
    [one] 1 afbeelding
   *[other] { $images } afbeeldingen
} lezen, { $web } downloaden van het web, zoeken naar pagina's die al in Nosdesk staan. Er wordt niets geschreven.
# MT: pending native review (nl-NL)
docs-import-dest-new = in een nieuwe collectie, { $name }
# MT: pending native review (nl-NL)
docs-import-dest-existing = in { $name }
# MT: pending native review (nl-NL)
docs-import-dest-existing-under = in { $name } onder { $under }
# MT: pending native review (nl-NL)
docs-import-dest-many = { $count ->
    [one] in 1 nieuwe collectie
   *[other] in { $count } nieuwe collecties
}
# MT: pending native review (nl-NL)
docs-import-headline-checked = { $count ->
    [one] 1 pagina gecontroleerd.
   *[other] { $count } pagina's gecontroleerd.
}
# MT: pending native review (nl-NL)
docs-import-headline-imported = { $count ->
    [one] 1 wordt geïmporteerd
   *[other] { $count } worden geïmporteerd
} { $dest }, { $status ->
    [published] gepubliceerd
    [as_files] zoals de bestanden aangeven
   *[drafts] als concept
}{ $copies ->
    [0] {""}
   *[other] {" "}({ $copies } als kopie)
}.
# MT: pending native review (nl-NL)
docs-import-headline-nothing = Er zou niets worden geïmporteerd.
# MT: pending native review (nl-NL)
docs-import-headline-skipped = { $count } overgeslagen: staan al in Nosdesk.
# MT: pending native review (nl-NL)
docs-import-headline-errors = { $count ->
    [one] 1 kon niet worden geconverteerd en wordt leeg geïmporteerd.
   *[other] { $count } konden niet worden geconverteerd en worden leeg geïmporteerd.
}
# MT: pending native review (nl-NL)
docs-import-tile-new = Nieuwe pagina's
# MT: pending native review (nl-NL)
docs-import-tile-new-copies = { $count } als kopie
# MT: pending native review (nl-NL)
docs-import-tile-new-errors = { $count } leeg geïmporteerd
# MT: pending native review (nl-NL)
docs-import-tile-new-sections = { $count ->
    [one] 1 sectiepagina zonder inhoud
   *[other] { $count } sectiepagina's zonder inhoud
}
# MT: pending native review (nl-NL)
docs-import-tile-images = Afbeeldingen
# MT: pending native review (nl-NL)
docs-import-tile-images-problems = { $count } met problemen
# MT: pending native review (nl-NL)
docs-import-tile-images-web = { $count } van het web
# MT: pending native review (nl-NL)
docs-import-tile-images-left-out = { $count } uitgesloten
# MT: pending native review (nl-NL)
docs-import-tile-links = Links herschreven
# MT: pending native review (nl-NL)
docs-import-tile-links-kept = { $count } als tekst behouden
# MT: pending native review (nl-NL)
docs-import-tile-links-all = Alle links worden gevonden
# MT: pending native review (nl-NL)
docs-import-tile-skipped = Overgeslagen
# MT: pending native review (nl-NL)
docs-import-tile-skipped-already = { $count } al in Nosdesk
# MT: pending native review (nl-NL)
docs-import-already-title = { $count ->
    [one] 1 pagina is al eerder geïmporteerd
   *[other] { $count } pagina's zijn al eerder geïmporteerd
}
# MT: pending native review (nl-NL)
docs-import-already-names-more = { $names } en { $count } meer
# MT: pending native review (nl-NL)
docs-import-already-by-source = gevonden via hun pad in een eerdere import in dezelfde collectie.
# MT: pending native review (nl-NL)
docs-import-already-by-uuid = ze komen uit de export van deze werkruimte.
# MT: pending native review (nl-NL)
docs-import-already-by-both = gevonden via een eerdere import, of ze komen uit de export van deze werkruimte.
# MT: pending native review (nl-NL)
docs-import-already-label = Pagina's die al in Nosdesk staan
# MT: pending native review (nl-NL)
docs-import-already-skip = Overslaan
# MT: pending native review (nl-NL)
docs-import-already-copy = Als kopie importeren
# MT: pending native review (nl-NL)
docs-import-already-skip-help = De pagina's in Nosdesk behouden hun inhoud. Er wordt niets ter plekke bijgewerkt.
# MT: pending native review (nl-NL)
docs-import-already-copy-help = Naast de bestaande pagina wordt een tweede pagina met dezelfde titel gemaakt. Er wordt niets ter plekke bijgewerkt.
# MT: pending native review (nl-NL)
docs-import-conversion-title = Wat er verandert bij de conversie
# MT: pending native review (nl-NL)
docs-import-conversion-clean = Elke pagina wordt ongewijzigd geconverteerd.
# MT: pending native review (nl-NL)
docs-import-conversion-footer = Niets verandert ongemerkt. Elke regel hier staat per pagina in het conversierapport.
# MT: pending native review (nl-NL)
docs-import-show-pages = Pagina's tonen
# MT: pending native review (nl-NL)
docs-import-line-pages = { $count ->
    [one] 1 pagina
   *[other] { $count } pagina's
}
# MT: pending native review (nl-NL)
docs-import-line-errors = { $count ->
    [one] 1 pagina kon niet worden geconverteerd. Deze wordt geïmporteerd met een lege inhoud.
   *[other] { $count } pagina's konden niet worden geconverteerd. Ze worden geïmporteerd met een lege inhoud.
}
# MT: pending native review (nl-NL)
docs-import-line-sections = { $count ->
    [one] 1 sectiepagina heeft geen inhoud: { $names }. Deze krijgt een lege inhoud die u kunt invullen.
   *[other] { $count } sectiepagina's hebben geen inhoud: { $names }. Ze krijgen een lege inhoud die u kunt invullen.
}
# MT: pending native review (nl-NL)
docs-import-line-front-matter = Front matter-velden die niet worden geïmporteerd: { $fields }.
# MT: pending native review (nl-NL)
docs-import-line-tags = { $count ->
    [one] 1 pagina heeft tags, die niet worden geïmporteerd.
   *[other] { $count } pagina's hebben tags, die niet worden geïmporteerd.
}
# MT: pending native review (nl-NL)
docs-import-note-tables-hoisted = { $count ->
    [one] 1 tabel in een lijst of citaat is erna geplaatst
   *[other] { $count } tabellen in een lijst of citaat zijn erna geplaatst
}
# MT: pending native review (nl-NL)
docs-import-note-table-rows-padded = { $count ->
    [one] Bij 1 tabel zijn de rijen gelijkgetrokken
   *[other] Bij { $count } tabellen zijn de rijen gelijkgetrokken
}
# MT: pending native review (nl-NL)
docs-import-note-table-cells-flattened = { $count ->
    [one] 1 tabelcel bevatte inhoud die een cel niet kan bevatten, nu als tekst behouden
   *[other] { $count } tabelcellen bevatten inhoud die een cel niet kan bevatten, nu als tekst behouden
}
# MT: pending native review (nl-NL)
docs-import-note-checklists-as-bullets = { $count ->
    [one] 1 takenlijst werd een opsomming
   *[other] { $count } takenlijsten werden opsommingen
}
# MT: pending native review (nl-NL)
docs-import-note-strikethrough-removed = { $count ->
    [one] Doorhaling of markering op 1 plek verwijderd; de tekst blijft behouden
   *[other] Doorhaling of markering op { $count } plekken verwijderd; de tekst blijft behouden
}
# MT: pending native review (nl-NL)
docs-import-note-callouts-as-quotes = { $count ->
    [one] 1 callout werd een citaat
   *[other] { $count } callouts werden citaten
}
# MT: pending native review (nl-NL)
docs-import-note-formulas-as-code = { $count ->
    [one] 1 formule werd code
   *[other] { $count } formules werden code
}
# MT: pending native review (nl-NL)
docs-import-note-links-dropped = { $count ->
    [one] 1 link gaat naar een bestemming waar een pagina niet naar kan linken. De tekst blijft behouden.
   *[other] { $count } links gaan naar bestemmingen waar een pagina niet naar kan linken. De tekst blijft behouden.
}
# MT: pending native review (nl-NL)
docs-import-note-images-dropped = { $count ->
    [one] 1 afbeelding heeft een bron die een pagina niet kan tonen. De alt-tekst blijft behouden.
   *[other] { $count } afbeeldingen hebben een bron die een pagina niet kan tonen. De alt-tekst blijft behouden.
}
# MT: pending native review (nl-NL)
docs-import-note-html-removed = { $count ->
    [one] Ingesloten HTML op 1 plek verwijderd (scripts, stijlen, frames)
   *[other] Ingesloten HTML op { $count } plekken verwijderd (scripts, stijlen, frames)
}
# MT: pending native review (nl-NL)
docs-import-note-html-as-text = { $count ->
    [one] HTML op 1 plek als tekst behouden
   *[other] HTML op { $count } plekken als tekst behouden
}
# MT: pending native review (nl-NL)
docs-import-note-nesting-flattened = { $count ->
    [one] Nesting dieper dan de editor toestaat op 1 plek platgemaakt
   *[other] Nesting dieper dan de editor toestaat op { $count } plekken platgemaakt
}
# MT: pending native review (nl-NL)
docs-import-note-table-cells-dropped = { $count ->
    [one] 1 tabelrij had meer cellen dan de kop; de extra cellen zijn verwijderd
   *[other] { $count } tabelrijen hadden meer cellen dan de kop; de extra cellen zijn verwijderd
}
# MT: pending native review (nl-NL)
docs-import-note-mentions-as-text = { $count ->
    [one] 1 vermelding werd tekst: de persoon zit niet in deze werkruimte
   *[other] { $count } vermeldingen werden tekst: de personen zitten niet in deze werkruimte
}
# MT: pending native review (nl-NL)
docs-import-note-ticket-links-as-text = { $count ->
    [one] 1 ticketlink werd tekst: het ticket staat niet in deze werkruimte
   *[other] { $count } ticketlinks werden tekst: de tickets staan niet in deze werkruimte
}
# MT: pending native review (nl-NL)
docs-import-note-embeds-as-text = { $count ->
    [one] 1 ingesloten pagina werd haar titel: de pagina zit niet in de import
   *[other] { $count } ingesloten pagina's werden hun titels: de pagina's zitten niet in de import
}
# MT: pending native review (nl-NL)
docs-import-note-links-unresolved = { $count ->
    [one] 1 link verwijst naar een pagina die niet in de import zit. De tekst blijft behouden.
   *[other] { $count } links verwijzen naar pagina's die niet in de import zitten. De tekst blijft behouden.
}
# MT: pending native review (nl-NL)
docs-import-note-links-ambiguous = { $count ->
    [one] 1 link op naam kwam overeen met meer dan één pagina; hij gaat naar de dichtstbijzijnde
   *[other] { $count } links op naam kwamen overeen met meer dan één pagina; elk gaat naar de dichtstbijzijnde
}
# MT: pending native review (nl-NL)
docs-import-note-attachments-left-out = { $count ->
    [one] 1 bijlage uitgesloten: PDF- en Office-bestanden worden nog niet geïmporteerd. De link behoudt zijn tekst.
   *[other] { $count } bijlagen uitgesloten: PDF- en Office-bestanden worden nog niet geïmporteerd. De links behouden hun tekst.
}
# MT: pending native review (nl-NL)
docs-import-note-front-matter-ignored = { $count ->
    [one] 1 front matter-blok kon niet worden gelezen en is weggelaten
   *[other] { $count } front matter-blokken konden niet worden gelezen en zijn weggelaten
}
# MT: pending native review (nl-NL)
docs-import-note-title-shortened = { $count ->
    [one] 1 titel was langer dan 255 tekens en is ingekort
   *[other] { $count } titels waren langer dan 255 tekens en zijn ingekort
}
# MT: pending native review (nl-NL)
docs-import-note-not-utf8 = { $count ->
    [one] 1 bestand was geen UTF-8; sommige tekens kunnen onjuist zijn
   *[other] { $count } bestanden waren geen UTF-8; sommige tekens kunnen onjuist zijn
}
# MT: pending native review (nl-NL)
docs-import-note-source-syntax-removed = { $count ->
    [one] Syntaxis die alleen de brontool begrijpt op 1 plek verwijderd
   *[other] Syntaxis die alleen de brontool begrijpt op { $count } plekken verwijderd
}
# MT: pending native review (nl-NL)
docs-import-note-database-rows-cut = { $count ->
    [one] 1 Notion-database had meer rijen dan een pagina toont; de eerste 200 zijn behouden
   *[other] { $count } Notion-databases hadden meer rijen dan een pagina toont; de eerste 200 zijn behouden
}
# MT: pending native review (nl-NL)
docs-import-note-images-unreadable = { $count ->
    [one] 1 afbeelding kon niet worden gelezen. De alt-tekst blijft behouden.
   *[other] { $count } afbeeldingen konden niet worden gelezen. De alt-tekst blijft behouden.
}
# MT: pending native review (nl-NL)
docs-import-note-svg-images-refused = { $count ->
    [one] 1 SVG-afbeelding uitgesloten: SVG kan scripts bevatten. De alt-tekst blijft behouden.
   *[other] { $count } SVG-afbeeldingen uitgesloten: SVG kan scripts bevatten. De alt-tekst blijft behouden.
}
# MT: pending native review (nl-NL)
docs-import-note-web-images-not-fetched = { $count ->
    [one] 1 afbeelding van het web kon niet worden gedownload. De alt-tekst blijft behouden.
   *[other] { $count } afbeeldingen van het web konden niet worden gedownload. De alt-tekst blijft behouden.
}
# MT: pending native review (nl-NL)
docs-import-note-expands-shown-open = { $count ->
    [one] 1 inklapbare sectie wordt opengeklapt getoond
   *[other] { $count } inklapbare secties worden opengeklapt getoond
}
# MT: pending native review (nl-NL)
docs-import-note-status-as-text = { $count ->
    [one] 1 statuslabel werd vetgedrukte tekst
   *[other] { $count } statuslabels werden vetgedrukte tekst
}
# MT: pending native review (nl-NL)
docs-import-note-jira-as-links = { $count ->
    [one] 1 Jira-issue werd een link
   *[other] { $count } Jira-issues werden links
}
# MT: pending native review (nl-NL)
docs-import-note-macros-removed = { $count ->
    [one] 1 macro zonder equivalent is verwijderd
   *[other] { $count } macro's zonder equivalent zijn verwijderd
}
# MT: pending native review (nl-NL)
docs-import-note-layout-flattened = { $count ->
    [one] 1 pagina-indeling werd de inhoud in leesvolgorde
   *[other] { $count } pagina-indelingen werden de inhoud in leesvolgorde
}
# MT: pending native review (nl-NL)
docs-import-note-includes-as-links = { $count ->
    [one] 1 ingevoegde pagina werd een link naar die pagina
   *[other] { $count } ingevoegde pagina's werden links naar die pagina's
}
# MT: pending native review (nl-NL)
docs-import-note-diagrams-as-images = { $count ->
    [one] 1 diagram werd de voorbeeldafbeelding
   *[other] { $count } diagrammen werden hun voorbeeldafbeeldingen
}
# MT: pending native review (nl-NL)
docs-import-note-diagrams-left-out = { $count ->
    [one] 1 diagram zonder voorbeeldafbeelding werd de naam
   *[other] { $count } diagrammen zonder voorbeeldafbeelding werden hun namen
}
# MT: pending native review (nl-NL)
docs-import-note-emoji-as-text = { $count ->
    [one] 1 emoticon werd een emoji of de naam
   *[other] { $count } emoticons werden emoji of hun namen
}
# MT: pending native review (nl-NL)
docs-import-image-unreadable = kon niet worden gelezen
# MT: pending native review (nl-NL)
docs-import-image-too-large = is groter dan 10 MB
# MT: pending native review (nl-NL)
docs-import-image-not-an-image = is geen afbeelding
# MT: pending native review (nl-NL)
docs-import-image-svg = is een SVG, die niet kan worden geïmporteerd
# MT: pending native review (nl-NL)
docs-import-image-refused-address = heeft een adres waarvan niet kan worden gedownload
# MT: pending native review (nl-NL)
docs-import-image-timed-out = deed te lang over het downloaden
# MT: pending native review (nl-NL)
docs-import-image-fetch-failed = kon niet worden gedownload
# MT: pending native review (nl-NL)
docs-import-image-over-limit = valt buiten de 500 webafbeeldingen die één import downloadt
# MT: pending native review (nl-NL)
docs-import-list-title = Pagina's
# MT: pending native review (nl-NL)
docs-import-filter-label = Tonen
# MT: pending native review (nl-NL)
docs-import-filter-all = Alle { $count }
# MT: pending native review (nl-NL)
docs-import-filter-notes = Met opmerkingen { $count }
# MT: pending native review (nl-NL)
docs-import-filter-skipped = Overgeslagen { $count }
# MT: pending native review (nl-NL)
docs-import-filter-errors = Fouten { $count }
# MT: pending native review (nl-NL)
docs-import-chip-sections = Sectiepagina's zonder inhoud
# MT: pending native review (nl-NL)
docs-import-chip-images = Afbeeldingsproblemen
# MT: pending native review (nl-NL)
docs-import-chip-links = Links als tekst behouden
# MT: pending native review (nl-NL)
docs-import-chip-changed = Gewijzigd sinds de controle
# MT: pending native review (nl-NL)
docs-import-chip-errors = Pagina's die niet konden worden geconverteerd
# MT: pending native review (nl-NL)
docs-import-chip-clear = Alle pagina's tonen
# MT: pending native review (nl-NL)
docs-import-list-keys = ↑ ↓ verplaatsen · Enter voorbeeld
# MT: pending native review (nl-NL)
docs-import-list-loading = Pagina's lezen
# MT: pending native review (nl-NL)
docs-import-list-failed = De pagina's konden niet worden geladen. Herlaad om het opnieuw te proberen.
# MT: pending native review (nl-NL)
docs-import-list-empty = Geen pagina's gevonden.
# MT: pending native review (nl-NL)
docs-import-list-empty-notes = Geen opmerkingen. Elke pagina wordt netjes geconverteerd.
# MT: pending native review (nl-NL)
docs-import-list-empty-skipped = Niets overgeslagen.
# MT: pending native review (nl-NL)
docs-import-list-empty-errors = Geen fouten. Elke pagina wordt geconverteerd.
# MT: pending native review (nl-NL)
docs-import-col-page = Pagina
# MT: pending native review (nl-NL)
docs-import-col-outcome = Resultaat
# MT: pending native review (nl-NL)
docs-import-col-notes = Opmerkingen
# MT: pending native review (nl-NL)
docs-import-top-level = Bovenste niveau
# MT: pending native review (nl-NL)
docs-import-no-notes = Geen opmerkingen
# MT: pending native review (nl-NL)
docs-import-pager = { $from } tot { $to } van { $total }
# MT: pending native review (nl-NL)
docs-import-pager-prev = Vorige
# MT: pending native review (nl-NL)
docs-import-pager-next = Volgende
# MT: pending native review (nl-NL)
docs-import-outcome-new = Nieuw
# MT: pending native review (nl-NL)
docs-import-outcome-copy = Kopie
# MT: pending native review (nl-NL)
docs-import-outcome-skipped = Overgeslagen
# MT: pending native review (nl-NL)
docs-import-outcome-error = Fout
# MT: pending native review (nl-NL)
docs-import-outcome-left = Niet geïmporteerd
# MT: pending native review (nl-NL)
docs-import-outcome-trash = In prullenbak
# MT: pending native review (nl-NL)
docs-import-outcome-kept = Behouden
# MT: pending native review (nl-NL)
docs-import-row-already-skip = Staat al in Nosdesk, wordt dus overgeslagen
# MT: pending native review (nl-NL)
docs-import-row-already-copy = Staat al in Nosdesk, er wordt dus een kopie gemaakt
# MT: pending native review (nl-NL)
docs-import-row-changed = Gewijzigd sinds de controle: deze pagina staat nu in Nosdesk
# MT: pending native review (nl-NL)
docs-import-row-image-problem = { $name } { $problem }
# MT: pending native review (nl-NL)
docs-import-row-attachment = Bijlage uitgesloten: { $name }
# MT: pending native review (nl-NL)
docs-import-row-unresolved = Link als tekst behouden: { $name } zit niet in de import
# MT: pending native review (nl-NL)
docs-import-row-section = Sectiepagina zonder inhoud
# MT: pending native review (nl-NL)
docs-import-preview-title = Voorbeeld
# MT: pending native review (nl-NL)
docs-import-preview-select = Selecteer een pagina om te zien hoe die eruitziet
# MT: pending native review (nl-NL)
docs-import-preview-empty = De geconverteerde pagina, alleen-lezen, in de weergave van de editor.
# MT: pending native review (nl-NL)
docs-import-preview-read-only = Alleen-lezen · de pagina zoals die wordt geschreven · afbeeldingen worden als bestand getoond
# MT: pending native review (nl-NL)
docs-import-preview-loading = Pagina converteren
# MT: pending native review (nl-NL)
docs-import-preview-failed = Het voorbeeld kon niet worden geladen. Selecteer de pagina opnieuw.
# MT: pending native review (nl-NL)
docs-import-preview-schema-failed = Het voorbeeld voldeed niet aan de schemacontrole van de editor. Dit is een fout in de converter, niet in uw pagina: { $reason }
# MT: pending native review (nl-NL)
docs-import-preview-error-line = { $count ->
    [one] Deze pagina wordt geïmporteerd met een lege inhoud. De andere pagina wordt geïmporteerd zoals gepland.
   *[other] Deze pagina wordt geïmporteerd met een lege inhoud. De andere { $count } pagina's worden geïmporteerd zoals gepland.
}
# MT: pending native review (nl-NL)
docs-import-preview-aria = Voorbeeld van { $title }
# MT: pending native review (nl-NL)
docs-import-preview-prev = Vorige
# MT: pending native review (nl-NL)
docs-import-preview-next = Volgende
# MT: pending native review (nl-NL)
docs-import-preview-was-callout = Was een callout
# MT: pending native review (nl-NL)
docs-import-preview-was-checklist = Was een takenlijst
# MT: pending native review (nl-NL)
docs-import-preview-table-moved = Uit de lijst gehaald
# MT: pending native review (nl-NL)
docs-import-preview-image-web = van het web
# MT: pending native review (nl-NL)
docs-import-preview-image-problem = { $problem } · alt-tekst behouden: { $alt }
# MT: pending native review (nl-NL)
docs-import-preview-image-aria = Afbeelding: { $name }
# MT: pending native review (nl-NL)
docs-import-preview-image-aria-problem = Afbeelding niet geïmporteerd: { $name }
# MT: pending native review (nl-NL)
docs-import-review-back = Terug naar Pagina's
# MT: pending native review (nl-NL)
docs-import-report = Conversierapport downloaden (.csv)
# MT: pending native review (nl-NL)
docs-import-review-skip-reason = { $count ->
    [one] 1 pagina wordt niet geïmporteerd
   *[other] { $count } pagina's worden niet geïmporteerd
}
# MT: pending native review (nl-NL)
docs-import-review-import = { $count ->
    [one] 1 pagina importeren
   *[other] { $count } pagina's importeren
}
# MT: pending native review (nl-NL)
docs-import-review-importing = Bezig met importeren
# MT: pending native review (nl-NL)
docs-import-review-nothing = Niets te importeren
# MT: pending native review (nl-NL)
docs-import-confirm-title = { $count ->
    [one] 1 pagina importeren?
   *[other] { $count } pagina's importeren?
}
# MT: pending native review (nl-NL)
docs-import-confirm-message = { $count ->
    [one] 1 pagina
   *[other] { $count } pagina's
} en { $images ->
    [one] 1 afbeelding
   *[other] { $images } afbeeldingen
} worden toegevoegd { $dest }, { $status ->
    [published] gepubliceerd
    [as_files] zoals de bestanden aangeven
   *[drafts] als concept
}.
# MT: pending native review (nl-NL)
docs-import-confirm-skipped = { $count ->
    [one] 1 pagina die al in Nosdesk staat wordt overgeslagen.
   *[other] { $count } pagina's die al in Nosdesk staan worden overgeslagen.
}
# MT: pending native review (nl-NL)
docs-import-confirm-copies = { $count ->
    [one] 1 pagina die al in Nosdesk staat wordt als kopie geïmporteerd.
   *[other] { $count } pagina's die al in Nosdesk staan worden als kopie geïmporteerd.
}
# MT: pending native review (nl-NL)
docs-import-confirm-errors = { $count ->
    [one] 1 pagina die niet kon worden geconverteerd wordt leeg geïmporteerd.
   *[other] { $count } pagina's die niet konden worden geconverteerd worden leeg geïmporteerd.
}
# MT: pending native review (nl-NL)
docs-import-confirm-published = Iedereen die de collectie kan zien, ziet ze meteen.
# MT: pending native review (nl-NL)
docs-import-plan-changed = Er is iets veranderd sinds uw controle. Bekijk het nieuwe plan hieronder; de aantallen en de knop Importeren zijn bijgewerkt.
# MT: pending native review (nl-NL)
docs-import-plan-changed-more = { $count ->
    [one] Er is iets veranderd sinds uw controle: nog 1 pagina staat al in Nosdesk. Bekijk het nieuwe plan hieronder; de aantallen en de knop Importeren zijn bijgewerkt.
   *[other] Er is iets veranderd sinds uw controle: nog { $count } pagina's staan al in Nosdesk. Bekijk het nieuwe plan hieronder; de aantallen en de knop Importeren zijn bijgewerkt.
}
# MT: pending native review (nl-NL)
docs-import-importing-title = { $count ->
    [one] 1 pagina importeren
   *[other] { $count } pagina's importeren
}
# MT: pending native review (nl-NL)
docs-import-importing-progress = { $written } van { $total } pagina's geschreven
# MT: pending native review (nl-NL)
docs-import-importing-finishing = Afronden: links, insluitingen en de zoekindex
# MT: pending native review (nl-NL)
docs-import-importing-leave = U kunt deze pagina verlaten. De import loopt door en verschijnt hier, en bij Recente imports, zodra hij klaar is.
# MT: pending native review (nl-NL)
docs-import-done-heading = Import voltooid
# MT: pending native review (nl-NL)
docs-import-done-summary = { $count ->
    [one] 1 pagina geïmporteerd in { $where }
   *[other] { $count } pagina's geïmporteerd in { $where }
}, { $status ->
    [published] gepubliceerd
    [as_files] zoals de bestanden aangeven
   *[drafts] als concept
}.
# MT: pending native review (nl-NL)
docs-import-done-many = { $count ->
    [one] 1 nieuwe collectie
   *[other] { $count } nieuwe collecties
}
# MT: pending native review (nl-NL)
docs-import-done-images = { $count ->
    [one] 1 afbeelding opgeslagen.
   *[other] { $count } afbeeldingen opgeslagen.
}
# MT: pending native review (nl-NL)
docs-import-done-skipped = { $count ->
    [one] 1 pagina die al in Nosdesk stond is overgeslagen.
   *[other] { $count } pagina's die al in Nosdesk stonden zijn overgeslagen.
}
# MT: pending native review (nl-NL)
docs-import-done-errors = { $count ->
    [one] 1 pagina kon niet worden geconverteerd en is leeg geïmporteerd.
   *[other] { $count } pagina's konden niet worden geconverteerd en zijn leeg geïmporteerd.
}
# MT: pending native review (nl-NL)
docs-import-done-drafts = De pagina's zijn concepten: alleen medewerkers kunnen ze zien. Lees er een paar en publiceer ze dan allemaal hier of een voor een.
# MT: pending native review (nl-NL)
docs-import-done-revision = De eerste revisie van elke pagina vermeldt "Geïmporteerd uit { $file }".
# MT: pending native review (nl-NL)
docs-import-done-open = { $name } openen
# MT: pending native review (nl-NL)
docs-import-done-open-docs = Documentatie openen
# MT: pending native review (nl-NL)
docs-import-done-another = Nog een bestand importeren
# MT: pending native review (nl-NL)
docs-import-conversion-done-title = Wat er veranderde bij de conversie
# MT: pending native review (nl-NL)
docs-import-conversion-done-footer = Het conversierapport vermeldt elke pagina met haar opmerkingen.
# MT: pending native review (nl-NL)
docs-import-detail-state = { $count ->
    [one] Geïmporteerd: 1 pagina
   *[other] Geïmporteerd: { $count } pagina's
} { $status ->
    [published] gepubliceerd
    [as_files] zoals de bestanden aangeven
   *[drafts] als concept
}
# MT: pending native review (nl-NL)
docs-import-detail-source = Bron
# MT: pending native review (nl-NL)
docs-import-detail-files = { $count ->
    [one] 1 bestand
   *[other] { $count } bestanden
}
# MT: pending native review (nl-NL)
docs-import-detail-into-existing = In { $name } (bestaand)
# MT: pending native review (nl-NL)
docs-import-detail-into-new = In { $name } (nieuw)
# MT: pending native review (nl-NL)
docs-import-detail-into-many = { $count ->
    [one] In 1 nieuwe collectie
   *[other] In { $count } nieuwe collecties
}
# MT: pending native review (nl-NL)
docs-import-detail-web-download = Webafbeeldingen gedownload
# MT: pending native review (nl-NL)
docs-import-detail-web-links = Webafbeeldingen als links behouden
# MT: pending native review (nl-NL)
docs-import-detail-dup-skip = Pagina's die al in Nosdesk stonden overgeslagen
# MT: pending native review (nl-NL)
docs-import-detail-dup-copy = Pagina's die al in Nosdesk stonden als kopie geïmporteerd
# MT: pending native review (nl-NL)
docs-import-detail-left-out = Uitgesloten: { $patterns }
# MT: pending native review (nl-NL)
docs-import-detail-tree-title = Pagina's die deze import schreef
# MT: pending native review (nl-NL)
docs-import-detail-tree-footer = Titels openen de pagina. Overgeslagen en niet geïmporteerde rijen zijn wat de controle vond; ze hebben niets geschreven.
# MT: pending native review (nl-NL)
docs-import-detail-kept = Details worden 30 dagen bewaard. De aantallen en opties blijven daarna staan.
# MT: pending native review (nl-NL)
docs-import-detail-state-removed = { $count ->
    [one] Verwijderd: 1 pagina naar de prullenbak verplaatst op { $date }
   *[other] Verwijderd: { $count } pagina's naar de prullenbak verplaatst op { $date }
}, { $kept } behouden

# Publish all
# MT: pending native review (nl-NL)
docs-import-publish-button = { $count ->
    [one] 1 pagina publiceren
   *[other] Alle { $count } pagina's publiceren
}
# MT: pending native review (nl-NL)
docs-import-publish-title = { $count ->
    [one] 1 pagina publiceren?
   *[other] { $count } pagina's publiceren?
}
# MT: pending native review (nl-NL)
docs-import-publish-message = Iedereen in de werkruimte die { $collection } kan zien, ziet ze. Pagina's die iemand sinds de import al heeft gewijzigd of gepubliceerd, blijven zoals ze zijn.
# MT: pending native review (nl-NL)
docs-import-publish-these-collections = deze collecties
# MT: pending native review (nl-NL)
docs-import-publish-confirm = { $count ->
    [one] 1 pagina publiceren
   *[other] { $count } pagina's publiceren
}
# MT: pending native review (nl-NL)
docs-import-published = { $count ->
    [one] 1 pagina gepubliceerd
   *[other] { $count } pagina's gepubliceerd
}
# MT: pending native review (nl-NL)
docs-import-published-left = { $count ->
    [one] 1 gelaten zoals hij was (gewijzigd sinds de import)
   *[other] { $count } gelaten zoals ze waren (gewijzigd sinds de import)
}
# MT: pending native review (nl-NL)
docs-import-publish-failed = Het publiceren van de pagina's is mislukt en er is niets gepubliceerd.

# Remove imported pages
# MT: pending native review (nl-NL)
docs-import-remove-button = Geïmporteerde pagina's verwijderen
# MT: pending native review (nl-NL)
docs-import-remove-window = Verplaatst ze naar de prullenbak. Alleen pagina's die sindsdien door niemand zijn gewijzigd. Tot { $date }.
# MT: pending native review (nl-NL)
docs-import-remove-running = Nog bezig met verwijderen. Deze pagina wordt bijgewerkt zodra het klaar is.
# MT: pending native review (nl-NL)
docs-import-remove-still-running-later = Het verwijderen duurt langer dan normaal. Kom later terug naar deze pagina om te zien wat er is gebeurd.
# MT: pending native review (nl-NL)
docs-import-remove-load-failed = De geïmporteerde pagina's konden niet worden gecontroleerd. Probeer het opnieuw.
# MT: pending native review (nl-NL)
docs-import-remove-failed = Het verwijderen van de geïmporteerde pagina's is mislukt en er is niets naar de prullenbak verplaatst.
# MT: pending native review (nl-NL)
docs-import-remove-not-committed = Deze import is niet uitgevoerd en heeft dus geen pagina's gemaakt.
# MT: pending native review (nl-NL)
docs-import-remove-already-removed = De pagina's die deze import heeft gemaakt, zijn al naar de prullenbak verplaatst.
# MT: pending native review (nl-NL)
docs-import-action-busy = Deze import wordt gewijzigd. Probeer het zo opnieuw.
# MT: pending native review (nl-NL)
docs-import-remove-nothing-none-created = Deze import heeft geen pagina's gemaakt, dus er is niets te verwijderen.
# MT: pending native review (nl-NL)
docs-import-remove-nothing-all-gone = De pagina's die deze import heeft gemaakt, zijn al verwijderd of naar de prullenbak verplaatst.
# MT: pending native review (nl-NL)
docs-import-remove-nothing-all-changed = Elke pagina die deze import heeft gemaakt, is sindsdien gewijzigd, dus er kan niets naar de prullenbak.
# MT: pending native review (nl-NL)
docs-import-remove-title = { $count ->
    [one] 1 pagina naar de prullenbak verplaatsen?
   *[other] { $count } pagina's naar de prullenbak verplaatsen?
}
# MT: pending native review (nl-NL)
docs-import-remove-title-none = Niets om naar de prullenbak te verplaatsen
# MT: pending native review (nl-NL)
docs-import-remove-confirm = { $count ->
    [one] 1 pagina naar de prullenbak verplaatsen
   *[other] { $count } pagina's naar de prullenbak verplaatsen
}
# MT: pending native review (nl-NL)
docs-import-remove-untouched = { $created ->
    [one] Van de 1 pagina die deze import heeft gemaakt,
   *[other] Van de { $created } pagina's die deze import heeft gemaakt,
} { $count ->
    [one] is er 1 ongewijzigd en gaat die naar de prullenbak, waar hij kan worden teruggezet.
   *[other] zijn er { $count } ongewijzigd en gaan die naar de prullenbak, waar ze kunnen worden teruggezet.
}
# MT: pending native review (nl-NL)
docs-import-remove-changed = { $count ->
    [one] 1 is sindsdien gewijzigd en blijft behouden.
   *[other] { $count } zijn sindsdien gewijzigd en blijven behouden.
}
# MT: pending native review (nl-NL)
docs-import-remove-gone = { $count ->
    [one] 1 was al verwijderd of in de prullenbak.
   *[other] { $count } waren al verwijderd of in de prullenbak.
}
# MT: pending native review (nl-NL)
docs-import-remove-existing-keeps = { $name } houdt zijn andere pagina's.
# MT: pending native review (nl-NL)
docs-import-remove-collection-if-empty = De collectie wordt verwijderd als hij leeg raakt.
# MT: pending native review (nl-NL)
docs-import-remove-collections-if-empty = Collecties die leeg raken, worden verwijderd.
# MT: pending native review (nl-NL)
docs-import-remove-once = Dit kan één keer, tot { $date }.
# MT: pending native review (nl-NL)
docs-import-remove-which-kept = { $count ->
    [one] Welke pagina blijft behouden?
   *[other] Welke { $count } blijven behouden?
}
# MT: pending native review (nl-NL)
docs-import-remove-reason-edited = Bewerkt op { $date }
# MT: pending native review (nl-NL)
docs-import-remove-reason-edited-by = Bewerkt op { $date } door { $name }
# MT: pending native review (nl-NL)
docs-import-remove-reason-pages-added = { $count ->
    [one] Er is sindsdien 1 pagina toegevoegd
   *[other] Er zijn sindsdien { $count } pagina's toegevoegd
}
# MT: pending native review (nl-NL)
docs-import-remove-reason-moved = Verplaatst naar een andere collectie
# MT: pending native review (nl-NL)
docs-import-remove-reason-kept-under = { $count ->
    [one] Behouden omdat 1 pagina eronder is gewijzigd
   *[other] Behouden omdat { $count } pagina's eronder zijn gewijzigd
}
# MT: pending native review (nl-NL)
docs-import-remove-result = { $count ->
    [one] 1 pagina naar de prullenbak verplaatst.
   *[other] { $count } pagina's naar de prullenbak verplaatst.
} { $kept } behouden.
# MT: pending native review (nl-NL)
docs-import-remove-result-restore = Zet ze zoals gewoonlijk terug vanuit de prullenbak.
# MT: pending native review (nl-NL)
docs-import-remove-result-existing = { $name } is behouden: er staan nog andere pagina's in.
# MT: pending native review (nl-NL)
docs-import-remove-result-collection-deleted = { $name } is verwijderd omdat hij leeg raakte.
# MT: pending native review (nl-NL)
docs-import-remove-result-collection-kept = { $count ->
    [one] { $name } is behouden: er staat nog 1 pagina in.
   *[other] { $name } is behouden: er staan nog { $count } pagina's in.
}
# MT: pending native review (nl-NL)
docs-import-remove-result-collections-deleted = { $count ->
    [one] 1 collectie die leeg raakte, is verwijderd.
   *[other] { $count } collecties die leeg raakten, zijn verwijderd.
}
# MT: pending native review (nl-NL)
docs-import-remove-result-collections-kept = De collecties zijn behouden: er staan nog pagina's in.

## Werkruimte-import: een Nosdesk-export in deze werkruimte (machine, nog na te kijken door moedertaalspreker)

route-title-admin-workspace-import = Een Nosdesk-export importeren
route-title-admin-workspace-import-detail = Werkruimte-import
admin-data-import-nosdesk-title = Nosdesk-export
admin-data-import-nosdesk-description = Verhuis een hele werkruimte vanuit Nosdesk Cloud of een andere zelf gehoste Nosdesk. Vult deze werkruimte zolang die nog leeg is.
admin-data-import-nosdesk-description-cloud = Verhuis een hele werkruimte vanuit een zelf gehoste Nosdesk. Nosdesk-support voert verhuizingen naar Cloud uit; neem contact op om er een te regelen.
admin-data-import-status-support = Nosdesk-support
admin-data-import-nosdesk-owner-only = Verhuis een hele werkruimte vanuit een andere Nosdesk. De eigenaar van de werkruimte voert dit uit.
admin-data-import-status-owner-only = Alleen eigenaar
workspace-import-title = Een Nosdesk-export importeren
workspace-import-subtitle = Vul { $workspace } met een werkruimte die is geëxporteerd uit Nosdesk Cloud of een andere Nosdesk.
workspace-import-cloud-elsewhere = Een werkruimte naar Nosdesk Cloud verhuizen doet Nosdesk-support. Neem contact op om het te regelen, en bewaar uw exportbestand.
workspace-import-owner-only = Alleen de eigenaar van de werkruimte kan een Nosdesk-export importeren.
workspace-import-step-archive = Archief
workspace-import-step-preview = Voorbeeld
workspace-import-step-import = Importeren
workspace-import-nothing-changes = Er verandert niets in deze werkruimte totdat u bij de stap Voorbeeld op Importeren drukt.
workspace-import-resume-failed = Deze import kon niet worden geopend. Begin opnieuw met het exportbestand.
workspace-import-upload-failed = Het uploaden is niet voltooid. Controleer de verbinding en kies het bestand opnieuw.
workspace-import-check-request-failed = De controle kon niet starten. Probeer het opnieuw.
workspace-import-confirm-failed = De import kon niet starten. Probeer het opnieuw.
workspace-import-retry-failed = De bestanden konden niet opnieuw worden geprobeerd. Probeer het opnieuw.

workspace-import-archive-heading = Archief
workspace-import-archive-unnamed = Naamloze export
workspace-import-archive-sealed = wachtwoord
workspace-import-uploading = { $size } · uploaden, { $pct }%
workspace-import-choose-another = Ander bestand kiezen
workspace-import-drop-idle = Kies het exportbestand
workspace-import-drop-hint = Een .nosdesk-archief uit Werkruimtegegevens exporteren. Tot { $max }.
workspace-import-password-label = Wachtwoord van het archief
workspace-import-password-placeholder = Alleen als er bij het exporteren een is ingesteld
workspace-import-password-hint = Laat leeg voor een archief dat zonder wachtwoord is geëxporteerd.
workspace-import-checks-heading = Controles
workspace-import-checks-before = voordat er iets wordt geschreven
workspace-import-checks-again = Dezelfde controles worden tijdens de import opnieuw uitgevoerd, dus een wijziging in de tussentijd wordt opgemerkt.
workspace-import-found-files =
    { $count ->
        [one] 1 bestand
       *[other] { $count } bestanden
    }
workspace-import-found-rows = { $what }: { $count }
workspace-import-check-not-empty-settings = Instellingen die u hebt gewijzigd, zoals workflowstatussen, tellen niet mee; de import vervangt ze.
workspace-import-fix-check = Controleren
workspace-import-fix-check-again = Opnieuw controleren
workspace-import-fix-new-ids = Opnieuw controleren met nieuwe id's
workspace-import-fix-follow = Volgen
workspace-import-fix-not-empty = Verwijder deze items en kom terug, of voer de import uit op een nieuwe installatie.
workspace-import-archive-next-note = Het voorbeeld toont alles wat het archief zou toevoegen voordat er iets wordt geschreven.
workspace-import-archive-wait-note = Het voorbeeld is klaar zodra het archief is gecontroleerd.
workspace-import-continue-to-preview = Verder naar voorbeeld

workspace-import-check-untouched = { $workspace } is nog leeg
workspace-import-check-untouched-detail = Alleen de beginconfiguratie, die de import vervangt.
workspace-import-check-untouched-pending = { $workspace } is nog leeg
workspace-import-check-untouched-pending-detail = Gecontroleerd zodra het bestand er is.
workspace-import-check-size-ok = { $size }, onder de limiet van { $max }
workspace-import-check-size-pending = Kleiner dan { $max }
workspace-import-check-version-ok = Gemaakt met Nosdesk { $export }; deze server draait { $server }
workspace-import-check-version-ok-detail = { $slug }, geëxporteerd op { $date } vanaf { $origin }.
workspace-import-check-reading = Archief lezen
workspace-import-check-reading-detail = De versie en inhoud worden gecontroleerd.
workspace-import-check-version-pending = Dezelfde release als deze server ({ $server })
workspace-import-check-version-pending-detail = Gecontroleerd zodra het bestand er is.
workspace-import-check-not-empty = { $workspace } bevat al gegevens
workspace-import-check-not-empty-detail = Een import vult een werkruimte die nog leeg is. Deze bevat:
workspace-import-check-in-progress = Er loopt al een import
workspace-import-check-in-progress-detail = Er loopt één import tegelijk. Volg deze om hem af te ronden of terug te zetten.
workspace-import-check-no-workspace = Deze werkruimte is niet beschikbaar
workspace-import-check-no-workspace-detail = Mogelijk is deze gearchiveerd. Laad de pagina opnieuw.
workspace-import-check-too-large = Dit bestand is { $size }; deze server accepteert tot { $max }
workspace-import-check-too-large-detail = Exporteer opnieuw met minder bijlagen, of vraag de beheerder van deze server om NOSDESK_MAX_IMPORT_BYTES te verhogen of het bestand op de server te importeren met nosdesk-cli workspace import FILE --into WORKSPACE, zonder groottelimiet.
workspace-import-check-format-too-old = Gemaakt met Nosdesk { $export } in een ouder formaat
workspace-import-check-format-too-old-detail = Dit archief bevat geen e-mailadressen, dus niemand zou kunnen inloggen. Werk die Nosdesk bij naar { $server } en exporteer opnieuw.
workspace-import-check-version = Gemaakt met Nosdesk { $export }; deze server draait { $server }
workspace-import-check-earlier-detail = Een archief wordt alleen in dezelfde release geïmporteerd. Werk de Nosdesk van herkomst bij naar { $server } en exporteer opnieuw, of importeer het op een server die { $export } draait.
workspace-import-check-newer-detail = Werk deze server bij naar Nosdesk { $export } en importeer daarna. Het archief blijft geldig.
workspace-import-check-unknown-version = Gemaakt met een Nosdesk die deze server niet herkent
workspace-import-check-unknown-version-detail = Het archief (Nosdesk { $export }) heeft een databasestructuur die deze server niet kent, zoals die van een ontwikkelversie. Exporteer opnieuw vanaf een server die Nosdesk { $server } draait.
workspace-import-check-sealed = Dit archief heeft een wachtwoord
workspace-import-check-sealed-detail = Voer het wachtwoord in waarmee het is geëxporteerd om het te controleren.
workspace-import-check-password-wrong = Het wachtwoord opent dit archief niet
workspace-import-check-password-wrong-detail = Het is het wachtwoord dat bij het exporteren is ingevoerd. Probeer het opnieuw.
workspace-import-check-unreadable = Dit bestand is geen Nosdesk-werkruimte-export
workspace-import-check-unreadable-detail = Of het is beschadigd. Kies het .nosdesk-bestand uit Werkruimtegegevens exporteren.
workspace-import-check-archive-missing = Het geüploade archief is er niet meer
workspace-import-check-archive-missing-detail = Kies het exportbestand opnieuw.
workspace-import-check-stopped = De controle is gestopt voordat die klaar was
workspace-import-check-stopped-detail = Er is niets geschreven. Controleer het archief opnieuw.
workspace-import-check-import-stopped = De import is gestopt voordat die klaar was
workspace-import-check-import-stopped-detail = Er is niets geïmporteerd.
workspace-import-check-failed = Het archief kon niet worden gecontroleerd tegen deze werkruimte
workspace-import-check-failed-detail = Er is niets geschreven. Controleer opnieuw; als het weer mislukt, staat de reden in het serverlogboek.
workspace-import-check-collision = Dit archief overlapt met gegevens die al op deze server staan
workspace-import-check-collision-ids-detail = { $rows } rijen in { $table } hebben id's die deze server al heeft, zoals bij een kopie van een werkruimte die nog op deze server staat. Controleer opnieuw met nieuwe id's om het als kopie te importeren.
workspace-import-check-collision-detail = { $rows } rijen in { $table } hebben waarden die deze server al heeft. Importeer het op een nieuwe installatie.
workspace-import-check-plan = Dit archief kan niet worden geïmporteerd zoals het is
workspace-import-check-plan-detail = De export klopt niet. Exporteer de werkruimte opnieuw; als dit terugkomt, stuur dan het onderstaande bericht naar support.
workspace-import-check-refused = Dit archief kan niet worden geïmporteerd
workspace-import-check-refused-detail = De server gaf deze reden:

workspace-import-preview-source = { $name }, geëxporteerd op { $date } vanaf { $origin }
workspace-import-preview-source-no-origin = { $name }, geëxporteerd op { $date }
workspace-import-preview-lead =
    Importeren vult { $workspace } met alles hieronder, vervangt de beginconfiguratie van deze werkruimte en brengt { $people ->
        [one] 1 persoon
       *[other] { $people } personen
    } over op e-mailadres. Inloggegevens verhuizen nooit; u voert ze daarna opnieuw in vanaf een checklist.
workspace-import-preview-made-by = Gemaakt met Nosdesk { $version } · { $size }
workspace-import-tile-tickets = Tickets
workspace-import-tile-pages = Pagina's
workspace-import-tile-assets = Assets
workspace-import-tile-people = Personen
workspace-import-tile-files = Bestanden
workspace-import-tile-people-sub = { $staff } medewerkers · { $requesters } aanvragers
workspace-import-tile-files-all = alle hersteld
workspace-import-tile-files-missing = { $count } opnieuw te proberen
workspace-import-tile-people-merged = inclusief u
workspace-import-tile-files-skipped = { $count } weggelaten
workspace-import-files-skipped =
    { $count ->
        [one] 1 bestand is weggelaten: het archief bevatte het niet, of deze server accepteert het type niet. Het rapport noemt het.
       *[other] { $count } bestanden zijn weggelaten: het archief bevatte ze niet, of deze server accepteert het type niet. Het rapport noemt ze.
    }
workspace-import-done-unsent-mail =
    { $count ->
        [one] 1 e-mail die nog niet was verzonden is achtergebleven, zodat niets twee keer wordt verstuurd.
       *[other] { $count } e-mails die nog niet waren verzonden zijn achtergebleven, zodat niets twee keer wordt verstuurd.
    }
workspace-import-jump-label = Onderdelen
workspace-import-jump-across = Wat er meekomt
workspace-import-jump-people = Personen
workspace-import-jump-signin = Inloggen
workspace-import-jump-replaces = Hier vervangen
workspace-import-jump-off = Komt uitgeschakeld
workspace-import-jump-not = Verhuist niet
workspace-import-jump-attention = Vraagt aandacht

workspace-import-across-heading = Wat er meekomt
workspace-import-area-tickets = Tickets
workspace-import-area-tickets-note = Ticketnummers blijven hetzelfde, dus #1042 blijft #1042.
workspace-import-area-docs = Documentatie
workspace-import-area-docs-note = Links en vermeldingen in pagina's wijzen naar de geïmporteerde pagina's. De welkomstcollectie hier wordt vervangen.
workspace-import-area-assets = Assets
workspace-import-area-projects = Projecten
workspace-import-area-people = Personen
workspace-import-area-people-note = Hoe elke persoon overkomt, staat hieronder bij Personen.
workspace-import-area-config = Configuratie
workspace-import-area-integrations = Integraties
workspace-import-area-integrations-note = Hun instellingen komen mee, hun inloggegevens niet. Zie Komt uitgeschakeld.
workspace-import-integration-smtp = instellingen voor uitgaande e-mail
workspace-import-integration-sso = een inlogprovider
workspace-import-integration-ldap = instellingen voor adreslijstsynchronisatie
workspace-import-integration-widget = de helpwidget
workspace-import-n-areas =
    { $count ->
        [one] 1 onderdeel
       *[other] { $count } onderdelen
    }
workspace-import-n-items =
    { $count ->
        [one] 1 item
       *[other] { $count } items
    }
workspace-import-n-integrations =
    { $count ->
        [one] 1 integratie
       *[other] { $count } integraties
    }
workspace-import-n-tickets =
    { $count ->
        [one] 1 ticket
       *[other] { $count } tickets
    }
workspace-import-n-comments =
    { $count ->
        [one] 1 opmerking
       *[other] { $count } opmerkingen
    }
workspace-import-n-attachments =
    { $count ->
        [one] 1 bijlage
       *[other] { $count } bijlagen
    }
workspace-import-n-merges =
    { $count ->
        [one] 1 samenvoeging
       *[other] { $count } samenvoegingen
    }
workspace-import-n-pages =
    { $count ->
        [one] 1 pagina
       *[other] { $count } pagina's
    }
workspace-import-n-collections =
    { $count ->
        [one] 1 collectie
       *[other] { $count } collecties
    }
workspace-import-n-revisions =
    { $count ->
        [one] 1 revisie
       *[other] { $count } revisies
    }
workspace-import-n-assets =
    { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
workspace-import-n-loans =
    { $count ->
        [one] 1 uitlening
       *[other] { $count } uitleningen
    }
workspace-import-n-disposals =
    { $count ->
        [one] 1 afvoer
       *[other] { $count } afvoeren
    }
workspace-import-n-asset-kinds =
    { $count ->
        [one] 1 assetsoort
       *[other] { $count } assetsoorten
    }
workspace-import-n-asset-photos =
    { $count ->
        [one] 1 assetfoto of -bestand
       *[other] { $count } assetfoto's en -bestanden
    }
workspace-import-n-projects =
    { $count ->
        [one] 1 project
       *[other] { $count } projecten
    }
workspace-import-n-cycles =
    { $count ->
        [one] 1 cyclus
       *[other] { $count } cycli
    }
workspace-import-n-groups =
    { $count ->
        [one] 1 groep
       *[other] { $count } groepen
    }
workspace-import-n-staff =
    { $count ->
        [one] 1 medewerker
       *[other] { $count } medewerkers
    }
workspace-import-n-requesters =
    { $count ->
        [one] 1 aanvrager
       *[other] { $count } aanvragers
    }
workspace-import-n-workflow-states =
    { $count ->
        [one] 1 workflowstatus
       *[other] { $count } workflowstatussen
    }
workspace-import-n-categories =
    { $count ->
        [one] 1 categorie
       *[other] { $count } categorieën
    }
workspace-import-n-sla =
    { $count ->
        [one] 1 SLA-beleid
       *[other] { $count } SLA-beleidsregels
    }
workspace-import-n-calendars =
    { $count ->
        [one] 1 werkkalender
       *[other] { $count } werkkalenders
    }
workspace-import-n-views =
    { $count ->
        [one] 1 opgeslagen weergave
       *[other] { $count } opgeslagen weergaven
    }
workspace-import-n-rules =
    { $count ->
        [one] 1 regel
       *[other] { $count } regels
    }
workspace-import-n-replies =
    { $count ->
        [one] 1 opgeslagen antwoord
       *[other] { $count } opgeslagen antwoorden
    }
workspace-import-n-webhooks =
    { $count ->
        [one] 1 webhook
       *[other] { $count } webhooks
    }
workspace-import-n-channels =
    { $count ->
        [one] 1 e-mailkanaal
       *[other] { $count } e-mailkanalen
    }
workspace-import-n-plugins =
    { $count ->
        [one] 1 plug-in
       *[other] { $count } plug-ins
    }

workspace-import-people-heading = Personen
workspace-import-people-by-email = { $count } op e-mailadres
workspace-import-group-merged =
    { $count ->
        [one] wordt met u samengevoegd
       *[other] worden met u samengevoegd
    }
workspace-import-group-staff-created =
    { $count ->
        [one] medewerker krijgt een nieuw account
       *[other] medewerkers krijgen een nieuw account
    }
workspace-import-group-staff-mapped =
    { $count ->
        [one] medewerker koppelt aan een bestaand account
       *[other] medewerkers koppelen aan bestaande accounts
    }
workspace-import-group-staff-no-email =
    { $count ->
        [one] medewerker zonder e-mailadres
       *[other] medewerkers zonder e-mailadres
    }
workspace-import-group-requesters-created =
    { $count ->
        [one] aanvrager krijgt een nieuw account
       *[other] aanvragers krijgen een nieuw account
    }
workspace-import-group-requesters-mapped =
    { $count ->
        [one] aanvrager koppelt aan een bestaand account
       *[other] aanvragers koppelen aan bestaande accounts
    }
workspace-import-group-placeholders = alleen op naam
workspace-import-people-note = Iedereen wordt gekoppeld op e-mailadres. Geen enkel bestaand account hier wordt gewijzigd; de geschiedenis uit het archief verwijst er alleen naar. Eigenaren in het archief anders dan u komen binnen als beheerder; maak daarna iemand eigenaar als u dat wilt.
workspace-import-filter-staff = Medewerkers { $count }
workspace-import-filter-attention = Het bekijken waard { $count }
workspace-import-filter-requesters = Aanvragers { $count }
workspace-import-person-you = u
workspace-import-person-no-email = geen e-mailadres
workspace-import-person-removed = verwijderd
workspace-import-person-unnamed = Geen naam
workspace-import-people-none = Niemand hier.
workspace-import-outcome-merged = Wordt samengevoegd met uw account
workspace-import-outcome-mapped = Koppelt aan het account met dit e-mailadres
workspace-import-outcome-created = Nieuw account als { $role }
workspace-import-outcome-created-was-owner = Nieuw account als { $role } (was eigenaar)
workspace-import-outcome-created-no-email = Nieuw account als { $role }, zonder e-mailadres
workspace-import-outcome-created-removed = Nieuw account, geen lid (was verwijderd)
workspace-import-outcome-created-no-member = Nieuw account, geen lid
workspace-import-outcome-placeholder = Alleen op naam
workspace-import-requesters-line = Aanvragers: { $created } nieuwe accounts, { $mapped } koppelen aan accounts die hier al zijn.

workspace-import-signin-heading = Hoe personen daarna inloggen
workspace-import-signin-you = U
workspace-import-signin-you-detail = Blijf inloggen zoals u nu doet. Als het archief uw e-mailadres bevat, wordt de geschiedenis onder dat adres meteen van u.
workspace-import-signin-staff = Medewerkers
workspace-import-signin-staff-detail = Krijgen hier accounts zonder wachtwoord. Stuur hun uitnodigingen vanuit de laatste stap; ieder stelt een wachtwoord in via de uitnodiging. Uitnodigingen gaan via de uitgaande e-mail van deze server, niet via de e-mailinstellingen van het archief, die uitgeschakeld binnenkomen. "Wachtwoord vergeten" werkt ook, en nosdesk-cli admin reset-password is de terugvaloptie als e-mail niet is ingesteld.
workspace-import-signin-requesters = Aanvragers
workspace-import-signin-requesters-detail = Loggen in op het portaal met een e-maillink of een wachtwoordherstel, zoals deze server toestaat. Hun e-mailadressen komen ongeverifieerd binnen.
workspace-import-signin-secrets = Wachtwoorden, passkeys en tweestapsverificatie
workspace-import-signin-secrets-detail = Verhuizen niet. Iedereen stelt tweestapsverificatie opnieuw in.
workspace-import-signin-sso-off = De inlogprovider komt uitgeschakeld binnen totdat u het geheim opnieuw invoert en de provider naar deze server laat wijzen.

workspace-import-replaces-heading = Wat deze werkruimte opgeeft
workspace-import-replaces-config = Configuratie
workspace-import-replaces-config-detail = De workflowstatussen, categorieën, SLA-beleidsregels, werkkalender, huisstijl, standaardmeldingen, persoonsvelden en documentatie uit het archief vervangen de beginwaarden van deze werkruimte.
workspace-import-replaces-config-note = Alles wat u tijdens de installatie hebt gewijzigd, wordt ook vervangen.
workspace-import-replaces-name = Naam
workspace-import-replaces-name-detail = Deze werkruimte blijft { $workspace }. Het archief komt van { $archive }; u kunt daarna de naam wijzigen.
workspace-import-replaces-members = Leden
workspace-import-replaces-members-detail = Uw lidmaatschap en rol blijven zoals ze zijn.

workspace-import-off-heading = Komt uitgeschakeld binnen
workspace-import-off-smtp = Uitgaande e-mail
workspace-import-off-smtp-detail = E-mailinstellingen komen binnen zonder inloggegevens.
workspace-import-off-smtp-hint = Voer ze opnieuw in en zet e-mail daarna aan.
workspace-import-off-sso = Inlogprovider
workspace-import-off-sso-detail = Komt binnen zonder clientgeheim.
workspace-import-off-sso-hint = Voer het opnieuw in, laat het omleidingsadres van de provider naar deze server wijzen en zet de provider aan.
workspace-import-off-ldap = Adreslijstsynchronisatie
workspace-import-off-ldap-detail = Komt binnen zonder bindwachtwoord.
workspace-import-off-ldap-hint = Voer het opnieuw in en zet synchronisatie daarna aan.
workspace-import-off-webhooks =
    { $count ->
        [one] 1 webhook
       *[other] { $count } webhooks
    }
workspace-import-off-webhooks-detail = Elk krijgt een nieuw ondertekeningsgeheim.
workspace-import-off-webhooks-hint = Geef de ontvangers het nieuwe geheim en zet ze daarna aan.
workspace-import-off-channels =
    { $count ->
        [one] 1 e-mailkanaal
       *[other] { $count } e-mailkanalen
    }
workspace-import-off-channels-detail = Komen binnen zonder wachtwoorden.
workspace-import-off-channels-hint = Voer ze opnieuw in en zet de kanalen daarna aan.
workspace-import-off-plugins =
    { $count ->
        [one] 1 plug-in
       *[other] { $count } plug-ins
    }
workspace-import-off-plugins-detail = Hun instellingen komen mee, hun geheime waarden niet.
workspace-import-off-plugins-hint = Voer de geheimen opnieuw in en zet daarna elke plug-in aan.
workspace-import-off-widget = Helpwidget
workspace-import-off-widget-detail = Komt uitgeschakeld binnen.
workspace-import-off-widget-hint = Zet deze weer aan vanuit de instellingen.
workspace-import-off-none = Niets komt uitgeschakeld binnen.
workspace-import-off-rule = De regel: alles wat met de buitenwereld praat, komt uitgeschakeld binnen, zodat een import nooit e-mail verstuurt, een webhook activeert of een verzoek aanneemt voordat u ernaar hebt gekeken.

workspace-import-not-heading = Verhuist niet
workspace-import-not-tokens = API-tokens
workspace-import-not-tokens-detail = Maak hier nieuwe aan. Alles wat de API met de oude aanriep, heeft een nieuwe nodig.
workspace-import-not-devices = Mobiele apps
workspace-import-not-devices-detail = Telefoons die voor meldingen zijn geregistreerd, loggen opnieuw in op het adres van deze server.
workspace-import-not-activity = Activiteitenfeeds
workspace-import-not-activity-detail = De activiteitenfeed blijft achter. Opmerkingen, toewijzingen en status staan in elk ticket.
workspace-import-not-passwords = Wachtwoorden en tweestapsverificatie
workspace-import-not-passwords-detail = Worden nooit geëxporteerd. Zie Hoe personen inloggen.
workspace-import-not-history = Importgeschiedenis
workspace-import-not-history-detail = Eerdere spreadsheet- en documentatie-imports blijven bij de andere Nosdesk.
workspace-import-not-mail = Onverzonden e-mail
workspace-import-not-mail-detail =
    { $count ->
        [one] 1 e-mail die nog niet was verzonden blijft achter, zodat niets twee keer wordt verstuurd.
       *[other] { $count } e-mails die nog niet waren verzonden blijven achter, zodat niets twee keer wordt verstuurd.
    }

workspace-import-attention-heading = Vraagt aandacht
workspace-import-attention-none = Niets vraagt aandacht.
workspace-import-attention-rules =
    { $count ->
        [one] 1 regel verwijst naar iets wat het archief niet bevat. Deze komt binnen als concept en wordt niet uitgevoerd totdat u hem herstelt.
       *[other] { $count } regels verwijzen naar iets wat het archief niet bevat. Ze komen binnen als concept en worden niet uitgevoerd totdat u ze herstelt.
    }
workspace-import-attention-views =
    { $count ->
        [one] 1 opgeslagen weergave filtert op iets wat het archief niet bevat. Dat filter vervalt; de rest van de weergave blijft.
       *[other] { $count } opgeslagen weergaven filteren op iets wat het archief niet bevat. Die filters vervallen; de rest van elke weergave blijft.
    }
workspace-import-attention-cleared =
    { $count ->
        [one] 1 waarde in { $table } verwees naar iets wat het archief niet bevat en wordt gewist.
       *[other] { $count } waarden in { $table } verwezen naar iets wat het archief niet bevat en worden gewist.
    }
workspace-import-attention-rows =
    { $count ->
        [one] 1 rij in { $table } hangt af van iets wat het archief niet bevat en wordt weggelaten.
       *[other] { $count } rijen in { $table } hangen af van iets wat het archief niet bevat en worden weggelaten.
    }
workspace-import-attention-mentions =
    { $count ->
        [one] 1 vermelding van iemand die het archief niet bevat, wordt platte tekst.
       *[other] { $count } vermeldingen van personen die het archief niet bevat, worden platte tekst.
    }
workspace-import-attention-ticket-links =
    { $count ->
        [one] 1 link naar een ticket dat het archief niet bevat, wordt platte tekst.
       *[other] { $count } links naar tickets die het archief niet bevat, worden platte tekst.
    }
workspace-import-attention-images =
    { $count ->
        [one] 1 afbeelding die het archief niet bevat, wordt de beschrijving ervan.
       *[other] { $count } afbeeldingen die het archief niet bevat, worden hun beschrijving.
    }
workspace-import-attention-embeds =
    { $count ->
        [one] 1 ingesloten pagina die het archief niet bevat, wordt de titel ervan.
       *[other] { $count } ingesloten pagina's die het archief niet bevat, worden hun titel.
    }
workspace-import-attention-documents =
    { $count ->
        [one] 1 document kon niet worden gelezen en wordt geladen zoals het is.
       *[other] { $count } documenten konden niet worden gelezen en worden geladen zoals ze zijn.
    }
workspace-import-attention-usernames =
    { $count ->
        [one] De gebruikersnaam van 1 persoon is hier al in gebruik. Deze komt binnen zonder gebruikersnaam.
       *[other] De gebruikersnamen van { $count } personen zijn hier al in gebruik. Zij komen binnen zonder gebruikersnaam.
    }

workspace-import-back-to-archive = Terug naar Archief
workspace-import-preview-reload-note = Elk open venster en elke app laadt zijn gegevens opnieuw wanneer de import klaar is.
workspace-import-import-button = { $name } importeren
workspace-import-confirm-title = { $name } in { $workspace } importeren?
workspace-import-confirm-subtitle = De import loopt op de achtergrond; u kunt de pagina intussen verlaten.
workspace-import-confirm-fills = Vult deze werkruimte met { $tickets } tickets, { $pages } pagina's, { $assets } assets en { $people } personen, gekoppeld op e-mailadres.
workspace-import-confirm-replaces = Vervangt de workflow, categorieën, SLA, kalender en huisstijl door die uit het archief.
workspace-import-confirm-off = Integraties komen uitgeschakeld binnen. U voert hun inloggegevens daarna opnieuw in vanaf een checklist.
workspace-import-confirm-reload = Elk open venster en elke app laadt zijn gegevens opnieuw wanneer het klaar is.
workspace-import-confirm-reset = Terugzetten maakt de werkruimte daarna weer leeg, maar verwijdert alles, ook wat later is toegevoegd. Er is geen gedeeltelijk ongedaan maken.
workspace-import-confirm-password-hint = De import leest het archief opnieuw en heeft het wachtwoord dus nog een keer nodig.
workspace-import-type-to-confirm = Typ { $workspace } om te bevestigen

workspace-import-progress-heading = { $name } wordt geïmporteerd
workspace-import-progress-started = gestart om { $time }
workspace-import-stage-check = Het archief en deze werkruimte controleren
workspace-import-stage-check-detail = Dezelfde controles als eerder, met een vergrendeling.
workspace-import-stage-rows = Het archief in de database laden
workspace-import-stage-rows-detail = Tickets, pagina's, assets, personen en instellingen gaan er in één transactie in, dus een fout hier laat de werkruimte zoals die was.
workspace-import-stage-files = Bestanden herstellen
workspace-import-stage-files-detail =
    { $count ->
        [one] 1 bestand, na de database. Als het niet wordt hersteld, gaat Bestanden opnieuw proberen vanaf daar verder.
       *[other] { $count } bestanden, na de database. Als sommige niet worden hersteld, gaat Bestanden opnieuw proberen verder waar het stopte.
    }
workspace-import-stage-finish = Afronden
workspace-import-stage-finish-detail = Zoeken wordt op de achtergrond opnieuw opgebouwd en elk open venster en elke app laadt zijn gegevens opnieuw.
workspace-import-progress-leave = U kunt deze pagina verlaten; de import gaat door en Recente imports toont hem.
workspace-import-importing = Importeren

workspace-import-seconds = { $s } s
workspace-import-minutes = { $m } min { $s } s
workspace-import-done-title = Import voltooid
workspace-import-done-detail = { $name } staat in { $workspace }: { $tickets } tickets, { $pages } pagina's, { $assets } assets en { $people } personen.
workspace-import-done-took = Klaar { $time }, in { $duration }.
workspace-import-done-reloaded = Elk open venster en elke app heeft zijn gegevens opnieuw geladen. Zoeken wordt op de achtergrond opnieuw opgebouwd.
workspace-import-partial-title =
    { $count ->
        [one] Geïmporteerd, met nog 1 bestand te herstellen
       *[other] Geïmporteerd, met nog { $count } bestanden te herstellen
    }
workspace-import-partial-detail = { $name } staat in { $workspace }. { $restored } van de { $total } bestanden zijn hersteld. Totdat een nieuwe poging de rest herstelt, tonen hun tickets en pagina's ze als ontbrekend.
workspace-import-retry-files = Bestanden opnieuw proberen
workspace-import-retry-unavailable = Het archief is niet meer opgeslagen, dus de bestanden kunnen niet opnieuw worden geprobeerd.
workspace-import-failed-title = De import is mislukt
workspace-import-failed-detail = Er is niets geïmporteerd; de werkruimte is zoals die was. Verwijder deze import en begin opnieuw met het exportbestand.
workspace-import-open-workspace = { $workspace } openen
workspace-import-report = Rapport
workspace-import-report-title = Importrapport
workspace-import-report-subtitle = Alles wat de import deed en niet kon doen, als JSON.
workspace-import-report-download = JSON downloaden
workspace-import-report-close = Sluiten
workspace-import-invites-cli = Zonder e-mail stelt nosdesk-cli admin reset-password voor elke persoon een wachtwoord in.
workspace-import-todo-heading = Volgende stappen
workspace-import-todo-count = { $done } van { $total } gedaan
workspace-import-todo-foot = Inloggegevens reizen nooit mee in een archief. Elke stap is een instelling die zonder geheim is meegekomen, of iets wat alleen aan de oude kant bestaat. Vinkjes worden in deze browser bewaard.
workspace-import-todo-smtp = Voer de e-mailgegevens opnieuw in en zet uitgaande e-mail daarna aan
workspace-import-todo-smtp-detail = Uitgaande e-mail is uitgeschakeld binnengekomen.
workspace-import-todo-go-email = E-mailinstellingen
workspace-import-todo-channels =
    { $count ->
        [one] Voer het wachtwoord van het e-mailkanaal opnieuw in en zet het aan
       *[other] Voer de wachtwoorden van { $count } e-mailkanalen opnieuw in en zet ze aan
    }
workspace-import-todo-channels-detail = Ze zijn zonder wachtwoorden binnengekomen.
workspace-import-todo-go-channels = Kanalen
workspace-import-todo-sso = Voer het clientgeheim van de inlogprovider opnieuw in en werk het omleidingsadres bij
workspace-import-todo-sso-detail = Laat de provider naar het adres van deze server wijzen en zet hem daarna aan.
workspace-import-todo-go-sso = Inlogproviders
workspace-import-todo-ldap = Voer het bindwachtwoord van de adreslijst opnieuw in
workspace-import-todo-ldap-detail = Adreslijstsynchronisatie is uitgeschakeld binnengekomen.
workspace-import-todo-go-ldap = Adreslijstsynchronisatie
workspace-import-todo-webhooks =
    { $count ->
        [one] Zet de webhook aan en geef de ontvanger het nieuwe ondertekeningsgeheim
       *[other] Zet de { $count } webhooks aan en geef de ontvangers de nieuwe ondertekeningsgeheimen
    }
workspace-import-todo-webhooks-detail = Elke webhook heeft een nieuw geheim. Er is niets verstuurd voor geïmporteerde tickets.
workspace-import-todo-go-webhooks = Webhooks
workspace-import-todo-plugins =
    { $count ->
        [one] Voer de geheimen van de plug-in opnieuw in en zet hem aan
       *[other] Voer de geheimen van { $count } plug-ins opnieuw in en zet ze aan
    }
workspace-import-todo-plugins-detail = Hun instellingen zijn meegekomen, hun geheime waarden niet.
workspace-import-todo-go-plugins = Plug-ins
workspace-import-todo-widget = Zet de helpwidget aan
workspace-import-todo-widget-detail = Deze is uitgeschakeld binnengekomen.
workspace-import-todo-go-widget = Helpwidget
workspace-import-todo-rules =
    { $count ->
        [one] Bekijk de regel die als concept is binnengekomen
       *[other] Bekijk { $count } regels die als concept zijn binnengekomen
    }
workspace-import-todo-rules-detail = Elk verwijst naar iets wat het archief niet bevatte. Concepten worden niet uitgevoerd.
workspace-import-todo-go-rules = Regels
workspace-import-todo-tokens = Maak nieuwe API-tokens aan
workspace-import-todo-tokens-detail = Tokens verhuizen nooit. Alles wat de API aanriep, heeft een nieuwe nodig.
workspace-import-todo-go-tokens = API-tokens

workspace-import-reset-button = Terugzetten naar leeg
workspace-import-reset-rule = Verwijdert alles wat deze import heeft gebracht en alles wat sindsdien is toegevoegd, inclusief de accounts die hij heeft aangemaakt. Beschikbaar tot ongeveer { $date }.
workspace-import-reset-closed = Een import kan 30 dagen lang worden teruggezet. Die termijn is verstreken.
workspace-import-reset-failed = Het terugzetten is niet uitgevoerd. Probeer het opnieuw.
workspace-import-reset-title = { $workspace } terugzetten naar leeg?
workspace-import-reset-subtitle = Zet de werkruimte terug naar hoe die was vóór de import van { $date }.
workspace-import-reset-confirm = Werkruimte terugzetten
workspace-import-reset-removes = Verwijdert alles wat de import heeft gebracht: { $tickets } tickets, { $pages } pagina's, { $assets } assets, alle bestanden en de { $people } accounts die hij heeft aangemaakt.
workspace-import-reset-since = Verwijdert ook alles wat sindsdien is toegevoegd en wist instellingen die daarna zijn ingevoerd.
workspace-import-reset-keeps = Uw account en lidmaatschap blijven, net als accounts die vóór de import bestonden.
workspace-import-reset-archive = Bewaar uw exportbestand; opnieuw importeren begint daarmee.
workspace-import-reset-final = Dit kan niet ongedaan worden gemaakt.
workspace-import-reset-done-title = Teruggezet naar leeg
workspace-import-reset-done-detail = { $workspace } is weer leeg, zoals vóór de import van { $date }. Teruggezet { $reset }.
workspace-import-reset-discarded = Deze import is verwijderd { $date }, voordat er iets was geïmporteerd.
workspace-import-reset-done-again = Het archief is verwijderd, dus opnieuw importeren begint met uw exportbestand.
workspace-import-again = Opnieuw importeren
workspace-import-discard-button = Deze import verwijderen
workspace-import-discard-rule = Er is niets geïmporteerd. Verwijderen wist het opgeslagen archief.
workspace-import-discard-title = Deze import verwijderen?
workspace-import-discard-detail = Er is niets geïmporteerd. Het opgeslagen archief wordt gewist; bewaar uw exportbestand om het opnieuw te proberen.
workspace-import-discard-confirm = Verwijderen

workspace-import-detail-title = Werkruimte-import
workspace-import-detail-source = { $name } uit Nosdesk { $version } op { $origin }
workspace-import-detail-source-no-origin = { $name } uit Nosdesk { $version }
workspace-import-detail-pruned = Er zijn dertig dagen verstreken: het rapport houdt zijn aantallen; de personen erin en het terugzetten zijn verdwenen.
workspace-import-detail-load-failed = Deze import kon niet worden geladen.
workspace-import-type = Werkruimte
workspace-import-state-checking = Controleren
workspace-import-state-importing = Importeren
workspace-import-state-files = Bestanden opnieuw proberen
workspace-import-state-failed = Mislukt
workspace-import-state-reset = Teruggezet
workspace-import-recent-reset = Teruggezet naar leeg
workspace-import-recent-on-archive = Concept bij Archief
workspace-import-recent-on-preview = Concept bij Voorbeeld
workspace-import-recent-importing = Wordt nu geïmporteerd
workspace-import-recent-failed = Niets geïmporteerd
workspace-import-recent-counts = { $tickets } tickets · { $pages } pagina's · { $people } personen

settings-export-moves-toggle = Wat er meeverhuist en wat niet
settings-export-moves-heading = Verhuist mee
settings-export-stays-heading = Verhuist niet
settings-export-moves-tickets = Tickets, opmerkingen, bijlagen, samenvoegingen, ticketnummers
settings-export-moves-docs = Documentatiepagina's en hun geschiedenis
settings-export-moves-assets = Assets, uitleningen, afvoeren, projecten, cycli
settings-export-moves-people = Personen met hun primaire e-mailadres en rol
settings-export-moves-config = Workflow, categorieën, SLA, kalender, huisstijl, regels, opgeslagen weergaven en antwoorden
settings-export-moves-integrations = Integratie-instellingen, zonder inloggegevens
settings-export-stays-passwords = Wachtwoorden, passkeys, tweestapsverificatie, sessies
settings-export-stays-secrets = Geheimen van e-mail, inlogprovider, webhooks en plug-ins
settings-export-stays-tokens = API-tokens en registraties voor mobiele meldingen
settings-export-stays-activity = De activiteitenfeed en het auditlogboek
settings-export-stays-history = Eerdere exports en geüploade importbestanden
settings-export-version = Gemaakt met Nosdesk { $version }. De andere Nosdesk moet ook { $version } draaien; zo niet, dan meldt de import dat.
settings-export-password-self = Een zelf gehoste Nosdesk accepteert het.
onboarding-complete-open = Naar uw werkruimte
onboarding-complete-import = Een werkruimte uit een andere Nosdesk overbrengen
# MACHINE TRANSLATION, pending native review
onboarding-complete-import-note = Brengt de tickets, personen en instellingen uit een export over naar deze werkruimte. Dit werkt alleen zolang de werkruimte nog leeg is.

# Regels: gepauzeerd is een eigen status (MACHINE TRANSLATION, pending native review).
admin-rules-state-paused = Gepauzeerd

# Regels: de conflictencontrole (MACHINE TRANSLATION, pending native review).
route-title-admin-rules-conflicts = Regelconflicten
admin-rules-conflicts-cta = Conflicten
admin-rules-conflicts-title = Regelconflicten
admin-rules-conflicts-help = Regels die vanzelf draaien kunnen elkaar in gang zetten wanneer de ene een veld wijzigt dat de andere controleert. Alleen actieve regels en regels in testrun worden hier gecontroleerd. Handmatige, concept- en gepauzeerde regels blijven buiten beschouwing.
admin-rules-conflicts-back = Terug naar regels
admin-rules-conflicts-error-load = Kan de regelconflicten niet laden.
admin-rules-conflicts-none-checked-title = Er draaien geen automatische regels
admin-rules-conflicts-none-checked-hint = Regels die vanzelf draaien verschijnen hier zodra ze actief zijn of in testrun staan.
admin-rules-conflicts-overlaps-title = Regels die andere regels in gang kunnen zetten
admin-rules-conflicts-overlaps-empty = Geen actieve regel wijzigt een veld dat een andere regel controleert.
admin-rules-conflicts-overlap-detail = { $writer } wijzigt: { $fields }, wat { $reader } controleert.
admin-rules-conflicts-co-fires-title = Regels die op dezelfde tickets draaiden
admin-rules-conflicts-co-fires-empty = Geen twee actieve regels draaiden in deze periode op hetzelfde ticket.
admin-rules-conflicts-co-fire-detail =
    { $count ->
        [one] Beide draaiden op één ticket, het laatst { $when }.
       *[other] Beide draaiden op { $count } tickets, het laatst { $when }.
    }
admin-rules-conflicts-and = en
admin-rules-conflicts-window = Laatste { $days } dagen
admin-rules-conflicts-field-status = status
admin-rules-conflicts-field-priority = prioriteit
admin-rules-conflicts-field-assignee = toegewezen persoon
admin-rules-conflicts-field-tags = tags
admin-rules-conflicts-field-updated = laatst bijgewerkt
admin-rules-conflicts-field-resolved = opgelost op
admin-rules-conflicts-field-first-response = eerste reactie
admin-rules-conflicts-field-replies = reacties

# Regels: gebeurtenistriggers, voorwaarden, live voorbeeld en testruns (machine, na te kijken door een moedertaalspreker).
admin-rule-editor-trigger-ticket-created-summary = Wanneer een ticket wordt aangemaakt.
admin-rule-editor-trigger-ticket-updated-summary = Wanneer een ticket verandert, zoals de status, prioriteit of toegewezene.
admin-rule-editor-trigger-ticket-replied-summary = Wanneer iemand een openbaar antwoord op een ticket plaatst.
admin-rule-editor-trigger-time-elapsed-summary = Wanneer een ingestelde tijd op een ticket is verstreken, geteld op de klok die je kiest.
admin-rule-editor-trigger-locked = Pauzeer de regel om de trigger te wijzigen.
admin-rule-editor-changed-fields-label = Uitvoeren wanneer deze veranderen
admin-rule-editor-changed-fields-any = Niets gekozen, dus de regel wordt uitgevoerd wanneer een veld verandert dat de voorwaarden controleren, of bij elke wijziging als er geen voorwaarden zijn.
admin-rule-editor-changed-fields-some = De regel wordt alleen uitgevoerd wanneer een update een van deze wijzigt.
admin-rule-editor-reply-kind-label = Uitvoeren bij antwoorden van
admin-rule-editor-reply-kind-customer = Een aanvrager
admin-rule-editor-reply-kind-agent = Een agent
admin-rule-editor-reply-kind-any = Iedereen
admin-rule-editor-section-conditions = Alleen als
admin-rule-editor-conditions-incomplete = Maak de hieronder gemarkeerde voorwaarden af en sla opnieuw op.
admin-rule-editor-state-new-event = Nieuwe regels beginnen als concept.
admin-rule-editor-state-draft-event = Concept. De regel wordt nog niet uitgevoerd.
admin-rule-editor-state-paused-event = Gepauzeerd. De regel wordt niet uitgevoerd.
admin-rule-editor-state-live-event = Actief. De regel wordt uitgevoerd op elk ticket dat overeenkomt.
admin-rule-editor-state-dry-run = Testrun. De regel controleert elk ticket dat overeenkomt en legt vast wat hij zou doen, zonder iets te wijzigen.
admin-rule-editor-dry-run-results = Bekijk wat de regel zou hebben gedaan
admin-rule-editor-verified-manually = Ik heb deze regel zelf gecontroleerd, dus hij kan worden geactiveerd zonder testrun
admin-rules-dry-run = Testrun starten
admin-rules-toast-dry-run = { $name } draait een testrun.
admin-rule-preview-incomplete = Maak de voorwaarden af om te zien welke recente tickets overeenkomen.
admin-rule-preview-loading = Recente tickets controleren
admin-rule-preview-error = Kan de voorwaarden niet controleren.
admin-rule-preview-no-tickets = Er zijn nog geen tickets om de voorwaarden op te controleren.
admin-rule-preview-none = Geen van de laatste { $scanned } tickets komt overeen. Controleer de voorwaarden, anders wordt de regel misschien nooit uitgevoerd.
admin-rule-preview-count = Komt overeen met { $matched } van de laatste { $scanned } tickets.
admin-rule-preview-broad = Komt overeen met { $matched } van de laatste { $scanned } tickets. Dat is meer dan de helft, dus controleer of de voorwaarden zo nauw zijn als bedoeld.
admin-rule-preview-samples = Bijvoorbeeld
admin-rule-preview-event-note = Voorwaarden op de update of het antwoord tellen hier als vervuld, omdat eerdere tickets geen gebeurtenis hebben om te controleren.
admin-rule-conditions-empty = Geen voorwaarden, dus de regel wordt uitgevoerd op elk ticket waarvoor de trigger afgaat.
admin-rule-conditions-match = Overeenkomen met
admin-rule-conditions-mode-all = Al deze
admin-rule-conditions-mode-any = Een van deze
admin-rule-conditions-mode-none = Geen van deze
admin-rule-conditions-mode-not-all = Niet al deze
admin-rule-conditions-add = Voorwaarde toevoegen
admin-rule-conditions-add-group = Groep toevoegen
admin-rule-conditions-remove = Voorwaarde verwijderen
admin-rule-conditions-remove-group = Groep verwijderen
admin-rule-conditions-field-label = Veld
admin-rule-conditions-op-label = Vergelijking
admin-rule-conditions-value-label = Waarde
admin-rule-conditions-minutes-label = Minuten
admin-rule-conditions-value-placeholder = Kies een waarde
admin-rule-conditions-text-placeholder = Tekst
admin-rule-conditions-list-placeholder = Waarden, gescheiden door komma's
admin-rule-conditions-pattern-placeholder = Een reguliere expressie
admin-rule-conditions-person-placeholder = Kies een persoon
admin-rule-conditions-people-placeholder = Persoon toevoegen
admin-rule-conditions-person-unknown = Onbekende persoon
admin-rule-conditions-person-remove = Persoon verwijderen
admin-rule-conditions-category-merged = Samengevoegd
admin-rule-conditions-problem-field = Dit veld kan niet worden gecontroleerd. Kies een ander veld.
admin-rule-conditions-problem-trigger = Dit veld geldt alleen voor een andere trigger. Kies een ander veld of verwijder de voorwaarde.
admin-rule-conditions-problem-op = Kies hoe je wilt vergelijken.
admin-rule-conditions-problem-value = Kies of typ een waarde.
admin-rule-conditions-problem-group-empty = Voeg een voorwaarde toe aan deze groep of verwijder de groep.
admin-rule-conditions-field-ticket-title = Titel
admin-rule-conditions-field-ticket-workflow-state-id = Status
admin-rule-conditions-field-ticket-workflow-state-category = Statusgroep
admin-rule-conditions-field-ticket-priority = Prioriteit
admin-rule-conditions-field-ticket-category-id = Categorie
admin-rule-conditions-field-ticket-tag-ids = Labels
admin-rule-conditions-field-ticket-assignee-uuid = Toegewezene
admin-rule-conditions-field-ticket-requester-uuid = Aanvrager
admin-rule-conditions-field-ticket-requester-email = E-mail van de aanvrager
admin-rule-conditions-field-ticket-requester-organization = Organisatie van de aanvrager
admin-rule-conditions-field-ticket-created-at = Aangemaakt
admin-rule-conditions-field-ticket-updated-at = Laatst bijgewerkt
admin-rule-conditions-field-ticket-first-response-at = Eerste reactie
admin-rule-conditions-field-ticket-resolved-at = Opgelost
admin-rule-conditions-field-ticket-due-date = Vervaldatum
admin-rule-conditions-field-event-changed-fields = Velden die de update wijzigde
admin-rule-conditions-field-reply-kind = Wie antwoordde
admin-rule-conditions-field-reply-author-role = Rol van de auteur van het antwoord
admin-rule-conditions-field-clock-minutes-since = Gewachte minuten
admin-rule-conditions-op-eq = is
admin-rule-conditions-op-neq = is niet
admin-rule-conditions-op-in = is een van
admin-rule-conditions-op-not-in = is geen van
admin-rule-conditions-op-contains = bevat
admin-rule-conditions-op-not-contains = bevat niet
admin-rule-conditions-op-starts-with = begint met
admin-rule-conditions-op-ends-with = eindigt op
admin-rule-conditions-op-matches-regex = komt overeen met het patroon
admin-rule-conditions-op-is-null = is leeg
admin-rule-conditions-op-is-not-null = is niet leeg
admin-rule-conditions-op-has-any = heeft een van
admin-rule-conditions-op-has-all = heeft alle
admin-rule-conditions-op-timestamp-gt = is na
admin-rule-conditions-op-timestamp-lt = is voor
admin-rule-conditions-op-timestamp-gte = is op of na
admin-rule-conditions-op-timestamp-lte = is op of voor
admin-rule-conditions-op-number-gt = is meer dan
admin-rule-conditions-op-number-lt = is minder dan
admin-rule-conditions-op-number-gte = is ten minste
admin-rule-conditions-op-number-lte = is ten hoogste
admin-rules-activity-row-dry-run = Testrun op ticket #{ $ticket_id }
admin-rules-activity-what-it-would-do = Wat de regel zou hebben gedaan
admin-rules-activity-filter-all-rules = Alle regels
admin-rules-activity-filter-rule = Regel

# Regels: stappen op de gekoppelde activa van een ticket en die van de aanvrager (machine, nog na te kijken door moedertaalspreker).
admin-rule-editor-action-assign-assets-to-requester = Gekoppelde activa aan de aanvrager toewijzen
admin-rule-editor-action-lend-assets = Gekoppelde activa aan de aanvrager uitlenen
admin-rule-editor-action-return-requester-assets = Activa van de aanvrager terugnemen
admin-rule-editor-assets-assign-hint = Elk activum dat aan het ticket is gekoppeld krijgt de aanvrager als gebruiker, en een activum dat nog niet in gebruik is gaat in gebruik. Activa die vanuit een ander systeem worden gesynchroniseerd blijven zoals ze zijn.
admin-rule-editor-assets-lend-hint = Elk activum dat aan het ticket is gekoppeld wordt aan de aanvrager uitgeleend, en de uitlening wordt aan het ticket gekoppeld. Een activum dat al aan deze persoon is uitgeleend blijft zoals het is.
admin-rule-editor-assets-return-hint = Voor uitdiensttreding. Elke lopende uitlening van de aanvrager komt terug, en elk activum dat deze persoon gebruikt gaat terug naar de voorraad zonder gebruiker. Activa die vanuit een ander systeem worden gesynchroniseerd houden de gebruiker die dat systeem ze geeft.
admin-rule-editor-assets-due-label = Terug na (dagen)
admin-rule-editor-assets-due-hint = Laat leeg voor een uitlening zonder retourdatum.
ticket-actions-step-assign-assets = De gekoppelde activa aan de aanvrager toewijzen
ticket-actions-step-lend-assets = De gekoppelde activa aan de aanvrager uitlenen
ticket-actions-step-lend-assets-days =
    { $days ->
        [one] De gekoppelde activa voor één dag aan de aanvrager uitlenen
       *[other] De gekoppelde activa voor { $days } dagen aan de aanvrager uitlenen
    }
ticket-actions-step-return-assets = De uitleningen en activa van de aanvrager terugnemen
admin-rules-activity-did-assets-none = Geen gekoppelde activa gevonden
admin-rules-activity-did-assign-assets =
    { $count ->
        [0] De gekoppelde activa bleven zoals ze waren
        [one] Eén activum aan de aanvrager toegewezen
       *[other] { $count } activa aan de aanvrager toegewezen
    }
admin-rules-activity-did-lend-assets =
    { $count ->
        [0] Niets nieuws uitgeleend, want de gekoppelde activa waren al aan de aanvrager uitgeleend
        [one] Eén activum aan de aanvrager uitgeleend
       *[other] { $count } activa aan de aanvrager uitgeleend
    }
admin-rules-activity-did-return-assets-none = De aanvrager had geen uitleningen of activa om terug te nemen
admin-rules-activity-did-return-assets =
    Van de aanvrager teruggenomen: { $loans ->
        [one] één uitlening
       *[other] { $loans } uitleningen
    } en { $cleared ->
        [one] één activum
       *[other] { $cleared } activa
    }
admin-rules-conflicts-field-asset-custody = gebruikers van activa
admin-rules-conflicts-field-asset-loan = uitleningen van activa

# Regels: automatische antwoorden gaan uit namens een gekozen medewerker, en de meldingsstap stuurt mensen een e-mail (machine, nog na te kijken door moedertaalspreker).
admin-rule-editor-action-notify = Iemand e-mailen
admin-rule-editor-reply-send-as-label = Versturen als
admin-rule-editor-reply-send-as-placeholder = Kies een medewerker
admin-rule-editor-reply-send-as-hint = De regel plaatst zijn antwoord namens deze medewerker, die hier tickets moet kunnen behandelen. Tenzij u iemand kiest, is dat de maker van de regel.
admin-rule-editor-notify-to = E-mail aan
admin-rule-editor-notify-to-requester = De aanvrager
admin-rule-editor-notify-to-person = Een persoon
admin-rule-editor-notify-person-placeholder = Kies een persoon
admin-rule-editor-notify-subject-label = Onderwerp
admin-rule-editor-notify-body-label = Bericht
admin-rule-editor-notify-hint = Alleen per e-mail verstuurd, met het ticketnummer in het onderwerp; er wordt niets op het ticket geplaatst. Het onderwerp en het bericht kennen dezelfde variabelen als een antwoord.
admin-rule-editor-step-needs-notify-person = Kies een persoon om te e-mailen.
admin-rule-editor-step-needs-notify-subject = Schrijf het onderwerp van de e-mail.
admin-rule-editor-step-needs-notify-body = Schrijf de e-mail.
ticket-actions-step-notify-requester = De aanvrager e-mailen
ticket-actions-step-notify-person = { $name } e-mailen
ticket-actions-step-notify-person-unknown = Een bepaalde persoon e-mailen
admin-rules-activity-did-notify-requester = E-mail verstuurd naar de aanvrager
admin-rules-activity-did-notify-person = E-mail verstuurd naar { $name }
admin-rules-activity-did-notify-person-unknown = E-mail verstuurd naar een bepaalde persoon
admin-rules-activity-did-notify-no-requester = Geen e-mail verstuurd, want het ticket heeft geen aanvrager
admin-rules-activity-did-notify-no-email = Geen e-mail verstuurd, want de aanvrager heeft geen e-mailadres
admin-rules-activity-held-spam = Tegengehouden, omdat het ticket mogelijk spam is: { $step }

# Regels: triggers op een gebeurtenis van een plug-in (machine, na te kijken door een moedertaalspreker).
admin-rules-trigger-plugin-event = Bij een plug-ingebeurtenis
admin-rule-editor-trigger-plugin-event-summary = Wanneer een geïnstalleerde plug-in een gebeurtenis over een ticket meldt.
admin-rule-editor-plugin-label = Plug-in
admin-rule-editor-plugin-placeholder = Kies een plug-in
admin-rule-editor-plugin-event-label = Gebeurtenis
admin-rule-editor-plugin-event-placeholder = Kies een gebeurtenis
admin-rule-editor-plugin-none = Nog geen geïnstalleerde plug-in meldt gebeurtenissen.
admin-rule-editor-plugin-not-running = { $name } (niet actief)
admin-rule-editor-plugin-missing = Een plug-in die niet meer is geïnstalleerd
admin-rule-editor-plugin-incomplete = Kies een plug-in en een van de gebeurtenissen ervan.
admin-rule-editor-plugin-hint = De regel draait op het ticket dat de gebeurtenis noemt, als een agent of beheerder de plug-in gebruikte en de plug-in leestoegang tot tickets heeft. Gebeurtenissen uit gebruik van de plug-in door aanvragers starten geen regels.

# E-mailkanaal: oudere e-mail komt alleen binnen als daarom gevraagd wordt, en stil (machine, nog na te kijken door moedertaalspreker).
admin-channels-email-field-backlog-since-label = Ook e-mail binnenhalen sinds
admin-channels-email-field-backlog-since-hint = Laat dit leeg om alleen e-mail te ontvangen die vanaf nu binnenkomt. E-mail van voor de koppeling van het kanaal komt stil binnen, zonder ontvangstbevestiging en zonder regels.

# Onderhoudshistorie importeren: eerder werk aan assets uit een spreadsheet (machine, nog na te kijken door moedertaalspreker).
# MT: pending native review (nl-NL)
csv-import-type-asset-records = Onderhoudshistorie
# MT: pending native review (nl-NL)
import-field-asset_records-asset-tag = Assettag
# MT: pending native review (nl-NL)
import-field-asset_records-serial-number = Serienummer
# MT: pending native review (nl-NL)
import-field-asset_records-record-type = Soort registratie
# MT: pending native review (nl-NL)
import-field-asset_records-occurred-on = Datum van het werk
# MT: pending native review (nl-NL)
import-field-asset_records-completed-on = Afgerond op
# MT: pending native review (nl-NL)
import-field-asset_records-outcome = Resultaat
# MT: pending native review (nl-NL)
import-field-asset_records-summary = Samenvatting
# MT: pending native review (nl-NL)
import-field-asset_records-notes = Notities
# MT: pending native review (nl-NL)
import-field-asset_records-vendor = Leverancier
# MT: pending native review (nl-NL)
import-field-asset_records-reference = Referentie
# MT: pending native review (nl-NL)
import-field-asset_records-cost = Kosten
# MT: pending native review (nl-NL)
import-field-asset_records-currency = Valuta
# MT: pending native review (nl-NL)
import-field-asset_records-location = Locatie destijds
# MT: pending native review (nl-NL)
import-field-asset_records-source-ref = Bronreferentie
# MT: pending native review (nl-NL)
import-field-asset_records-performed-by = Uitgevoerd door
# MT: pending native review (nl-NL)
import-field-asset_records-holder = Destijds in gebruik bij
# MT: pending native review (nl-NL)
import-field-asset_records-ticket = Ticket
# MT: pending native review (nl-NL)
import-field-asset_records-replacement-asset-tag = Assettag van vervanger
# MT: pending native review (nl-NL)
import-options-match-tag-then-serial = Assettag, dan serienummer
# MT: pending native review (nl-NL)
import-options-match-records-asset-tag-help = Elke rij vindt zijn asset op assettag. Een rij waarvan de tag hier niet bestaat, wordt overgeslagen en vermeld.
# MT: pending native review (nl-NL)
import-options-match-records-serial-number-help = Elke rij vindt zijn asset op serienummer. Een rij waarvan het serienummer hier niet bestaat, wordt overgeslagen en vermeld.
# MT: pending native review (nl-NL)
import-options-match-records-tag-then-serial-help = Elke rij vindt zijn asset op assettag, of op serienummer als de tag leeg is of niets vindt.
# MT: pending native review (nl-NL)
import-options-mode-create-update-help-records = Rijen waarvan een registratie de bronreferentie heeft, werken die registratie bij. De andere maken er een aan.
# MT: pending native review (nl-NL)
import-options-mode-create-only-help-records = Rijen waarvan een registratie de bronreferentie al heeft, worden overgeslagen. De andere maken er een aan.
# MT: pending native review (nl-NL)
import-options-mode-update-only-help-records = Rijen waarvan een registratie de bronreferentie heeft, werken die bij. De andere worden overgeslagen als niet gevonden.
# MT: pending native review (nl-NL)
import-options-blank-completion = Een lege afronddatum betekent dat het werk die dag klaar was
# MT: pending native review (nl-NL)
import-options-blank-completion-same-day-help = Oude historie is afgerond werk. Vink dit uit om rijen zonder afronddatum als nog open te importeren.
# MT: pending native review (nl-NL)
import-options-blank-completion-open-help = Rijen zonder afronddatum worden als open werk geïmporteerd.
# MT: pending native review (nl-NL)
import-history-options-blank-open = Lege afronddatum betekent open
# MT: pending native review (nl-NL)
import-map-summary-match-asset_records = { $key ->
    [serial_number] Assets zoeken op serienummer
    [tag_then_serial] Assets zoeken op assettag, dan serienummer
   *[other] Assets zoeken op assettag
   }
# MT: pending native review (nl-NL)
import-map-create-heading-asset_records = Nieuwe registraties hebben { $fields } nodig
# MT: pending native review (nl-NL)
import-map-create-asset_records = Niets levert { $count ->
    [one] dit
   *[other] deze
   }, dus rijen die een registratie bijwerken via de bronreferentie gaan door, en rijen voor nieuwe registraties worden gemeld bij Controleren.
# MT: pending native review (nl-NL)
import-map-detect-asset_records = Dit bestand heeft de kolommen { $headers }. Importeer je onderhoudshistorie?
# MT: pending native review (nl-NL)
import-map-switch-asset_records = Overschakelen naar onderhoudshistorie
# MT: pending native review (nl-NL)
import-map-switch-asset_records-help = Kolommen worden opnieuw gekoppeld voor onderhoudshistorie.
# MT: pending native review (nl-NL)
import-template-record-type-label = Soort registratie
# MT: pending native review (nl-NL)
import-template-record-type-none = Alleen gedeelde kolommen
# MT: pending native review (nl-NL)
import-template-record-type-help = Kies een soort registratie om de eigen velden toe te voegen, met de resultaten in de keuzelijst Resultaat.
# MT: pending native review (nl-NL)
import-review-notice-likely-duplicate = { $count ->
    [one] 1 rij lijkt al geregistreerd: een registratie van dezelfde asset, soort en dag heeft dezelfde referentie, kosten of samenvatting. Deze wordt overgeslagen.
   *[other] { $count } rijen lijken al geregistreerd: een registratie van dezelfde asset, soort en dag heeft dezelfde referentie, kosten of samenvatting. Deze worden overgeslagen.
   }
# MT: pending native review (nl-NL)
import-review-notice-unmatched-assets = { $count ->
    [one] 1 rij gaat over een asset die nog niet in Nosdesk staat.
   *[other] { $count } rijen gaan over assets die nog niet in Nosdesk staan.
   } Onderhoudshistorie maakt nooit assets aan: importeer die eerst, en daarna dit bestand opnieuw.
# MT: pending native review (nl-NL)
import-review-import-assets-first = Eerst de assets importeren
# MT: pending native review (nl-NL)
import-review-notice-before-purchase = { $count ->
    [one] 1 registratie is gedateerd vóór de aankoopdatum van de asset.
   *[other] { $count } registraties zijn gedateerd vóór de aankoopdatum van hun asset.
   }
# MT: pending native review (nl-NL)
import-review-notice-completed-long-after = { $count ->
    [one] 1 registratie is meer dan vijf jaar na de start van het werk afgerond.
   *[other] { $count } registraties zijn meer dan vijf jaar na de start van het werk afgerond.
   }
# MT: pending native review (nl-NL)
import-review-duplicates-include = Toch importeren
# MT: pending native review (nl-NL)
import-review-duplicates-skip = Weer overslaan
# MT: pending native review (nl-NL)
import-review-duplicates-included = Rijen die al geregistreerd lijken, worden ook geïmporteerd.
# MT: pending native review (nl-NL)
import-review-history-title = Dit bestand in één oogopslag
# MT: pending native review (nl-NL)
import-review-history-assets = { $count ->
    [one] 1 asset
   *[other] { $count } assets
   }
# MT: pending native review (nl-NL)
import-review-history-span = { $from } tot { $to }
# MT: pending native review (nl-NL)
import-review-history-costs = Kosten
# MT: pending native review (nl-NL)
import-review-new-record-types = Soorten registratie toegevoegd uit de ingebouwde ({ $count })
# MT: pending native review (nl-NL)
import-review-count-record-types = { $count ->
    [one] 1 soort registratie
   *[other] { $count } soorten registratie
   }
# MT: pending native review (nl-NL)
import-review-ni-ticket-reason = geen ticket met dit nummer, zonder geïmporteerd
# MT: pending native review (nl-NL)
import-review-ni-currency-reason = een valuta zonder kosten, weggelaten
# MT: pending native review (nl-NL)
import-review-ni-person-reason-blank = { $values ->
    [one] geen lid, leeg gelaten
   *[other] geen leden, leeg gelaten
   }
# MT: pending native review (nl-NL)
import-review-ni-attribute-reason-records = { $kind }-registraties hebben geen { $header }, weggelaten
# MT: pending native review (nl-NL)
import-remove-button-records = Geïmporteerde registraties verwijderen
# MT: pending native review (nl-NL)
import-remove-window-records = Alleen registraties die sindsdien niemand heeft gewijzigd. Tot { $date }.
# MT: pending native review (nl-NL)
import-remove-load-failed-records = Kan de geïmporteerde registraties niet controleren. Probeer het opnieuw.
# MT: pending native review (nl-NL)
import-remove-failed-records = Het verwijderen van de geïmporteerde registraties is mislukt en er is niets verwijderd.
# MT: pending native review (nl-NL)
import-remove-already-removed-records = De registraties die deze import heeft aangemaakt, zijn al verwijderd.
# MT: pending native review (nl-NL)
import-remove-nothing-none-created-records = Deze import heeft geen registraties aangemaakt, dus er is niets te verwijderen.
# MT: pending native review (nl-NL)
import-remove-nothing-all-gone-records = De registraties die deze import heeft aangemaakt, waren al verwijderd.
# MT: pending native review (nl-NL)
import-remove-nothing-all-changed-records = Elke registratie die deze import heeft aangemaakt, is sindsdien gewijzigd, dus er is niets verwijderd.
# MT: pending native review (nl-NL)
import-remove-title-records = { $count ->
    [one] 1 registratie verwijderen?
   *[other] { $count } registraties verwijderen?
   }
# MT: pending native review (nl-NL)
import-remove-confirm-records = { $count ->
    [one] 1 registratie verwijderen
   *[other] { $count } registraties verwijderen
   }
# MT: pending native review (nl-NL)
import-remove-created-records = { $count ->
    [one] Deze import heeft 1 registratie aangemaakt.
   *[other] Deze import heeft { $count } registraties aangemaakt.
   }
# MT: pending native review (nl-NL)
import-remove-result-records = { $count ->
    [one] 1 registratie verwijderd op { $date } door { $name }.
   *[other] { $count } registraties verwijderd op { $date } door { $name }.
   }
# MT: pending native review (nl-NL)
import-remove-result-anonymous-records = { $count ->
    [one] 1 registratie verwijderd op { $date }.
   *[other] { $count } registraties verwijderd op { $date }.
   }
# MT: pending native review (nl-NL)
import-remove-group-schedule = { $count } die een onderhoudsschema afronden
# MT: pending native review (nl-NL)
import-remove-reason-schedule = Rondt een onderhoudsschema af
# MT: pending native review (nl-NL)
import-review-ni-performer-reason = { $values ->
    [one] kan hier geen tickets behandelen, leeg gelaten
   *[other] kunnen hier geen tickets behandelen, leeg gelaten
   }
# MT: pending native review (nl-NL)
import-review-ni-person-reason-blank-kept = { $values ->
    [one] geen lid, geregistreerde waarde behouden
   *[other] geen leden, geregistreerde waarden behouden
   }
# MT: pending native review (nl-NL)
import-review-ni-performer-reason-kept = { $values ->
    [one] kan hier geen tickets behandelen, geregistreerde waarde behouden
   *[other] kunnen hier geen tickets behandelen, geregistreerde waarden behouden
   }

# Statuswijziging: de registratie die een overgang opent, en het afronden
# ervan bij het verlaten.
# MT: pending native review (nl-NL)
asset-lifecycle-record-open = Reparatieregistratie openen
# MT: pending native review (nl-NL)
asset-lifecycle-record-open-type = Registratie openen: { $type }
# MT: pending native review (nl-NL)
asset-lifecycle-record-complete = Reparatieregistratie afronden
# MT: pending native review (nl-NL)
asset-lifecycle-record-complete-type = Registratie afronden: { $type }
# MT: pending native review (nl-NL)
asset-lifecycle-record-summary = Samenvatting
# MT: pending native review (nl-NL)
asset-lifecycle-record-vendor = Leverancier of technicus
# MT: pending native review (nl-NL)
asset-lifecycle-record-reference = Referentie
# MT: pending native review (nl-NL)
asset-lifecycle-record-reference-placeholder = RMA, werkorder of factuurnummer
# MT: pending native review (nl-NL)
asset-lifecycle-record-which = Af te ronden registratie
# MT: pending native review (nl-NL)
asset-lifecycle-record-which-placeholder = Kies een registratie
# MT: pending native review (nl-NL)
asset-lifecycle-record-choice = Geopend op { $date } ({ $detail })
# MT: pending native review (nl-NL)
asset-lifecycle-record-choice-plain = Geopend op { $date }
# MT: pending native review (nl-NL)
asset-lifecycle-record-outcome = Uitkomst
# MT: pending native review (nl-NL)
asset-lifecycle-record-outcome-none = Niet vastgelegd
# MT: pending native review (nl-NL)
asset-lifecycle-record-cost = Kosten ({ $currency })
# MT: pending native review (nl-NL)
asset-lifecycle-record-completed-on = Afgerond op
# MT: pending native review (nl-NL)
asset-lifecycle-record-cost-invalid = Voer de kosten in als getal
# MT: pending native review (nl-NL)
asset-lifecycle-record-cost-ambiguous = Dit bedrag is op twee manieren te lezen; schrijf het zonder scheidingsteken voor duizendtallen
# MT: pending native review (nl-NL)
asset-lifecycle-record-cost-negative = Kosten kunnen niet negatief zijn

# Tijdlijn van het activum, registratieformulier en registratieweergave.
# MT: pending native review (nl-NL)
asset-record-ago-days = { $count } dagen geleden
# MT: pending native review (nl-NL)
asset-record-ago-months = { $count ->
    [one] { $count } maand geleden
   *[other] { $count } maanden geleden
}
# MT: pending native review (nl-NL)
asset-record-ago-today = Vandaag
# MT: pending native review (nl-NL)
asset-record-ago-years = { $count ->
    [one] { $count } jaar geleden
   *[other] { $count } jaar geleden
}
# MT: pending native review (nl-NL)
asset-record-ago-yesterday = Gisteren
# MT: pending native review (nl-NL)
asset-record-delete = Verwijderen
# MT: pending native review (nl-NL)
asset-record-delete-failed = De registratie kon niet worden verwijderd
# MT: pending native review (nl-NL)
asset-record-delete-message = De registratie verdwijnt uit de tijdlijn. Dit kan niet ongedaan worden gemaakt.
# MT: pending native review (nl-NL)
asset-record-delete-message-files = { $count ->
    [one] De registratie verdwijnt uit de tijdlijn. Het bestand blijft bij het activum.
   *[other] De registratie verdwijnt uit de tijdlijn. De { $count } bestanden blijven bij het activum.
}
# MT: pending native review (nl-NL)
asset-record-delete-title = Deze registratie verwijderen?
# MT: pending native review (nl-NL)
asset-record-deleted = Registratie verwijderd
# MT: pending native review (nl-NL)
asset-record-detail-completed = Afgerond
# MT: pending native review (nl-NL)
asset-record-detail-edited-label = Bewerkt
# MT: pending native review (nl-NL)
asset-record-detail-files-all = Alle { $count } bestanden tonen
# MT: pending native review (nl-NL)
asset-record-detail-files-fewer = Minder tonen
# MT: pending native review (nl-NL)
asset-record-detail-holder = Wie het toen had
# MT: pending native review (nl-NL)
asset-record-detail-location = Waar het toen was
# MT: pending native review (nl-NL)
asset-record-detail-recorded-label = Geregistreerd
# MT: pending native review (nl-NL)
asset-record-detail-recorded-value-by = { $date } door { $name }
# MT: pending native review (nl-NL)
asset-record-detail-snapshot-current = zoals bij het registreren
# MT: pending native review (nl-NL)
asset-record-detail-snapshot-loan = volgens de uitlening van toen
# MT: pending native review (nl-NL)
asset-record-detail-source-api = Toegevoegd via de API
# MT: pending native review (nl-NL)
asset-record-detail-source-backfill = Overgenomen uit een eerdere statuswijziging
# MT: pending native review (nl-NL)
asset-record-detail-source-import = Geïmporteerd uit een spreadsheet
# MT: pending native review (nl-NL)
asset-record-detail-source-rule = Toegevoegd door een regel
# MT: pending native review (nl-NL)
asset-record-detail-source-transition = Geopend bij een statuswijziging
# MT: pending native review (nl-NL)
asset-record-detail-span-days = { $count ->
    [one] { $count } dag later
   *[other] { $count } dagen later
}
# MT: pending native review (nl-NL)
asset-record-detail-started = Begonnen
# MT: pending native review (nl-NL)
asset-record-detail-title = { $type }, { $date }
# MT: pending native review (nl-NL)
asset-record-detail-type = Type
# MT: pending native review (nl-NL)
asset-record-detail-work-done = Werk uitgevoerd
# MT: pending native review (nl-NL)
asset-record-edit = Bewerken
# MT: pending native review (nl-NL)
asset-record-files-failed = De registratie is opgeslagen, maar de bestanden konden niet worden geüpload
# MT: pending native review (nl-NL)
asset-record-form-add = Toevoegen:
# MT: pending native review (nl-NL)
asset-record-form-add-another = Hierna nog een toevoegen
# MT: pending native review (nl-NL)
asset-record-form-add-files = bestanden
# MT: pending native review (nl-NL)
asset-record-form-add-holder = wie het toen had
# MT: pending native review (nl-NL)
asset-record-form-add-notes = notities
# MT: pending native review (nl-NL)
asset-record-form-add-technician = onze technicus
# MT: pending native review (nl-NL)
asset-record-form-add-ticket = een ticket
# MT: pending native review (nl-NL)
asset-record-form-add-time = tijdstip
# MT: pending native review (nl-NL)
asset-record-form-backdated = { $ago }. De registratie komt in de tijdlijn op { $date } en staat als vandaag door u geregistreerd.
# MT: pending native review (nl-NL)
asset-record-form-before-purchase = Dit is vóór de aankoopdatum ({ $date }). U kunt het toch opslaan.
# MT: pending native review (nl-NL)
asset-record-form-cancel = Annuleren
# MT: pending native review (nl-NL)
asset-record-form-completed = Afgerond op
# MT: pending native review (nl-NL)
asset-record-form-conflict = Iemand anders heeft deze registratie gewijzigd terwijl u die open had. Sluit en open haar opnieuw om de wijziging te zien.
# MT: pending native review (nl-NL)
asset-record-form-currency-unset = Er is geen valuta voor de werkruimte ingesteld, dus dit gebruikt { $code }.
# MT: pending native review (nl-NL)
asset-record-form-error = De registratie kon niet worden opgeslagen.
# MT: pending native review (nl-NL)
asset-record-form-files = Bestanden
# MT: pending native review (nl-NL)
asset-record-form-files-remove = { $name } verwijderen
# MT: pending native review (nl-NL)
asset-record-form-finished = Afgerond
# MT: pending native review (nl-NL)
asset-record-form-in-progress = Nog bezig
# MT: pending native review (nl-NL)
asset-record-form-list-hint = Scheid items met komma's.
# MT: pending native review (nl-NL)
asset-record-form-none = Geen
# MT: pending native review (nl-NL)
asset-record-form-notes = Notities
# MT: pending native review (nl-NL)
asset-record-form-outcome-none = Geen uitkomst
# MT: pending native review (nl-NL)
asset-record-form-remove = Verwijderen
# MT: pending native review (nl-NL)
asset-record-form-replacement = Vervangen door
# MT: pending native review (nl-NL)
asset-record-form-replacement-hint = Kies het activum dat het overnam. Laat leeg als de leverancier het apparaat onder hetzelfde inventarisnummer heeft omgeruild.
# MT: pending native review (nl-NL)
asset-record-form-replacement-none = Zelfde inventarisnummer, of niet in Nosdesk
# MT: pending native review (nl-NL)
asset-record-form-required = Verplicht voor dit registratietype.
# MT: pending native review (nl-NL)
asset-record-form-required-day = Vul de datum van het werk in.
# MT: pending native review (nl-NL)
asset-record-form-required-type = Kies het soort werk.
# MT: pending native review (nl-NL)
asset-record-form-save = Opslaan
# MT: pending native review (nl-NL)
asset-record-form-save-new = Registratie opslaan
# MT: pending native review (nl-NL)
asset-record-form-snapshot-current-both = Bij { $name } op { $location }, zoals nu.
# MT: pending native review (nl-NL)
asset-record-form-snapshot-current-holder = Bij { $name }, zoals nu.
# MT: pending native review (nl-NL)
asset-record-form-snapshot-current-location = Op { $location }, zoals nu.
# MT: pending native review (nl-NL)
asset-record-form-snapshot-loan = Uitgeleend aan { $name } op { $date }.
# MT: pending native review (nl-NL)
asset-record-form-snapshot-none = Wie had het op { $date }? Onbekend.
# MT: pending native review (nl-NL)
asset-record-form-status-unchanged = Wordt toegevoegd aan de geschiedenis van { $asset }. De status blijft { $status }.
# MT: pending native review (nl-NL)
asset-record-form-summary-placeholder = Bijvoorbeeld: lensvatting vervangen
# MT: pending native review (nl-NL)
asset-record-form-technician = Onze technicus
# MT: pending native review (nl-NL)
asset-record-form-time = Tijdstip
# MT: pending native review (nl-NL)
asset-record-form-title-complete = Afronden: { $type }
# MT: pending native review (nl-NL)
asset-record-form-title-edit = Registratie bewerken
# MT: pending native review (nl-NL)
asset-record-form-title-new = Nieuwe registratie voor { $asset }
# MT: pending native review (nl-NL)
asset-record-form-type = Wat voor werk?
# MT: pending native review (nl-NL)
asset-record-form-type-first-run = Deze werkruimte heeft nog geen registratietypen. Kies er een om het toe te voegen en verder te gaan.
# MT: pending native review (nl-NL)
asset-record-form-type-first-run-hint = Een beheerder kan deze hernoemen, hun velden wijzigen en eigen typen toevoegen in Instellingen.
# MT: pending native review (nl-NL)
asset-record-form-type-more-hint = Toevoegen uit de catalogus:
# MT: pending native review (nl-NL)
asset-record-form-type-short = Type
# MT: pending native review (nl-NL)
asset-record-form-type-use = Gebruiken
# MT: pending native review (nl-NL)
asset-record-form-when-short = Werk uitgevoerd
# MT: pending native review (nl-NL)
asset-record-saved-edit = Registratie { $type } opgeslagen
# MT: pending native review (nl-NL)
asset-record-saved-new = { $type } geregistreerd op { $date }
# MT: pending native review (nl-NL)
asset-record-saved-status = { $asset } blijft { $status }.
# MT: pending native review (nl-NL)
asset-record-value-no = Nee
# MT: pending native review (nl-NL)
asset-record-value-yes = Ja
# MT: pending native review (nl-NL)
asset-record-warning-before-purchase = De datum ligt vóór de aankoopdatum ({ $date }).
# MT: pending native review (nl-NL)
asset-record-warning-completed-long-after = Het werk is meer dan vijf jaar na de start afgerond.
# MT: pending native review (nl-NL)
asset-timeline-add = Registratie toevoegen
# MT: pending native review (nl-NL)
asset-timeline-complete = Afronden
# MT: pending native review (nl-NL)
asset-timeline-empty-description = Voeg reparaties, inspecties en onderhoud toe wanneer u ze tegenkomt, hoe lang geleden ook. Elke registratie krijgt de datum waarop het werk is gedaan.
# MT: pending native review (nl-NL)
asset-timeline-empty-title = Nog geen werk geregistreerd
# MT: pending native review (nl-NL)
asset-timeline-expected-back = Terug verwacht op { $date }
# MT: pending native review (nl-NL)
asset-timeline-fact = { $label }: { $value }
# MT: pending native review (nl-NL)
asset-timeline-field-asset_tag = Inventarisnummer
# MT: pending native review (nl-NL)
asset-timeline-field-change = { $label }: { $before } → { $after }
# MT: pending native review (nl-NL)
asset-timeline-field-changed = { $fields } gewijzigd
# MT: pending native review (nl-NL)
asset-timeline-field-changed-more = { $fields } en { $count } meer gewijzigd
# MT: pending native review (nl-NL)
asset-timeline-field-external_sync_source = Gesynchroniseerd vanuit
# MT: pending native review (nl-NL)
asset-timeline-field-horizon = Veldwijzigingen van vóór { $date } worden niet bewaard.
# MT: pending native review (nl-NL)
asset-timeline-field-kind = Type
# MT: pending native review (nl-NL)
asset-timeline-field-location = Locatie
# MT: pending native review (nl-NL)
asset-timeline-field-low_stock_threshold = Drempel voor lage voorraad
# MT: pending native review (nl-NL)
asset-timeline-field-managed_by_user_uuid = Beheerd door
# MT: pending native review (nl-NL)
asset-timeline-field-manufacturer = Fabrikant
# MT: pending native review (nl-NL)
asset-timeline-field-model = Model
# MT: pending native review (nl-NL)
asset-timeline-field-name = Naam
# MT: pending native review (nl-NL)
asset-timeline-field-none = geen
# MT: pending native review (nl-NL)
asset-timeline-field-notes = Notities
# MT: pending native review (nl-NL)
asset-timeline-field-primary_user_uuid = Primaire gebruiker
# MT: pending native review (nl-NL)
asset-timeline-field-purchase_cost = Aankoopprijs
# MT: pending native review (nl-NL)
asset-timeline-field-purchase_date = Aankoopdatum
# MT: pending native review (nl-NL)
asset-timeline-field-removed = Verwijderd
# MT: pending native review (nl-NL)
asset-timeline-field-serial_number = Serienummer
# MT: pending native review (nl-NL)
asset-timeline-field-unit = Eenheid
# MT: pending native review (nl-NL)
asset-timeline-files = { $count ->
    [one] { $count } bestand
   *[other] { $count } bestanden
}
# MT: pending native review (nl-NL)
asset-timeline-filter-all = Alles
# MT: pending native review (nl-NL)
asset-timeline-filter-aria = Tonen: { $value }
# MT: pending native review (nl-NL)
asset-timeline-filter-changes = Veldwijzigingen
# MT: pending native review (nl-NL)
asset-timeline-filter-label = Tonen
# MT: pending native review (nl-NL)
asset-timeline-filter-loans = Uitleningen
# MT: pending native review (nl-NL)
asset-timeline-filter-records = Registraties
# MT: pending native review (nl-NL)
asset-timeline-filter-status = Status
# MT: pending native review (nl-NL)
asset-timeline-filter-tickets = Tickets
# MT: pending native review (nl-NL)
asset-timeline-heading = Tijdlijn
# MT: pending native review (nl-NL)
asset-timeline-imported-fact = geïmporteerd op { $date }
# MT: pending native review (nl-NL)
asset-timeline-in-progress = Bezig
# MT: pending native review (nl-NL)
asset-timeline-include-predecessor = Geschiedenis van { $name } meenemen
# MT: pending native review (nl-NL)
asset-timeline-loan-lent = Uitgeleend aan { $name }
# MT: pending native review (nl-NL)
asset-timeline-loan-lent-due = Uitgeleend aan { $name }, terug op { $date }
# MT: pending native review (nl-NL)
asset-timeline-loan-returned = Teruggebracht door { $name }
# MT: pending native review (nl-NL)
asset-timeline-marker-added = Toegevoegd aan Nosdesk
# MT: pending native review (nl-NL)
asset-timeline-marker-purchased = Aangeschaft
# MT: pending native review (nl-NL)
asset-timeline-more = Meer
# MT: pending native review (nl-NL)
asset-timeline-move-from-fact = vanaf { $place }
# MT: pending native review (nl-NL)
asset-timeline-move-nowhere = Plaats gewist
# MT: pending native review (nl-NL)
asset-timeline-move-to = Verplaatst naar { $place }
# MT: pending native review (nl-NL)
asset-timeline-move-usual-fact = nu de vaste plaats
# MT: pending native review (nl-NL)
asset-timeline-moved-to = naar { $status }
# MT: pending native review (nl-NL)
asset-timeline-nothing-matches = Niets voor dit filter.
# MT: pending native review (nl-NL)
asset-timeline-record-fallback = Registratie
# MT: pending native review (nl-NL)
asset-timeline-recorded-fact = geregistreerd op { $date }
# MT: pending native review (nl-NL)
asset-timeline-records-count = { $count ->
    [one] { $count } registratie
   *[other] { $count } registraties
}
# MT: pending native review (nl-NL)
asset-timeline-replaced-by = Vervangen door { $name }
# MT: pending native review (nl-NL)
asset-timeline-replaced-by-fact = vervangen door { $name }
# MT: pending native review (nl-NL)
asset-timeline-replacement-gone = een verwijderd activum
# MT: pending native review (nl-NL)
asset-timeline-replaces = Vervangt { $name }
# MT: pending native review (nl-NL)
asset-timeline-sentence = { $records }.
# MT: pending native review (nl-NL)
asset-timeline-sentence-cost = { $records }, { $costs } in totaal.
# MT: pending native review (nl-NL)
asset-timeline-sentence-cost-last = { $records }, { $costs } in totaal. Laatste werk { $date }.
# MT: pending native review (nl-NL)
asset-timeline-sentence-last = { $records }. Laatste werk { $date }.
# MT: pending native review (nl-NL)
asset-timeline-show-older-than = Items vóór { $date } tonen
# MT: pending native review (nl-NL)
asset-timeline-someone = iemand
# MT: pending native review (nl-NL)
asset-timeline-standin-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
}
# MT: pending native review (nl-NL)
asset-timeline-standin-ended = Vervanging beëindigd
# MT: pending native review (nl-NL)
asset-timeline-standin-for = Vervangt tijdelijk { $original }
# MT: pending native review (nl-NL)
asset-timeline-standin-started = { $standin } vervangt tijdelijk
# MT: pending native review (nl-NL)
asset-timeline-status-moved = Naar { $status }
# MT: pending native review (nl-NL)
asset-timeline-ticket-closed = Gesloten op { $date }
# MT: pending native review (nl-NL)
asset-timeline-ticket-untitled = Ticket
# MT: pending native review (nl-NL)
asset-timeline-year-totals = { $records }, { $costs }
# MT: pending native review (nl-NL)
asset-record-carry-title = Overzetten naar { $asset }
# MT: pending native review (nl-NL)
asset-record-carry-description = De registratie is opgeslagen. Kies wat van { $old } naar { $asset } gaat; er verandert niets zonder vinkje.
# MT: pending native review (nl-NL)
asset-record-carry-tickets = Open tickets koppelen
# MT: pending native review (nl-NL)
asset-record-carry-tickets-detail = { $count ->
    [0] { $old } heeft geen open tickets
    [one] Eén open ticket wordt ook aan { $asset } gekoppeld en blijft op { $old }
   *[other] { $count } open tickets worden ook aan { $asset } gekoppeld en blijven op { $old }
}
# MT: pending native review (nl-NL)
asset-record-carry-assignment = Gebruiker, beheerder, locatie en groepen kopiëren
# MT: pending native review (nl-NL)
asset-record-carry-assignment-none = { $old } heeft geen gebruiker, beheerder, locatie of groepen
# MT: pending native review (nl-NL)
asset-record-carry-assignment-replaces = Vervangt wat { $asset } nu heeft; de eigen groepen blijven
# MT: pending native review (nl-NL)
asset-record-carry-assignment-synced = { $asset } wordt gesynchroniseerd, dus gebruiker en locatie blijven van de synchronisatie
# MT: pending native review (nl-NL)
asset-record-carry-managed-by = beheerd door { $name }
# MT: pending native review (nl-NL)
asset-record-carry-groups = { $count } groepen
# MT: pending native review (nl-NL)
asset-record-carry-move = Status van { $old } wijzigen
# MT: pending native review (nl-NL)
asset-record-carry-move-detail = Huidige status: { $status }
# MT: pending native review (nl-NL)
asset-record-carry-move-to = Nieuwe status
# MT: pending native review (nl-NL)
asset-record-carry-move-disposed = { $old } is afgevoerd, en dat is definitief
# MT: pending native review (nl-NL)
asset-record-carry-move-on-loan = { $old } is uitgeleend; het terugbrengen van de lening verplaatst het
# MT: pending native review (nl-NL)
asset-record-carry-skip = Overslaan
# MT: pending native review (nl-NL)
asset-record-carry-apply = Overzetten
# MT: pending native review (nl-NL)
asset-record-carry-done = Overgezet naar { $asset }
# MT: pending native review (nl-NL)
asset-record-carry-error = Overzetten is mislukt. De registratie is opgeslagen.
# MT: pending native review (nl-NL)
asset-record-serial-offer = Serienummer van dit activum wijzigen in { $serial }
# MT: pending native review (nl-NL)
asset-record-serial-updated = Serienummer gewijzigd in { $serial }
# MT: pending native review (nl-NL)
asset-record-serial-failed = Serienummer kon niet worden gewijzigd

# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-label = Klok
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-placeholder = Kies een klok
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-created = Sinds het ticket is aangemaakt
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-created-hint = Telt vanaf het moment dat het ticket is geopend.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-status-change = Sinds de laatste statuswijziging
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-status-change-hint = Telt vanaf de laatste overstap naar een andere status, of vanaf het openen als de status nooit is gewijzigd.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-assigned = Sinds het is toegewezen
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-assigned-hint = Telt vanaf het moment dat het de huidige toegewezene kreeg. Loopt niet zolang niemand is toegewezen.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-last-agent-reply = Sinds het laatste antwoord van het team
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-last-agent-reply-hint = Telt vanaf het laatste openbare antwoord van het team. Loopt niet zolang er nog geen is.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-last-customer-reply = Sinds het laatste bericht van de aanvrager
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-since-last-customer-reply-hint = Telt vanaf het laatste openbare bericht van iemand buiten het team, inclusief het bericht waarmee het ticket is geopend.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-awaiting-requester = Wacht op de aanvrager
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-awaiting-requester-hint = Telt vanaf een openbaar antwoord van het team waarop sindsdien niemand buiten het team heeft gereageerd. Een antwoord van de aanvrager stopt de klok.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-until-due-at = Voor de vervaldatum
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-until-due-at-hint = Telt af tot het einde van de vervaldag van het ticket. Loopt niet zolang er geen vervaldatum is.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-after-label = Tijd nadat de klok start
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-before-label = Tijd voor het einde van de vervaldag
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-unit-label = Eenheid
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-unit-minutes = Minuten
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-unit-hours = Uren
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-unit-days = Dagen
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-repeat-label = Herhalen zolang de klok loopt
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-every-label = Elke
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-hint = De regel let alleen op open tickets. Als hij live gaat, worden tickets die de tijd al voorbij zijn kort daarna afgehandeld.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-clock-missing = Kies de klok waarop de regel wacht.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-after-missing = Stel in hoe lang de regel wacht.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-after-range = Stel een tijd in van 1 minuut tot 365 dagen.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-before-range = Stel een tijd in van 0 minuten tot 365 dagen voor de vervaldatum.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-repeat-missing = Stel in hoe vaak de regel herhaalt.
# MT: pending native review (nl-NL)
admin-rule-editor-elapsed-repeat-range = Stel een herhaling in van 1 uur tot 365 dagen.
# MT: pending native review (nl-NL)
admin-rule-elapsed-duration-minutes =
    { $count ->
        [one] { $count } minuut
       *[other] { $count } minuten
    }
# MT: pending native review (nl-NL)
admin-rule-elapsed-duration-hours =
    { $count ->
        [one] { $count } uur
       *[other] { $count } uur
    }
# MT: pending native review (nl-NL)
admin-rule-elapsed-duration-days =
    { $count ->
        [one] { $count } dag
       *[other] { $count } dagen
    }
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-since-created = Wanneer een ticket { $duration } oud is.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-since-status-change = Wanneer een ticket { $duration } dezelfde status heeft.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-since-assigned = Wanneer een ticket { $duration } dezelfde toegewezene heeft.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-since-last-agent-reply = Wanneer het team { $duration } geleden voor het laatst openbaar op een ticket antwoordde.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-since-last-customer-reply = Wanneer de aanvrager { $duration } geleden voor het laatst op een ticket schreef.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-awaiting-requester = Wanneer een ticket { $duration } op de aanvrager wacht.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-until-due-at = Wanneer een ticket over { $duration } vervalt.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-until-due-at-zero = Wanneer een ticket het einde van zijn vervaldag bereikt.
# MT: pending native review (nl-NL)
admin-rule-elapsed-summary-repeat = Hij herhaalt { $duration } na elke uitvoering zolang de klok loopt.
# MT: pending native review (nl-NL)
admin-rule-preview-elapsed-note = Dit telt recente tickets die aan de voorwaarden voldoen, open of gesloten. De klok wordt hier niet gecontroleerd, en een voorwaarde op gewachte minuten telt als vervuld.
# MT: pending native review (nl-NL)
admin-rule-conditions-problem-countdown = De klok voor de vervaldatum telt af, dus gewachte minuten bereiken dit nooit. Verwijder de voorwaarde en stel de tijd in op de trigger.
# MT: pending native review (nl-NL)
admin-rule-conditions-problem-zero-always = Minstens 0 klopt altijd. Kies een getal boven 0, of verwijder de voorwaarde.
# MT: pending native review (nl-NL)
admin-rule-conditions-problem-zero-never = Minder dan 0 klopt nooit. Kies een getal boven 0.
# MT: pending native review (nl-NL)
admin-rules-starters-when-automatic = Draait vanzelf zodra je hem aanzet.
# MT: pending native review (nl-NL)
admin-webhooks-event-asset-record-created = Registratie aangemaakt
# MT: pending native review (nl-NL)
admin-webhooks-event-asset-record-updated = Registratie bijgewerkt
# MT: pending native review (nl-NL)
admin-webhooks-event-asset-record-deleted = Registratie verwijderd
# MT: pending native review (nl-NL)
admin-webhooks-event-asset-moved = Apparaat verplaatst
# MT: pending native review (nl-NL)
admin-webhooks-event-asset-standin-started = Vervanging gestart
# MT: pending native review (nl-NL)
admin-webhooks-event-asset-standin-ended = Vervanging beëindigd
# MT: pending native review (nl-NL)
admin-webhooks-event-site-created = Vestiging aangemaakt
# MT: pending native review (nl-NL)
admin-webhooks-event-site-updated = Vestiging bijgewerkt
# MT: pending native review (nl-NL)
admin-webhooks-event-site-archived = Vestiging gearchiveerd
# MT: pending native review (nl-NL)
admin-webhooks-event-site-restored = Vestiging hersteld
# MT: pending native review (nl-NL)
admin-webhooks-event-ticket-place-changed = Plaats van ticket gewijzigd
# MT: pending native review (nl-NL)
admin-rule-editor-action-open-asset-record = Een registratie openen op de gekoppelde activa
# MT: pending native review (nl-NL)
admin-rule-editor-action-complete-asset-records = De registraties van het ticket afronden
# MT: pending native review (nl-NL)
admin-rule-editor-records-type-label = Registratietype
# MT: pending native review (nl-NL)
admin-rule-editor-records-type-placeholder = Kies een registratietype
# MT: pending native review (nl-NL)
admin-rule-editor-records-type-any = Elk type
# MT: pending native review (nl-NL)
admin-rule-editor-records-summary-label = Samenvatting
# MT: pending native review (nl-NL)
admin-rule-editor-records-summary-hint = Optioneel. Elke registratie krijgt deze regel.
# MT: pending native review (nl-NL)
admin-rule-editor-records-outcome-label = Uitkomst
# MT: pending native review (nl-NL)
admin-rule-editor-records-outcome-placeholder = Kies een uitkomst
# MT: pending native review (nl-NL)
admin-rule-editor-records-create-label = Een afgeronde registratie schrijven op een gekoppeld activum dat er geen heeft
# MT: pending native review (nl-NL)
admin-rule-editor-records-open-hint = Elk activum dat aan het ticket is gekoppeld krijgt een open registratie van dit type, met de datum van vandaag en gekoppeld aan het ticket. Een activum dat er al een open heeft vanuit dit ticket krijgt geen tweede. De status van het activum blijft zoals hij is.
# MT: pending native review (nl-NL)
admin-rule-editor-records-complete-hint = De open registraties van het ticket van dit type, of van elk type met deze uitkomst, worden vandaag met deze uitkomst afgerond. Een registratie die wordt geschreven waar er geen was, begint bij het aanmaken van het ticket en heeft een type nodig.
# MT: pending native review (nl-NL)
admin-rule-editor-step-needs-record-type = Kies een registratietype.
# MT: pending native review (nl-NL)
admin-rule-editor-step-needs-outcome = Kies een uitkomst.
# MT: pending native review (nl-NL)
admin-rule-editor-step-needs-record-type-to-create = Kies een registratietype om registraties te schrijven waar er geen zijn.
# MT: pending native review (nl-NL)
ticket-actions-step-open-record = Een registratie van type { $type } openen op elk gekoppeld activum
# MT: pending native review (nl-NL)
ticket-actions-step-open-record-unknown = Een registratie openen op elk gekoppeld activum
# MT: pending native review (nl-NL)
ticket-actions-step-complete-records = De open registraties van type { $type } van het ticket afronden als { $outcome }
# MT: pending native review (nl-NL)
ticket-actions-step-complete-records-create = De registraties van type { $type } van het ticket afronden als { $outcome }, en er een schrijven op elk gekoppeld activum dat er geen heeft
# MT: pending native review (nl-NL)
ticket-actions-step-complete-records-any = De open registraties van het ticket afronden als { $outcome }
# MT: pending native review (nl-NL)
ticket-actions-step-complete-records-unknown = De open registraties van het ticket afronden
# MT: pending native review (nl-NL)
admin-rules-activity-did-open-records =
    { $count ->
        [0] Geen nieuwe registraties geopend
        [one] Eén registratie geopend
       *[other] { $count } registraties geopend
    }
# MT: pending native review (nl-NL)
admin-rules-activity-did-complete-records =
    { $count ->
        [0] Geen open registraties gevonden om af te ronden
        [one] Eén registratie afgerond
       *[other] { $count } registraties afgerond
    }
# MT: pending native review (nl-NL)
admin-rules-activity-did-complete-records-wrote =
    { $created ->
        [one] Eén afgeronde registratie geschreven waar er geen was
       *[other] { $created } afgeronde registraties geschreven waar er geen waren
    }
# MT: pending native review (nl-NL)
admin-rules-activity-did-complete-records-created =
    { $count ->
        [one] Eén registratie afgerond
       *[other] { $count } registraties afgerond
    } en { $created ->
        [one] één geschreven waar er geen was
       *[other] { $created } geschreven waar er geen waren
    }
# MT: pending native review (nl-NL)
admin-rule-editor-records-no-types = Deze werkruimte heeft nog geen registratietypen.
# MT: pending native review (nl-NL)
admin-rule-editor-records-no-types-link = Registratietypen toevoegen
# MT: pending native review (nl-NL)
admin-rules-conflicts-field-asset-record = registraties van activa
# MT: pending native review (nl-NL)
plan-day-previous = Vorige dag
# MT: pending native review (nl-NL)
plan-day-next = Volgende dag
# MT: pending native review (nl-NL)
plan-day-today = Vandaag
# MT: pending native review (nl-NL)
plan-day-load =
    { $count ->
        [one] 1 taak
       *[other] { $count } taken
    }
# MT: pending native review (nl-NL)
plan-day-load-sized =
    { $count ->
        [one] 1 taak, ongeveer { $hours } u
       *[other] { $count } taken, ongeveer { $hours } u
    }
# MT: pending native review (nl-NL)
plan-section-booked = Ingepland
# MT: pending native review (nl-NL)
plan-section-any-time = Op elk moment
# MT: pending native review (nl-NL)
plan-day-empty = Niets gepland voor deze dag.
# MT: pending native review (nl-NL)
plan-row-due = vervalt { $day }
# MT: pending native review (nl-NL)
plan-row-time-aria = Tijd voor #{ $number }: { $time }
# MT: pending native review (nl-NL)
plan-row-move-aria = #{ $number } verplaatsen
# MT: pending native review (nl-NL)
plan-row-overlap = Begint voordat #{ $number } om { $time } klaar zou zijn
# MT: pending native review (nl-NL)
plan-size-label = Omvang
# MT: pending native review (nl-NL)
plan-size-s = Klein
# MT: pending native review (nl-NL)
plan-size-m = Middel
# MT: pending native review (nl-NL)
plan-size-l = Groot
# MT: pending native review (nl-NL)
plan-size-none = Geen omvang
# MT: pending native review (nl-NL)
plan-size-letter-s = K
# MT: pending native review (nl-NL)
plan-size-letter-m = M
# MT: pending native review (nl-NL)
plan-size-letter-l = G
# MT: pending native review (nl-NL)
plan-size-length-s = 30 min
# MT: pending native review (nl-NL)
plan-size-length-m = 2 u
# MT: pending native review (nl-NL)
plan-size-length-l = 6 u
# MT: pending native review (nl-NL)
plan-size-aria = Omvang van #{ $number }: { $size }
# MT: pending native review (nl-NL)
plan-size-set-aria = Omvang instellen voor #{ $number }
# MT: pending native review (nl-NL)
plan-time-title = Tijd
# MT: pending native review (nl-NL)
plan-time-start-title = Begintijd
# MT: pending native review (nl-NL)
plan-time-due-title = Vervaltijd
# MT: pending native review (nl-NL)
plan-time-clear = Wissen
# MT: pending native review (nl-NL)
plan-time-add = Tijd toevoegen
# MT: pending native review (nl-NL)
plan-menu-set-time = Tijd instellen
# MT: pending native review (nl-NL)
plan-menu-change-time = Tijd wijzigen
# MT: pending native review (nl-NL)
plan-menu-clear-time = Tijd wissen
# MT: pending native review (nl-NL)
plan-menu-move-top = Bovenaan zetten
# MT: pending native review (nl-NL)
plan-menu-aria = #{ $number } plannen
# MT: pending native review (nl-NL)
views-display-menu-sort-manual = Handmatig
# MT: pending native review (nl-NL)
tickets-column-size = Omvang
# MT: pending native review (nl-NL)
tickets-column-size-description = Hoe groot de taak is: klein, middel of groot
# MT: pending native review (nl-NL)
plan-drop-too-many = Hiermee zouden meer dan { $count } taken met de hand worden geplaatst. Zet hem dichter bij de taken die al geplaatst zijn.


## Asset Records tab: work done across every asset.
# MT: pending native review (nl-NL)
route-title-asset-records = Registraties van assets
# MT: pending native review (nl-NL)
asset-tabs-records = Registraties
# MT: pending native review (nl-NL)
asset-records-search-placeholder = Samenvatting, leverancier of referentie
# MT: pending native review (nl-NL)
asset-records-column-date = Datum
# MT: pending native review (nl-NL)
asset-records-column-asset = Asset
# MT: pending native review (nl-NL)
asset-records-column-type = Type
# MT: pending native review (nl-NL)
asset-records-column-summary = Samenvatting
# MT: pending native review (nl-NL)
asset-records-column-vendor = Leverancier
# MT: pending native review (nl-NL)
asset-records-column-reference = Referentie
# MT: pending native review (nl-NL)
asset-records-column-cost = Kosten
# MT: pending native review (nl-NL)
asset-records-count =
    { $count ->
        [one] { $count } registratie
       *[other] { $count } registraties
    }
# MT: pending native review (nl-NL)
asset-records-open-count = { $count } bezig
# MT: pending native review (nl-NL)
asset-records-total-label = Totaal
# MT: pending native review (nl-NL)
asset-records-show-more = Nog { $count } tonen
# MT: pending native review (nl-NL)
asset-records-load-failed = Registraties konden niet worden geladen. Probeer het opnieuw.
# MT: pending native review (nl-NL)
asset-records-filter-type = Type
# MT: pending native review (nl-NL)
asset-records-filter-status = Status
# MT: pending native review (nl-NL)
asset-records-filter-status-completed = Afgerond
# MT: pending native review (nl-NL)
asset-records-filter-vendor = Leverancier
# MT: pending native review (nl-NL)
asset-records-filter-asset = Asset
# MT: pending native review (nl-NL)
asset-records-filter-count =
    { $count ->
        [one] { $count } registratie
       *[other] { $count } registraties
    }
# MT: pending native review (nl-NL)
asset-records-period-label = Datum
# MT: pending native review (nl-NL)
asset-records-period-any = Elke datum
# MT: pending native review (nl-NL)
asset-records-period-last-30 = Afgelopen 30 dagen
# MT: pending native review (nl-NL)
asset-records-period-this-month = Deze maand
# MT: pending native review (nl-NL)
asset-records-period-this-year = Dit jaar
# MT: pending native review (nl-NL)
asset-records-period-last-year = Vorig jaar
# MT: pending native review (nl-NL)
asset-records-period-custom = Aangepaste periode
# MT: pending native review (nl-NL)
asset-records-period-range = { $from } tot { $to }
# MT: pending native review (nl-NL)
asset-records-period-from = Vanaf { $from }
# MT: pending native review (nl-NL)
asset-records-period-until = Tot { $to }
# MT: pending native review (nl-NL)
asset-records-period-clear = Datumfilter wissen
# MT: pending native review (nl-NL)
asset-records-group-none = Niet groeperen
# MT: pending native review (nl-NL)
asset-records-group-vendor = Leverancier
# MT: pending native review (nl-NL)
asset-records-group-type = Type
# MT: pending native review (nl-NL)
asset-records-group-asset = Asset
# MT: pending native review (nl-NL)
asset-records-group-month = Maand
# MT: pending native review (nl-NL)
asset-records-group-no-vendor = Zelf uitgevoerd
# MT: pending native review (nl-NL)
asset-records-group-clear = Groeperen stoppen
# MT: pending native review (nl-NL)
asset-records-more = Meer
# MT: pending native review (nl-NL)
asset-records-export-csv = CSV exporteren
# MT: pending native review (nl-NL)
asset-records-export-started =
    { $count ->
        [one] { $count } registratie
       *[other] { $count } registraties
    } exporteren
# MT: pending native review (nl-NL)
asset-records-export-capped = De eerste { $rows } van { $total } registraties geëxporteerd. Verfijn de filters om de rest te exporteren.
# MT: pending native review (nl-NL)
asset-records-export-failed = De registraties konden niet worden geëxporteerd. Probeer het opnieuw.
# MT: pending native review (nl-NL)
asset-records-import = Onderhoudshistorie importeren
# MT: pending native review (nl-NL)
asset-records-empty-title = Nog geen registraties
# MT: pending native review (nl-NL)
asset-records-empty-description = Registraties zijn het werk dat aan je assets is gedaan: reparaties, inspecties, upgrades. Voeg er een toe vanuit de tijdlijn van een asset, of importeer jaren aan historie uit een spreadsheet.
# MT: pending native review (nl-NL)
asset-records-no-match-title = Geen registraties gevonden
# MT: pending native review (nl-NL)
asset-records-no-match-description = Niets past bij deze zoekopdracht en deze filters.
# MT: pending native review (nl-NL)
asset-records-clear-filters = Filters wissen
# MT: pending native review (nl-NL)
admin-rules-activity-did-notify-no-channel = Geen e-mail verstuurd, want de mailbox van het ticket staat uit en geen andere mailbox kan het antwoord ontvangen
# MT: pending native review (nl-NL)
admin-rules-activity-did-notify-suppressed = Geen e-mail verstuurd, want het adres staat op de onderdrukkingslijst
# MT: pending native review (nl-NL)
admin-rules-activity-held-warning-unsent = Niet uitgevoerd, want de e-mail is niet verstuurd: { $step }
# MT: pending native review (nl-NL)
ticket-comments-placeholder-short-public = Beantwoorden
# MT: pending native review (nl-NL)
ticket-comments-placeholder-short-internal = Interne notitie
# MT: pending native review (nl-NL)
ticket-comments-via-email = per e-mail
# MT: pending native review (nl-NL)
settings-text-size-heading = Tekstgrootte
# MT: pending native review (nl-NL)
settings-text-size-value = { $percent }%
# MT: pending native review (nl-NL)
settings-text-size-device-label = Tekstgrootte van apparaat gebruiken
# MT: pending native review (nl-NL)
settings-text-size-device-default = { $platform ->
    [ios] Nosdesk volgt de tekstgrootte die op deze iPhone is ingesteld.
    [ipad] Nosdesk volgt de tekstgrootte die op deze iPad is ingesteld.
    [android] Nosdesk volgt de lettergrootte die op deze telefoon is ingesteld.
   *[web] Nosdesk volgt de tekstgrootte die in deze browser is ingesteld.
}
# MT: pending native review (nl-NL)
settings-text-size-device-larger = { $platform ->
    [ios] Deze iPhone staat op grotere tekst, en Nosdesk volgt dat.
    [ipad] Deze iPad staat op grotere tekst, en Nosdesk volgt dat.
    [android] Deze telefoon staat op een grotere letter, en Nosdesk volgt dat.
   *[web] Deze browser staat op grotere tekst, en Nosdesk volgt dat.
}
# MT: pending native review (nl-NL)
settings-text-size-device-capped = { $platform ->
    [ios] Deze iPhone staat op de grootste tekst. Nosdesk volgt dat tot 200%. Knijp om verder te zoomen.
    [ipad] Deze iPad staat op de grootste tekst. Nosdesk volgt dat tot 200%. Knijp om verder te zoomen.
    [android] Deze telefoon staat op de grootste letter. Nosdesk volgt dat tot 200%. Knijp om verder te zoomen.
   *[web] Deze browser staat op zeer grote tekst. Nosdesk volgt dat tot 200%. Zoom de pagina in voor meer.
}
# MT: pending native review (nl-NL)
settings-text-size-own = Je eigen grootte, bewaard op dit apparaat.
# MT: pending native review (nl-NL)
settings-text-size-device-default-bold = { $platform ->
    [ios] Nosdesk volgt de tekstgrootte en vette tekst die op deze iPhone zijn ingesteld.
    [ipad] Nosdesk volgt de tekstgrootte en vette tekst die op deze iPad zijn ingesteld.
   *[android] Nosdesk volgt de lettergrootte en vette tekst die op deze telefoon zijn ingesteld.
}
# MT: pending native review (nl-NL)
settings-text-size-device-larger-bold = { $platform ->
    [ios] Deze iPhone staat op grotere, vette tekst, en Nosdesk volgt dat.
    [ipad] Deze iPad staat op grotere, vette tekst, en Nosdesk volgt dat.
   *[android] Deze telefoon staat op een grotere, vette letter, en Nosdesk volgt dat.
}
# MT: pending native review (nl-NL)
settings-text-size-device-capped-bold = { $platform ->
    [ios] Deze iPhone staat op de grootste tekst, vet. Nosdesk volgt dat tot 200%. Knijp om verder te zoomen.
    [ipad] Deze iPad staat op de grootste tekst, vet. Nosdesk volgt dat tot 200%. Knijp om verder te zoomen.
   *[android] Deze telefoon staat op de grootste letter, vet. Nosdesk volgt dat tot 200%. Knijp om verder te zoomen.
}
# MT: pending native review (nl-NL)
settings-text-size-own-bold = { $platform ->
    [ios] Je eigen grootte, bewaard op dit apparaat. Vette tekst volgt nog steeds deze iPhone.
    [ipad] Je eigen grootte, bewaard op dit apparaat. Vette tekst volgt nog steeds deze iPad.
   *[android] Je eigen grootte, bewaard op dit apparaat. Vette tekst volgt nog steeds deze telefoon.
}
# MT: pending native review (nl-NL)
settings-text-size-sample-title = Printer op verdieping 2 offline na de stroomstoring
# MT: pending native review (nl-NL)
settings-text-size-sample-state = Bezig
# MT: pending native review (nl-NL)
settings-text-size-sample-reply = Bedankt Priya. SC 542 is een fout in de fuser, dus hier is de leverancier voor nodig. Ik heb een melding gemaakt en Boekhouding vandaag naar de printer op verdieping 3 gestuurd.
# MT: pending native review (nl-NL)
tickets-email-html-full-size = Tonen op mijn tekstgrootte
# MT: pending native review (nl-NL)
tickets-email-html-fit-width = Passend maken
# MT: pending native review (nl-NL)
ticket-comments-internal-toggle = Interne notitie
# MT: pending native review (nl-NL)
asset-attribute-money-invalid = Voer het bedrag in als getal
# MT: pending native review (nl-NL)
asset-attribute-money-ambiguous = Dit bedrag is op twee manieren te lezen; schrijf het zonder scheidingsteken voor duizendtallen
# MT: pending native review (nl-NL)
asset-attribute-money-negative = Dit bedrag kan niet negatief zijn
# MT: pending native review (nl-NL)
asset-attribute-money-too-many-decimals = { $digits ->
    [0] Bedragen in { $code } hebben geen decimalen
   *[other] Bedragen in { $code } hebben maximaal { $digits } decimalen
}
# MT: pending native review (nl-NL)
asset-attribute-money-below-minimum = Voer minstens { $min } in
# MT: pending native review (nl-NL)
asset-attribute-money-above-maximum = Voer hoogstens { $max } in

# Locatiekaart: de kaart onder een adres, op een ticket of bij een asset (machine, nog na te kijken door moedertaalspreker).
location-map-label = Kaart
location-map-zoom-in = Inzoomen
location-map-zoom-out = Uitzoomen
location-map-keyboard-hint = Gebruik de pijltjestoetsen om de kaart te verplaatsen, en plus of min om te zoomen.
location-map-center-pin-hint = De speld blijft in het midden. Verplaats de kaart eronder om de plek te kiezen.
location-map-wheel-hint = Houd { $key } ingedrukt en scrol om op de kaart te zoomen
location-map-touch-hint = Gebruik twee vingers om de kaart te verplaatsen
location-map-approximate-street = Bij benadering: de straat is gevonden, niet het huisnummer
location-map-approximate-locality = Bij benadering: ergens in { $place }
location-map-approximate-town = Bij benadering: de plaats is gevonden, niet het adres
location-map-approximate-place = Bij benadering: controleer de wijk
location-map-approximate-unknown = Bij benadering: het adres is niet precies gevonden
location-map-pin-approximate = { $label }, bij benadering
location-map-pin-numbered = { $order }. { $name }
location-map-pin-move-hint = Sleep de speld, of gebruik de pijltjestoetsen, om hem te verplaatsen.
location-map-cluster = { $count } plaatsen dicht bij elkaar. Zoom in om ze afzonderlijk te zien.
location-map-unavailable = De kaartachtergrond kan nu niet worden geladen.
location-map-open-in-maps = Openen in Maps
location-map-credits = Kaartbronnen

## Location search: address packs on this server
# MACHINE TRANSLATION, pending native review
location-search-text-required = Voer een adres in om te zoeken.
location-search-text-too-long = Een adres mag hoogstens { $max } tekens lang zijn.
location-search-postal-address = Een postbus is een plek waar post wordt opgehaald, geen plek op de kaart. Zoek in plaats daarvan op het straatadres.
location-search-not-found = Geen adres gevonden. Controleer de straat, de plaats en de postcode.
location-search-unreadable = Dit lijkt geen adres. Probeer een straat, een plaats en een postcode.
location-search-country-not-covered = Deze server kan geen adressen in dat land zoeken.
location-search-country-needed = Kies in welk land u wilt zoeken.
location-search-unknown-country = Dit land herkent deze server niet. Gebruik een code van twee letters, zoals AU.
location-search-off = Zoeken op adres staat hier niet aan.

# Locaties importeren: locaties en de plekken erin, uit een spreadsheet
# (location 1.2).
# MT: pending native review (nl-NL)
csv-import-type-sites = Locaties en plekken
# MT: pending native review (nl-NL)
import-field-sites-name = Naam
# MT: pending native review (nl-NL)
import-field-sites-code = Code
# MACHINE TRANSLATION, pending native review
import-field-sites-client = Klant
# MT: pending native review (nl-NL)
import-field-sites-external-ref = Externe referentie
# MT: pending native review (nl-NL)
import-field-sites-kind = Soort
# MT: pending native review (nl-NL)
import-field-sites-status = Status
# MT: pending native review (nl-NL)
import-field-sites-street = Straat
# MT: pending native review (nl-NL)
import-field-sites-city = Plaats
# MT: pending native review (nl-NL)
import-field-sites-region = Provincie of regio
# MT: pending native review (nl-NL)
import-field-sites-postal-code = Postcode
# MT: pending native review (nl-NL)
import-field-sites-country = Land
# MT: pending native review (nl-NL)
import-field-sites-latitude = Breedtegraad
# MT: pending native review (nl-NL)
import-field-sites-longitude = Lengtegraad
# MT: pending native review (nl-NL)
import-field-sites-time-zone = Tijdzone
# MT: pending native review (nl-NL)
import-field-sites-residential = Woning
# MT: pending native review (nl-NL)
import-field-sites-resident = Bewoner
# MT: pending native review (nl-NL)
import-field-sites-notes = Notities
# MT: pending native review (nl-NL)
import-field-sites-parent = Bovenliggende plek
# MT: pending native review (nl-NL)
import-field-sites-location = Plek
# MT: pending native review (nl-NL)
import-field-sites-location-kind = Soort plek
# MT: pending native review (nl-NL)
import-sites-status-planned = Gepland
# MT: pending native review (nl-NL)
import-sites-status-active = Actief
# MT: pending native review (nl-NL)
import-sites-status-closed = Gesloten
# MT: pending native review (nl-NL)
import-options-match-sites = Elke rij zoekt zijn locatie op externe referentie, dan op code, dan op naam. Een rij die er geen vindt, maakt een nieuwe locatie.
# MT: pending native review (nl-NL)
import-map-summary-match-sites = Locaties zoeken op externe referentie, code of naam
# MT: pending native review (nl-NL)
import-map-create-heading-sites = Nieuwe locaties hebben { $fields } nodig
# MT: pending native review (nl-NL)
import-map-create-sites = Niets levert { $count ->
    [one] dit
   *[other] deze
   }, dus rijen die een locatie vinden werken die bij, en rijen voor nieuwe locaties worden gemeld bij Controleren.
# MT: pending native review (nl-NL)
import-map-detect-sites = Dit bestand heeft de kolommen { $headers }. Importeert u locaties?
# MT: pending native review (nl-NL)
import-map-switch-sites = Overschakelen naar locaties
# MT: pending native review (nl-NL)
import-map-switch-sites-help = Kolommen worden opnieuw gekoppeld voor locaties.
# MT: pending native review (nl-NL)
import-template-sites-help = Zet elke plek op een locatie op een eigen rij met de naam van de locatie, als pad vanaf het hoogste niveau, zoals Verdieping 2 > Serverruimte. Rijen mogen de gegevens van de locatie herhalen of leeg laten.

# Plaatsen: boom van vestigingen, pagina van een vestiging en locaties (location 1.2, P11) (machine, nog na te lezen door een moedertaalspreker).
nav-places = Plaatsen
nav-group-more = Meer
route-title-places = Plaatsen
route-title-place-view = Plaats
search-entity-type-sites = Vestigingen
search-entity-type-site-locations = Locaties
search-global-filter-places = Plaatsen
places-title = Plaatsen
places-add = Toevoegen
places-add-place = Een plaats toevoegen
places-find = Een plaats zoeken
places-find-none = Geen plaats met de naam “{ $query }”.
places-segment-label = Tonen
places-segment-sites = Vestigingen
places-segment-jobs = Klussen
places-empty = Hier staat nog niets. Plaatsen verschijnen zodra klussen en assets een adres krijgen.
places-choose = Kies een plaats om te zien waar die is en wat er staat.
places-archived = Gearchiveerd
places-archived-note = Gearchiveerd. Blijft in de geschiedenis en wordt niet meer aangeboden in keuzelijsten.
places-show-archived = { $count ->
        [one] 1 gearchiveerde vestiging tonen
       *[other] { $count } gearchiveerde vestigingen tonen
    }
places-hide-archived = Gearchiveerde vestigingen verbergen
places-only-on-map = Alleen tonen wat op de kaart staat
places-no-fixed-address = Geen vast adres
places-site-home = Een woning
places-job-address = Een adres
places-count-assets = { $count ->
        [one] 1 asset
       *[other] { $count } assets
    }
places-count-open-tickets = { $count ->
        [one] 1 open ticket
       *[other] { $count } open tickets
    }
places-count-other-jobs = { $count ->
        [one] 1 andere klus hier
       *[other] { $count } andere klussen hier
    }
places-count-standins = { $count ->
        [one] 1 vervanger
       *[other] { $count } vervangers
    }
places-count-sites = { $count ->
        [one] 1 vestiging
       *[other] { $count } vestigingen
    }
places-count-jobs = { $count ->
        [one] 1 klus
       *[other] { $count } klussen
    }
places-count-jobs-today = { $count ->
        [one] 1 klus vandaag
       *[other] { $count } klussen vandaag
    }
places-jobs-earlier = Eerder
places-jobs-today = Vandaag
places-jobs-tomorrow = Morgen
places-jobs-later = Later
places-jobs-none = Geen dag
places-jobs-here = Andere klussen hier
places-map-sites = Kaart van vestigingen
places-map-jobs = Kaart van open klussen
places-map-of = Kaart van { $name }
places-tree-expand = Tonen wat er in { $name } zit
places-tree-collapse = Verbergen wat er in { $name } zit
places-sheet-resize = Lijst groter of kleiner maken
places-back-to-list = Terug naar de lijst
places-open-page = Pagina openen
places-open-ticket = Ticket openen
places-move-pin = Speld verplaatsen
places-set-pin = Speld plaatsen
places-pin-title = Speld voor { $name }
places-pin-use = Deze plek gebruiken
places-pin-remove = Speld verwijderen
places-here-now = Hier nu
places-inside = Binnen
places-inside-empty = Nog geen locaties binnen.
places-inside-add-short = Toevoegen
places-save-failed = Dat kon niet worden opgeslagen. Probeer het opnieuw.
places-off-title = Plaatsen staat uit
places-off-body = Plaatsen staat uit in deze werkruimte. De vestigingen en locaties blijven bewaard en komen terug zodra een beheerder Plaatsen weer aanzet.
places-off-back = Terug naar het dashboard
places-missing-title = Deze plaats is er niet
places-missing-body = Mogelijk is de plaats verwijderd, of klopt de link niet.
places-section-where = Waar het is
places-section-getting-in = Hoe je binnenkomt
places-notes-label = Toegang
places-notes-hint = Parkeren, receptie, sleutels, wie je moet vragen. Alleen voor medewerkers.
places-notes-add = Notities over de toegang toevoegen
places-standins = Vervangers hier
places-standin-since = sinds { $date }
# MT: pending native review (nl-NL)
places-standin-for = voor { $original }
places-open-tickets = Open tickets
places-assets = Assets
places-assets-all = Alle
places-assets-by-location = Assets per locatie
places-assets-empty = Hier is niets vastgelegd.
places-assets-no-location = Niet in een locatie
places-assets-show-all = Alle { $count } tonen
places-fact-client = Klant
places-fact-time-zone = Tijdzone
places-fact-contact = Contact
places-menu = Acties voor deze plaats
places-menu-edit-site = Vestiging bewerken
places-menu-arrange = Indelen wat binnen is
places-menu-archive = Vestiging archiveren
places-menu-restore = Vestiging herstellen
places-menu-delete-location = Locatie verwijderen
places-archive-title = { $name } archiveren?
places-archive-body = De vestiging verdwijnt uit de boom en de keuzelijsten. De geschiedenis blijft en herstellen kan altijd.
places-site-add-title = Een plaats toevoegen
places-site-edit-title = Vestiging bewerken
places-site-name = Naam
places-site-name-placeholder = Hoofdkantoor
places-site-name-required = Geef de plaats een naam.
places-site-address = Adres
places-site-street = Straat en huisnummer
places-site-address-hint = Laat het adres leeg voor een plaats die beweegt, zoals een bestelbus.
places-site-city = Plaats
places-site-region = Provincie of regio
places-site-postal-code = Postcode
places-site-country = Land
places-site-residential = Dit is iemands woning
places-site-residential-hint = Het adres van een woning blijft bij medewerkers en wordt teruggebracht tot de plaats als de gegevens van die persoon worden gewist.
places-site-resident = Wie hier woont
places-site-resident-placeholder = Zoek personen
places-site-resident-hint = Als de gegevens van deze persoon worden gewist, wordt deze woning dan gevonden, wat het adres ook zegt.
places-homes-foot = { $count ->
        [one] { $count } woning vermeldt niet wie er woont
       *[other] { $count } woningen vermelden niet wie er woont
    }
places-homes-all = Alle vestigingen tonen
places-inside-title = Binnen { $name }
places-inside-tabs = Wat wil je doen
places-inside-tab-arrange = Indelen
places-inside-tab-type = Typen
places-inside-tab-catalogue = Catalogus
places-inside-tab-assets = Uit assets
places-inside-none = Nog niets binnen. Voeg locaties toe door ze te typen, uit de catalogus, of uit wat assets al vermelden.
places-inside-type-label = Locaties binnen { $name }
places-inside-type-hint = Eén per regel. Spring een regel in om die in de regel erboven te plaatsen. Een geplakte lijst werkt ook.
places-inside-type-placeholder = Verdieping 1
      Receptie
      Studio A
    Verdieping 2
places-inside-add = Locaties toevoegen
places-inside-add-count = { $count ->
        [one] 1 locatie toevoegen
       *[other] { $count } locaties toevoegen
    }
places-inside-added = { $count ->
        [one] 1 locatie toegevoegd.
       *[other] { $count } locaties toegevoegd.
    }
places-inside-added-reused = { $count } toegevoegd. { $reused } bestonden al.
places-inside-moved-assets = { $count ->
        [one] 1 asset verplaatst.
       *[other] { $count } assets verplaatst.
    }
places-inside-catalogue-hint = Kies een indeling, vink aan wat deze plaats heeft en hernoem wat je wilt. Alleen wat je aanvinkt wordt toegevoegd.
places-inside-catalogue-name = Naam voor { $name }
places-inside-assets-hint = Locaties die getypt staan op assets die nog niet bij een vestiging staan. Vink aan wat binnen { $name } ligt.
places-inside-assets-none = Elke asset met een getypte locatie staat al bij een vestiging.
places-inside-assets-move = Die assets ook hierheen verplaatsen
places-inside-assets-move-hint = Alleen assets die nog niet bij een vestiging staan. De tekst blijft als notitie op elke asset.
places-inside-move-up = { $name } omhoog
places-inside-move-down = { $name } omlaag
places-inside-move-in = { $name } in de regel erboven plaatsen
places-inside-move-out = { $name } een niveau naar buiten
places-inside-rename = { $name } hernoemen
places-inside-done = Klaar
places-inside-delete-title = { $name } verwijderen?
places-inside-delete-body = Assets en tickets die hier staan blijven bij de vestiging. Dit kan niet ongedaan worden gemaakt.
places-inside-delete-body-inside = { $count ->
        [one] De locatie die erin zit wordt ook verwijderd. Assets en tickets die daar staan blijven bij de vestiging. Dit kan niet ongedaan worden gemaakt.
       *[other] De { $count } locaties die erin zitten worden ook verwijderd. Assets en tickets die daar staan blijven bij de vestiging. Dit kan niet ongedaan worden gemaakt.
    }
places-timeline = Tijdlijn
places-timeline-filter = Tonen in de tijdlijn
places-timeline-filter-all = Alles
places-timeline-filter-moves = Verplaatsingen
# MT: pending native review (nl-NL)
places-timeline-filter-standins = Vervangers
places-timeline-filter-tickets = Tickets
places-timeline-filter-work = Werk
places-timeline-filter-changes = Wijzigingen
places-timeline-empty = Hier is nog niets gebeurd.
places-timeline-older = Oudere tonen
places-timeline-an-asset = Een asset
places-timeline-a-ticket = Een ticket
places-timeline-arrived = { $asset } is aangekomen
places-timeline-arrived-from = { $asset } is aangekomen van { $from }
places-timeline-left = { $asset } is vertrokken
places-timeline-left-for = { $asset } is vertrokken naar { $to }
places-timeline-moved = { $asset } is verplaatst
places-timeline-moved-to = { $asset } is verplaatst naar { $to }
places-timeline-from = van { $from }
places-timeline-work = Werk aan { $asset }
places-timeline-added = Toegevoegd aan Nosdesk
places-timeline-location-added = { $name } toegevoegd
places-timeline-archived = Gearchiveerd
places-timeline-restored = Hersteld
# MT: pending native review (nl-NL)
places-timeline-standin-started = { $standin } vervangt { $original }
# MT: pending native review (nl-NL)
places-timeline-standin-ended = { $standin } vervangt { $original } niet meer
# MT: pending native review (nl-NL)
places-timeline-standin-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagen
}
places-timeline-edited = Gegevens gewijzigd
places-timeline-changed = Gewijzigd: { $what }
places-change-name = naam
places-change-address = adres
places-change-pin = speld
places-change-notes = notities
places-change-code = code
places-change-kind = soort
places-change-status = status
places-change-time-zone = tijdzone
places-change-residential = woningmarkering
places-change-external-ref = referentie
places-change-parent = positie
places-catalogue-office = Kantoor
places-catalogue-office-reception = Receptie
places-catalogue-office-meeting-room = Vergaderruimte
places-catalogue-office-comms-room = Serverruimte
places-catalogue-office-store-room = Magazijn
places-catalogue-office-kitchen = Keuken
places-catalogue-levels = Verdiepingen
places-catalogue-levels-ground-floor = Begane grond
places-catalogue-levels-level-1 = Verdieping 1
places-catalogue-levels-level-2 = Verdieping 2
places-catalogue-levels-basement = Kelder
places-catalogue-school = School
places-catalogue-school-front-office = Administratie
places-catalogue-school-block-a = Gebouw A
places-catalogue-school-room-1 = Lokaal 1
places-catalogue-school-room-2 = Lokaal 2
places-catalogue-school-library = Bibliotheek
places-catalogue-school-hall = Aula
places-catalogue-broadcast = Omroep
places-catalogue-broadcast-studio-a = Studio A
places-catalogue-broadcast-studio-b = Studio B
places-catalogue-broadcast-control-room = Regiekamer
places-catalogue-broadcast-rack-room = Rackruimte
places-catalogue-broadcast-edit-suite = Montageruimte
places-catalogue-workshop = Werkplaats
places-catalogue-workshop-bench = Werkbank
places-catalogue-workshop-loan-shelf = Uitleenplank
places-catalogue-workshop-quarantine = Quarantaine
places-catalogue-workshop-parts-store = Onderdelenmagazijn

# Plaatsen: de plaatskiezer, de plaats van een ticket en van een asset, verplaatsingen, vervangers en de plaats in Mijn dag (location 1.2, P10) (machine, nog na te kijken door moedertaalspreker).
place-picker-aria = Een plaats kiezen
place-picker-title = Plaats
place-picker-back = Terug
place-picker-find = Zoek een plaats of adres
place-picker-find-names = Zoek een plaats
place-picker-for = Voor { $name }
place-picker-address-home = Thuis
place-picker-address-work = Werk
place-picker-address-other = Ander adres
place-picker-works-at = Werkt bij
place-picker-sites = Vestigingen
place-picker-more-sites = { $count ->
    [one] Nog 1 vestiging. Typ om die te vinden.
   *[other] Nog { $count } vestigingen. Typ om er een te vinden.
}
place-picker-more-matches = { $count ->
    [one] Nog 1 resultaat. Typ verder om te verfijnen.
   *[other] Nog { $count } resultaten. Typ verder om te verfijnen.
}
place-picker-recent = Recent
place-picker-drop-pin = Zet een speld op de kaart
place-picker-name-this = Deze plaats een naam geven
place-picker-search-addresses = Adressen zoeken voor “{ $query }”
place-picker-no-match-search = Geen plaats met de naam “{ $query }”. Zoek in adressen
place-picker-no-match = Geen plaats met de naam “{ $query }”.
place-picker-use-typed = “{ $query }” gebruiken zoals getypt
place-picker-addresses = Adressen
place-picker-searching = Adressen zoeken
place-picker-search-failed = De adreszoeker gaf geen antwoord. Probeer het opnieuw.
place-picker-search-in = Zoeken in { $country }
place-picker-precision-house = Huisnummer
place-picker-precision-house-unconfirmed = Huisnummer, bij benadering: controleer de wijk
place-picker-precision-street = Alleen de straat, bij benadering
place-picker-precision-town = Alleen de plaats, bij benadering
place-picker-declined-po-box = Een postbus kan niet op een kaart worden gezet.
place-picker-declined-not-found-pin = Geen adres gevonden. Controleer de straat, plaats en postcode, of zet een speld.
place-picker-declined-not-found-plain = Geen adres gevonden. Controleer de straat, plaats en postcode.
place-picker-declined-unreadable = Dat lijkt geen adres. Probeer een straat, een plaats en een postcode.
place-picker-declined-country-pin = Adressen zoeken is nog niet beschikbaar voor { $country }. Zet in plaats daarvan een speld.
place-picker-declined-country-plain = Adressen zoeken is nog niet beschikbaar voor { $country }.
place-picker-declined-country-unnamed-pin = Adressen zoeken is nog niet beschikbaar voor dat land. Zet in plaats daarvan een speld.
place-picker-declined-country-unnamed-plain = Adressen zoeken is nog niet beschikbaar voor dat land.
place-picker-declined-country-needed = In welk land ligt het?
place-picker-declined-off = Adressen zoeken staat hier niet aan.
place-picker-empty = Nog geen plaatsen. Zoek een vestiging op naam, of voeg er een toe in Plaatsen.
place-picker-empty-sites = Nog geen vestigingen. Voeg er een toe in Plaatsen en kies die dan hier.
place-picker-where-at = Waar bij { $site }?
place-picker-anywhere = Ergens bij { $site }
place-picker-use-place = Deze plaats gebruiken
place-picker-pin-title = Een speld zetten
place-picker-pin-hint = Verschuif de kaart om de plek te kiezen
place-picker-pin-exact = Een speld die je zelf zet is exact.
place-picker-use-where-i-am = Gebruik waar ik ben
place-picker-locate-failed = Je positie is niet gevonden. Verschuif de kaart.
place-picker-dropped-pin = Gezette speld
place-picker-name-title = Deze plaats een naam geven
place-picker-name-label = Naam
place-picker-name-placeholder = Hoofdkantoor
place-picker-name-why = Met een naam kun je de plaats opnieuw kiezen.
place-picker-name-why-site = De plaats van een asset heeft een naam nodig, zodat die terug te vinden en opnieuw te kiezen is.
place-picker-name-save = Opslaan
place-picker-name-failed = Die plaats kon niet worden opgeslagen. Probeer het opnieuw.
ticket-place-heading = Plaats
ticket-place-add = Plaats toevoegen
ticket-place-change = Wijzigen
ticket-place-remove = De plaats verwijderen
ticket-place-use = Gebruiken voor deze klus
ticket-place-update = Bijwerken
ticket-place-keep = Behouden
ticket-place-site-moved = { $site } is verhuisd op { $date }. Deze klus bijwerken?
ticket-place-the-site = De vestiging
ticket-place-the-requester = de aanvrager
ticket-place-suggested = Suggestie: adres van { $name } ({ $kind })
ticket-place-suggested-plain = Suggestie: adres van de aanvrager ({ $kind })
ticket-place-pin-only = Een speld op de kaart
ticket-place-open-place = Deze plaats openen
ticket-place-call = { $name } bellen
ticket-place-call-plain = Bellen
ticket-place-earlier-jobs = { $count ->
    [one] 1 andere klus hier
   *[other] { $count } andere klussen hier
}
ticket-place-save-failed = De plaats kon niet worden opgeslagen. Probeer het opnieuw.
ticket-place-remove-failed = De plaats kon niet worden verwijderd. Probeer het opnieuw.
asset-place-heading = Plaats
asset-place-move = Verplaatsen
asset-place-set = Plaats instellen
asset-place-none = Nog geen plaats
asset-place-away = Niet op de gebruikelijke plaats
asset-place-away-since = Niet op de gebruikelijke plaats sinds { $date }
asset-place-now-at = Nu bij
asset-place-usually = Gewoonlijk
asset-place-note = Locatie zoals getypt
asset-place-standing-in-for = Vervangt tijdelijk
asset-place-is-standing-in = vervangt het tijdelijk
asset-move-title = { $name } verplaatsen
asset-move-title-many = { $count ->
    [one] { $count } asset verplaatsen
   *[other] { $count } assets verplaatsen
}
asset-move-bulk-action = { $count ->
    [one] { $count } asset verplaatsen
   *[other] { $count } assets verplaatsen
}
asset-move-back-many = Verplaatsen
asset-move-to = Naar
asset-move-to-placeholder = Kies een plaats
asset-move-when = Wanneer
asset-move-note = Notitie
asset-move-note-placeholder = Optioneel
asset-move-usual = Dit is vanaf nu de gebruikelijke plaats
asset-move-usual-many = Dit is vanaf nu hun gebruikelijke plaats
asset-move-usual-on = Deze plaats wordt waar het thuishoort.
asset-move-usual-off = Een uitstap: de gebruikelijke plaats blijft zoals die is.
# MACHINE TRANSLATION, pending native review
asset-move-usual-on-many = Deze plaats wordt waar ze thuishoren.
asset-move-usual-off-many = Een uitstap: hun gebruikelijke plaatsen blijven zoals ze zijn.
asset-move-submit = Verplaatsen
asset-move-failed = Die verplaatsing kon niet worden opgeslagen. Probeer het opnieuw.
asset-move-already-there = { $name } staat al bij { $place }.
asset-move-done-many = { $count ->
    [one] { $count } asset verplaatst
   *[other] { $count } assets verplaatst
}
asset-move-done-many-some = { $moved } verplaatst, { $there } stonden er al
asset-standin-something = Iets
asset-standin-this-asset = dit asset
asset-standin-end = Vervanging beëindigen
asset-standin-end-title = De tijdelijke vervanging beëindigen
asset-standin-end-return-original = { $asset } terugzetten op de gebruikelijke plaats
asset-standin-end-return-standin = { $standin } terugsturen naar de gebruikelijke plaats
asset-standin-end-hint = Vink een regel uit om dat item te laten staan waar het is.
# MACHINE TRANSLATION, pending native review
asset-standin-end-nothing-to-return = Beide blijven waar ze zijn, want geen van beide heeft een gebruikelijke plaats om naar terug te gaan.
asset-standin-end-failed = De vervanging kon niet worden beëindigd. Probeer het opnieuw.
asset-standin-where-going = Waar gaat het heen?
asset-standin-where-going-placeholder = Kies een plaats, of laat het staan waar het is
asset-standin-where-going-clear = Plaats wissen
asset-standin-while-away = Vervanger zolang het weg is
asset-standin-find = Zoek een asset
asset-standin-none-found = Geen beschikbaar asset gevonden.
asset-standin-change = Wijzigen
asset-standin-describe-instead = Niet in Nosdesk? Beschrijf het dan
asset-standin-choose-instead = Toch een asset kiezen
asset-standin-describe-label = Beschrijf de vervanger
asset-standin-describe-placeholder = Huur van Videocraft, serienummer 88214
asset-standin-described-hint = Eén regel. Die staat bij { $asset } en bij de plaats, zonder eigen pagina.
asset-standin-goes-to = Gaat naar { $place }, waar { $asset } nu staat.
asset-standin-goes-nowhere = { $asset } heeft nog geen plaats, dus de vervanger blijft waar die is.
asset-standin-set-status = { $standin } op In gebruik zetten
asset-standin-copy-assignment = Ook de hoofdgebruiker en groepen van { $asset } geven
asset-standin-return-usual = { $asset } terugzetten bij { $place }
asset-standin-return-end = Vervanging beëindigen: { $standin } terugsturen naar { $place }
asset-standin-return-end-came-from = Vervanging beëindigen: { $standin } terugsturen naar waar het vandaan kwam
asset-standin-return-end-described = Vervanging beëindigen: { $standin }
asset-standin-return-hint = Laat de vervanging uitgevinkt om { $standin } te laten staan tot iemand het ophaalt.
asset-standin-timeline-left-for-repair = Weg voor reparatie. { $standin } vervangt het
asset-standin-timeline-returned-ended = Terug bij { $place }. Vervanging beëindigd
asset-standin-timeline-ended-returned = Vervanging beëindigd. Terug bij { $place }
asset-standin-timeline-became-replacement = Is de definitieve vervanger van { $original } geworden
asset-standin-timeline-replaced-by-standin = Vervanging beëindigd. { $standin } is de definitieve vervanger geworden
asset-standin-timeline-cancelled = Vervanging geannuleerd
asset-standin-timeline-route = { $from } → { $to }
places-timeline-standin-left-for-repair = { $original } is weg voor reparatie. { $standin } vervangt het
places-timeline-standin-became-replacement = { $standin } is de definitieve vervanger van { $original } geworden
# P10, My day town line: no new keys. The Maps control and the row menu reuse location-map-open-in-maps.
# End of location 1.2, P10.

# Plaatsen 1.2: de suggesties op de kaart van een ticket en de woningmarkering op een adres of speld (machine, nog na te kijken door moedertaalspreker).
ticket-place-suggested-work = Suggestie: waar { $name } werkt
ticket-place-suggested-work-plain = Suggestie: waar de aanvrager werkt
ticket-place-suggested-client-site = Suggestie: de enige vestiging van { $client }
ticket-place-suggested-client-site-plain = Suggestie: de enige vestiging van hun klant
ticket-place-home = Dit is iemands woning
ticket-place-home-hint = Alleen medewerkers zien dit adres. Als de gegevens van de aanvrager worden gewist, wordt een woning teruggebracht tot de plaats. Een bedrijf blijft staan, tenzij het ook het thuisadres is.
ticket-place-marker-failed = De plaats kon niet worden gemarkeerd. Probeer het opnieuw.
# End of location 1.2, card suggestions and home marker.

# Plaatsen 1.2: waar iemand werkt, op de pagina van een persoon, in de lijst met personen en bij het importeren van personen (machine, nog na te kijken door moedertaalspreker).
user-work-title = Werk
user-work-site-title = Werkt bij
user-work-site-placeholder = Kies een vestiging
user-work-site-clear = Wissen waar deze persoon werkt
user-work-site-none = Niet ingesteld
user-work-site-hint = Hun tickets stellen deze plaats als eerste voor.
user-work-site-archived = Deze vestiging is gearchiveerd. Ze blijft hier staan, en hun tickets stellen haar niet meer voor.
user-work-site-save-failed = Waar deze persoon werkt kon niet worden opgeslagen. Probeer het opnieuw.
user-mgmt-column-works-at = Werkt bij
import-field-users-works-at = Werkt bij
# End of location 1.2, where someone works.

# Klanten: de organisaties die een werkruimte bedient, hun pagina en domeinen, en de klant van een persoon, vestiging, asset en ticket (location 1.2, P15) (machine, nog na te kijken door moedertaalspreker).
nav-clients = Klanten
route-title-clients = Klanten
route-title-client-view = Klant
search-entity-type-clients = Klanten
clients-title = Klanten
clients-add = Klant toevoegen
clients-find = Klant zoeken
clients-find-none = Geen klant met de naam “{ $query }”.
clients-empty-title = Nog geen klanten
clients-empty-body = Een klant is een organisatie waarvoor u het werk doet. De naam staat op de vestigingen, personen, assets en tickets van de klant, zodat u alles van die klant op één plek ziet en het “Hoofdkantoor” van twee klanten uit elkaar houdt.
clients-first-note = Zodra u een klant toevoegt, zien aanvragers alleen de vestigingen van hun eigen klant. Vestigingen die bij geen enkele klant horen, zijn dan alleen zichtbaar voor medewerkers.
clients-col-name = Naam
clients-col-sites = Vestigingen
clients-col-people = Personen
clients-col-assets = Assets
clients-col-open-tickets = Open tickets
clients-count-sites = { $count ->
        [one] 1 vestiging
       *[other] { $count } vestigingen
    }
clients-count-people = { $count ->
        [one] 1 persoon
       *[other] { $count } personen
    }
clients-holds-nothing = Nog niets
clients-holds-nothing-long = Nog niets draagt de naam van deze klant. Geef de klant een vestiging, personen, assets of tickets.
clients-show-archived = { $count ->
        [one] 1 gearchiveerde klant tonen
       *[other] { $count } gearchiveerde klanten tonen
    }
clients-hide-archived = Gearchiveerde klanten verbergen
clients-show-all = Alle { $count } tonen
clients-save-failed = Die wijziging kon niet worden opgeslagen. Probeer het opnieuw.
clients-form-add-title = Klant toevoegen
clients-form-edit-title = Klant bewerken
clients-form-name = Naam
clients-form-name-placeholder = Acme Vracht
clients-form-name-required = Geef de klant een naam.
clients-form-name-taken = Een andere klant heeft die naam al.
clients-form-code = Code
clients-form-code-hint = Een korte naam voor lijsten, zoals ACME. Optioneel.
clients-form-code-taken = Een andere klant heeft die code al.
clients-form-notes = Notities
clients-form-notes-hint = Alleen voor medewerkers: contracten, wie te bellen, alles wat het weten waard is.
clients-notes-add = Notities over deze klant toevoegen
clients-archived-note = Gearchiveerd. De vestigingen, personen, assets en tickets houden de naam, maar de klant staat niet meer in keuzelijsten en de domeinen brengen niemand nieuw binnen.
clients-menu = Acties voor klant
clients-menu-edit = Gegevens bewerken
clients-menu-domains = Domeinen bewerken
clients-menu-archive = Archiveren
clients-menu-restore = Herstellen
clients-archive-title = { $name } archiveren?
clients-archive-body = De klant verdwijnt uit keuzelijsten en zoekresultaten. Alles wat de naam draagt, houdt die, en de domeinen brengen niemand nieuw binnen. U kunt de klant later herstellen.
clients-missing-title = Deze klant is er niet
clients-missing-body = De klant is misschien verwijderd, of u hebt er geen toegang toe.
clients-sites = Vestigingen
clients-sites-empty = Nog geen vestigingen.
clients-add-site = Vestiging toevoegen
clients-people = Personen
clients-people-source-domain = { $count ->
        [one] 1 via het e-maildomein
       *[other] { $count } via het e-maildomein
    }
clients-people-source-manual = { $count ->
        [one] 1 toegevoegd door medewerkers
       *[other] { $count } toegevoegd door medewerkers
    }
clients-people-source-import = { $count ->
        [one] 1 uit een import
       *[other] { $count } uit een import
    }
clients-people-source-directory = { $count ->
        [one] 1 uit de directory
       *[other] { $count } uit de directory
    }
clients-fact-code = Code
clients-fact-external-ref = Externe referentie
clients-fact-source = Afkomstig van
clients-fact-source-import = Een import
clients-fact-added = Toegevoegd
clients-picker-none = Geen klant
clients-picker-archived = { $name } (gearchiveerd)
clients-picker-find = Klant zoeken
clients-picker-no-match = Geen klant gevonden.
clients-domains-heading = Domeinen
clients-domains-add-short = Toevoegen
clients-domains-rule = Personen met een geverifieerd adres op deze domeinen worden automatisch lid.
clients-domains-empty = Voeg de e-maildomeinen van de klant toe; personen met een geverifieerd adres daarop worden automatisch lid van de klant.
clients-domains-title = Domeinen van { $client }
clients-domains-explain = Personen met een e-mailadres op een van deze domeinen worden lid van { $client } zodra dat adres hier is geverifieerd: ze zijn ermee ingelogd, hebben gereageerd op een e-mail naar dat adres, of uw inlogprovider of directory staat ervoor in. Tot die tijd wachten ze, en ze worden lid zodra het zover is. Niemand wordt uit een andere klant gehaald.
clients-domains-archived = { $client } is gearchiveerd, dus de domeinen brengen niemand binnen tot de klant is hersteld.
clients-domains-add-label = Domein toevoegen
clients-domains-add-placeholder = example.com
clients-domains-add = Toevoegen
clients-domains-remove = { $domain } verwijderen
clients-domains-none = Geen domeinen. Personen worden alleen lid van deze klant als medewerkers ze toevoegen.
clients-domains-not-a-domain = “{ $domain }” is geen domein.
clients-domains-check-failed = Die wijziging kon niet worden gecontroleerd. Probeer het opnieuw.
clients-domains-joining = { $count ->
        [one] 1 persoon wordt nu lid van { $client }
       *[other] { $count } personen worden nu lid van { $client }
    }
clients-domains-waiting = { $count ->
        [one] 1 wordt lid zodra het adres is geverifieerd
       *[other] { $count } worden lid zodra hun adres is geverifieerd
    }
clients-domains-elsewhere = { $count ->
        [one] 1 blijft bij een andere klant
       *[other] { $count } blijven bij een andere klant
    }
clients-domains-nobody-yet = Nog niemand hier heeft een adres op dit domein.
clients-domains-leaving = { $count ->
        [one] 1 persoon die via { $domains } lid werd, verlaat { $client }.
       *[other] { $count } personen die via { $domains } lid werden, verlaten { $client }.
    }
clients-domains-removed-nobody = Niemand werd lid via { $domains }, dus niemand vertrekt.
clients-domains-joined = { $count ->
        [one] 1 persoon is lid geworden van { $client }.
       *[other] { $count } personen zijn lid geworden van { $client }.
    }
clients-domains-left = { $count ->
        [one] 1 persoon heeft { $client } verlaten.
       *[other] { $count } personen hebben { $client } verlaten.
    }
places-our-places = Onze plaatsen
places-client-label = Klant
places-client-no-sites = Nog geen vestigingen
places-add-client = Klant toevoegen
places-site-client = Klant
places-site-client-hint = Van wie de vestiging is. Een aanvrager ziet de vestigingen van de eigen klant.
user-client-title = Klant
user-client-hint = Bij welke klant deze persoon hier hoort. Iemand kan ook lid worden via een geverifieerd e-maildomein.
user-client-set-by-hand = Handmatig ingesteld: blijft bij { $client }, wat het e-maildomein ook is.
asset-client-heading = Klant
asset-client-none = Van ons
asset-client-hint = Van wie de asset is, waar die ook staat.
asset-client-save-failed = De klant kon niet worden opgeslagen. Probeer het opnieuw.
asset-move-client-hint = Overgenomen van de vestiging de eerste keer dat het een plaats krijgt. Latere verplaatsingen laten het ongemoeid.
ticket-detail-prop-client = Klant
admin-rule-conditions-field-ticket-client = Klant
admin-rule-conditions-field-ticket-requester-client = Klant van de aanvrager
admin-rule-conditions-field-ticket-client-id = Klant
# End of location 1.2, P15.

# Plaatsen: de kaarten. De kaart onder iemands adres, en Mijn dag naast de kaart (location 1.2, P12) (machine, na te lezen door een moedertaalspreker).
user-addresses-show-map = Kaart tonen
user-addresses-hide-map = Kaart verbergen
user-addresses-not-placed = Dit adres kon niet op de kaart worden gezet.
user-addresses-drop-pin = Een speld zetten
user-addresses-pin-failed = Die speld kon niet worden opgeslagen. Probeer het opnieuw.
plan-day-show-map = De dag op een kaart tonen
plan-day-show-list = De dag alleen als lijst tonen
plan-day-map-label = De taken van de dag, genummerd in de volgorde van de dag
plan-row-pin = Speld { $order } op de kaart
job-place-suggested = Suggestie: { $place }
location-map-pin-suggested = { $name }, suggestie
places-job-suggested = Suggestie. Open het ticket om deze te gebruiken.
plan-day-map-unplaced =
    { $count ->
        [one] 1 taak heeft geen speld op de kaart.
       *[other] { $count } taken hebben geen speld op de kaart.
    }
# End of location 1.2, P12.
# Plaatsen 1.2, P21: de bronnenpagina van de kaart en Beheer > Plaatsen (machine, nog na te kijken door moedertaalspreker).
location-map-credits-link = Bronnen
route-title-place-credits = Kaartbronnen
route-title-admin-places = Plaatsen
admin-nav-places-title = Plaatsen
admin-nav-places-description = De kaart, zoeken op adres en hun bronnen
place-credits-map-heading = De kaart
place-credits-map-data = Kaartgegevens
place-credits-basemap = Basiskaart
place-credits-landcover = Bodembedekking
place-credits-renderer = Getekend door
place-credits-tiles-from = Tegels van
place-credits-map-tiles = Kaarttegels
place-credits-maps-off = Kaarten staan uit op deze server.
place-credits-tiles-off = Niet ingesteld op deze server.
place-credits-archive = Archief { $version }
place-credits-packs-heading = Zoeken op adres
place-credits-no-packs = Deze server heeft geen adrespakketten.
place-credits-pack-no-notice = Bij dit pakket zat geen vermelding.
place-credits-pack-sources = Alle bronnen
place-credits-privacy-heading = Privacy
place-credits-privacy-tiles = Elke kaart laadt zijn tegels van { $host }, dat uw IP-adres en het getoonde gebied ziet. Er wordt geen adres, naam of ticket verstuurd.
place-credits-privacy-tile-logs = De logs bewaren geen tegelpaden.
place-credits-privacy-policy = Privacybeleid van Nosdesk
place-credits-privacy-search = Draait op deze server. Adressen worden nergens heen gestuurd.
place-credits-privacy-open-in-maps = Stuurt het adres alleen naar Apple Kaarten of Google Maps als u daarvoor kiest.
admin-places-title = Plaatsen
admin-places-description = De kaart, zoeken op adres en hun bronnen.
admin-places-workspace-heading = Deze werkruimte
admin-places-map = Kaart
admin-places-map-on-desc = Aan. Kaarten laden tegels van { $host }, en deze server zet adressen, locaties en open klussen op de kaart.
admin-places-map-on-no-tiles-desc = Aan. Deze server zet adressen, locaties en open klussen op de kaart.
admin-places-map-off-desc = Uit. Geen kaarten, geen zoeken op adres en geen tegelverzoeken.
admin-places-map-not-offered = Niet beschikbaar: kaarten staan uit op deze server.
admin-places-area = Plaatsen in de zijbalk
admin-places-area-desc = Weggestopt zet het onder Meer. Plaatsen werken hoe dan ook.
admin-places-area-shown = Zichtbaar
admin-places-area-tucked = Weggestopt
admin-places-country = Standaardland
admin-places-country-from-regional = Uit de regionale instellingen van de werkruimte
admin-places-country-change = Wijzigen in de regionale instellingen
admin-places-country-from-locale = Uit de taal van de werkruimte
admin-places-country-from-only = Het enige land met een adrespakket
admin-places-country-not-covered = Deze server heeft er geen adrespakket voor
admin-places-country-none = Geen
admin-places-country-none-desc = Bij een adres zonder land wordt gevraagd in welk land te zoeken.
admin-places-feature-error = Deze wijziging kon niet worden opgeslagen. Probeer het opnieuw.
admin-places-server-heading = Deze server
admin-places-server-maps = Kaarten
admin-places-on = Aan
admin-places-off = Uit
admin-places-not-read = Niet gelezen zolang kaarten uit staan
admin-places-server-tiles = Kaarttegels
admin-places-tiles-off = Niet ingesteld: er worden geen kaarten getekend
admin-places-server-archive = Tegelarchief
admin-places-server-packs = Adrespakketten
admin-places-packs-folder-unset = Geen pakkettenmap ingesteld
admin-places-packs-folder-unreadable = De pakkettenmap kan niet worden gelezen
admin-places-packs-none = Geen pakketten in de map
admin-places-packs-count =
    { $packs ->
        [one] 1 pakket
       *[other] { $packs } pakketten
    } voor { $countries ->
        [one] 1 land
       *[other] { $countries } landen
    }
admin-places-hint-enabled = Zet het op true om kaarten te tekenen en op adres te zoeken.
admin-places-hint-tile-base = Niet ingesteld betekent https://maps.nosdesk.com. Leeg zet tegels uit.
admin-places-hint-archive = Stel het alleen in om over te stappen op een nieuwer archief op de tegelserver.
admin-places-hint-packs = Een map met .pack-bestanden, elk met zijn .NOTICE.txt ernaast.
admin-places-server-privacy = Privacy
admin-places-privacy-tiles = Tegelverzoeken gaan naar { $host }, dat het IP-adres van elke kijker en het getoonde gebied ziet.
admin-places-restart = Deze staan in de omgeving van de server en worden bij het starten gelezen. Herstart hem na een wijziging.
admin-places-packs-heading = Adrespakketten
admin-places-credits-link = Bronnen en vermeldingen
admin-places-pack-licence-in-notice = Licentie in de vermelding
admin-places-pack-no-notice = Geen vermelding. Zet { $file } naast het pakket.
admin-places-packs-empty = Geen pakketten, dus er wordt niet op adres gezocht.
admin-places-skipped-unreviewed = Niet doorzocht: de bronnen zijn niet vrijgegeven voor gebruik.
admin-places-skipped-unreadable = Niet doorzocht: deze versie van Nosdesk kan het niet lezen.
admin-places-backfill-heading = Op de kaart gezet
admin-places-backfill-addresses = Adressen van personen
admin-places-backfill-sites = Locaties
admin-places-backfill-jobs = Open klussen
admin-places-backfill-status = Zoeken op de achtergrond
admin-places-backfill-none = Niets op de kaart te zetten
admin-places-backfill-placed = { $count } op de kaart
admin-places-backfill-waiting = { $count } wachtend
admin-places-backfill-not-found = { $count } niet gevonden
admin-places-backfill-walking = Wordt nu doorzocht
admin-places-backfill-walked = Laatst gezocht { $at }
admin-places-backfill-not-walked = Nog niet gezocht
admin-places-retry = Opnieuw zoeken
admin-places-retry-desc =
    { $count ->
        [one] Doorzoekt de pakketten opnieuw naar de plaats die niet is gevonden, zoals na het toevoegen van een pakket.
       *[other] Doorzoekt de pakketten opnieuw naar de { $count } plaatsen die niet zijn gevonden, zoals na het toevoegen van een pakket.
    }
admin-places-retried =
    { $count ->
        [one] 1 plaats wordt binnen een minuut opnieuw gezocht.
       *[other] { $count } plaatsen worden binnen een minuut opnieuw gezocht.
    }
admin-places-retry-error = Het zoeken kon niet worden gestart. Probeer het opnieuw.
admin-places-map-on-title = De kaart aanzetten?
admin-places-map-on-message = Deze server zet de adressen, locaties en open klussen van de werkruimte op de kaart. Kaarten laden tegels van { $host }, dat het IP-adres van elke kijker en het getoonde gebied ziet.
admin-places-map-on-message-no-tiles = Deze server zet de adressen, locaties en open klussen van de werkruimte op de kaart.
admin-places-map-on-confirm = Aanzetten
admin-places-map-off-title = De kaart uitzetten?
admin-places-map-off-message = Kaarten en zoeken op adres stoppen voor deze werkruimte. Al geplaatste spelden blijven bewaard, en verborgen.
admin-places-map-off-confirm = Uitzetten
# End of location 1.2, P21.

# Plaatsen 1.2: de locaties die op assets getypt stonden voor er plaatsen waren, ingedeeld bij vestigingen en locaties vanuit Plaatsen, en de export van vestigingen naast de import (machine, nog na te kijken door moedertaalspreker).
places-empty-typed = Je assets zeggen al waar ze staan, in tekst: { $names ->
        [one] 1 locatie
       *[other] { $names } locaties
    } bij { $assets ->
        [one] 1 asset
       *[other] { $assets } assets
    }. Deel ze in bij vestigingen en locaties, dan verschijnen ze hier.
places-typed-sort = Getypte locaties indelen
places-typed-foot = { $count ->
        [one] 1 getypte locatie om in te delen
       *[other] { $count } getypte locaties om in te delen
    }
places-typed-title = Getypte locaties
places-typed-hint = Assets die nog niet bij een vestiging staan, op de locatie die erop getypt is. Zet namen binnen een vestiging, of maak er een eigen vestiging van. De assets gaan daarheen, en de getypte tekst blijft als notitie op elke asset.
places-typed-none = Alles is ingedeeld. Elke asset met een getypte locatie staat bij een vestiging.
places-typed-put-inside = Binnen een vestiging zetten
places-typed-put-inside-count = { $count ->
        [one] 1 binnen een vestiging zetten
       *[other] { $count } binnen een vestiging zetten
    }
places-typed-make-site = Er een vestiging van maken
places-typed-leave-hint = Vink één naam aan om er een vestiging van te maken. Wat je laat staan houdt zijn getypte tekst en blijft op deze lijst.
places-typed-site-title = Van “{ $text }” een vestiging maken
places-typed-site-hint = { $count ->
        [one] 1 asset zegt “{ $text }”. Die gaat naar de nieuwe vestiging, die zijn vaste plaats wordt.
       *[other] { $count } assets zeggen “{ $text }”. Ze gaan naar de nieuwe vestiging, die hun vaste plaats wordt.
    }
places-typed-address-add = Een adres toevoegen (optioneel)
places-typed-address-clear = Het adres weghalen
places-typed-address-hint = Laat het leeg voor een plaats zonder vast adres. Je kunt er later een toevoegen.
places-typed-name-taken = Een andere vestiging heeft die naam al. Geef deze een andere naam, of ga terug en verplaats de assets naar die vestiging.
places-typed-back = Terug
places-typed-make-site-save = Vestiging maken
places-typed-done-inside = { $count ->
        [0] Toegevoegd aan { $place }. Geen asset hoefde te verhuizen.
        [one] Toegevoegd aan { $place }, en 1 asset daarheen verplaatst.
       *[other] Toegevoegd aan { $place }, en { $count } assets daarheen verplaatst.
    }
places-typed-done-site = { $count ->
        [0] { $site } is nu een vestiging. Geen asset hoefde te verhuizen.
        [one] { $site } is nu een vestiging, en 1 asset is daarheen verplaatst.
       *[other] { $site } is nu een vestiging, en { $count } assets zijn daarheen verplaatst.
    }
places-typed-move-to = Verplaatsen naar { $site }
places-typed-done-move = { $count ->
        [0] Geen asset hoefde naar { $site } te verhuizen.
        [one] 1 asset naar { $site } verplaatst.
       *[other] { $count } assets naar { $site } verplaatst.
    }
place-picker-find-address = Een adres zoeken
place-picker-type-address = Het adres typen
place-picker-empty-address = Typ het adres om het te bewaren zoals geschreven.
import-export-sites = Vestigingen exporteren
import-export-sites-help = Of begin bij de vestigingen die je hebt: Vestigingen exporteren bewaart ze in deze kolommen, om te bewerken en weer te importeren.
import-export-sites-failed = De vestigingen konden niet worden geëxporteerd. Probeer het opnieuw.
# End of location 1.2, typed locations and the sites export.

# MACHINE TRANSLATION, pending native review
## Een persoon wissen: een contact van de werkruimte, gewist door de beheerders.
person-erased = Gewiste persoon
# Iemand die een aanvrager niet kent, genoemd in een antwoord dat die kan lezen.
person-unseen = Iemand
person-erasure-action-title = { $name } wissen
person-erasure-action-description = Naam, adressen, foto, aanmeldingen en instellingen verdwijnen direct, zonder wachttijd en zonder ongedaan maken. Opmerkingen en bijlagen blijven, ontkoppeld van deze persoon.
person-erasure-button = Wissen
person-erasure-refused-held = Deze persoon staat in de wacht. Hef de blokkade op om de persoon te wissen.
person-erasure-refused-account = Deze persoon heeft een Nosdesk-account buiten deze werkruimte en kan hier nog niet worden gewist.
person-erasure-refused-named-elsewhere = Gegevens van een andere werkruimte noemen deze persoon, dus de persoon kan hier nog niet worden gewist.
person-erasure-refused-absorbed = Dit contact is samengevoegd met een account.
person-erasure-refused-already-erased = Deze persoon is al gewist.
person-erasure-hold-off = Geen blokkade. Een blokkade voorkomt dat iemand deze persoon wist, bij een geschil of juridische kwestie.
person-erasure-hold-on = Geblokkeerd: { $reason }
person-erasure-hold-place = Blokkeren
person-erasure-hold-release = Blokkade opheffen
person-erasure-hold-reason = Reden van de blokkade
person-erasure-hold-failed = De blokkade kon niet worden gewijzigd
person-erasure-done = Persoon gewist
person-erasure-failed = De persoon kon niet worden gewist
person-erasure-modal-title = Deze persoon wissen?
person-erasure-modal-warning = { $name } wordt gewist zodra u bevestigt. Dit kan niet ongedaan worden gemaakt.
person-erasure-modal-removes = Dit verwijdert:
person-erasure-modal-keeps = Dit behoudt, ontkoppeld en getoond als "Gewiste persoon":
person-erasure-item-identity = Naam, foto, instellingen en { $addresses ->
    [one] { $addresses } adres
   *[other] { $addresses } adressen
}
person-erasure-item-sessions = Aanmeldingen ({ $sessions ->
    [one] { $sessions } sessie
   *[other] { $sessions } sessies
})
person-erasure-item-tickets-deleted = { $count ->
    [one] { $count } aangevraagd ticket
   *[other] { $count } aangevraagde tickets
} (deze werkruimte verwijdert ze)
person-erasure-item-comments = { $comments ->
    [one] { $comments } opmerking
   *[other] { $comments } opmerkingen
} en { $attachments ->
    [one] { $attachments } bijlage
   *[other] { $attachments } bijlagen
}
person-erasure-item-tickets-kept = { $count ->
    [one] { $count } aangevraagd ticket
   *[other] { $count } aangevraagde tickets
}
person-erasure-open-tickets-kept = { $count ->
    [one] { $count } aangevraagd ticket staat nog open. Het blijft open met "Gewiste persoon" als aanvrager, en kan niet meer per e-mail worden beantwoord.
   *[other] { $count } aangevraagde tickets staan nog open. Ze blijven open met "Gewiste persoon" als aanvrager, en kunnen niet meer per e-mail worden beantwoord.
}
person-erasure-open-tickets-deleted = { $count ->
    [one] { $count } aangevraagd ticket staat nog open. Het wordt met de andere verwijderd.
   *[other] { $count } aangevraagde tickets staan nog open. Ze worden met de andere verwijderd.
}
person-erasure-cancel = Annuleren
person-erasure-confirm = Nu wissen

admin-nav-erasures-title = Wissingen
admin-nav-erasures-description = Personen die uit deze werkruimte zijn gewist, elk met een certificaat, en wat een wissing met hun tickets doet
route-title-admin-erasures = Wissingen
erasures-title = Wissingen
erasures-description = Elke wissing bewaart een certificaat van wat is verwijderd en wat ontkoppeld blijft. Certificaten bevatten aantallen, geen namen.
erasures-settings-tickets-label = Tickets die de persoon aanvroeg
erasures-settings-tickets-keep = Behouden, ontkoppeld
erasures-settings-tickets-delete = Verwijderen
erasures-settings-tickets-keep-hint = De tickets blijven, met "Gewiste persoon" als aanvrager.
erasures-settings-tickets-delete-hint = De tickets worden verwijderd met hun opmerkingen en bestanden, open tickets inbegrepen.
erasures-settings-save = Opslaan
erasures-settings-saved = Wisinstellingen opgeslagen
erasures-settings-save-failed = Wisinstellingen konden niet worden opgeslagen
erasures-list-title = Gewiste personen
erasures-list-empty = Er is niemand uit deze werkruimte gewist.
erasures-actor-retention = Bewaartermijn
erasures-certificate = Certificaat
erasures-certificate-erased = Gewist
erasures-certificate-kept = Behouden
erasures-certificate-not-yet = Nog niet gewist
erasures-certificate-not-yet-hint = Een latere update van wissen verwijdert deze.
erasures-certificate-not-reached = Buiten bereik
erasures-item-person-record = Persoonsgegevens
erasures-item-addresses = Adressen ({ $count })
erasures-item-identity-records = Identiteitsgegevens ({ $count })
erasures-item-activity-records = Activiteitsgegevens ({ $count })
erasures-item-sessions = Sessies ({ $count })
erasures-item-photos = Foto's ({ $count })
erasures-item-requested-tickets = Aangevraagde tickets ({ $count })
erasures-item-comments = Opmerkingen ({ $count })
erasures-item-attachments = Bijlagen ({ $count })
erasures-item-change-history = Wijzigingsgeschiedenis
erasures-item-mail-copies = Kopieën van e-mails
erasures-item-mail-records = E-mailrecords ({ $count })
erasures-item-original-messages = Originele berichten ({ $count })
erasures-item-notifications = Meldingen ({ $count })
erasures-item-searches = Zoekopdrachten ({ $count })
erasures-item-homes = Woningen, teruggebracht tot hun plaats ({ $count })
erasures-item-home-addresses-on-tickets = Thuisadressen op tickets, teruggebracht tot hun plaats ({ $count })
erasures-item-mail-suppressions = E-mailblokkades ({ $count })
erasures-reason-content-unlinked = wat de persoon schreef blijft, ontkoppeld
erasures-reason-workspace-setting = behouden, volgens de instelling van de werkruimte
erasures-reason-suppression-hashed = het adres blijft geblokkeerd, alleen bewaard als sleutelhash
erasures-not-reached-mail-already-delivered = E-mail die al bij anderen is bezorgd
erasures-not-reached-webhook-receivers = Kopieën die een webhook al elders heeft verzonden
erasures-not-reached-downloaded-exports = Exports die al zijn gedownload
erasures-not-reached-backups = Back-ups, totdat ze verlopen

# MACHINE TRANSLATION, pending native review
## Instellingen: de groepen van het register, en regionale instellingen.
settings-group-workspace = Werkruimte
settings-group-people = Personen
settings-group-tickets = Tickets
settings-group-email = E-mail en meldingen
settings-group-portal = Portaal
settings-group-assets = Activa
settings-group-data = Gegevens en integraties
settings-group-server = Server
settings-group-account = Nosdesk-account
admin-nav-regional-title = Regionale instellingen
admin-nav-regional-description = Tijdzone, land, taal en valuta
admin-nav-team-title = Team
admin-nav-team-description = Medewerkers in deze werkruimte en hun rollen
route-title-admin-regional = Regionale instellingen
admin-regional-title = Regionale instellingen
admin-regional-description = De tijdzone, het land, de taal en de valuta van deze werkruimte.
admin-regional-heading = Regio
admin-regional-never-set = Nooit ingesteld. Dit zijn de waarden waarmee Nosdesk begon.
admin-regional-time-zone = Tijdzone
admin-regional-country = Land
admin-regional-language = Taal
admin-regional-currency = Valuta
admin-regional-not-set = Niet ingesteld
admin-regional-change = Wijzigen
admin-regional-done = Klaar
admin-regional-currency-follow = De valuta van het land
admin-regional-country-follow = Op basis van de taal
admin-regional-effect-time-zone = Een vervaldatum zonder tijd eindigt om middernacht in deze tijdzone. { $count ->
    [0] Geen open tickets hebben er een.
    [one] 1 open ticket heeft er een.
   *[other] { $count } open tickets hebben er een.
}
admin-regional-effect-sla = SLA-uren volgen hun eigen kalender: { $name }, { $zone }.
admin-regional-effect-sla-link = SLA-instellingen
admin-regional-effect-language = Gebruikt voor e-mail aan mensen die geen taal hebben gekozen, en voor nieuwe medewerkers tot ze er een kiezen.
admin-regional-effect-currency = Gebruikt voor kosten die zonder valuta zijn ingevoerd.
admin-regional-save = Opslaan
admin-regional-saved = Regionale instellingen opgeslagen
admin-regional-save-error = Regionale instellingen zijn niet opgeslagen
admin-regional-load-error = Regionale instellingen konden niet worden geladen
money-currency-pick = Valuta
money-currency-pick-hint = Deze werkruimte heeft nog geen valuta. Een beheerder kan er een instellen bij Regionale instellingen.
money-currency-needed = Kies de valuta van dit bedrag

# MACHINE TRANSLATION, pending native review
exchange-rates-about = ongeveer { $amount }
exchange-rates-about-dated = ongeveer { $amount } tegen de koersen van { $date }
exchange-rates-about-stale = ongeveer { $amount } tegen de koersen van { $date }, sindsdien niet bijgewerkt
exchange-rates-about-not-counting = { $about }, zonder { $missing } (geen koers)
admin-exchange-rates-heading = Wisselkoersen
admin-exchange-rates-source = Totalen omrekenen met
admin-exchange-rates-source-off = Geen koersen
admin-exchange-rates-source-ecb = Dagelijkse koersen van de Europese Centrale Bank
admin-exchange-rates-source-ecb-owner-only = Alleen de eigenaar van de server kan deze kiezen, omdat de hele server ze ophaalt
admin-exchange-rates-source-manual = Alleen koersen die hier zijn ingevoerd
admin-exchange-rates-effect-off = Totalen tonen elke valuta apart. Er wordt niets opgehaald.
admin-exchange-rates-effect-manual = Totalen in andere valuta tonen ook een benaderd totaal, alleen met de koersen die hier zijn ingevoerd. Er wordt niets opgehaald.
admin-exchange-rates-effect-ecb = Totalen in andere valuta tonen ook een benaderd totaal. Nosdesk haalt de openbare referentiekoersen één keer per dag op en verstuurt niets over deze werkruimte. Laatste koersen: { $date }.
admin-exchange-rates-effect-ecb-pending = Totalen in andere valuta tonen ook een benaderd totaal. Nosdesk haalt de openbare referentiekoersen één keer per dag op en verstuurt niets over deze werkruimte. De eerste keer ophalen gebeurt binnen het uur.
admin-exchange-rates-manual-heading = Hier ingevoerde koersen
admin-exchange-rates-manual-wins = Een koers die hier is ingevoerd, wordt gebruikt in plaats van de referentiekoers voor dezelfde twee valuta.
admin-exchange-rates-manual-only = Totalen worden alleen omgerekend tussen valuta die hier een koers hebben.
admin-exchange-rates-pair = 1 { $base } = { $rate } { $quote }
admin-exchange-rates-remove = Verwijderen
admin-exchange-rates-currency = Valuta
admin-exchange-rates-rate = Koers in { $quote }
admin-exchange-rates-rate-placeholder = 1.52
admin-exchange-rates-add = Koers toevoegen
admin-exchange-rates-needs-currency = Stel hierboven de valuta van de werkruimte in om koersen in te voeren.
admin-exchange-rates-saved = Wisselkoersen opgeslagen
admin-exchange-rates-rate-saved = Koers opgeslagen
admin-exchange-rates-rate-removed = Koers verwijderd
admin-exchange-rates-save-error = De wisselkoersen zijn niet opgeslagen
admin-exchange-rates-source-default = Standaard van deze server ({ $source })
admin-exchange-rates-effect-ecb-stale = Totalen in andere valuta tonen ook een benaderd totaal. Nosdesk haalt de openbare referentiekoersen één keer per dag op en verstuurt niets over deze werkruimte. Laatste koersen: { $date }, sindsdien niet bijgewerkt.
# Help: de Help-pagina, het formulier, Uw verzoeken, de antwoordmail en de lijst van de beheerder.
nav-help = Help
help-page-title = Help
help-page-description = Vind een antwoord, meld een probleem, vraag om een functie of vraag om hulp. Wat u verstuurt, ziet u hieronder met het antwoord.
help-row-docs-title = Zoeken in de documentatie
help-row-docs-description = De pagina's van deze werkruimte
help-row-guide-title = De Nosdesk-handleiding
help-row-problem-title = Probleem melden
help-row-problem-description = Er is iets kapot of het ziet er verkeerd uit
help-row-feature-title = Om een functie vragen
help-row-feature-description = Iets wat Nosdesk nog niet doet
help-row-help-title = Hulp vragen
help-row-help-description-hosted = Schrijf naar Nosdesk-support. Het antwoord komt per e-mail en op deze pagina.
help-row-help-description-self-hosted = Vraag het de mensen die deze server beheren. Het antwoord komt per e-mail en op deze pagina.
help-row-github-title = Nosdesk op GitHub
help-row-github-description = Openbare issues, waar de verzoeken voor het project staan
help-terms = Nosdesk antwoordt wanneer het kan. Er is geen beloofde reactietijd. Gegarandeerde support wordt apart verkocht.
help-terms-link = Supportabonnementen
help-account-questions = Voor uw account, abonnement of facturering, mail naar
help-requests-title = Uw verzoeken
help-requests-empty = Nog niets verstuurd. Wat u vanaf deze pagina verstuurt, verschijnt hier met het antwoord.
help-requests-error = Uw verzoeken konden niet worden geladen.
help-requests-sent = Verstuurd op { $date }
help-requests-answer-label = Beantwoord op { $date }
help-requests-searched = Gezocht naar "{ $query }"
help-requests-link = Meer hierover
help-requests-shipped-in = Uitgebracht in { $release }
help-requests-planned-for = Gepland voor { $release }
help-state-received = Ontvangen
help-state-seen = Gelezen
help-state-answered = Beantwoord
help-state-planned = Gepland
help-state-shipped = Uitgebracht
help-state-declined = Afgewezen
help-kind-problem = Probleem
help-kind-feature = Functieverzoek
help-kind-help = Hulp
feedback-form-title-problem = Probleem melden
feedback-form-title-feature = Om een functie vragen
feedback-form-title-help = Hulp vragen
feedback-form-label-problem = Wat is er gebeurd?
feedback-form-label-feature = Wat zou u willen dat Nosdesk doet?
feedback-form-label-help = Waarmee heeft u hulp nodig?
feedback-form-placeholder-problem = bv. ik probeerde een reactie op te slaan en kreeg een rode banner; stond net daarvoor op het menu voor toewijzing.
feedback-form-placeholder-feature = bv. een korte enquête sturen als een ticket wordt gesloten
feedback-form-placeholder-help = bv. antwoorden van één klant komen niet bij hun ticket aan
feedback-form-hint = Een of twee zinnen zijn genoeg.
feedback-form-context-problem-hosted = We voegen de pagina waar u vandaan kwam, de buildversie, en de laatste navigaties en API-aanroepen toe. Het gaat naar het Nosdesk-team.
feedback-form-context-problem-self-hosted = We voegen de pagina waar u vandaan kwam, de buildversie, en de laatste navigaties en API-aanroepen toe. Het blijft op deze server, waar de beheerders het kunnen lezen.
feedback-form-to-hosted = Het gaat naar het Nosdesk-team.
feedback-form-to-self-hosted = Het blijft op deze server, waar de beheerders het kunnen lezen.
feedback-form-cancel = Annuleren
feedback-form-send = Versturen
feedback-form-error = Versturen is niet gelukt. Probeer het zo opnieuw.
feedback-form-too-long = Dit is te lang om te versturen. Maak het wat korter.
feedback-answer-subject = { $from ->
    [hosted] Nosdesk heeft
   *[other] De beheerders van deze server hebben
} uw { $kind ->
    [problem] probleemmelding
    [feature] functieverzoek
   *[other] hulpvraag
} beantwoord
feedback-answer-shipped-in = Uitgebracht in { $release }.
feedback-answer-shipped = Uitgebracht.
feedback-answer-you-asked = U schreef:
feedback-answer-view = Uw verzoeken en de antwoorden: { $url }
admin-nav-bug-reports-title = Feedback
admin-nav-bug-reports-description = Probleemmeldingen, functieverzoeken en hulpvragen vanaf de Help-pagina
route-title-admin-bug-reports = Feedback
admin-bug-reports-title = Feedback
admin-bug-reports-description = Wat mensen vanaf de Help-pagina versturen, nieuwste eerst, over alle werkruimten. Beantwoord een verzoek om de status te zetten; de persoon ziet het in Uw verzoeken en krijgt het antwoord per e-mail.
admin-bug-reports-forbidden = Deze weergave is alleen beschikbaar voor platformbeheerders.
admin-bug-reports-error-load = Feedback laden mislukt
admin-bug-reports-empty-title = Hier staat nog niets
admin-bug-reports-empty-description = Probleemmeldingen, functieverzoeken en hulpvragen vanaf de Help-pagina verschijnen hier.
admin-bug-reports-anonymous = anon
admin-bug-reports-filter-label = Tonen
admin-bug-reports-filter-all = Alles
admin-bug-reports-filter-unread = Nog niet gelezen
admin-bug-reports-workspace = Werkruimte { $id }
admin-bug-reports-answered = Antwoord: { $answer }
admin-bug-reports-answer = Beantwoorden
admin-bug-reports-answer-title = Dit verzoek beantwoorden
admin-bug-reports-answer-state = Status
admin-bug-reports-answer-text = Antwoord
admin-bug-reports-answer-hint = Wie het verstuurde, ziet de status en het antwoord in Uw verzoeken en krijgt het antwoord per e-mail.
admin-bug-reports-answer-needs-state = Zet de status op beantwoord, gepland, uitgebracht of afgewezen om een antwoord te schrijven.
admin-bug-reports-answer-link = Link
admin-bug-reports-answer-release = Versie
admin-bug-reports-answer-save = Opslaan
admin-bug-reports-answer-error = Het antwoord kon niet worden opgeslagen.
admin-bug-reports-send-to-nosdesk = Naar Nosdesk sturen
admin-bug-reports-send-to-nosdesk-hint = Naar Nosdesk sturen opent een nieuwe openbare issue op GitHub met de woorden van het verzoek en uw Nosdesk-versie, verder niets. Lees het na en plaats het daarna met uw eigen account. Deze server verstuurt niets.

# MACHINE TRANSLATION, pending native review
## Inrichting: de stand van de werkruimte, als regels met label en waarde.
admin-nav-setup-title = Inrichting
nav-setup = Inrichting
ticket-list-first-turn-on-form = Zet het aanvraagformulier aan
onboarding-progress-second-factor-title = Nu uw tweede factor
onboarding-progress-second-factor-subtitle = Uw beheerdersaccount is aangemaakt. Stel een tweede factor in om aan te melden.
admin-nav-setup-description = Hoe de werkruimte is ingericht, in één oogopslag
route-title-admin-setup = Inrichting
setup-title = Inrichting
setup-load-error = De inrichting kon niet worden geladen. Probeer het zo opnieuw.
setup-switching = Komt u van een andere helpdesk?
setup-switching-link = Neem uw gegevens mee.
setup-checked = Gecontroleerd { $when }
setup-email-title = E-mail
setup-email-write-to = Klanten schrijven naar
setup-email-no-address = Nog geen adres ingesteld
setup-email-sent-from = Antwoorden worden verstuurd vanaf
setup-email-no-sender = Nog geen verzendadres, dus antwoorden wachten
setup-email-new-mail = Nieuwe verzoeken wachten in
setup-email-new-mail-triage = Triage, niet toegewezen
setup-email-new-mail-triage-team = Eigenaren en beheerders krijgen een melding. Wie er een oppakt, wijst die toe.
setup-email-new-mail-triage-solo = U krijgt van elk verzoek een melding.
setup-email-route-link = Verzoeken automatisch verdelen
setup-email-new-requests = Nieuwe verzoeken
setup-email-new-mail-rules = Verdeeld door { $count ->
    [one] een regel
   *[other] { $count } regels
}. Wat ze niet toewijzen, wacht in Triage.
setup-email-rule-failed = { $rule } kon { $count ->
    [one] een verzoek
   *[other] { $count } verzoeken
} in de afgelopen week niet toewijzen: { $reason }
setup-email-rule-failed-no-team-member = niemand in het team kan tickets behandelen.
setup-email-rule-failed-ineligible = de genoemde persoon kan geen tickets toegewezen krijgen.
setup-email-rule-failed-other = de regelactiviteit vermeldt waarom.
setup-email-rule-trying-out = { $rule } wordt uitgeprobeerd: de regel legt vast wat hij zou doen en wijst niets toe.
setup-email-routing-undo = Zet een regel uit en nieuwe verzoeken wachten weer in Triage.
setup-email-nothing-yet = Er is nog niets binnengekomen.
setup-email-not-set-up = Er kan nog geen e-mail binnenkomen.
setup-email-last-message = Laatste bericht { $when }.
setup-email-last-reply = Laatste antwoord verstuurd { $when }.
setup-notifications-title = Meldingen
setup-notifications-new-requests = Nieuwe verzoeken bereiken eigenaren en beheerders
setup-notifications-by-push = op hun telefoon
setup-notifications-by-email = per e-mail
setup-notifications-by-in-app = in Nosdesk
setup-notifications-nobody = Niemand krijgt een melding
setup-app-title = Mobiele app
setup-app-in-use = In gebruik op deze telefoon
setup-app-none = Op geen enkele telefoon geïnstalleerd
setup-app-installed = Geïnstalleerd op { $phones }
setup-app-iphone = een iPhone
setup-app-android = een Android-telefoon
setup-team-title = Team
setup-team-only = Alleen { $name }
setup-team-staff = { $count ->
    [one] 1 medewerker
   *[other] { $count } medewerkers
}
setup-team-with-invites = { $team }, { $count ->
    [one] 1 uitnodiging wacht
   *[other] { $count } uitnodigingen wachten
} sinds { $since }
setup-regional-title = Regio
setup-regional-never-set = { $values }. Nooit bevestigd
setup-features-title = Functies
setup-features-sla-on = SLA-tijdmeting aan
setup-features-sla-off = SLA-tijdmeting uit
setup-features-all-shown = Alle functies zichtbaar, { $sla }
setup-features-tucked = { $names } weggezet, { $sla }
setup-feature-projects = Projecten
setup-feature-assets = Activa
setup-feature-docs = Documentatie
setup-feature-sizes = Groottes
setup-feature-recurrence = Terugkerende tickets
setup-feature-costs = Kosten
setup-form-title = Aanvraagformulier
setup-form-off = Openbaar formulier uit
setup-form-on = Aan, open voor iedereen met de link
setup-form-on-confirmed = Aan, afzenders bevestigen eerst hun adres
setup-sign-in-title = Aanmelden bij het portaal
setup-sign-in-email-link = Link per e-mail
setup-sign-in-with = Link per e-mail en { $providers }
setup-imports-title = Neem uw gegevens mee
setup-imports-none = Niets geïmporteerd
setup-imports-done = { $count ->
    [one] 1 import
   *[other] { $count } imports
}, de laatste op { $last }

## Setup flow

route-title-setup-flow = Nosdesk instellen
setup-flow-back = Terug
setup-flow-skip = Instellen overslaan
setup-flow-continue = Doorgaan
setup-flow-later = Later instellen in Instellingen
setup-flow-start = Aan de slag met Nosdesk
setup-flow-done = Klaar
setup-flow-copy = Kopiëren
setup-flow-copied = Gekopieerd
setup-flow-save-failed = Dat is niet opgeslagen. Probeer het opnieuw, of stel het later in bij Instellingen.

setup-flow-language-title = Taal en tijd
setup-flow-language-body = Nosdesk toont datums, deadlines en herinneringen in jouw tijdzone en jouw taal.

setup-flow-look-title = Kies een weergave
setup-flow-look-body = Volg je apparaat, of kies licht of donker. Meer thema's en de tekstgrootte vind je in Instellingen.

setup-flow-notifications-title = Hoor het als er een verzoek binnenkomt
setup-flow-notifications-body = Laat deze browser je waarschuwen als er een verzoek binnenkomt of iemand je nodig heeft, ook als Nosdesk niet het tabblad is waar je bent.
setup-flow-notifications-pending = Zet meldingen aan zodat een nieuw verzoek je bereikt
setup-flow-notifications-title-agent = Hoor het als iemand je nodig heeft
setup-flow-notifications-body-agent = Laat deze browser je waarschuwen als er een ticket aan je wordt toegewezen of iemand je nodig heeft, ook als Nosdesk niet het tabblad is waar je bent.
setup-flow-notifications-pending-agent = Zet meldingen aan zodat je tickets je bereiken
setup-flow-notifications-allow = Meldingen toestaan
setup-flow-notifications-on = Meldingen staan aan in deze browser.
setup-flow-notifications-blocked = Deze browser blokkeert de meldingen van Nosdesk. Je kunt ze toestaan in de site-instellingen van de browser.
setup-flow-notifications-anyway = De bel en e-mail bereiken je hoe dan ook. Wat je onderbreekt, en waarvoor, kies je in Instellingen.

setup-flow-phone-title = Nosdesk op je telefoon
setup-flow-phone-body = Beantwoord verzoeken, voeg foto's van een klus toe en krijg meldingen onderweg.
setup-flow-phone-pending = Zet de app op je telefoon
setup-flow-phone-app-store = App Store
setup-flow-phone-play-store = Google Play
setup-flow-phone-qr-alt = QR-code voor { $store }
setup-flow-phone-server = Serveradres
setup-flow-phone-server-note = Typ dit in de app als die vraagt bij welke Nosdesk je wilt inloggen.

setup-flow-requests-title = Waar verzoeken binnenkomen
setup-flow-requests-body = Klanten mailen naar dit adres en elk bericht wordt een ticket. Probeer het: stuur jezelf er een.
setup-flow-requests-pending = Stuur jezelf een eerste ticket
setup-flow-requests-pending-no-address = Kies waar klanten je mailen
setup-flow-requests-body-no-address = Klanten mailen naar je supportadres en elk bericht wordt een ticket. Koppel een mailbox of stuur er een door, en de verzoeken komen binnen.
setup-flow-requests-address = Je supportadres
setup-flow-requests-send-yourself = Stuur jezelf een ticket
setup-flow-requests-send-yourself-note = Je mailprogramma opent. Je bericht komt binnen als een ticket van jou.
setup-flow-requests-no-address = Er ontvangt nog geen adres mail. Je kunt op elk moment een mailbox koppelen of doorsturen vanuit Inrichting.
setup-flow-requests-form-on = Mensen kunnen het ook via je aanvraagformulier vragen, dat aan staat.
setup-flow-requests-form-off = Een aanvraagformulier dat mensen zonder account kunnen invullen, staat klaar wanneer je wilt. Het staat nu uit.
setup-flow-requests-write = Een verzoek dat op een andere manier binnenkomt, telefonisch of persoonlijk, schrijf je zelf als ticket.

setup-flow-team-title = Je team
setup-flow-team-body = Nodig de mensen uit die samen met jou verzoeken beantwoorden. Ze krijgen een e-mail om hun wachtwoord in te stellen.
setup-flow-team-pending = Nodig je team uit
setup-flow-team-name = Naam
setup-flow-team-email = E-mail
setup-flow-team-invite = Uitnodiging sturen
setup-flow-team-invited = { $name } ({ $email }) uitgenodigd
setup-flow-team-failed = De uitnodiging is niet verstuurd.
setup-flow-team-note = Iedereen die je hier uitnodigt, komt bij het team. Rollen en groepen pas je aan bij Personen.

setup-flow-bring-data-title = Kom je ergens anders vandaan?
setup-flow-bring-data-body = Neem je mensen, apparaten en geschiedenis mee, nu of wanneer je er klaar voor bent.
setup-flow-bring-data-sheet = Een spreadsheet
setup-flow-bring-data-sheet-note = Mensen, assets of tickets uit een CSV- of Excelbestand
setup-flow-bring-data-entra = Microsoft Entra ID
setup-flow-bring-data-entra-note = Gebruikers, groepen en apparaten uit je Microsoft-tenant
setup-flow-bring-data-nosdesk = Een andere Nosdesk
setup-flow-bring-data-nosdesk-note = Een hele werkruimte, uit de export
setup-flow-bring-data-fresh = Ik begin opnieuw

setup-flow-areas-title = Je helpdesk
setup-flow-areas-body = Dit zit erin. Alles blijft in de zijbalk staan, zodat het er is wanneer je het nodig hebt.
setup-flow-areas-body-set-up = Je team heeft deze werkruimte al ingericht. Dit zit erin, en alles blijft in de zijbalk staan voor als je het nodig hebt.
setup-flow-areas-home = Je dag: wat op je wacht, wat moet en wat nieuw is
setup-flow-areas-tickets = Elk verzoek, via e-mail, het formulier of zelf geschreven
setup-flow-areas-projects = Grotere klussen, opgedeeld in tickets
setup-flow-areas-assets = Apparaten en uitrusting, wie ze heeft en waar
setup-flow-areas-people = Je klanten en je team
setup-flow-areas-docs = Handleidingen voor je team en antwoorden voor je klanten

settings-finish-setting-up = Instellen afronden
settings-finish-see-setup = Alles bekijken in Inrichting
## Home als welkom: een werkruimte die nog nooit een ticket heeft gehad.
home-welcome-tickets = Tickets
home-welcome-send-title = Stuur uzelf het eerste ticket
home-welcome-send-body = Mail { $address } vanaf uw eigen adres. Het komt hier binnen als het eerste ticket van de werkruimte, gevraagd door u.
home-welcome-send-body-no-reply = Mail { $address } vanaf uw eigen adres. Het komt hier binnen als het eerste ticket van de werkruimte, gevraagd door u. Antwoorden aan klanten blijven in Nosdesk tot uitgaande mail is ingesteld.
home-welcome-send-action = { $address } mailen
home-welcome-copy-address = Adres kopiëren
home-welcome-copy-link = Link kopiëren
home-welcome-copied = Gekopieerd
home-welcome-write-instead = Het ticket liever hier schrijven
home-welcome-send-instead = Het liever per e-mail sturen
home-welcome-set-up-sending = Uitgaande mail instellen
home-welcome-write-body-admin = Deze werkruimte heeft nog geen mailbox, dus het eerste ticket schrijft u hier. Zodra er een mailbox is gekoppeld, komt mail naar die mailbox binnen als tickets.
home-welcome-write-body = Leg een verzoek vast dat u op een andere manier bereikte, telefonisch of persoonlijk.
home-welcome-title-placeholder = Wat heeft iemand nodig?
home-welcome-write-opens = Opent op een eigen pagina, gevraagd door
home-welcome-create = Ticket aanmaken
home-welcome-untitled = Ticket zonder titel
home-welcome-arrived = Ticket #{ $number } is binnen
home-welcome-arrived-reply = Open het om te antwoorden. Een antwoord aan een klant gaat per e-mail naar die klant; een interne notitie blijft in Nosdesk.
home-welcome-arrived-reply-inside = Open het om te antwoorden. Tot uitgaande mail is ingesteld, blijven antwoorden in Nosdesk.
home-welcome-ways = Hoe een ticket binnenkomt
home-welcome-way-email = Per e-mail naar
home-welcome-way-email-none = Nog geen adres
home-welcome-email-none = Nosdesk leest nog geen mailbox voor deze werkruimte.
home-welcome-email-waiting = Ontvangt.
home-welcome-connect-mailbox = Een mailbox koppelen
home-welcome-own-address = Een adres op uw eigen domein gebruiken
home-welcome-way-form = Via het aanvraagformulier op
home-welcome-form-open = Open voor iedereen met de link.
home-welcome-form-closed = Gesloten. Niemand kan er een verzoek mee sturen.
home-welcome-form-open-action = Het formulier openen
home-welcome-form-close = Het formulier sluiten
home-welcome-form-error = Het aanvraagformulier is niet gewijzigd
home-welcome-way-import = Uit een spreadsheet
home-welcome-way-import-what = Tickets, personen en assets uit een .csv- of .xlsx-bestand
home-welcome-way-import-quiet = Stil binnengehaald. Niemand krijgt een e-mail.
home-welcome-bring-tickets = Tickets binnenhalen
home-welcome-ticket-error = Het ticket is niet aangemaakt
home-welcome-project-error = Het project is niet aangemaakt
home-welcome-page-error = De pagina is niet aangemaakt
home-welcome-asset-error = De asset is niet aangemaakt
home-welcome-area-projects = Projecten
home-welcome-area-projects-holds = Tickets gebundeld rond één doel, als lijst, bord of tijdlijn.
home-welcome-area-projects-act = Een project starten
home-welcome-area-projects-label = Projectnaam
home-welcome-area-projects-finish = Project starten
home-welcome-area-assets = Assets
home-welcome-area-assets-holds = Laptops, telefoons en apparatuur, elk met wie het in gebruik heeft en de tickets erover.
home-welcome-area-assets-act = Een asset toevoegen
home-welcome-area-assets-bring = Assets binnenhalen uit een spreadsheet
home-welcome-area-people = Personen
home-welcome-area-people-holds = Het team dat tickets beantwoordt, en de mensen die iets vragen.
home-welcome-area-people-act = Een teamlid toevoegen
home-welcome-area-people-bring = Personen binnenhalen uit een spreadsheet of een directory
home-welcome-area-docs = Documentatie
home-welcome-area-docs-holds = Pagina's die uw team eenmaal schrijft en vanuit tickets koppelt.
home-welcome-area-docs-act = Een pagina schrijven
home-welcome-area-docs-label = Paginatitel
home-welcome-area-docs-finish = Pagina starten
home-welcome-area-docs-bring = Pagina's binnenhalen uit Confluence, BookStack, Notion of Obsidian

## Settings search: one search over personal and workspace settings, down to
## single rows (frontend/src/components/settings/search/settingsIndex.ts).
## A `-words` message is a comma-separated list of extra search words in this
## language; it is never shown.

settings-search-placeholder = Instellingen zoeken
settings-search-results-label = Gevonden instellingen
settings-search-count = { $count ->
    [0] Geen instellingen gevonden
    [one] 1 instelling gevonden
   *[other] { $count } instellingen gevonden
}
settings-search-none = Geen instellingen gevonden voor ‘{ $query }’.
settings-search-everything = Overal zoeken naar ‘{ $query }’
settings-search-ask = Erom vragen, of hulp krijgen

settings-find-profile-details = Naam en foto
settings-find-profile-emails = E-mailadressen
settings-find-time-zone = Tijdzone
settings-find-display-currency = Valuta voor totalen
settings-find-notification-channels = Hoe u een melding krijgt
settings-find-two-factor = Tweefactorauthenticatie
settings-find-sign-in-methods = Aanmeldmethoden
settings-find-setup-email = Waar verzoeken binnenkomen
settings-find-setup-notifications = Wie over nieuwe verzoeken hoort
settings-find-branding-app-name = Naam en kleur
settings-find-guest-request-form = Verzoekformulier
settings-find-guest-org-domains = E-maildomeinen van de organisatie

settings-find-profile-details-words = naam, voornaam, profielfoto, avatar
settings-find-profile-pronouns-words = voornaamwoorden, voornaamwoord
settings-find-profile-signature-words = handtekening, ondertekening
settings-find-profile-emails-words = e-mailadres, mail, tweede adres
settings-find-appearance-theme-words = thema, donkere modus, lichte modus, kleuren
settings-find-appearance-text-size-words = tekstgrootte, lettergrootte, groter, leesbaarheid
settings-find-appearance-color-blind-words = kleurenblind, kleurenblindheid, toegankelijkheid, contrast
settings-find-language-language-words = taal, Nederlands, Engels, Frans
settings-find-language-time-zone-words = tijdzone, lokale tijd, klok
settings-find-language-currency-words = valuta, munteenheid, euro, totalen
settings-find-notifications-channels-words = meldingen, notificaties, waarschuwingen, frequentie, samenvatting
settings-find-notifications-interruptions-words = onderbrekingen, niet storen, pop-ups, banners
settings-find-security-password-words = wachtwoord, wachtwoord wijzigen, vergeten
settings-find-security-two-factor-words = tweestaps, 2FA, authenticator-app, code
settings-find-security-passkeys-words = toegangssleutel, vingerafdruk, biometrie, beveiligingssleutel
settings-find-security-sign-in-methods-words = aanmelden, inloggen, gekoppelde accounts, eenmalige aanmelding
settings-find-security-sessions-words = sessies, apparaten, overal afmelden
settings-find-setup-email-words = supportadres, doorsturen, mailbox, e-mail
settings-find-setup-notifications-words = nieuwe verzoeken, nieuwe tickets, wie hoort het
settings-find-regional-time-zone-words = tijdzone, werktijden, deadlines
settings-find-regional-country-words = land, regio, locatie
settings-find-regional-language-words = taal, standaardtaal
settings-find-regional-currency-words = valuta, munteenheid, kosten, prijzen
settings-find-regional-exchange-rates-words = wisselkoersen, omrekenen, ECB
settings-find-branding-app-name-words = bedrijfsnaam, hoofdkleur, merk
settings-find-branding-logo-words = logo, afbeelding, merk
settings-find-branding-favicon-words = tabbladpictogram, pictogram
settings-find-guest-request-form-words = formulier, webformulier, verzoek indienen, gasten
settings-find-guest-public-docs-words = openbare documentatie, kennisbank, helpcentrum, FAQ
settings-find-guest-org-domains-words = domeinen, bedrijfsdomein, organisatie
settings-find-notification-push-detail-words = voorbeeld, vergrendelscherm, inhoud verbergen, privé
settings-find-system-export-words = exporteren, downloaden, back-up, mijn gegevens

# Settings search: titles for rows found by name, topics and the reasons
# a related result is offered. `-words` messages are never shown.
settings-search-group-matches = Overeenkomsten
settings-search-group-related = Verwant
settings-find-regional-defaults = Regio van de werkruimte
settings-find-user-fields-schema = Eigen velden voor personen
settings-find-workflow-states = Ticketstatussen
settings-find-channels-email-status = Status van de mailbox
settings-find-notification-defaults-ticket = Ticketmeldingen voor iedereen
settings-find-requester-sso-provider = Aanmeldprovider voor aanvragers
settings-find-teams-entra = Entra-app voor Teams
settings-find-teams-enable = De Teams-app inschakelen
settings-find-teams-package = Pakket van de Teams-app
settings-find-asset-kinds-list = Soorten assets
settings-find-asset-currency = Valuta voor assetkosten
settings-find-places-workspace = Plaatsen in deze werkruimte
settings-find-places-server = Kaarten op deze server
settings-find-plugins-browse = Het pluginregister doorzoeken
settings-find-auth-providers-list = Aanmeldproviders
settings-find-unrouted-count = Niet-gerouteerde berichten deze week
settings-find-bug-reports-filter = Meldingen per status
settings-topic-email-words = e-mailadres, mailserver, post
settings-topic-alerts-words = melding, waarschuwing, herinnering, notificatie
settings-topic-assignment-words = toewijzing, toewijzen, routering
settings-topic-people-words = personen, gebruikers, medewerkers, aanvragers
settings-topic-security-words = beveiliging, wachtwoord, aanmelden
settings-topic-branding-words = huisstijl, kleur, uiterlijk
settings-topic-mobile-words = telefoon, mobiel, smartphone
settings-topic-integrations-words = integratie, koppeling, koppelen
settings-topic-hours-words = openingstijden, werktijden, tijdzone, feestdagen
settings-topic-reason-api-keys = Sleutels voor scripts en andere systemen
settings-topic-reason-assigned-notification = Melding als een ticket aan u wordt toegewezen
settings-topic-reason-audit = Wie wat heeft gewijzigd
settings-topic-reason-auto-replies = Automatische antwoorden per e-mail
settings-topic-reason-directory = Personen uit uw directory
settings-topic-reason-email-domains = Koppelt personen aan hun e-maildomein
settings-topic-reason-email-notifications = Meldingen per e-mail
settings-topic-reason-erasure = De gegevens van een persoon wissen
settings-topic-reason-groups = Groepen waaraan tickets worden toegewezen
settings-topic-reason-import = Gegevens uit andere tools halen
settings-topic-reason-inbound = Inkomende e-mail
settings-topic-reason-interruptions = Pop-ups en bureaubladmeldingen
settings-topic-reason-lock-screen = Wat het vergrendelscherm toont
settings-topic-reason-new-requests = Wie hoort over nieuwe aanvragen
settings-topic-reason-notices = Banners die aanvragers waarschuwen voor een storing
settings-topic-reason-notification-defaults = Standaard voor iedereen in de werkruimte
settings-topic-reason-outbound = Uitgaande e-mail
settings-topic-reason-own-addresses = Uw eigen e-mailadressen
settings-topic-reason-phishing = Anti-phishingregel in e-mails
settings-topic-reason-plugins = Functies toevoegen met plugins
settings-topic-reason-push-relay = Push naar telefoons gaat via de Cloud-relay
settings-topic-reason-push-to-phone = Push naar uw telefoon
settings-topic-reason-requester-sign-in = Hoe aanvragers zich aanmelden
settings-topic-reason-rules-assign = Regels kunnen tickets toewijzen en routeren
settings-topic-reason-server-sign-in = Aanmelden voor de hele server
settings-topic-reason-sessions = Waar u bent aangemeld
settings-topic-reason-signature = Toegevoegd aan uw e-mailantwoorden
settings-topic-reason-signed-in-phones = Telefoons waarop u bent aangemeld
settings-topic-reason-sla-group = SLA-beleid kan op de groep van de toegewezene filteren
settings-topic-reason-sla-warnings = Waarschuwt voor en na een gemiste SLA
settings-topic-reason-starter-rules = Kant-en-klare regels om mee te beginnen
settings-topic-reason-team = Uw team en aanvragers
settings-topic-reason-teams = Nosdesk in Microsoft Teams
settings-topic-reason-triage = Melding als niemand aan een aanvraag is toegewezen
settings-topic-reason-user-fields = Velden bij elke persoon
settings-topic-reason-webhooks = Gebeurtenissen naar andere systemen sturen
settings-topic-reason-widget = De hulpwidget op uw website
settings-topic-reason-working-hours = Werktijden voor SLA-tijden
settings-topic-reason-workspace-brand = Hoe de werkruimte er voor iedereen uitziet
settings-topic-reason-workspace-time-zone = De tijdzone van de werkruimte
settings-topic-reason-your-notifications = Waarover u een melding krijgt, en hoe
settings-topic-reason-your-sign-in = Hoe u zich aanmeldt
settings-topic-reason-your-theme = Hoe Nosdesk er voor u uitziet
settings-topic-reason-your-time-zone = Uw eigen tijdzone

# Settings home: one place for the person's own settings and the workspace's.
user-menu-settings = Instellingen
settings-group-you = U
settings-area-workspace = Werkruimte
settings-home-subtitle = Uw eigen instellingen, op één plek.
settings-home-subtitle-admin = Uw eigen instellingen en die van de werkruimte, op één plek.
settings-home-you-summary = Profiel, weergave, taal, meldingen, beveiliging
