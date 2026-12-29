## Catalogue Fluent fr-FR (français métropolitain).
##
## DRAFT — Première traduction non révisée. Les locuteurs natifs
## sont invités à proposer des corrections via une PR; les
## changements sont des modifications de ce fichier uniquement,
## aucun code à toucher.
##
## Convention: tutoiement non utilisé. L'interface s'adresse aux
## utilisateurs à la deuxième personne du pluriel ("vous") comme
## il est d'usage dans les applications professionnelles
## francophones.

# Generic
greeting = Bonjour, { $name }.
unread-count = { $count ->
    [0] Aucun nouveau message.
    [one] Un nouveau message.
   *[other] { $count } nouveaux messages.
}

# Transactional email subjects.
password-reset-subject = Réinitialiser votre mot de passe { $app }
invitation-subject = Vous avez été invité à rejoindre { $app } - Créez votre compte
# Invitation email body.
invitation-title = Bienvenue sur { $app } !
invitation-greeting = Bonjour <strong>{ $name }</strong>,
invitation-intro = Vous avez été invité à rejoindre <strong>{ $app }</strong> par <strong>{ $by }</strong>.
# MACHINE TRANSLATION, pending native review
email-greeting-anonymous = Bonjour,
invitation-intro-anonymous = Vous avez été invité à rejoindre <strong>{ $app }</strong>.
invitation-body-text-anonymous =
    Bonjour,

    Vous avez été invité à rejoindre { $app }.

    Pour finaliser la création de votre compte et choisir votre mot de passe, ouvrez ce lien dans votre navigateur :

    { $link }

    À savoir :
      - Cette invitation expirera dans 7 jours.
      - Vous choisirez un mot de passe pendant la configuration.
      - Choisissez un mot de passe robuste d'au moins 8 caractères.
      - Si vous n'attendiez pas cette invitation, vous pouvez ignorer cet e-mail.
password-reset-body-text-anonymous =
    Bonjour,

    Nous avons reçu une demande de réinitialisation du mot de passe de votre compte { $app }. Si vous n'êtes pas à l'origine de cette demande, vous pouvez ignorer cet e-mail.

    Pour réinitialiser votre mot de passe, ouvrez ce lien dans votre navigateur :

    { $link }

    Notes de sécurité :
      - Ce lien expirera dans 1 heure.
      - Ce lien ne peut être utilisé qu'une seule fois.
      - Ne partagez jamais ce lien avec personne.
      - Si vous n'avez pas demandé cette réinitialisation, sécurisez votre compte.

    Pour toute question, contactez votre administrateur système.
invitation-action-prompt = Pour finaliser la création de votre compte et choisir votre mot de passe, cliquez sur le bouton ci-dessous :
invitation-cta-label = Configurer mon compte
invitation-notice-expiry = Ce lien d'invitation expirera dans <strong>7 jours</strong>
invitation-notice-create-password = Vous devrez choisir un mot de passe pendant la configuration
invitation-notice-strong-password = Choisissez un mot de passe robuste d'au moins 8 caractères
invitation-notice-unexpected = Si vous n'attendiez pas cette invitation, vous pouvez ignorer cet e-mail
invitation-footer = Pour toute question, contactez votre administrateur système.
invitation-body-text =
    Bonjour { $name },

    Vous avez été invité à rejoindre { $app } par { $by }.

    Pour finaliser la création de votre compte et choisir votre mot de passe, ouvrez ce lien dans votre navigateur :

    { $link }

    À savoir :
      - Cette invitation expirera dans 7 jours.
      - Vous choisirez un mot de passe pendant la configuration.
      - Choisissez un mot de passe robuste d'au moins 8 caractères.
      - Si vous n'attendiez pas cette invitation, vous pouvez ignorer cet e-mail.

    -- { $app }

# Connexion sans mot de passe au portail client (traduction automatique, en attente de relecture).
route-title-verify-email = Confirmer l’e-mail
verify-email-working = Confirmation de votre adresse…
verify-email-success-title = Adresse confirmée
verify-email-success-body = Cette adresse est désormais confirmée sur votre compte.
verify-email-success-body-address = { $address } est désormais confirmée sur votre compte.
verify-email-failed-title = Impossible de confirmer cette adresse
verify-email-failed-body = Ce lien de confirmation est invalide ou a expiré.
verify-email-failed-hint = Les liens de confirmation expirent après 24 heures et ne servent qu’une fois. Vous pouvez en envoyer un nouveau depuis votre profil.
verify-email-missing-token = Ce lien ne contient pas de code de confirmation.
verify-email-continue = Continuer
# MACHINE TRANSLATION, pending native review
verify-email-confirm-title = Confirmer cette adresse
verify-email-confirm-body = Appuyez sur le bouton pour confirmer cette adresse sur votre compte.
verify-email-confirm-button = Confirmer l'adresse
settings-emails-resend = Renvoyer la confirmation
settings-emails-resend-sending = Envoi…
settings-emails-resend-sent = Confirmation envoyée
settings-emails-resend-error = Impossible d’envoyer l’e-mail de confirmation.

email-verify-subject = Confirmez votre adresse e-mail pour { $app }
email-verify-title = Confirmez votre adresse e-mail
email-verify-greeting = Bonjour <strong>{ $name }</strong>,
email-verify-intro = Utilisez le bouton ci-dessous pour confirmer <strong>{ $address }</strong> afin de l'utiliser avec votre compte <strong>{ $app }</strong>.
email-verify-cta-label = Confirmer cette adresse
email-verify-notice-expiry = Ce lien expire dans <strong>24 heures</strong> et ne peut être utilisé qu'une fois
email-verify-notice-unexpected = Si vous n'avez pas ajouté cette adresse, vous pouvez ignorer cet e-mail
email-verify-body-text =
    Bonjour { $name },

    Utilisez ce lien pour confirmer { $address } afin de l'utiliser avec votre compte :

    { $link }

    À savoir :
      - Ce lien expire dans 24 heures et ne peut être utilisé qu'une fois.
      - Si vous n'avez pas ajouté cette adresse, vous pouvez ignorer cet e-mail.

    -- { $app }

portal-magic-link-subject = Connectez-vous à l'assistance { $app }
portal-magic-link-title = Connectez-vous à { $app }
portal-magic-link-greeting = Bonjour <strong>{ $name }</strong>,
portal-magic-link-intro = Utilisez le bouton ci-dessous pour vous connecter au portail d'assistance <strong>{ $app }</strong> et consulter vos tickets.
portal-magic-link-cta-label = Se connecter
portal-magic-link-notice-expiry = Ce lien et ce code expirent dans <strong>20 minutes</strong> et ne fonctionnent qu'une fois
portal-magic-link-code = Ou saisissez ce code sur la page de connexion : <strong>{ $code }</strong>
portal-magic-link-code-text = Ou saisissez ce code sur la page de connexion : { $code }
portal-magic-link-notice-unexpected = Si vous n'êtes pas à l'origine de cette demande, vous pouvez ignorer cet e-mail
portal-magic-link-body-text =
    Bonjour { $name },

    Utilisez ce lien pour vous connecter au portail d'assistance { $app } et consulter vos tickets :

    { $link }

    À savoir :
      - Ce lien de connexion expire dans 20 minutes et ne peut être utilisé qu'une seule fois.
      - Si vous n'êtes pas à l'origine de cette demande, vous pouvez ignorer cet e-mail.

    -- { $app }

# Notification email subjects.
notif-ticket-assigned = [{ $app }] Ticket assigné : { $title }
notif-ticket-status-changed = [{ $app }] Statut modifié : { $title }
notif-comment-added = [{ $app }] Nouveau commentaire : { $title }
notif-mentioned = [{ $app }] { $actor } vous a mentionné
notif-ticket-referenced = [{ $app }] { $actor } a mentionné votre ticket
# MACHINE TRANSLATION, pending native review
notif-ticket-created-requester = [{ $app }] Nous avons bien reçu votre demande n° { $number }
notif-ticket-redacted = [{ $app }] Mise à jour de la demande n° { $number }
notif-redacted-body = La demande n° { $number } a été mise à jour.
notif-doc-page-updated = [{ $app }] Page mise à jour : { $title }
notif-asset-low-stock = [{ $app }] Low stock: { $title }
# MACHINE TRANSLATION, pending native review
notif-sla-breached = [{ $app }] SLA dépassé : { $title }
notif-loan-due-soon = [{ $app }] Prêt bientôt à rendre : { $title }
notif-loan-overdue = [{ $app }] Prêt en retard : { $title }
# Notification email body.
notif-body-fallback = Vous avez une nouvelle notification.
notif-from-row = <strong>De :</strong> { $actor }
notif-cta-view-in = Ouvrir dans { $app }
# Resolved-request question (machine, pending native review)
notif-feedback-question = C'est réglé ?
notif-feedback-fixed = Oui, c'est réglé
notif-feedback-not-fixed = Non, j'ai encore besoin d'aide
participant-added-subject = [{ $app }] { $adder } vous a ajouté à une demande : { $title }
participant-added-title = Vous avez été ajouté à une demande
participant-added-body = { $adder } vous a ajouté à la demande n° { $id } : { $title }.
participant-added-replies = Vous recevrez les réponses de l'équipe par e-mail et pourrez y répondre.
participant-added-cta = Voir la demande
# MACHINE TRANSLATION, pending native review
participant-added-subject-redacted = [{ $app }] Vous avez été ajouté à la demande n° { $id }
participant-added-body-redacted = Vous avez été ajouté à la demande n° { $id }.
notif-footer-preferences = Vous recevez cet e-mail en raison de vos préférences de notification.
# Notification digest (machine, pending native review)
notif-digest-subject = [{ $app }] { $count ->
    [one] { $count } nouvelle notification
   *[other] { $count } nouvelles notifications
}
notif-digest-intro = { $count ->
    [one] Vous avez { $count } nouvelle notification dans { $app } :
   *[other] Vous avez { $count } nouvelles notifications dans { $app } :
}
notif-digest-view = Les consulter : { $url }
notif-body-text =
    { $title }

    { $body }

    De : { $actor }

    { $cta_label } : { $cta }

    -- Vous recevez cet e-mail en raison de vos préférences de notification dans { $app }.

notif-body-text-no-actor =
    { $title }

    { $body }

    { $cta_label } : { $cta }

    -- Vous recevez cet e-mail en raison de vos préférences de notification dans { $app }.

# Login + MFA challenge view.
login-subtitle = Connectez-vous à votre compte
# Titre et hero d'authentification (machine, à relire par un locuteur natif).
login-title = Bon retour
auth-hero-pill = Auto-hébergé
# Écran natif « choisir votre serveur » (machine, à relire par un locuteur natif).
connect-title = Se connecter à Nosdesk
connect-subtitle = Choisissez le serveur de connexion.
connect-hero-title = Votre assistance, partout
connect-hero-subtitle = Connectez l'application à Nosdesk Cloud ou à votre propre instance auto-hébergée.
connect-cloud = Nosdesk Cloud
connect-self-hosted = Utiliser un serveur auto-hébergé
connect-server-label = Adresse du serveur
connect-server-placeholder = aide.votreentreprise.com
connect-submit = Se connecter
connect-back = Retour
connect-no-account = Il vous faut un espace de travail Nosdesk pour vous connecter. En savoir plus sur nosdesk.com.
connect-switch-server = Changer de serveur
# MACHINE TRANSLATION, pending native review
connect-update-app = Mettre à jour l'application
login-email-label = E-mail
login-email-placeholder = Saisissez votre e-mail
login-password-label = Mot de passe
login-password-placeholder = Saisissez votre mot de passe
login-password-show = Afficher le mot de passe
login-password-hide = Masquer le mot de passe
login-forgot-password = Mot de passe oublié ?
login-submit = Se connecter
login-submitting = Connexion...
login-passkey-cta = Se connecter avec une clé d'accès
login-passkey-authenticating = Authentification...
login-microsoft-cta = Se connecter avec Microsoft Entra
login-microsoft-connecting = Connexion...
login-microsoft-logout-title = Se déconnecter du compte Microsoft
login-oidc-cta = Se connecter avec { $provider }
login-oidc-logout-title = Se déconnecter du compte { $provider }
login-oidc-connecting = Connexion...
login-divider-or = ou
# MACHINE TRANSLATION, pending native review
login-error-no-seat = Ce compte n'a pas encore accès à un espace de travail. Demandez à votre administrateur de vous accorder l'accès, puis reconnectez-vous.
login-error-no-email = Votre fournisseur d'identité n'a pas communiqué d'adresse e-mail pour ce compte. Demandez à votre administrateur de vérifier la configuration de connexion.
login-error-email-unverified = Votre fournisseur d'identité n'a pas vérifié votre adresse e-mail, elle ne peut donc pas être utilisée pour se connecter ici. Vérifiez-la auprès du fournisseur, puis réessayez.
login-error-generic = Échec de la connexion. Veuillez réessayer.
login-error-state-expired = Votre connexion a pris trop de temps. Veuillez vous reconnecter.
login-error-provider-denied = La connexion a été annulée.
login-error-signin-failed = La connexion n'a pas pu aboutir. Veuillez réessayer.
# (machine, à relire par un locuteur natif)
login-error-provider-mfa = La connexion du personnel exige l'authentification multifacteur auprès de votre fournisseur d'identité. Configurez-la chez ce fournisseur ou contactez votre administrateur.
login-mfa-title = Authentification à deux facteurs
login-mfa-subtitle = Veuillez saisir votre code d'authentification
login-mfa-code-label = Code d'authentification
login-mfa-code-help = Saisissez le code à 6 chiffres de votre application d'authentification ou un code de secours à 8 caractères
login-mfa-back = Retour
login-mfa-verify = Vérifier et se connecter
login-mfa-verifying = Vérification...
login-passkey-mfa-verified = Mot de passe vérifié pour { $email }
login-passkey-mfa-verify-cta = Vérifier avec une clé d'accès
login-passkey-mfa-use-recovery = Utiliser un code de secours
login-passkey-mfa-back-to-login = Retour à la connexion
login-recovery-code-label = Code de secours
login-recovery-code-placeholder = Saisissez le code de secours
login-recovery-code-help = Saisissez l'un des codes de secours à 8 caractères enregistrés lors de la configuration

# Forgot-password modal.
forgot-password-title = Réinitialiser votre mot de passe
forgot-password-close-modal = Fermer la fenêtre
forgot-password-intro = Saisissez votre adresse e-mail et nous vous enverrons un lien pour réinitialiser votre mot de passe.
forgot-password-email-label = Adresse e-mail
forgot-password-email-placeholder = vous@exemple.com
forgot-password-cancel = Annuler
forgot-password-submit = Envoyer le lien
forgot-password-submitting = Envoi...
forgot-password-error-default = Échec de l'envoi de l'e-mail. Veuillez réessayer.
forgot-password-success-title = Vérifiez votre boîte mail
forgot-password-success-body = Si un compte existe avec cette adresse, nous avons envoyé un lien de réinitialisation à { $email }
forgot-password-success-important = Important :
forgot-password-success-tip-expiry = Le lien expirera dans <strong>1 heure</strong>
forgot-password-success-tip-spam = Consultez votre dossier spam si vous ne le voyez pas
forgot-password-success-tip-close = Vous pouvez fermer cette fenêtre
forgot-password-success-done = Terminé

# Profile settings tabs.
settings-tab-profile = Profil
settings-tab-appearance = Apparence
settings-tab-language = Langue
settings-tab-notifications = Notifications
settings-tab-security = Sécurité
settings-sidebar-heading = Paramètres
settings-subtitle = Gérez votre profil, vos préférences et vos paramètres de sécurité
settings-loading-user = Chargement des paramètres utilisateur...
settings-user-heading = Paramètres utilisateur
settings-section-suffix = - Paramètres

# Dashboard.
dashboard-greeting-morning = Bonjour { $name }.
dashboard-greeting-afternoon = Bon après-midi { $name }.
dashboard-greeting-evening = Bonsoir { $name }.
dashboard-greeting-late-night = Bonsoir { $name }, il se fait tard.
dashboard-subtitle = Bienvenue sur votre tableau de bord { $app }
dashboard-edit-button = Modifier le tableau de bord
dashboard-guest-fallback = Invité

# Sélecteur de période (machine, à relire par un locuteur natif).
dashboard-time-range-today = Aujourd'hui
dashboard-time-range-7d = 7 j
dashboard-time-range-30d = 30 j
dashboard-time-range-90d = 90 j
dashboard-time-range-1y = 1 an
dashboard-time-range-3y = 3 ans
dashboard-time-range-custom = Personnalisé
dashboard-time-range-custom-apply = Appliquer
dashboard-time-range-custom-cancel = Annuler
# MACHINE TRANSLATION, pending native review
dashboard-compare-toggle-label = Comparer
dashboard-compare-toggle-tooltip = Superposer la même période de l'intervalle précédent
dashboard-annotations-toggle-label = Annotations
dashboard-annotations-toggle-tooltip = Marquer les modifications de règles, de SLA et d'horaires d'ouverture sur les graphiques temporels
dashboard-refresh-tooltip = Actualiser les données non temps réel (R)
dashboard-refresh-updated-prefix = Mis à jour
dashboard-refresh-just-loaded = à l'instant
dashboard-refresh-unknown = récemment
dashboard-anchor-rail-aria-label = Sections du tableau de bord
dashboard-section-today = Aujourd'hui
dashboard-section-volume-sla = Volume et SLA
dashboard-section-queue-health = État de la file
dashboard-section-agents = Agents
dashboard-section-categories = Catégories
dashboard-section-backlog-ageing = Arriéré et ancienneté
dashboard-section-audit-activity = Activité d'audit

# États vides des principales listes.
empty-documentation-grid-title = Aucune documentation pour le moment
empty-documentation-grid-description = Créez votre première page de documentation pour commencer.
empty-documentation-index-title = Démarrez votre base de connaissances
empty-documentation-index-description = Les pages de documentation permettent à votre équipe de centraliser procédures, FAQ et politiques. Créez la première page pour commencer.
empty-documentation-archived-title = Aucune page archivée
empty-documentation-archived-description = Les pages archivées apparaîtront ici.
empty-documentation-trash-title = La corbeille est vide
empty-documentation-trash-description = Les pages supprimées apparaîtront ici.
empty-project-search-title = Aucun projet trouvé
empty-project-search-description = Essayez d'ajuster vos critères de recherche
empty-project-available-title = Aucun projet disponible
empty-project-available-description = Créez un projet pour commencer
empty-asset-search-prompt-title = Rechercher des actifs
empty-asset-search-prompt-description = Commencez à taper pour trouver des actifs par nom, numéro de série ou utilisateur
empty-asset-search-title = Aucun actif trouvé
empty-asset-search-description = Essayez d'ajuster vos critères de recherche
empty-users-default-title = Aucun utilisateur trouvé
empty-users-default-description = Invitez des utilisateurs pour commencer
# empty-users-deleted-* (machine, à relire par un locuteur natif).
empty-users-deleted-title = Aucun utilisateur supprimé
empty-users-deleted-description = Les utilisateurs que vous supprimez apparaissent ici pendant 30 jours, où vous pouvez les restaurer avant leur suppression définitive.
empty-users-search-title = Aucun utilisateur ne correspond
empty-users-search-description = Essayez d'ajuster vos critères de recherche
empty-assets-default-title = Aucun actif trouvé
empty-assets-default-description = Ajoutez votre premier actif pour commencer
empty-assets-search-title = Aucun actif ne correspond à votre recherche
empty-assets-search-description = Essayez d'ajuster votre recherche ou vos filtres
empty-groups-title = Aucun groupe pour le moment
empty-groups-description = Créez votre premier groupe pour organiser les utilisateurs
empty-webhooks-title = Aucun webhook
empty-webhooks-description = Créez un webhook pour envoyer des événements à des services externes
empty-api-tokens-title = Aucun jeton API
empty-api-tokens-description = Créez un jeton API pour activer l'accès programmatique à l'API
empty-categories-title = Aucune catégorie
empty-categories-description = Créez des catégories pour organiser les tickets
empty-plugins-installed-title = Aucun plugin installé
empty-plugins-installed-description = Les plugins étendent { $app } avec des intégrations et fonctionnalités personnalisées. Parcourez le registre pour une installation en un clic.

# Persistent shell.
nav-group-work = Travail
nav-group-resources = Ressources
# machine, à relire par un locuteur natif
nav-group-plugins = Extensions
nav-dashboard = Tableau de bord
nav-tickets = Tickets
# MACHINE TRANSLATION, pending native review
nav-triage-count-label = { $count ->
    [one] 1 ticket en attente de tri
   *[other] { $count } tickets en attente de tri
}
nav-projects = Projets
nav-assets = Ressources matérielles
nav-asset-planner = Planificateur d'actifs

# Tab strip across the top of the asset section. Used in place
asset-tabs-inventory = Inventory
asset-tabs-catalog = Catalogue
nav-users = Personnes
nav-documentation = Documentation
nav-inbox = Boîte de réception
nav-collapse = Réduire
nav-search = Rechercher
nav-more = Plus
# Machine translated, pending native review
nav-primary = Navigation principale
nav-expand-sidebar = Développer la barre latérale
nav-collapse-sidebar = Réduire la barre latérale
nav-search-with-shortcut = Rechercher ({ $shortcut })
nav-secondary = Navigation secondaire
# TODO native-review fr-FR for the bottom-bar pin keys below.
nav-pins-edit = Modifier
nav-pins-done = Terminé
nav-pins-reset = Réinitialiser
nav-pins-edit-hint = { $remaining } sur { $max } emplacements libres
nav-pins-pin = Épingler { $name } à la barre du bas
nav-pins-unpin = Désépingler { $name } de la barre du bas
user-menu-aria = Menu utilisateur
user-menu-view-profile = Voir le profil
user-menu-workspaces = Espaces de travail
user-menu-workspace-current = Actuel
user-menu-account = Compte
user-menu-administration = Administration
# MACHINE TRANSLATION, pending native review
user-menu-team = Équipe
# MACHINE TRANSLATION, pending native review
user-menu-plan-billing = Offre et facturation
# MACHINE TRANSLATION, pending native review
user-menu-help = Aide
user-menu-sign-out = Se déconnecter
user-menu-guest-name = Invité

# Rappels de fin d'essai Cloud, pour le propriétaire de l'espace.
# MACHINE TRANSLATION, pending native review
trial-notice-menu-line = { $days ->
    [0] L'essai se termine aujourd'hui
    [1] L'essai se termine demain, { $date }
   *[other] L'essai se termine le { $date }, dans { $days } jours
}
trial-notice-menu-line-cancelled = L'essai se termine le { $date }, sans reconduction
trial-notice-soon-title = Votre essai se termine le { $date }, dans { $days } jours.
trial-notice-soon-body = Votre offre et la possibilité d'annuler se trouvent dans Gérer la facturation, dans votre compte Nosdesk. Rien ne change dans votre espace de travail d'ici là.
trial-notice-imminent-title = { $days ->
    [0] Votre essai se termine aujourd'hui.
    [1] Votre essai se termine demain, { $date }.
   *[other] Votre essai se termine dans { $days } jours, le { $date }.
}
trial-notice-imminent-body = Si vous n'avez pas encore décidé, votre offre et la possibilité d'annuler se trouvent dans Gérer la facturation, dans votre compte Nosdesk. Tout ce que vous avez configuré reste en l'état d'ici là.
trial-notice-cancelled-title = Votre essai se termine le { $date } et ne sera pas reconduit.
trial-notice-cancelled-body = Vous n'avez rien à faire. Si vous souhaitez finalement conserver Nosdesk, vous pouvez le faire depuis Gérer la facturation, dans votre compte Nosdesk, à tout moment d'ici là.
trial-notice-manage-billing = Gérer la facturation
trial-notice-manage-billing-aria = Gérer la facturation, ouvre votre compte Nosdesk dans un nouvel onglet
trial-notice-opens-account = Ouvre votre compte Nosdesk dans un nouvel onglet
trial-notice-dismiss = Masquer le rappel de fin d'essai

# Contacter le support (Cloud uniquement).
# MACHINE TRANSLATION, pending native review
contact-support-title = Contacter le support
contact-support-body = Pour toute question sur votre compte, votre offre ou la facturation, écrivez à l'équipe Nosdesk.
support-address-copy = Copier l'adresse
support-address-copied = Adresse copiée

# Tickets — états vides + barre d'actions groupées.
ticket-list-loading = Chargement des tickets…
# MACHINE TRANSLATION, pending native review
ticket-list-view-loading = Chargement de cette vue…
# MACHINE TRANSLATION, pending native review
ticket-list-view-not-found-title = Cette vue n'est pas disponible
# MACHINE TRANSLATION, pending native review
ticket-list-view-not-found-description = Elle a peut-être été supprimée, ou elle ne peut pas s'afficher sous forme de liste. Choisissez une autre vue.
# MACHINE TRANSLATION, pending native review
ticket-list-view-unsupported-title = Cette vue utilise un filtre que la liste ne peut pas appliquer
# MACHINE TRANSLATION, pending native review
ticket-list-view-unsupported-description = Aucun ticket n'est affiché plutôt que les mauvais. Choisissez une autre vue, ou supprimez celle-ci et enregistrez-la à nouveau.
# MACHINE TRANSLATION, pending native review
ticket-list-view-load-failed-title = Les vues enregistrées n'ont pas pu être chargées
# MACHINE TRANSLATION, pending native review
ticket-list-load-failed-title = Les tickets n'ont pas pu être chargés
# MACHINE TRANSLATION, pending native review
ticket-list-load-failed-description = Vérifiez votre connexion, puis réessayez.
# MACHINE TRANSLATION, pending native review
ticket-list-retry = Réessayer
# MACHINE TRANSLATION, pending native review
ticket-list-load-partial = Le chargement n'a pas pu se terminer.
# MACHINE TRANSLATION, pending native review
ticket-list-empty-no-assigned-message = Aucun ticket ouvert ne vous est assigné.
ticket-list-empty-showing-all-active = Affichage de tous les tickets actifs à la place.
ticket-list-empty-no-match-title = Aucun ticket ne correspond.
ticket-list-empty-no-match-description = Retirez des filtres pour en voir plus.
# MACHINE TRANSLATION, pending native review
ticket-list-empty-triage-clear-title = Aucune demande en attente de tri.
# MACHINE TRANSLATION, pending native review
ticket-list-empty-triage-clear-description = Les nouvelles demandes restent ici jusqu'à ce que quelqu'un les attribue, change leur statut ou les marque comme triées.
ticket-list-empty-all-caught-up-title = Tout est à jour.
ticket-list-empty-all-caught-up-description = Aucun ticket ouvert ne vous est assigné.
ticket-list-empty-no-active-title = Aucun ticket actif.
ticket-list-empty-no-active-description = Tous les tickets sont résolus ou annulés.
ticket-list-empty-all-tickets-title = Aucun ticket pour l'instant.
ticket-list-empty-all-tickets-description = Les tickets créés dans cet espace de travail apparaîtront ici.
ticket-list-empty-unassigned-title = Tout est attribué.
ticket-list-empty-unassigned-description = Aucun ticket actif n'attend d'être attribué.
ticket-list-empty-overdue-title = Rien en retard.
ticket-list-empty-overdue-description = Tous les tickets actifs respectent encore leur échéance.
ticket-list-empty-no-in-view-title = Aucun ticket dans cette vue.
ticket-list-empty-no-in-view-description = Ajustez le filtre ou choisissez une autre vue.

# MACHINE TRANSLATION, pending native review
ticket-list-first-title = Aucun ticket pour le moment.
ticket-list-first-body-admin = Les tickets arrivent de trois façons.
ticket-list-first-body = Créez le premier, ou attendez qu'un ticket arrive.
ticket-list-first-guide = Comment ça marche
ticket-list-first-connect-mailbox = Connecter une boîte mail
ticket-list-first-share-form = Partager le formulaire de demande
ticket-list-first-form-copied = Lien du formulaire copié
ticket-list-first-create = En créer un
ticket-list-first-invite = Inviter votre équipe
ticket-list-bulk-actions-aria = Actions groupées
ticket-list-bulk-status = Statut
ticket-list-bulk-priority = Priorité
ticket-list-bulk-assign = Assigner
# MACHINE TRANSLATION, pending native review
ticket-list-bulk-mark-triaged = Marquer comme trié
ticket-list-bulk-clear-title = Effacer la sélection (Échap)
ticket-list-bulk-clear = Effacer

# Modification refusée par le serveur et annulée (machine, à relire par un locuteur natif).
sync-rejected-assign = { $count ->
    [one] Impossible d'assigner 1 ticket
   *[other] Impossible d'assigner { $count } tickets
}
sync-rejected-status = { $count ->
    [one] Impossible de changer le statut de 1 ticket
   *[other] Impossible de changer le statut de { $count } tickets
}
sync-rejected-priority = { $count ->
    [one] Impossible de changer la priorité de 1 ticket
   *[other] Impossible de changer la priorité de { $count } tickets
}
sync-rejected-rename = { $count ->
    [one] Impossible de renommer 1 ticket
   *[other] Impossible de renommer { $count } tickets
}
sync-rejected-tags = { $count ->
    [one] Impossible de modifier les étiquettes de 1 ticket
   *[other] Impossible de modifier les étiquettes de { $count } tickets
}
sync-rejected-dates = { $count ->
    [one] Impossible de modifier les dates de 1 ticket
   *[other] Impossible de modifier les dates de { $count } tickets
}
sync-rejected-ticket = { $count ->
    [one] Impossible de mettre à jour 1 ticket
   *[other] Impossible de mettre à jour { $count } tickets
}
sync-rejected-project = { $count ->
    [one] Impossible de mettre à jour 1 projet
   *[other] Impossible de mettre à jour { $count } projets
}
sync-rejected-other = { $count ->
    [one] Impossible d'enregistrer 1 modification
   *[other] Impossible d'enregistrer { $count } modifications
}
sync-rejected-reason-invalid-assignee = Seuls les agents et les administrateurs peuvent se voir assigner des tickets.
sync-rejected-reason-forbidden = Vous n'avez pas l'autorisation d'effectuer cette modification.
sync-rejected-reason-ticket-merged = Les tickets fusionnés ne peuvent pas être modifiés.
sync-rejected-reason-approval-pending = Les demandes en attente d'approbation restent ouvertes. Approuvez ou passez outre l'approbation d'abord.
sync-rejected-reason-invalid-reference = La modification fait référence à un élément qui n'existe plus.
sync-rejected-reason-not-found = { $count ->
    [one] Il a été supprimé, ou vous ne pouvez plus le voir.
   *[other] Ils ont été supprimés, ou vous ne pouvez plus les voir.
}
sync-rejected-reason-internal = Une erreur s'est produite sur le serveur. Veuillez réessayer.
sync-rejected-reason-unsupported = Cette modification ne peut pas être enregistrée ici. Rechargez la page et réessayez.
sync-rejected-reason-generic = Le serveur n'a pas accepté la modification.
# MACHINE TRANSLATION, pending native review
ticket-list-context-copy-number = Copier le numéro du ticket
ticket-list-context-assign-to-me = Me l'attribuer
ticket-list-context-actions-heading = Actions
ticket-list-context-selection-heading = Sélection
ticket-list-context-select = Sélectionner
ticket-list-context-deselect = Désélectionner
# Machine translation, pending native review.
ticket-list-context-merge-into = Fusionner dans #{ $number }…
ticket-list-context-merge-hint = Sélectionnez au moins 2 tickets à fusionner
ticket-list-context-flagged-toast = Signalé pour la documentation
ticket-flag-already-documented = Déjà documenté dans « { $title } »
ticket-flag-failed = Impossible de signaler le ticket.
ticket-list-row-density-aria = Densité des lignes
ticket-list-save-view-title = Enregistrer l'état actuel comme vue privée
ticket-list-recurring-title = Ticket récurrent
ticket-list-sla-breached-title = SLA dépassée

# Détail du ticket.
ticket-detail-reconnecting-title = Reconnexion aux mises à jour en direct
ticket-detail-connecting = Connexion...
ticket-detail-more-actions = Plus d'actions
# MACHINE TRANSLATION, pending native review
ticket-detail-back-to-tickets = Retour aux tickets
ticket-detail-section-details = Détails du ticket
ticket-detail-section-notes = Notes du ticket
ticket-detail-section-comments = Commentaires et pièces jointes
ticket-detail-prop-title = Titre
ticket-detail-prop-requester = Demandeur
ticket-detail-prop-assignee = Assigné à
ticket-detail-prop-status = Statut
ticket-detail-prop-priority = Priorité
ticket-detail-prop-category = Catégorie
ticket-detail-prop-created = Créé
ticket-detail-prop-last-modified = Dernière modification
ticket-detail-delete-title = Supprimer le ticket
ticket-detail-delete-confirm-heading = Supprimer ce ticket ?
ticket-detail-delete-confirm-body = Cette action est irréversible. Le ticket et son historique seront supprimés.
ticket-detail-delete-cancel = Annuler
ticket-detail-delete-confirm = Supprimer
# Échec de suppression d'un ticket (machine, à relire par un locuteur natif).
ticket-delete-failed = Le ticket n'a pas été supprimé. Seuls les administrateurs peuvent supprimer des tickets.

# Settings.
settings-localization-title = Langue et fuseau horaire
settings-localization-help = Détermine la langue des messages et l'affichage des dates. La valeur par défaut du site s'applique si rien n'est sélectionné.
settings-language-label = Langue
settings-timezone-label = Fuseau horaire
settings-locale-site-default = Par défaut du site
settings-locale-en-US = Anglais (États-Unis)
settings-locale-en-GB = Anglais (Royaume-Uni)
settings-locale-en-AU = Anglais (Australie)
settings-locale-fr-FR = Français (France)
settings-locale-nl-NL = Néerlandais (Pays-Bas)
settings-timezone-browser-detected = Détecté par le navigateur ({ $tz })
settings-timezone-use-device = Utiliser le fuseau de l'appareil
settings-timezone-search-placeholder = Rechercher une ville ou un décalage (ex. Paris, UTC+1)
settings-timezone-no-matches = Aucun fuseau ne correspond
settings-save = Enregistrer
settings-saving = Enregistrement...
settings-localization-saved = Préférences de langue et de fuseau enregistrées
settings-localization-save-failed = Échec de l'enregistrement des préférences

# MACHINE TRANSLATION, pending native review
settings-display-currency-title = Devise
settings-display-currency-label = Afficher les totaux en
settings-display-currency-follow = Devise de l'espace de travail
settings-display-currency-workspace-none = Non définie pour cet espace de travail
settings-display-currency-effect = Les montants s'affichent toujours dans leur propre devise, et les nouveaux montants commencent dans celle de l'espace de travail. Lorsque les taux de change sont activés, les totaux en d'autres devises affichent aussi un total approximatif dans cette devise.
settings-display-currency-search-placeholder = Rechercher une devise
settings-display-currency-no-matches = Aucune devise ne correspond à cette recherche
settings-display-currency-saved = Préférence de devise enregistrée
settings-display-currency-save-failed = Échec de l'enregistrement de la préférence de devise

# Footer on an agent reply sent with no email channel (replies to it are lost).
reply-email-reply-elsewhere = Les réponses à cet e-mail ne nous parviennent pas. Pour répondre, ouvrez votre demande :
reply-email-view-request = Voir votre demande
# MACHINE TRANSLATION, pending native review
reply-email-redacted-body = Il y a une nouvelle réponse à la demande n° { $number }.

# Channel auto-acknowledgement.
auto-ack-default-template = Votre demande (#{ $ticket_id }) a été reçue et est en cours d'examen par notre équipe d'assistance. Pour ajouter d'autres commentaires, répondez à cet e-mail.
# Traduction automatique, en attente de relecture par un locuteur natif.
ack-known-issue = Nous sommes au courant d'un problème qui pourrait être lié : { $title }

# Inbox-time connecting copy.
inbox-time-just-now = À l'instant
inbox-time-yesterday = Hier à { $time }
inbox-time-weekday = { $day } à { $time }

# Password-reset email body.
password-reset-title = Demande de réinitialisation du mot de passe
password-reset-greeting = Bonjour <strong>{ $name }</strong>,
password-reset-intro = Nous avons reçu une demande de réinitialisation du mot de passe de votre compte <strong>{ $app }</strong>. Si vous n'êtes pas à l'origine de cette demande, vous pouvez ignorer cet e-mail.
password-reset-action-prompt = Pour réinitialiser votre mot de passe, cliquez sur le bouton ci-dessous :
password-reset-cta-label = Réinitialiser le mot de passe
password-reset-notice-expiry = Ce lien expirera dans <strong>1 heure</strong>
password-reset-notice-single-use = Ce lien ne peut être utilisé qu'<strong>une seule fois</strong>
password-reset-notice-never-share = Ne partagez jamais ce lien avec personne
password-reset-notice-account-security = Si vous n'avez pas demandé cette réinitialisation, sécurisez immédiatement votre compte
password-reset-footer = Pour toute question, contactez votre administrateur système.
password-reset-body-text =
    Bonjour { $name },

    Nous avons reçu une demande de réinitialisation du mot de passe de votre compte { $app }. Si vous n'êtes pas à l'origine de cette demande, vous pouvez ignorer cet e-mail.

    Pour réinitialiser votre mot de passe, ouvrez ce lien dans votre navigateur :

    { $link }

    Notes de sécurité :
      - Ce lien expirera dans 1 heure.
      - Ce lien ne peut être utilisé qu'une seule fois.
      - Ne partagez jamais ce lien avec personne.
      - Si vous n'avez pas demandé cette réinitialisation, sécurisez votre compte.

    Pour toute question, contactez votre administrateur système.

    -- { $app }

# Onboarding administrateur (premier démarrage).
# MACHINE TRANSLATION, pending native review
onboarding-welcome-title = Configurer Nosdesk
# MACHINE TRANSLATION, pending native review
onboarding-welcome-subtitle = Commencez par votre compte administrateur. Il gère l'espace de travail et invite tous les autres.
# MACHINE TRANSLATION, pending native review
onboarding-hero-title = Votre centre d'assistance commence ici
onboarding-hero-subtitle = Créez le compte administrateur, ajoutez un second facteur, puis accédez à votre espace de travail.
# MACHINE TRANSLATION, pending native review
onboarding-hero-subtitle-no-mfa = Créez le compte administrateur, puis accédez à votre espace de travail.
# Onboarding hero (machine, à relire par un locuteur natif).
onboarding-error-setup-status = Impossible de vérifier l'état de l'installation. Veuillez réessayer.
onboarding-success-fallback = Compte créé avec succès. Veuillez vous connecter avec vos identifiants.
onboarding-success-fallback-redirect = Compte créé avec succès. Veuillez vous connecter.
onboarding-error-setup-failed = L'installation a échoué. Veuillez réessayer.
onboarding-error-unexpected = Une erreur inattendue s'est produite. Veuillez réessayer.
onboarding-validation-token = Le jeton d'amorçage est requis
onboarding-validation-name = Le nom de l'administrateur est requis
onboarding-validation-email = L'adresse e-mail est requise
onboarding-validation-email-format = Veuillez saisir une adresse e-mail valide
onboarding-validation-password-length = Le mot de passe doit comporter au moins 8 caractères
onboarding-validation-password-mismatch = Les mots de passe ne correspondent pas
onboarding-error-token-required = Un jeton de configuration est requis. Consultez les journaux de démarrage du serveur pour l'URL de configuration, ou collez le jeton qui y est affiché.
onboarding-error-token-expired = Ce lien de configuration a expiré. Redémarrez le serveur pour générer un nouveau lien de configuration, puis utilisez-le pour créer votre compte administrateur.
onboarding-error-token-mismatch = Le jeton de configuration est incorrect. Vérifiez le jeton dans les journaux de démarrage du serveur, puis réessayez.
onboarding-error-token-not-present = Ce lien de configuration n'est plus valable. Redémarrez le serveur pour générer un nouveau lien de configuration, puis utilisez-le pour créer votre compte administrateur.
onboarding-error-validation = Veuillez corriger les champs indiqués, puis réessayer.
onboarding-error-email-taken = Cette adresse e-mail est déjà utilisée.
onboarding-error-setup-complete = La configuration est déjà terminée. Cette page n'est plus disponible.
onboarding-token-label = Jeton d'amorçage
onboarding-token-placeholder = Collez le jeton à usage unique du serveur
onboarding-token-hint = Consultez les journaux de démarrage du serveur pour l'URL d'installation, ou récupérez-le manuellement avec
onboarding-name-label = Nom de l'administrateur
onboarding-name-placeholder = Saisissez votre nom complet
onboarding-email-label = Adresse e-mail
onboarding-email-placeholder = Saisissez votre adresse e-mail
onboarding-password-label = Mot de passe
onboarding-password-placeholder = Choisissez un mot de passe sécurisé (8 caractères minimum)
onboarding-confirm-password-label = Confirmer le mot de passe
onboarding-confirm-password-placeholder = Confirmez votre mot de passe
onboarding-submit = Créer le compte administrateur
onboarding-submit-loading = Création de l'administrateur...
# MACHINE TRANSLATION, pending native review
onboarding-progress-title = Connexion en cours
# MACHINE TRANSLATION, pending native review
onboarding-progress-subtitle = Votre compte administrateur est créé. Cela prend un instant.
onboarding-complete-title = Bienvenue dans Nosdesk
# MACHINE TRANSLATION, pending native review
onboarding-complete-subtitle = Votre compte est configuré et vous êtes connecté.
# MACHINE TRANSLATION, pending native review
onboarding-complete-eyebrow = Configuration terminée
# MACHINE TRANSLATION, pending native review
onboarding-complete-role = Propriétaire
# MACHINE TRANSLATION, pending native review
onboarding-complete-hero-title = Votre helpdesk est prêt
# MACHINE TRANSLATION, pending native review
onboarding-complete-hero-subtitle = Invitez l'équipe, connectez une boîte mail et traitez le premier ticket depuis l'espace de travail.
# MACHINE TRANSLATION, pending native review
onboarding-complete-opening = Ouverture de votre espace de travail
# Reformulé (machine, à relire) : la restauration ne nécessite pas de créer un compte au préalable.

# Assistant de configuration MFA.
mfa-setup-header-default = Finalisez la configuration de votre compte
mfa-setup-header-offer = Ajouter une autre méthode ?
mfa-setup-header-additional = Ajouter une méthode de secours
mfa-setup-subtitle-default = Votre type de compte exige une authentification multifacteur pour la sécurité
mfa-setup-subtitle-choose = Choisissez votre méthode d'authentification préférée
mfa-setup-subtitle-offer-passkey = Les passkeys offrent une connexion plus rapide et sans mot de passe
mfa-setup-subtitle-offer-totp = Une application d'authentification sert de secours si vous perdez votre passkey
mfa-setup-subtitle-passkey-additional = Configurez une passkey pour une connexion plus rapide
mfa-setup-subtitle-totp-additional = Configurez une application d'authentification en tant que secours
mfa-setup-totp-name = Application d'authentification
mfa-setup-totp-description = Utilisez une application comme Google Authenticator, Authy ou 1Password pour générer des codes temporels
mfa-setup-passkey-name = Passkey
mfa-setup-passkey-description = Utilisez la biométrie (Face ID, Touch ID) ou une clé de sécurité matérielle pour une connexion sans mot de passe
mfa-setup-which-title = Laquelle choisir ?
mfa-setup-which-passkey-label = Les passkeys
mfa-setup-which-passkey-body = sont plus sûres et plus pratiques, utilisez simplement votre empreinte ou votre visage.
mfa-setup-which-totp-label = Les applications d'authentification
mfa-setup-which-totp-body = fonctionnent sur tout appareil et ne nécessitent pas la biométrie.
mfa-setup-totp-success-title = Application d'authentification configurée !
mfa-setup-totp-success-body = Souhaitez-vous également ajouter une passkey pour une connexion plus rapide et sans mot de passe ?
mfa-setup-passkey-success-title = Passkey créée !
mfa-setup-passkey-success-body = Souhaitez-vous également configurer une application d'authentification comme méthode de secours ?
mfa-setup-add-passkey-title = Ajouter une passkey
mfa-setup-add-passkey-description = Utilisez Face ID, Touch ID ou une clé de sécurité
mfa-setup-add-totp-title = Configurer une application d'authentification
mfa-setup-add-totp-description = À utiliser en secours si vous perdez l'accès à votre passkey
mfa-setup-skip-now = Ignorer pour l'instant
mfa-setup-back-to-login = Retour à la connexion
mfa-setup-back-skip = Ignorer
mfa-setup-back-different = Choisir une autre méthode
mfa-setup-error-session-expired = Session expirée. Veuillez vous reconnecter pour configurer la MFA.
mfa-setup-error-invalid-access = Accès invalide. Redirection vers la connexion...

# Réinitialisation du mot de passe.
password-reset-page-title = Réinitialiser votre mot de passe
password-reset-subtitle = Saisissez votre nouveau mot de passe ci-dessous
password-reset-success-title = Réinitialisation terminée !
password-reset-success-body = Votre mot de passe a été mis à jour. Vous pouvez vous connecter avec le nouveau mot de passe.
password-reset-success-cta = Aller à la connexion
password-reset-field-new = Nouveau mot de passe
password-reset-field-new-placeholder = Saisissez le nouveau mot de passe
password-reset-field-confirm = Confirmer le nouveau mot de passe
password-reset-field-confirm-placeholder = Confirmez le nouveau mot de passe
password-reset-req-length = Au moins 8 caractères
password-reset-match-yes = Les mots de passe correspondent
password-reset-match-no = Les mots de passe ne correspondent pas
password-reset-submit = Réinitialiser le mot de passe
password-reset-submit-loading = Réinitialisation...
password-reset-back-to-login = Retour à la connexion
password-reset-error-no-token = Jeton de réinitialisation invalide ou manquant. Veuillez demander une nouvelle réinitialisation.
password-reset-error-failed = Échec de la réinitialisation. Le lien a peut-être expiré.

# Acceptation d'invitation / ticket invité.
accept-invitation-heading-validating = Un instant…
accept-invitation-heading-guest = Confirmer l'envoi de votre ticket
accept-invitation-heading-welcome = Bienvenue dans { $app }
# MACHINE TRANSLATION, pending native review
accept-invitation-heading-added = { $inviter } vous a ajouté à { $workspace }
accept-invitation-heading-workspace = Vous avez été ajouté à { $workspace }
accept-invitation-subheading-validating = Vérification de votre lien.
accept-invitation-subheading-guest = Définissez un mot de passe pour valider votre ticket.
accept-invitation-subheading-guest-confirm = Confirmez votre adresse e-mail pour transmettre votre demande à l'équipe.
accept-invitation-submit-guest-confirm = Confirmer ma demande
accept-invitation-confirmed-guest = Votre demande a été transmise à l'équipe. Les réponses vous parviendront par e-mail.
accept-invitation-subheading-invitation = Choisissez un mot de passe et c'est parti.
accept-invitation-checking = Vérification de votre lien…
accept-invitation-invalid-title-guest = Ce lien de confirmation n'est plus valide
accept-invitation-invalid-title-invitation = Invitation invalide
accept-invitation-go-to-signin = Aller à la connexion
accept-invitation-activating-title-guest = Validation de votre ticket…
accept-invitation-activating-title-invitation = Activation de votre compte…
accept-invitation-signing-in = Connexion en cours…
accept-invitation-success-title-guest = Tout est prêt
accept-invitation-success-title-invitation = Bienvenue dans { $app }
accept-invitation-manual-login = Connectez-vous avec le mot de passe que vous venez de définir.
accept-invitation-password-label = Mot de passe
accept-invitation-password-placeholder = Au moins 8 caractères
accept-invitation-confirm-label = Confirmer le mot de passe
accept-invitation-confirm-placeholder = Saisissez-le à nouveau
accept-invitation-req-length = Au moins 8 caractères
accept-invitation-match-yes = Les mots de passe correspondent
accept-invitation-match-no = Les mots de passe ne correspondent pas
accept-invitation-show-password = Afficher le mot de passe
accept-invitation-hide-password = Masquer le mot de passe
accept-invitation-submit-guest = Confirmer et valider le ticket
accept-invitation-submit-loading-guest = Confirmation…
accept-invitation-submit-invitation = Définir le mot de passe et se connecter
accept-invitation-submit-loading-invitation = Activation…
accept-invitation-back-to-signin = Retour à la connexion
accept-invitation-error-missing-token = Lien de confirmation invalide ou manquant.
accept-invitation-error-default = Ce lien est invalide ou a expiré.
accept-invitation-error-validation-failed = Échec de la validation du lien. Veuillez réessayer plus tard.
accept-invitation-error-submit = Échec de la confirmation. Le lien a peut-être expiré.

# Admin : journal d'audit.
admin-audit-title = Journal d'audit
admin-audit-description = Trace de qui a modifié quoi sur les entités auditées. Par défaut, les 7 derniers jours et les 50 entrées les plus récentes ; affinez avec les filtres ci-dessous.
admin-audit-filter-entity = Entité
admin-audit-filter-any = Toutes
admin-audit-filter-entity-id = ID d'entité
admin-audit-filter-entity-id-placeholder = ex. 42
admin-audit-filter-actor = UUID de l'acteur
admin-audit-filter-actor-placeholder = ex. 0192…
admin-audit-clear-filters = Effacer les filtres
admin-audit-empty-title = Aucune entrée d'audit
admin-audit-empty-description = Aucune entité auditée n'a changé sur la période sélectionnée, ou les filtres excluent toutes les lignes.
admin-audit-by = par
admin-audit-corr = corr
admin-audit-diff-field = Champ
admin-audit-diff-old = Ancien
admin-audit-diff-new = Nouveau
admin-audit-no-diff = Pas de diff au niveau du champ pour cette entrée.
admin-audit-op-created = Créé
admin-audit-op-updated = Mis à jour
admin-audit-op-deleted = Supprimé
admin-audit-actor-system = Système
# MT: pending native review
admin-audit-actor-support = Support Nosdesk
# machine, à relire par un locuteur natif
admin-audit-actor-token = Jeton d'API
# machine, à relire par un locuteur natif
admin-audit-actor-anonymous = Anonyme
# machine, à relire par un locuteur natif
admin-audit-col-event = Événement
# machine, à relire par un locuteur natif
admin-audit-col-actor = Acteur
# machine, à relire par un locuteur natif
admin-audit-col-target = Cible
# machine, à relire par un locuteur natif
admin-audit-col-time = Heure
# machine, à relire par un locuteur natif
admin-audit-source-field = Source
# machine, à relire par un locuteur natif
admin-audit-actor-any = Tout acteur
# machine, à relire par un locuteur natif
admin-audit-redacted = [masqué]
# machine, à relire par un locuteur natif
admin-audit-col-details = Détails
# machine, à relire par un locuteur natif
admin-audit-copy = Copier
# machine, à relire par un locuteur natif
admin-audit-live-count = { $count ->
    [one] { $count } événement
   *[other] { $count } événements
}
# machine, à relire par un locuteur natif
admin-audit-live-loaded = { $count ->
    [one] { $count } événement supplémentaire chargé
   *[other] { $count } événements supplémentaires chargés
}
# machine, à relire par un locuteur natif
admin-audit-day-today = Aujourd'hui
# machine, à relire par un locuteur natif
admin-audit-day-yesterday = Hier
# machine, à relire par un locuteur natif
admin-audit-empty-filtered-title = Aucun événement correspondant
# machine, à relire par un locuteur natif
admin-audit-empty-filtered-description = Aucun événement ne correspond à ces filtres. Essayez de les effacer ou de les élargir.
admin-audit-load-more = Charger plus
admin-audit-loading-more = Chargement…
admin-audit-error-load = Échec du chargement du journal d'audit
admin-audit-error-load-more = Échec du chargement de plus d'entrées
# MACHINE TRANSLATION, pending native review
admin-audit-tier-all = Tous
admin-audit-tier-app = Application
admin-audit-tier-auth = Authentification
admin-audit-tier-change = Modifications
admin-audit-filter-event = Type d'événement
admin-audit-filter-event-placeholder = ex. auth.
admin-audit-filter-severity = Gravité
admin-audit-severity-any = Toutes
admin-audit-export = Exporter en JSON
admin-audit-exporting = Export en cours…
admin-audit-payload = Contenu
admin-audit-target = Cible
admin-audit-source-ip = Adresse IP source
admin-audit-source-tier1 = Application
admin-audit-source-tier2 = Authentification
admin-audit-source-tier3 = Modification

# Admin : liste de suppression d'e-mails.
admin-suppressions-title = Liste de suppression d'e-mails
admin-suppressions-description = Adresses auxquelles nous ne tenterons pas de livrer. Les bounces durs (SMTP 5xx / 5.x.x) y arrivent automatiquement ; ajoutez manuellement pour les blocages liés à la conformité ou aux plaintes. Les bounces souples (4xx, transitoires) ne suppriment jamais automatiquement.
admin-suppressions-count-singular = suppression
admin-suppressions-count-plural = suppressions
admin-suppressions-add-title = Ajouter une suppression
admin-suppressions-add-email-placeholder = utilisateur@exemple.com
admin-suppressions-add-note-placeholder = Note facultative (demande de conformité, etc.)
admin-suppressions-adding = Ajout…
admin-suppressions-add = Ajouter
admin-suppressions-empty-title = Aucune suppression
admin-suppressions-empty-description = Les destinataires en bounce dur et les adresses ajoutées manuellement apparaîtront ici.
admin-suppressions-bounce-count-title = Bounce { $count } fois
admin-suppressions-remove = Retirer
admin-suppressions-confirm-title = Retirer de la liste de suppression ?
admin-suppressions-confirm-message = Les envois futurs vers cette adresse seront tentés normalement. Si l'échec initial était un bounce dur, ils échoueront probablement et seront resupprimés.
admin-suppressions-confirm-keep = Garder supprimé
admin-suppressions-load-more = Charger plus
admin-suppressions-show-all = Tout afficher
admin-suppressions-loading-more = Chargement…
admin-suppressions-error-load = Échec du chargement des suppressions
admin-suppressions-error-load-more = Échec du chargement de plus
admin-suppressions-error-add = Échec de l'ajout de la suppression
admin-suppressions-error-remove = Échec du retrait
admin-suppressions-reason-hard-bounce = bounce dur
admin-suppressions-reason-manual = manuelle
admin-suppressions-erased-address = Adresse effacée

# Admin : file d'attente des e-mails sortants.
admin-email-queue-title = File d'attente des e-mails sortants
admin-email-queue-description = Trace durable de chaque réponse que nous avons tenté d'envoyer. Le worker vide les lignes en attente toutes les quelques secondes ; les envois échoués réessaient avec un backoff exponentiel. Utilisez cette vue pour investiguer pourquoi une notification n'est pas partie.
admin-email-queue-stat-pending = En attente
admin-email-queue-stat-oldest = Plus ancien : { $age }
admin-email-queue-stat-sent = Envoyé
admin-email-queue-stat-failed = Échoué (réessai en cours)
admin-email-queue-stat-dead = Mort (sans réessai)
admin-email-queue-filter-status = Statut
# MACHINE TRANSLATION, pending native review
admin-email-queue-filter-ticket = Numéro de ticket
admin-email-queue-filter-ticket-placeholder = 42
admin-email-queue-filter-domain = Domaine du destinataire
admin-email-queue-filter-domain-placeholder = exemple.com
admin-email-queue-clear-filters = Effacer les filtres
admin-email-queue-status-pending = en attente
admin-email-queue-status-sending = envoi
admin-email-queue-status-sent = envoyé
admin-email-queue-status-failed = échoué
admin-email-queue-status-dead = mort
admin-email-queue-status-suppressed = supprimé
admin-email-queue-empty-title = Aucun e-mail sortant
admin-email-queue-empty-description = Aucune réponse n'a été envoyée récemment, ou les filtres excluent toutes les lignes.
admin-email-queue-bounced = Bounce
admin-email-queue-bounced-with-diagnostic = Bounce : { $diagnostic }
admin-email-queue-bounced-no-diagnostic = Bounce (aucun diagnostic en amont capturé)
admin-email-queue-attempts-title = { $count } tentative(s)
admin-email-queue-retry-now = Réessayer maintenant
admin-email-queue-cancel = Annuler
admin-email-queue-details = Détails
admin-email-queue-hide = Masquer
admin-email-queue-field-recipient = Destinataire
admin-email-queue-field-channel = Canal
admin-email-queue-field-ticket = Ticket
admin-email-queue-field-comment = Commentaire
admin-email-queue-field-next-attempt = Prochaine tentative
admin-email-queue-field-sent-at = Envoyé le
admin-email-queue-field-failed-at = Échoué le
admin-email-queue-field-smtp-code = Code SMTP
admin-email-queue-field-last-error = Dernière erreur
admin-email-queue-field-bounced-at = Bounce le
admin-email-queue-field-bounce-recipient = Destinataire du bounce
admin-email-queue-field-bounce-reason = Raison du bounce
admin-email-queue-load-more = Charger plus
admin-email-queue-show-all = Tout afficher
admin-email-queue-loading-more = Chargement…
admin-email-queue-confirm-title = Annuler l'e-mail en file d'attente ?
admin-email-queue-confirm-message = L'e-mail sera marqué comme supprimé et ne sera pas envoyé.
admin-email-queue-confirm-yes = Annuler l'envoi
admin-email-queue-confirm-no = Conserver
admin-email-queue-error-load = Échec du chargement de la file d'attente
admin-email-queue-error-load-more = Échec du chargement de plus d'entrées
admin-email-queue-error-stats = Échec du chargement des statistiques
admin-email-queue-error-retry = Échec du réessai
admin-email-queue-error-cancel = Échec de l'annulation

# Admin : états du workflow.
admin-workflow-states-title = Workflow
admin-workflow-states-description = Ajoutez des états de ticket nommés dans les catégories de workflow standard. Les catégories sont fixes pour que la SLA, les tableaux de bord et l'automatisation fonctionnent de manière cohérente entre les équipes. Les nouveaux tickets démarrent dans l'état marqué comme défaut.
admin-workflow-states-count-singular = état
admin-workflow-states-count-plural = états
admin-workflow-states-default-badge = Défaut
admin-workflow-states-make-default = Définir par défaut
admin-workflow-states-archive-title = Archiver l'état
admin-workflow-states-archive-disabled-title = Impossible d'archiver l'état par défaut
admin-workflow-states-archive-confirm-title = Archiver l’état ?
admin-workflow-states-archive-confirm-label = Archiver
admin-workflow-states-archive-confirm = Archiver « { $name } » ? Les tickets existants conserveront cet état.
admin-workflow-states-empty-category = Aucun état dans cette catégorie.
admin-workflow-states-add-placeholder = Ajouter un nom d'état
admin-workflow-states-add = Ajouter
admin-workflow-states-error-name-required = Le nom est requis
admin-workflow-states-error-load = Échec du chargement des états de workflow
admin-workflow-states-error-save = Échec de l'enregistrement de l'état
admin-workflow-states-error-default = Échec de la définition par défaut
admin-workflow-states-error-archive = Échec de l'archivage de l'état
admin-workflow-states-error-promote-first = Promouvez un autre état comme défaut avant d'archiver celui-ci.
admin-workflow-states-error-create = Échec de la création de l'état
admin-workflow-states-saved = Enregistré
admin-workflow-states-default-flash = { $name } est désormais l'état par défaut pour les nouveaux tickets
admin-workflow-states-archived-flash = { $name } archivé
# États archivés (machine, à relire par un locuteur natif).
admin-workflow-states-archived-heading = Archivés
admin-workflow-states-archived-hint = Les tickets déjà dans un état archivé le conservent, mais personne ne peut le choisir. Restaurez un état pour le rendre de nouveau disponible.
admin-workflow-states-restore = Restaurer
admin-workflow-states-restore-label = Restaurer { $name }
admin-workflow-states-restored-flash = { $name } est de retour dans { $category }
admin-workflow-states-error-restore = Impossible de restaurer l'état
admin-workflow-states-added-flash = { $name } ajouté à { $category }
admin-workflow-states-sla-paused = Met le SLA en pause
admin-workflow-states-sla-running = Lance le SLA
admin-workflow-states-sla-paused-title = Les tickets dans cet état mettent en pause le compteur SLA. Cliquez pour le relancer.
admin-workflow-states-sla-running-title = Les tickets dans cet état font tourner le compteur SLA. Cliquez pour le mettre en pause.
admin-workflow-states-sla-now-paused-flash = { $name } met désormais le SLA en pause
admin-workflow-states-sla-now-running-flash = { $name } fait désormais tourner le SLA
# Couleurs des états du workflow (machine, à relire par un locuteur natif).
admin-workflow-states-color-slate = Ardoise
admin-workflow-states-color-gray = Ambre
admin-workflow-states-color-blue = Bleu
admin-workflow-states-color-purple = Violet
admin-workflow-states-color-green = Vert
admin-workflow-states-color-subtle = Discret

# DRAFT (needs native-review pass): asset-kinds registry.
admin-asset-kinds-title = Types d'actifs
admin-asset-kinds-description = Définissez les types d'actifs suivis. Chaque type a un slug (utilisé en interne), un libellé, et un schéma d'attributs au format JSON Schema (sous-ensemble) qui décrit les champs collectés à la création d'un actif de ce type.
admin-asset-kinds-builtin-heading = Types intégrés
admin-asset-kinds-builtin-description = Ces types sont fournis avec Nosdesk. Vous pouvez modifier le libellé, la description et le schéma d'attributs ; le slug reste fixe pour que les actifs existants continuent à résoudre.
admin-asset-kinds-builtin-tag = intégré
admin-asset-kinds-custom-heading = Types personnalisés
admin-asset-kinds-custom-description = Types définis par l'administrateur pour toute donnée à suivre (matériaux, véhicules, licences, etc.). Le slug est immuable une fois créé.
admin-asset-kinds-custom-empty = Aucun type personnalisé. Utilisez le formulaire ci-dessous pour en ajouter un.
admin-asset-kinds-create-heading = Créer un nouveau type
admin-asset-kinds-create-button = Créer le type
admin-asset-kinds-edit = Modifier
admin-asset-kinds-edit-schema = Modifier
admin-asset-kinds-delete = Supprimer
admin-asset-kinds-save = Enregistrer
admin-asset-kinds-cancel = Annuler
admin-asset-kinds-field-slug = Slug
admin-asset-kinds-field-slug-placeholder = ex. piece_plomberie
admin-asset-kinds-field-label = Libellé
admin-asset-kinds-field-description = Description
admin-asset-kinds-field-icon = Nom d'icône
admin-asset-kinds-field-sort-order = Ordre de tri
admin-asset-kinds-field-category = Catégorie
admin-asset-kinds-field-attribute-schema = Schéma d'attributs (JSON)
admin-asset-kinds-category-it = Matériel informatique
admin-asset-kinds-category-logical = Logique (licence, abonnement)
admin-asset-kinds-category-physical = Physique (véhicule, équipement)
admin-asset-kinds-category-bulk = En vrac (mesuré par quantité et unité)
admin-asset-kinds-category-generic = Générique
admin-asset-kinds-saved = Enregistré

# Schema-conflict surface when an attribute_schema change would invalidate existing rows.
admin-asset-kinds-conflict-heading = { $count } existing asset(s) would no longer validate against this schema:
admin-asset-kinds-conflict-help = Fix the listed assets first, or click Force save to apply the schema change anyway. Force-saved assets stay in the database with their old attributes; the asset detail page will flag them.
admin-asset-kinds-force-save = Force save
admin-asset-kinds-created = Type créé
admin-asset-kinds-deleted = { $label } supprimé
admin-asset-kinds-error-load = Échec du chargement des types d'actifs
admin-asset-kinds-error-save = Échec de l'enregistrement du type
admin-asset-kinds-error-create = Échec de la création du type
admin-asset-kinds-error-delete = Échec de la suppression du type
admin-asset-kinds-error-slug-required = Le slug est requis
admin-asset-kinds-error-label-required = Le libellé est requis
admin-asset-kinds-error-bad-schema-json = Le schéma d'attributs n'est pas un JSON valide : { $error }
admin-asset-kinds-delete-confirm-title = Supprimer le type d'actif ?
admin-asset-kinds-delete-confirm = Supprimer « { $label } » ? Les actifs existants conserveront cette valeur, mais vous ne pourrez plus en créer de nouveaux tant que le type n'est pas réajouté.
admin-asset-kinds-new = Nouveau type
admin-asset-kinds-back-label = Retour aux types d'actifs
admin-asset-kinds-search-placeholder = Rechercher par libellé, slug ou description...
admin-asset-kinds-loading = Chargement des types d'actifs...
admin-asset-kinds-empty-title = Aucun type d'actif pour l'instant
admin-asset-kinds-empty-description = Créez votre premier type d'actif pour décrire ce que votre équipe suit.
admin-asset-kinds-no-matches-title = Aucun type correspondant
admin-asset-kinds-no-matches-description = Rien ne correspond à « { $query } ». Essayez un autre mot.
admin-asset-kinds-updated = Mis à jour { $when }
admin-asset-kinds-delete-aria = Supprimer le type { $label }
admin-asset-kinds-delete-confirm-zero = Supprimer « { $label } » ? Aucun actif n'utilise actuellement ce type.
admin-asset-kinds-delete-confirm-with-count = Supprimer « { $label } » ? { $count } actif(s) existant(s) référencent ce type. Ils conserveront la valeur du slug, mais vous ne pourrez plus en créer de nouveaux tant que le type n'est pas réajouté.
admin-asset-kinds-builtin-no-delete = Les types intégrés ne peuvent pas être supprimés
admin-asset-kinds-create-title = Nouveau type d'actif
admin-asset-kinds-edit-title = Modifier le type d'actif
admin-asset-kinds-edit-not-found = Ce type d'actif est introuvable. Il a peut-être été supprimé dans un autre onglet.
admin-asset-kinds-prettify = Reformater le JSON
admin-asset-kinds-field-slug-hint = Lettres minuscules, chiffres et tirets bas. Usage interne ; ne peut plus être modifié une fois le type créé.
admin-asset-kinds-field-slug-locked = Le slug est verrouillé après la création pour que les actifs existants continuent de se résoudre.
admin-asset-kinds-field-icon-hint = Nom d'icône optionnel (par ex. « monitor », « phone »). Affiché dans le sélecteur d'actifs.
admin-asset-kinds-field-attribute-schema-hint = Sous-ensemble JSON Schema. Le constructeur est la vue par défaut ; passez en mode JSON pour éditer à la main.
admin-asset-kinds-view-builder = Voir le constructeur
admin-asset-kinds-view-json = Voir le JSON
# MT: pending native review (fr-FR)
asset-access-title = Accès des demandeurs
# MT: pending native review (fr-FR)
asset-access-description = Ce que les personnes ayant le rôle de demandeur voient des actifs de cet espace de travail. Le personnel voit toujours tous les actifs.
# MT: pending native review (fr-FR)
asset-access-all = Tous les actifs
# MT: pending native review (fr-FR)
asset-access-none = Aucun
# MT: pending native review (fr-FR)
asset-access-client = Ceux de leur client
# MT: pending native review (fr-FR)
asset-access-all-hint = Les demandeurs voient tous les actifs, y compris ceux qu'ils n'ont pas, dans leur application et sur les pages des actifs.
# MT: pending native review (fr-FR)
asset-access-none-hint = Les demandeurs ne voient aucun actif : ni la liste des actifs, ni les actifs liés à leurs tickets, ni les appareils ou prêts de leur propre profil.
# MT: pending native review (fr-FR)
asset-access-client-hint = Les demandeurs ne voient que les actifs appartenant à leur client : dans la liste des actifs, sur leurs tickets et sur leur propre profil. Une personne sans client n'en voit aucun.
# MT: pending native review (fr-FR)
asset-access-saved = Accès des demandeurs enregistré
# MT: pending native review (fr-FR)
asset-access-save-failed = Impossible d'enregistrer l'accès des demandeurs
# MT: pending native review (fr-FR)
asset-currency-title = Devise
# MT: pending native review (fr-FR)
asset-currency-description = La devise dans laquelle les coûts sont saisis par défaut. Chaque coût garde la devise dans laquelle il a été saisi : changer ce réglage ne modifie jamais les coûts déjà enregistrés.
# MT: pending native review (fr-FR)
asset-currency-not-set = Non définie
# MT: pending native review (fr-FR)
asset-currency-set-hint = Les nouveaux coûts sont saisis en { $code } par défaut.
# MT: pending native review (fr-FR)
asset-currency-suggested-hint = Non définie. Tant que vous n'en choisissez pas, les champs de coût proposent { $code }, d'après la langue par défaut de l'espace de travail.
# MT: pending native review (fr-FR)
asset-currency-unset-hint = Non définie. Choisissez la devise dans laquelle votre équipe paie.
# MT: pending native review (fr-FR)
asset-currency-search-placeholder = Rechercher une devise
# MT: pending native review (fr-FR)
asset-currency-no-matches = Aucune devise ne correspond
# MT: pending native review (fr-FR)
asset-currency-saved = Devise enregistrée
# MT: pending native review (fr-FR)
asset-currency-save-failed = Impossible d'enregistrer la devise

# Interventions sur les actifs : noms des types intégrés, de leurs champs et
# de leurs résultats, et pourquoi Supprimer garde un actif qui en a.
# MT: pending native review (fr-FR)
asset-record-type-repair = Réparation
# MT: pending native review (fr-FR)
asset-record-type-inspection = Inspection
# MT: pending native review (fr-FR)
asset-record-type-preventative_maintenance = Maintenance préventive
# MT: pending native review (fr-FR)
asset-record-type-firmware_update = Mise à jour du micrologiciel
# MT: pending native review (fr-FR)
asset-record-field-repair-fault = Panne
# MT: pending native review (fr-FR)
asset-record-field-repair-offsite = Envoyé à l'extérieur
# MT: pending native review (fr-FR)
asset-record-field-repair-expected_return = Retour prévu
# MT: pending native review (fr-FR)
asset-record-field-repair-serial_received = Numéro de série reçu
# MT: pending native review (fr-FR)
asset-record-field-inspection-inspector_certificate = Certificat de l'inspecteur
# MT: pending native review (fr-FR)
asset-record-field-inspection-next_due = Prochaine échéance
# MT: pending native review (fr-FR)
asset-record-field-preventative_maintenance-tasks_done = Tâches effectuées
# MT: pending native review (fr-FR)
asset-record-field-firmware_update-from_version = Version d'origine
# MT: pending native review (fr-FR)
asset-record-field-firmware_update-to_version = Nouvelle version
# MT: pending native review (fr-FR)
asset-record-outcome-repair-repaired = Réparé
# MT: pending native review (fr-FR)
asset-record-outcome-repair-replaced = Remplacé
# MT: pending native review (fr-FR)
asset-record-outcome-repair-beyond_repair = Irréparable
# MT: pending native review (fr-FR)
asset-record-outcome-repair-no_fault_found = Aucune panne constatée
# MT: pending native review (fr-FR)
asset-record-outcome-inspection-passed = Réussie
# MT: pending native review (fr-FR)
asset-record-outcome-inspection-passed_with_notes = Réussie avec remarques
# MT: pending native review (fr-FR)
asset-record-outcome-inspection-failed = Échouée
# MT: pending native review (fr-FR)
asset-record-outcome-preventative_maintenance-completed = Terminée
# MT: pending native review (fr-FR)
asset-record-outcome-preventative_maintenance-partially_completed = Partiellement terminée
# MT: pending native review (fr-FR)
asset-record-outcome-firmware_update-updated = Mise à jour effectuée
# MT: pending native review (fr-FR)
asset-record-outcome-firmware_update-failed = Échouée
# MT: pending native review (fr-FR)
asset-record-outcome-firmware_update-rolled_back = Version précédente rétablie
# MT: pending native review (fr-FR)
import-remove-reason-records = { $count ->
    [one] A 1 intervention enregistrée
   *[other] A { $count } interventions enregistrées
   }
# MT: pending native review (fr-FR)
import-remove-group-records = { $count } avec des interventions enregistrées

# Types d'intervention dans les paramètres : la liste, le catalogue des
# types intégrés et l'éditeur (champs, résultats, champs communs, types d'actifs).
# MT: pending native review (fr-FR)
route-title-admin-asset-record-types = Types d'intervention
# MT: pending native review (fr-FR)
route-title-admin-asset-record-types-new = Nouveau type d'intervention
# MT: pending native review (fr-FR)
route-title-admin-asset-record-types-edit = Modifier le type d'intervention
# MT: pending native review (fr-FR)
admin-nav-asset-record-types-title = Types d'intervention
# MT: pending native review (fr-FR)
admin-nav-asset-record-types-description = Les types de travaux que votre équipe consigne sur les actifs, avec leurs champs et leurs résultats
# MT: pending native review (fr-FR)
admin-asset-record-types-title = Types d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-description = Les types de travaux que votre équipe consigne sur les actifs, comme les réparations et les inspections. Chaque type a ses propres champs et résultats.
# MT: pending native review (fr-FR)
admin-asset-record-types-back-label = Retour à l'administration
# MT: pending native review (fr-FR)
admin-asset-record-types-back-to-list = Retour aux types d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-new = Nouveau type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-workspace-heading = Vos types d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-none = Aucun type d'intervention pour l'instant. Ajoutez un type intégré ci-dessous, ou créez le vôtre.
# MT: pending native review (fr-FR)
admin-asset-record-types-show-archived = Afficher les archivés ({ $count })
# MT: pending native review (fr-FR)
admin-asset-record-types-builtin-tag = intégré
# MT: pending native review (fr-FR)
admin-asset-record-types-record-count = { $count ->
    [0] Aucune intervention
    [one] 1 intervention
   *[other] { $count } interventions
   }
# MT: pending native review (fr-FR)
admin-asset-record-types-archived-heading = Archivés
# MT: pending native review (fr-FR)
admin-asset-record-types-archived-hint = Les interventions gardent un type archivé, mais personne ne peut le choisir pour un nouveau travail. Ouvrez-en un pour le restaurer.
# MT: pending native review (fr-FR)
admin-asset-record-types-archived-tag = Archivé
# MT: pending native review (fr-FR)
admin-asset-record-types-catalogue-heading = Ajouter depuis le catalogue
# MT: pending native review (fr-FR)
admin-asset-record-types-catalogue-hint = Des types intégrés, prêts à l'emploi. Une fois ajouté, vous pouvez le renommer et le modifier comme les vôtres ; tant que vous ne le renommez pas, son nom suit la langue de chacun.
# MT: pending native review (fr-FR)
admin-asset-record-types-catalogue-outcomes = Résultats :
# MT: pending native review (fr-FR)
admin-asset-record-types-add = Ajouter
# MT: pending native review (fr-FR)
admin-asset-record-types-add-aria = Ajouter { $name }
# MT: pending native review (fr-FR)
admin-asset-record-types-added = { $name } ajouté
# MT: pending native review (fr-FR)
admin-asset-record-types-error-load = Impossible de charger les types d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-error-add = Impossible d'ajouter le type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-create-title = Nouveau type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-edit-title = Modifier le type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-not-found = Ce type d'intervention n'existe pas, ou a été supprimé.
# MT: pending native review (fr-FR)
admin-asset-record-types-field-name = Nom
# MT: pending native review (fr-FR)
admin-asset-record-types-field-name-builtin-hint = Laissez vide pour utiliser le nom intégré, affiché dans la langue de chacun.
# MT: pending native review (fr-FR)
admin-asset-record-types-reset-name = Utiliser le nom intégré ({ $name })
# MT: pending native review (fr-FR)
admin-asset-record-types-field-slug = Identifiant
# MT: pending native review (fr-FR)
admin-asset-record-types-field-slug-hint = Lettres minuscules, chiffres et tirets bas. Les imports et l'API l'utilisent, et il ne peut plus changer ensuite.
# MT: pending native review (fr-FR)
admin-asset-record-types-field-slug-locked = L'identifiant reste fixe pour que les imports et l'API retrouvent toujours ce type.
# MT: pending native review (fr-FR)
admin-asset-record-types-field-description = Description
# MT: pending native review (fr-FR)
admin-asset-record-types-look-heading = Icône et couleur
# MT: pending native review (fr-FR)
admin-asset-record-types-field-icon = Icône
# MT: pending native review (fr-FR)
admin-asset-record-types-field-color = Couleur
# MT: pending native review (fr-FR)
admin-asset-record-types-color-add = Ajouter une couleur
# MT: pending native review (fr-FR)
admin-asset-record-types-color-remove = Retirer la couleur
# MT: pending native review (fr-FR)
admin-asset-record-types-fields-heading = Champs
# MT: pending native review (fr-FR)
admin-asset-record-types-fields-hint = Les informations qu'une intervention de ce type recueille. Elles apparaissent dans cet ordre sur le formulaire et dans les modèles d'import.
# MT: pending native review (fr-FR)
admin-asset-record-types-fields-empty-title = Aucun champ pour l'instant
# MT: pending native review (fr-FR)
admin-asset-record-types-fields-empty-description = Ajoutez un champ pour recueillir une autre information sur chaque intervention de ce type.
# MT: pending native review (fr-FR)
admin-asset-record-types-fields-add = Ajouter un champ
# MT: pending native review (fr-FR)
admin-asset-record-types-outcomes-heading = Résultats
# MT: pending native review (fr-FR)
admin-asset-record-types-outcomes-hint = Comment le travail s'est terminé. Chaque résultat a une catégorie, qui sert à regrouper les rapports et qui décide de ce que fait le résultat.
# MT: pending native review (fr-FR)
admin-asset-record-types-outcomes-empty = Aucun résultat. Les interventions de ce type ne demanderont pas comment le travail s'est terminé.
# MT: pending native review (fr-FR)
admin-asset-record-types-outcome-name = Nom
# MT: pending native review (fr-FR)
admin-asset-record-types-outcome-name-placeholder = Par exemple, Conforme
# MT: pending native review (fr-FR)
admin-asset-record-types-outcome-category = Catégorie
# MT: pending native review (fr-FR)
admin-asset-record-types-outcome-move-up = Monter
# MT: pending native review (fr-FR)
admin-asset-record-types-outcome-move-down = Descendre
# MT: pending native review (fr-FR)
admin-asset-record-types-outcome-remove = Retirer le résultat
# MT: pending native review (fr-FR)
admin-asset-record-types-outcome-add = Ajouter un résultat
# MT: pending native review (fr-FR)
admin-asset-record-types-category-done = Fait
# MT: pending native review (fr-FR)
admin-asset-record-types-category-done-hint = Le travail a été fait.
# MT: pending native review (fr-FR)
admin-asset-record-types-category-not_done = Non fait
# MT: pending native review (fr-FR)
admin-asset-record-types-category-not_done-hint = Le travail n'a pas été terminé, ou l'actif a échoué.
# MT: pending native review (fr-FR)
admin-asset-record-types-category-no_fault = Aucun défaut
# MT: pending native review (fr-FR)
admin-asset-record-types-category-no_fault-hint = Rien n'allait mal, donc il n'y avait rien à faire.
# MT: pending native review (fr-FR)
admin-asset-record-types-category-replaced = Remplacé
# MT: pending native review (fr-FR)
admin-asset-record-types-category-replaced-hint = L'actif a été échangé contre un autre, vers lequel l'intervention peut pointer.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-heading = Champs communs
# MT: pending native review (fr-FR)
admin-asset-record-types-core-hint = Tous les types d'intervention ont ces champs, pour que les rapports puissent les comparer d'un type à l'autre. Masquez ceux que ce type n'utilise pas.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-mode-hidden = Masqué
# MT: pending native review (fr-FR)
admin-asset-record-types-core-mode-optional = Facultatif
# MT: pending native review (fr-FR)
admin-asset-record-types-core-mode-required = Obligatoire
# MT: pending native review (fr-FR)
admin-asset-record-types-core-summary = Résumé
# MT: pending native review (fr-FR)
admin-asset-record-types-core-summary-hint = Une courte note sur ce qui a été fait.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-outcome = Résultat
# MT: pending native review (fr-FR)
admin-asset-record-types-core-outcome-hint = L'un des résultats ci-dessus.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-vendor = Prestataire
# MT: pending native review (fr-FR)
admin-asset-record-types-core-vendor-hint = Qui a fait le travail : une entreprise, ou votre propre technicien.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-reference = Référence
# MT: pending native review (fr-FR)
admin-asset-record-types-core-reference-hint = Un numéro de dossier, de RMA ou de facture.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-cost = Coût
# MT: pending native review (fr-FR)
admin-asset-record-types-core-cost-hint = Ce que le travail a coûté.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-ticket = Ticket
# MT: pending native review (fr-FR)
admin-asset-record-types-core-ticket-hint = Le ticket pour lequel le travail a été fait.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-holder = Détenteur
# MT: pending native review (fr-FR)
admin-asset-record-types-core-holder-hint = Qui avait l'actif à ce moment-là.
# MT: pending native review (fr-FR)
admin-asset-record-types-core-location = Emplacement
# MT: pending native review (fr-FR)
admin-asset-record-types-core-location-hint = Où se trouvait l'actif à ce moment-là.
# MT: pending native review (fr-FR)
admin-asset-record-types-kinds-heading = Types d'actifs
# MT: pending native review (fr-FR)
admin-asset-record-types-kinds-hint = Les actifs qui proposent ce type quand quelqu'un ajoute une intervention.
# MT: pending native review (fr-FR)
admin-asset-record-types-kinds-all = Tous les types
# MT: pending native review (fr-FR)
admin-asset-record-types-kinds-some = Types choisis
# MT: pending native review (fr-FR)
admin-asset-record-types-conflict-heading = { $count ->
    [one] 1 intervention de ce type ne correspondrait plus à cette modification.
   *[other] { $count } interventions de ce type ne correspondraient plus à cette modification.
   }
# MT: pending native review (fr-FR)
admin-asset-record-types-conflict-asset-tagged = { $name } ({ $tag })
# MT: pending native review (fr-FR)
admin-asset-record-types-conflict-help = Enregistrez quand même pour garder la modification : les interventions gardent ce qu'elles ont, et vous pourrez les corriger ensuite. Ou annulez la modification et enregistrez à nouveau.
# MT: pending native review (fr-FR)
admin-asset-record-types-force-save = Enregistrer quand même
# MT: pending native review (fr-FR)
admin-asset-record-types-cancel = Annuler
# MT: pending native review (fr-FR)
admin-asset-record-types-save = Enregistrer
# MT: pending native review (fr-FR)
admin-asset-record-types-create = Créer le type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-created = Type d'intervention créé
# MT: pending native review (fr-FR)
admin-asset-record-types-saved = Type d'intervention enregistré
# MT: pending native review (fr-FR)
admin-asset-record-types-archive = Archiver
# MT: pending native review (fr-FR)
admin-asset-record-types-restore = Restaurer
# MT: pending native review (fr-FR)
admin-asset-record-types-archived = { $name } archivé
# MT: pending native review (fr-FR)
admin-asset-record-types-restored = { $name } restauré
# MT: pending native review (fr-FR)
admin-asset-record-types-delete = Supprimer
# MT: pending native review (fr-FR)
admin-asset-record-types-delete-title = Supprimer le type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-delete-confirm = Supprimer { $name } ? Aucune intervention ne l'utilise.
# MT: pending native review (fr-FR)
admin-asset-record-types-deleted = { $name } supprimé
# MT: pending native review (fr-FR)
admin-asset-record-types-error-save = Impossible d'enregistrer le type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-error-delete = Impossible de supprimer le type d'intervention
# MT: pending native review (fr-FR)
admin-asset-record-types-error-name-required = Donnez un nom au type d'intervention.
# MT: pending native review (fr-FR)
admin-asset-record-types-error-slug-required = Donnez un identifiant au type d'intervention.
# MT: pending native review (fr-FR)
admin-asset-record-types-error-outcome-name = Donnez un nom à chaque résultat.
# MT: pending native review (fr-FR)
admin-asset-record-types-error-kinds = Choisissez au moins un type d'actif, ou proposez ce type pour tous les types d'actifs.
# MT: pending native review (fr-FR)
admin-asset-record-types-error-slug-taken = Un autre type d'intervention utilise déjà cet identifiant.
# MT: pending native review (fr-FR)
admin-asset-record-types-error-slug-reserved = Cet identifiant appartient à un type intégré. Ajoutez-le plutôt depuis le catalogue.
# MT: pending native review (fr-FR)
admin-asset-record-types-error-schema-json = Les champs ne sont pas du JSON valide : { $error }

# Constructeur d'attributs typé.
asset-kind-attribute-editor-add = Ajouter un attribut
asset-kind-attribute-editor-empty-title = Aucun attribut pour l'instant
asset-kind-attribute-editor-empty-description = Cliquez sur « Ajouter un attribut » pour décrire un champ à collecter dans le formulaire d'actif.
asset-kind-attribute-editor-parse-error = Impossible de parser le schéma : { $error }. Passez en vue JSON pour le corriger directement.
asset-kind-attribute-row-move = Position
asset-kind-attribute-row-move-up = Déplacer vers le haut
asset-kind-attribute-row-move-down = Déplacer vers le bas
asset-kind-attribute-row-remove = Supprimer l'attribut
asset-kind-attribute-row-name = Nom
asset-kind-attribute-row-name-placeholder = par ex. serial_number
asset-kind-attribute-row-name-hint = Lettres minuscules, chiffres et tirets bas. Utilisé comme clé JSON.
asset-kind-attribute-row-name-invalid = Doit contenir des lettres minuscules, chiffres ou tirets bas, et commencer par une lettre.
asset-kind-attribute-row-kind = Type
asset-kind-attribute-row-required = Obligatoire
asset-kind-attribute-row-description = Description
asset-kind-attribute-row-description-placeholder = Texte d'aide facultatif affiché sous le champ
asset-kind-attribute-row-raw-warning = Forme de propriété non reconnue. Modifiez cet attribut via la vue JSON ; le constructeur la conserve lors de l'enregistrement.
asset-kind-attribute-row-max-length = Longueur max
asset-kind-attribute-row-pattern = Motif (regex)
asset-kind-attribute-row-pattern-hint = Facultatif. Regex POSIX ; par ex. ^[A-Z0-9-]+$ pour majuscules + chiffres.
asset-kind-attribute-row-minimum = Minimum
asset-kind-attribute-row-maximum = Maximum
asset-kind-attribute-row-enum-values = Valeurs autorisées
asset-kind-attribute-row-enum-remove = Supprimer la valeur { $value }
asset-kind-attribute-row-enum-add-placeholder = Tapez une valeur, appuyez sur Entrée
asset-kind-attribute-row-enum-empty = Ajoutez au moins une valeur autorisée.
asset-kind-attribute-kind-text = Texte
asset-kind-attribute-kind-email = E-mail
asset-kind-attribute-kind-url = URL
asset-kind-attribute-kind-number = Nombre (entier)
asset-kind-attribute-kind-decimal = Décimal
asset-kind-attribute-kind-boolean = Oui / Non
asset-kind-attribute-kind-date = Date
asset-kind-attribute-kind-datetime = Date et heure
asset-kind-attribute-kind-select = Choix unique
asset-kind-attribute-kind-multi_select = Choix multiple
asset-kind-attribute-kind-user = Référence utilisateur
asset-kind-attribute-kind-asset = Référence d'actif
asset-kind-attribute-kind-raw = Personnalisé (lecture seule)
asset-kind-attribute-user-loading = Chargement des utilisateurs...
asset-kind-attribute-user-none = Aucun utilisateur sélectionné
asset-kind-attribute-user-load-error = Échec du chargement des utilisateurs
asset-kind-attribute-row-asset-scope = Restreindre au type d'actif
asset-kind-attribute-row-asset-scope-any = Tout type
asset-kind-attribute-row-asset-scope-hint = Limite le sélecteur côté saisie aux actifs du type choisi. Laissez « Tout type » pour autoriser toute référence d'actif.
asset-kind-attribute-asset-loading = Chargement des actifs...
asset-kind-attribute-asset-none = Aucun actif sélectionné
asset-kind-attribute-asset-load-error = Échec du chargement des actifs
asset-kind-attribute-asset-empty-for-scope = Aucun actif de type « { $kind } » pour l'instant.

admin-nav-asset-kinds-title = Types d'actifs
admin-nav-asset-kinds-description = Définissez les types d'actifs suivis et les attributs portés par chaque type

# Habillage de l'administration.
admin-back-to-dashboard = Retour au tableau de bord
admin-heading = Administration
admin-search-placeholder = Rechercher dans les paramètres...
admin-search-empty = Aucun paramètre ne correspond à « { $query } »
admin-clear-search = Effacer la recherche
admin-index-subtitle = Gérez vos paramètres système, intégrations et la configuration de l'espace de travail

# Groupe « Portail d'assistance » (machine, à relire par un locuteur natif).

admin-nav-groups-title = Groupes
admin-nav-groups-description = Gérez les groupes d'utilisateurs et leurs membres
admin-nav-categories-title = Catégories
admin-nav-categories-description = Configurez les catégories de tickets et leur visibilité par groupe
# MACHINE TRANSLATION, pending native review
admin-nav-rules-title = Règles
admin-nav-rules-description = Des étapes qui s'exécutent sur les tickets, d'elles-mêmes ou quand un agent les applique
admin-nav-workflow-title = Workflow
admin-nav-workflow-description = Ajoutez des états de ticket nommés dans les catégories de workflow standard
admin-nav-sla-title = SLA
admin-nav-sla-description = Politiques de niveau de service et calendriers d'heures ouvrées
admin-nav-canned-responses-title = Réponses enregistrées
admin-nav-canned-responses-description = Modèles de réponse réutilisables avec variables substituées
admin-nav-api-tokens-title = Jetons d'API
admin-nav-api-tokens-description = Gérez les jetons d'API pour l'accès programmatique
admin-nav-webhooks-title = Webhooks
admin-nav-webhooks-description = Configurez les webhooks pour envoyer des événements à des services externes
admin-nav-plugins-title = Plugins
admin-nav-plugins-description = Gérez les plugins installés et les intégrations
admin-nav-ldap-title = LDAP / Active Directory
admin-nav-ldap-description = Synchroniser les utilisateurs et les groupes depuis un serveur LDAP ou Active Directory
admin-nav-data-import-title = Import de données
# MT: pending native review (fr-FR)
admin-nav-data-import-description = Importez depuis des feuilles de calcul, des exports de documentation ou un autre Nosdesk, et synchronisez avec un annuaire
admin-nav-audit-log-title = Journal d'audit
admin-nav-audit-log-description = Trace forensique des modifications, issue des triggers par table
admin-nav-branding-title = Marque
admin-nav-branding-description = Personnalisez l'apparence et la marque de l'application
# MACHINE TRANSLATION, pending native review (verified sending domain)
admin-nav-workspaces-title = Espaces de travail

# MACHINE TRANSLATION, pending native review (verified sending domain)
route-title-admin-email-sending-domain = Domaine d'envoi
email-domain-setup-intro = Saisissez l'adresse depuis laquelle votre helpdesk doit envoyer. Nous vous fournirons un enregistrement DNS à publier.
email-domain-from-name-label = Nom d'expéditeur
email-domain-from-name-placeholder = Support Acme
email-domain-from-email-label = Adresse d'expéditeur
email-domain-from-email-placeholder = support@votreentreprise.com
email-domain-from-email-help = Nous signons les e-mails pour le domaine de cette adresse.
email-domain-setup-button = Configurer le domaine d'envoi
email-domain-status-verified = Vérifié
email-domain-status-pending = Vérification en attente
email-domain-record-instructions = Ajoutez cet enregistrement TXT chez votre fournisseur DNS, puis vérifiez.
email-domain-record-name-label = Nom de l'enregistrement
email-domain-record-value-label = Valeur de l'enregistrement
email-domain-copy = Copier
email-domain-copied = Copié dans le presse-papiers
email-domain-dns-propagation-note = La propagation des changements DNS peut prendre un certain temps.
email-domain-verify-button = Vérifier
email-domain-test-button = Envoyer un e-mail de test
email-domain-remove-button = Supprimer
email-domain-setup-success = Domaine d'envoi configuré. Publiez l'enregistrement DNS, puis vérifiez.
email-domain-verified-success = Votre domaine d'envoi est vérifié.
email-domain-pending-still = Pas encore vérifié. L'enregistrement DNS est peut-être en cours de propagation.
email-domain-removed = Domaine d'envoi supprimé.
email-domain-error-load = Impossible de charger les paramètres du domaine d'envoi.
email-domain-error-setup = Impossible de configurer le domaine d'envoi.
email-domain-error-verify = Impossible de vérifier le domaine d'envoi.
email-domain-error-test = Impossible d'envoyer l'e-mail de test.
email-domain-error-remove = Impossible de supprimer le domaine d'envoi.
# MACHINE TRANSLATION, pending native review
email-domain-dns-title = État DNS
# MACHINE TRANSLATION, pending native review
email-domain-dns-description = Vérification en direct des enregistrements d'authentification e-mail de ce domaine.
# MACHINE TRANSLATION, pending native review
email-domain-dns-check-button = Vérifier le DNS
email-domain-dns-dkim = DKIM
email-domain-dns-dmarc = DMARC
email-domain-dns-spf = SPF
email-domain-dns-mx = MX
# MACHINE TRANSLATION, pending native review
email-domain-error-dns-check = Impossible d'exécuter la vérification DNS.

email-mode-heading = Mode d'envoi de cet espace de travail
email-mode-subtitle = Choisissez l'adresse et le serveur utilisés pour les e-mails de votre helpdesk. Chaque option conserve ses réglages, vous pouvez donc revenir en arrière à tout moment.
email-mode-in-use = Utilisé
email-mode-default-title = Réglage du serveur
email-mode-default-body = Le serveur SMTP défini dans l'environnement de ce serveur.
email-mode-default-body-managed = Nosdesk envoie depuis l'adresse intégrée de votre espace de travail.
email-mode-domain-title = Votre domaine
email-mode-domain-body = Envoyez depuis votre propre adresse via le SMTP du serveur, avec une signature DKIM.
email-mode-domain-body-managed = Envoyez depuis votre propre adresse via Nosdesk, avec une signature DKIM.
email-mode-relay-title = Votre serveur SMTP
email-mode-relay-body = Envoyez via Microsoft 365, Google Workspace, Amazon SES ou tout autre serveur SMTP.
email-mode-error-switch = Impossible de changer le mode d'envoi de cet espace de travail.
email-mode-cancel = Annuler
email-default-env-note = Défini par l'opérateur du serveur dans son environnement. Modifiez-les dans le fichier .env ou l'environnement Docker, puis redémarrez.
email-default-managed-note = Les e-mails partent de l'adresse intégrée de votre espace de travail, distribués par Nosdesk. Les clients peuvent y répondre directement.
email-default-not-configured = Le serveur n'a pas de réglages SMTP : rien n'est envoyé dans ce mode. Définissez les variables ci-dessous ou choisissez une autre option.
email-default-env-vars = Variables d'environnement
# Server default sign-in (machine, pending native review)
email-default-auth-label = Connexion
email-default-auth-password = Nom d'utilisateur et mot de passe
email-default-auth-none = Sans authentification
email-default-auth-ignored = Identifiants ignorés sur une connexion non chiffrée
email-default-config-error = Les réglages SMTP du serveur ne sont pas utilisables : { $error }
email-default-use-button = Utiliser le réglage du serveur
email-default-now-active = Cet espace de travail envoie désormais avec le réglage du serveur.
email-domain-setup-intro-self-hosted = Saisissez l'adresse d'envoi de votre helpdesk. Les e-mails passent par les réglages SMTP du serveur, signés pour votre domaine, et vous publiez un enregistrement DNS.
email-domain-use-button = Envoyer depuis ce domaine
email-domain-now-active = Cet espace de travail envoie désormais depuis son domaine.
email-domain-pending-fallback-note = Tant que le domaine n'est pas vérifié, les e-mails partent avec le réglage du serveur.
email-domain-error-from-moved = L'adresse d'expédition n'est plus sur ce domaine. Configurez à nouveau le domaine pour envoyer depuis celui-ci.
email-domain-remove-confirm-title = Supprimer le domaine d'envoi ?
email-domain-remove-confirm-message = Sa clé DKIM est supprimée et l'espace de travail revient au réglage du serveur. Reconfigurer le domaine nécessitera un nouvel enregistrement DNS.
# MACHINE TRANSLATION, pending native review
email-domain-connect-intro = { $provider } héberge le DNS de ce domaine et peut ajouter l'enregistrement pour vous.
email-domain-connect-button = Connecter { $provider }
email-domain-connect-manual = Ou ajoutez l'enregistrement vous-même :
email-domain-connect-dmarc-intro = Ce domaine n'a pas d'enregistrement DMARC. { $provider } peut en ajouter un qui surveille seulement (p=none), sans rien rejeter.
email-domain-connect-dmarc-button = Ajouter DMARC avec { $provider }
email-domain-connect-verified = L'enregistrement a été ajouté et votre domaine d'envoi est vérifié.
email-domain-connect-pending = L'enregistrement a été ajouté. La vérification peut prendre quelques minutes pendant la mise à jour du DNS ; vérifiez de nouveau sous peu.
email-domain-connect-dmarc-added = L'enregistrement DMARC a été ajouté. La santé DNS l'affichera après la mise à jour du DNS.
email-domain-connect-cancelled = La configuration DNS a été annulée. Vous pouvez ajouter l'enregistrement vous-même.
email-domain-connect-failed = Votre fournisseur DNS n'a pas pu ajouter l'enregistrement. Vous pouvez l'ajouter vous-même.
email-domain-connect-error-start = Impossible de démarrer la configuration DNS.
email-domain-connect-error-return = Impossible de terminer la configuration DNS.
email-domain-connect-blocked = Un autre enregistrement TXT existe déjà sous ce nom. Remplacez-le par l'enregistrement ci-dessous chez votre fournisseur DNS ; ajouter le nôtre à côté casserait DKIM.
email-domain-dkim-conflict = Plusieurs enregistrements TXT sont publiés sous ce nom, les destinataires ne peuvent donc pas vérifier DKIM. Supprimez les autres pour ne garder que l'enregistrement ci-dessous.
email-domain-connect-dmarc-conflict = Le domaine a maintenant plusieurs enregistrements DMARC. Supprimez celui en trop chez votre fournisseur DNS pour n'en garder qu'un.
email-domain-connect-retry = Réessayer
email-relay-provider-label = Fournisseur
email-relay-preset-other = Autre
email-relay-preset-m365-help = La boîte aux lettres doit avoir SMTP AUTH activé. Microsoft désactive par défaut la connexion SMTP par mot de passe à partir de fin 2026 : vérifiez que votre tenant l'autorise encore.
email-relay-preset-google-help = Connectez-vous avec l'adresse du compte et un mot de passe d'application (validation en deux étapes requise). Pour le relais Google autorisé par IP, utilisez smtp-relay.gmail.com et laissez le nom d'utilisateur vide.
email-relay-preset-ses-help = Utilisez le point de terminaison de votre région et les identifiants SMTP de la console SES (pas vos clés d'accès AWS). Le domaine d'expédition doit être vérifié dans SES.
email-relay-preset-mailgun-help = Utilisez les identifiants SMTP des réglages de votre domaine. Les domaines de la région UE utilisent smtp.eu.mailgun.org.
email-relay-preset-postmark-help = Utilisez un jeton d'API de serveur comme nom d'utilisateur et comme mot de passe.
email-relay-host-label = Serveur
email-relay-port-label = Port
email-relay-security-label = Sécurité
email-relay-security-none = Aucune
email-relay-username-label = Nom d'utilisateur
email-relay-password-label = Mot de passe
email-relay-password-stored = Enregistré. Laissez vide pour le conserver.
email-relay-password-remove = Supprimer le mot de passe enregistré
email-relay-password-removed = Mot de passe enregistré supprimé.
email-relay-no-username-warning = Vide : l'envoi se fait sans connexion. Votre serveur doit accepter les e-mails provenant de l'adresse de ce serveur.
email-relay-from-help = Votre serveur SMTP doit autoriser l'envoi avec cette adresse.
email-relay-port-465-needs-tls = Le port 465 nécessite TLS. Utilisez 587 pour STARTTLS.
email-relay-port-587-needs-starttls = Le port 587 nécessite STARTTLS. Utilisez 465 pour TLS.
email-relay-port-25-warning = Le port 25 sert au relais entre serveurs et est souvent bloqué. Préférez 587 ou 465.
email-relay-plaintext-warning = Sans sécurité, le mot de passe et les e-mails circulent sans chiffrement. À utiliser uniquement pour un relais sur un réseau de confiance.
email-relay-test-and-use = Tester et utiliser
email-relay-test-and-save = Tester et enregistrer
email-relay-test-only = Envoyer un test seulement
email-relay-test-note = Les tests vous envoient un message.
email-relay-save-anyway = Enregistrer quand même
email-relay-saved = Serveur SMTP enregistré.
email-relay-now-active = Cet espace de travail envoie désormais via votre serveur SMTP.
email-relay-error-save = Impossible d'enregistrer le serveur SMTP.
email-relay-error-host = Saisissez un nom de serveur comme smtp.example.com, sans port ni https://.
email-relay-error-port = Saisissez un port entre 1 et 65535.
email-relay-error-port-security = Ce port et ce réglage de sécurité ne fonctionnent pas ensemble.
email-relay-error-from = Saisissez une adresse d'expédition valide.
email-relay-error-password-required = Saisissez le mot de passe. Celui enregistré n'est utilisé que pour le serveur et le nom d'utilisateur enregistrés.
email-relay-error-rate-limited = Trop de tests. Patientez quelques minutes et réessayez.
email-relay-dns-description = Vérification en direct du domaine d'expédition. Son enregistrement SPF doit inclure votre fournisseur.
email-test-heading = Tester l'envoi
email-test-description = Vous envoie un message de test avec le mode actuellement utilisé par cet espace de travail.
email-test-ok-title = Accepté par le serveur
email-test-ok-hint = Vérifiez { $to } pour le message de test. Accepté signifie que le serveur l'a pris en charge ; il peut encore mettre une minute à arriver ou finir dans les spams.
email-test-dns-title = Serveur introuvable
email-test-dns-hint = Vérifiez le nom du serveur.
email-test-egress-blocked-title = Connexion non autorisée
email-test-egress-blocked-hint = Les adresses privées et internes sont bloquées. L'opérateur du serveur peut autoriser un hôte avec NOSDESK_OUTBOUND_ALLOWED_HOSTS.
email-test-egress-blocked-hosted-hint = Les adresses privées et internes sont bloquées. Utilisez le nom de serveur public de votre fournisseur.
email-test-connect-title = Connexion impossible
email-test-connect-hint = Vérifiez le port et que les connexions sortantes sur ce port sont autorisées.
email-test-tls-title = Échec de la connexion sécurisée
email-test-tls-hint = Vérifiez que la sécurité correspond au port : STARTTLS sur 587, TLS sur 465.
email-test-auth-title = Connexion refusée
email-test-auth-hint = Vérifiez le nom d'utilisateur et le mot de passe. De nombreux fournisseurs exigent un mot de passe d'application ou l'activation de la connexion SMTP pour la boîte aux lettres.
email-test-rejected-title = Message refusé
email-test-rejected-hint = Le serveur n'autorise peut-être pas l'envoi depuis cette adresse d'expédition.
email-test-timeout-title = Pas de réponse à temps
email-test-timeout-hint = Vérifiez le port et tout pare-feu entre les deux serveurs.
email-test-incomplete-title = Aucun moyen d'envoi
email-test-incomplete-hint = Cet espace de travail n'a pas encore de configuration d'envoi fonctionnelle.
email-test-invalid-title = Réglages incomplets
email-test-invalid-hint = Vérifiez les champs ci-dessus.
email-test-unknown-title = Le test a échoué
email-test-unknown-hint = La réponse du serveur figure ci-dessous.

imap-preset-google-help = Activez IMAP dans les paramètres de Gmail, puis connectez-vous avec un mot de passe d'application (validation en deux étapes requise).
imap-preset-m365-help = Microsoft 365 n'accepte plus les mots de passe via IMAP : ses boîtes aux lettres ne peuvent donc pas être relevées ainsi. Transférez plutôt la boîte vers une adresse de l'espace de travail.
imap-preset-m365-forwarding-link = Configurer le transfert
imap-test-ok-title = Connecté
imap-test-ok-hint = Le serveur a accepté la connexion et la boîte aux lettres s'est ouverte.
imap-test-dns-title = Serveur introuvable
imap-test-dns-hint = Vérifiez le nom du serveur.
imap-test-egress-blocked-title = Connexion non autorisée
imap-test-connect-title = Connexion impossible
imap-test-connect-hint = Vérifiez le port (généralement 993) et que les connexions sortantes sur ce port sont autorisées.
imap-test-tls-title = Échec de la connexion sécurisée
imap-test-tls-hint = Le serveur doit proposer TLS sur ce port. La plupart utilisent 993.
imap-test-auth-title = Connexion refusée
imap-test-auth-hint = Vérifiez le nom d'utilisateur et le mot de passe. De nombreux fournisseurs exigent un mot de passe d'application et l'activation d'IMAP pour la boîte aux lettres.
imap-test-mailbox-title = Boîte aux lettres introuvable
imap-test-mailbox-hint = Vérifiez le nom de la boîte aux lettres. La plupart des serveurs utilisent INBOX.
imap-test-timeout-title = Pas de réponse à temps
imap-test-timeout-hint = Vérifiez le port et tout pare-feu entre les deux serveurs.
imap-test-invalid-title = Réglages incomplets
imap-test-invalid-hint = Vérifiez les champs ci-dessus.
imap-test-unknown-title = Le test a échoué
imap-test-unknown-hint = La réponse du serveur figure ci-dessous.
admin-nav-workspaces-description = Créez, archivez et gérez les espaces de travail des clients et leurs membres.

# Admin: Workspaces (AdminWorkspacesView). Tenant lifecycle —
# create, rename, archive, restore, hard-delete.
admin-workspaces-title = Espaces de travail
admin-workspaces-description = Créez et gérez les espaces de travail des clients. Les slugs sont des identifiants permanents ; archivez un espace de travail avant de le supprimer définitivement.
admin-workspaces-create = Nouvel espace de travail
# admin-workspaces-community-cap (machine, à relire par un locuteur natif).
admin-workspaces-community-cap = Ce déploiement auto-hébergé est limité à { $max } espace de travail. Une licence lève cette limite.
admin-workspaces-include-archived = Inclure les archivés
admin-workspaces-loading = Chargement des espaces de travail…
admin-workspaces-error-load = Échec du chargement des espaces de travail
admin-workspaces-col-slug = Slug
admin-workspaces-col-name = Nom
admin-workspaces-col-plan = Plan
admin-workspaces-col-domain = Domaine personnalisé
admin-workspaces-col-status = Statut
admin-workspaces-col-members = Membres
admin-workspaces-status-active = Actif
admin-workspaces-status-archived = Archivé
admin-workspaces-domain-none = —
admin-workspaces-members-link = Gérer
admin-workspaces-action-rename = Renommer
admin-workspaces-archive = Archiver
admin-workspaces-restore = Restaurer
admin-workspaces-delete = Supprimer définitivement
admin-workspaces-delete-not-archived-hint = Archivez cet espace de travail avant la suppression définitive
admin-workspaces-modal-create-title = Créer un espace de travail
admin-workspaces-modal-rename-title = Renommer l'espace de travail
admin-workspaces-field-slug = Slug
admin-workspaces-field-slug-placeholder = par ex. acme-corp
admin-workspaces-field-slug-hint = Lettres minuscules, chiffres et traits d'union. Non modifiable par la suite.
admin-workspaces-field-name = Nom d'affichage
admin-workspaces-field-name-placeholder = Acme Corporation
admin-workspaces-rename-slug-note = Le slug { $slug } ne peut pas être modifié.
admin-workspaces-rename-submit = Enregistrer le nom
admin-workspaces-cancel = Annuler
admin-workspaces-created-success = Espace de travail { $slug } créé
admin-workspaces-error-create = Échec de la création de l'espace de travail
admin-workspaces-error-archive = Échec de l'archivage de l'espace de travail
admin-workspaces-error-restore = Échec de la restauration de l'espace de travail
admin-workspaces-error-rename = Échec du renommage de l'espace de travail
admin-workspaces-error-delete = Échec de la suppression définitive de l'espace de travail
admin-workspaces-error-slug-required = Le slug est requis
admin-workspaces-error-name-required = Le nom est requis
admin-workspaces-archive-confirm-title = Archiver l'espace de travail ?
admin-workspaces-archive-confirm-message = Archiver { $name } ? Les membres perdront l'accès jusqu'à la restauration. Vous pourrez le supprimer définitivement après l'archivage.
admin-workspaces-archive-confirm-label = Archiver
admin-workspaces-delete-title = Supprimer définitivement l'espace de travail ?
admin-workspaces-delete-message = Supprimer définitivement { $name } et toutes ses données ? Cette action est irréversible.
admin-workspaces-delete-confirm = Supprimer définitivement
admin-workspaces-delete-type-label = Saisissez { $slug } pour confirmer

empty-workspaces-title = Aucun espace de travail
empty-workspaces-description = Créez un espace de travail pour intégrer un nouveau client.

# Admin: Workspace members (AdminWorkspaceMembersView).
admin-workspace-members-title = Membres
admin-workspace-members-back = Retour aux espaces de travail
admin-workspace-members-workspace-label = { $name } ({ $slug })
admin-workspace-members-workspace-fallback = Espace de travail nº{ $id }
admin-workspace-members-description = Invitez des utilisateurs et gérez leurs rôles dans cet espace de travail.
admin-workspace-members-loading = Chargement des membres…
admin-workspace-members-error-load = Échec du chargement des membres
admin-workspace-members-archived-notice = Cet espace de travail est archivé. Restaurez-le avant d'ajouter de nouveaux membres.
admin-workspace-members-invite-heading = Ajouter un membre
admin-workspace-members-invite-user-label = Utilisateur
admin-workspace-members-invite-user-placeholder = Rechercher par nom ou e-mail…
admin-workspace-members-invite-role-label = Rôle
admin-workspace-members-invite-submit = Ajouter le membre
admin-workspace-members-col-user = Utilisateur
admin-workspace-members-col-role = Rôle
admin-workspace-members-col-invited = Invité le
admin-workspace-members-col-accepted = Accepté le
admin-workspace-members-accepted-pending = En attente
admin-workspace-members-role-owner = Propriétaire
admin-workspace-members-role-admin = Administrateur
admin-workspace-members-role-agent = Agent
admin-workspace-members-role-member = Membre
admin-workspace-members-remove = Retirer le membre
admin-workspace-members-remove-confirm-title = Retirer le membre ?
admin-workspace-members-remove-confirm-message = Retirer { $name } de cet espace de travail ? L'accès sera immédiatement révoqué.
admin-workspace-members-remove-confirm-label = Retirer
admin-workspace-members-last-owner-hint = Promouvez un autre membre au rang de propriétaire avant de modifier ou de retirer l'unique propriétaire.
admin-workspace-members-error-last-owner = Impossible de modifier ou de retirer l'unique propriétaire. Promouvez d'abord un autre membre au rang de propriétaire.
admin-workspace-members-error-archived = Impossible d'ajouter des membres à un espace de travail archivé.
admin-workspace-members-error-user-required = Sélectionnez un utilisateur à inviter.
admin-workspace-members-already-member = Cet utilisateur est déjà membre de cet espace de travail.
admin-workspace-members-added-success = { $name } ajouté à l'espace de travail
admin-workspace-members-error-add = Échec de l'ajout du membre
admin-workspace-members-error-role = Échec de la mise à jour du rôle
admin-workspace-members-error-remove = Échec du retrait du membre

empty-workspace-members-title = No members yet
empty-workspace-members-description = Use the form above to add the first member.

# MACHINE TRANSLATION, pending native review (P1.3 workspace members)
route-title-workspace-members = Équipe
workspace-members-title = Équipe
workspace-members-invite = Inviter un coéquipier
# workspace-members-manage-in-control-plane (machine, à relire par un locuteur natif).
workspace-members-manage-in-control-plane = Gérer le personnel dans votre compte Nosdesk
workspace-members-staff-role-hint = Son rôle est un siège de votre compte Nosdesk. Modifiez-le là-bas.
workspace-members-empty-description = Invitez des coéquipiers à collaborer dans cet espace de travail.
workspace-members-error-forbidden = Vous ne pouvez gérer que les agents et les membres. La gestion des administrateurs ou des propriétaires nécessite le rôle de propriétaire.
workspace-members-you = (vous)
workspace-members-search-placeholder = Rechercher des coéquipiers…
workspace-members-col-status = Statut
workspace-members-col-joined = Arrivée
workspace-members-status-active = Actif
workspace-members-invited-label = Invité
workspace-members-role-trigger = Modifier le rôle de { $name } (actuellement { $role })
workspace-members-empty-search-title = Aucun coéquipier correspondant
workspace-members-empty-search-description = Essayez un autre nom ou une autre adresse e-mail.

admin-nav-guest-access-title = Accès invité
admin-nav-guest-access-description = Contrôlez ce que les visiteurs non authentifiés peuvent voir et soumettre
admin-nav-auth-providers-title = Fournisseurs de connexion
admin-nav-auth-providers-description = Configurez le SSO, Microsoft Entra et l'authentification locale
admin-nav-search-title = Recherche
admin-nav-search-description = Gérez l'index de recherche et consultez les statistiques d'indexation
admin-nav-system-settings-title = Paramètres système
admin-nav-system-settings-description = Gérez le stockage, nettoyez les fichiers obsolètes et la maintenance
admin-nav-backup-restore-title = Sauvegarde et restauration
admin-nav-backup-restore-description = Exportez et restaurez les données système et les pièces jointes

# Admin : Paramètres système.
admin-system-title = Paramètres système
admin-system-storage-title = Gestion du stockage
admin-system-storage-description = Supprimez les anciennes images de profil et avatars qui ne sont plus nécessaires pour libérer de l'espace disque.
admin-system-storage-clean = Nettoyer
admin-system-storage-cleaning = Nettoyage...
admin-system-storage-confirm-title = Nettoyer les images obsolètes ?
admin-system-storage-confirm-message = Cette action est irréversible.
admin-system-storage-confirm-label = Nettoyer
admin-system-cleanup-success = Nettoyage terminé
admin-system-cleanup-failed = Échec du nettoyage
admin-system-cleanup-stat-avatars = Avatars :
admin-system-cleanup-stat-banners = Bannières :
admin-system-cleanup-stat-thumbnails = Miniatures :
admin-system-cleanup-stat-checked = Vérifiés :
admin-system-cleanup-stat-errors = Erreurs :
admin-system-cleanup-view-errors = Voir les erreurs ({ $count })
admin-system-cleanup-error-unexpected = Une erreur inattendue est survenue lors du nettoyage des images
# MACHINE TRANSLATION, pending native review
admin-system-thumbnails-title = Miniatures des photos de profil
admin-system-thumbnails-description = Régénère les miniatures d'avatar manquantes ou obsolètes. Les restaurations omettent les miniatures pour économiser de l'espace ; lancez cette opération si les photos de profil semblent cassées après une restauration. Sans risque à tout moment : seul ce qui manque est régénéré.
admin-system-thumbnails-action = Régénérer
admin-system-thumbnails-running = Régénération en cours...
admin-system-thumbnails-success = Miniatures régénérées
admin-system-thumbnails-failed = Échec de la régénération
admin-system-thumbnails-stat-checked = Vérifiées :
admin-system-thumbnails-stat-regenerated = Régénérées :
admin-system-thumbnails-stat-failed = Échecs :
admin-system-thumbnails-error-unexpected = Une erreur inattendue s'est produite lors de la régénération des miniatures

# Admin : gestion de l'index de recherche.
admin-search-mgmt-title = Gestion de l'index de recherche
admin-search-mgmt-description = Gérez l'index de recherche en texte intégral pour les tickets, la documentation, les actifs et les utilisateurs.
admin-search-mgmt-stats-title = Statistiques de l'index
admin-search-mgmt-refresh = Actualiser
admin-search-mgmt-stats-loading = Chargement des statistiques d’index de recherche
admin-search-mgmt-total-documents = Documents totaux
admin-search-mgmt-index-size = Taille de l'index
admin-search-mgmt-status = Statut
admin-search-mgmt-status-rebuilding = Reconstruction
admin-search-mgmt-status-ready = Prêt
admin-search-mgmt-entity-types = Types d'entités
admin-search-mgmt-stats-error = Échec de la récupération des statistiques de l'index
admin-search-mgmt-rebuild-title = Reconstruire l'index de recherche
admin-search-mgmt-rebuild-description = Reconstruit l'intégralité de l'index de recherche à partir de la base de données. Réindexe tous les tickets, commentaires, pages de documentation, pièces jointes, actifs et utilisateurs. À utiliser si les résultats de recherche sont manquants ou obsolètes.
admin-search-mgmt-rebuild = Reconstruire l'index
admin-search-mgmt-rebuilding = Reconstruction...
admin-search-mgmt-rebuild-success = Index reconstruit avec succès
admin-search-mgmt-rebuild-failed = Échec de la reconstruction
admin-search-mgmt-rebuild-stat-tickets = Tickets :
admin-search-mgmt-rebuild-stat-comments = Commentaires :
admin-search-mgmt-rebuild-stat-docs = Documents :
admin-search-mgmt-rebuild-stat-attachments = Pièces jointes :
admin-search-mgmt-rebuild-stat-devices = Actifs :
admin-search-mgmt-rebuild-stat-users = Utilisateurs :
admin-search-mgmt-rebuild-stat-projects = Projets :
admin-search-mgmt-rebuild-stat-total = Total :
admin-search-mgmt-rebuild-confirm-title = Reconstruire l'index de recherche ?
admin-search-mgmt-rebuild-confirm-message = Cela peut prendre quelques instants selon le volume de données.
admin-search-mgmt-rebuild-confirm-label = Reconstruire
admin-search-mgmt-rebuild-error-unexpected = Une erreur inattendue est survenue lors de la reconstruction de l'index

# Admin : Configuration des e-mails.
# (machine, à relire par un locuteur natif).
# (machine, à relire par un locuteur natif).
admin-nav-email-delivery-title = Distribution des e-mails
admin-nav-email-delivery-description = Identité d'expéditeur, domaine et activité de distribution
route-title-admin-email-delivery = Distribution des e-mails
admin-email-delivery-title = Distribution des e-mails
admin-email-delivery-description = Comment cet espace de travail envoie ses e-mails et comment se déroule la distribution.
admin-email-delivery-tab-setup = Configuration
admin-email-delivery-tab-activity = Activité
# (machine, à relire par un locuteur natif).
admin-nav-channels-title = Canaux
admin-nav-channels-description = Sources entrantes qui deviennent des tickets
route-title-admin-channels = Canaux
admin-channels-list-title = Canaux
admin-channels-list-description = Sources entrantes qui transforment les messages en tickets.
admin-channels-add = Ajouter un canal
admin-channels-add-prompt = Choisissez un type de canal
admin-channels-type-email-imap = E-mail (IMAP)
admin-channels-type-email-imap-description = Interroger une boîte aux lettres et transformer les messages en tickets
# MT: pending native review (fr-FR)
admin-channels-type-email-managed = Adresse e-mail de l'espace de travail
admin-channels-type-email-managed-description = Votre adresse de support intégrée ; reçoit les e-mails des clients et envoie vos réponses
admin-channels-type-email-forward = Transfert d'e-mails
# MT: pending native review (fr-FR)
admin-channels-type-email-forward-description = Transférez votre boîte de support vers une adresse que nous générons ; aucun identifiant requis
# MT: pending native review (fr-FR)
admin-channels-forwarding-title = Transfert d'e-mails
# MT: pending native review (fr-FR)
admin-channels-forwarding-description = Transférez votre boîte de support vers une adresse générée et les nouveaux e-mails deviennent des tickets. Aucun identifiant de boîte aux lettres requis.
# MT: pending native review (fr-FR)
admin-channels-forwarding-not-enabled = Le transfert d'e-mails n'est pas disponible sur cette instance.
# MT: pending native review (fr-FR)
admin-channels-forwarding-create-heading = Configurer le transfert
# MT: pending native review (fr-FR)
admin-channels-forwarding-create-description = Créez le canal pour générer votre adresse de transfert.
# MT: pending native review (fr-FR)
admin-channels-forwarding-name-placeholder = Nom du canal (facultatif)
# MT: pending native review (fr-FR)
admin-channels-forwarding-default-name = Transfert d'e-mails
# MT: pending native review (fr-FR)
admin-channels-forwarding-create-button = Créer l'adresse de transfert
# MT: pending native review (fr-FR)
admin-channels-forwarding-creating = Création...
# MT: pending native review (fr-FR)
admin-channels-forwarding-error-create = Échec de la création du canal de transfert
# MT: pending native review (fr-FR)
admin-channels-forwarding-address-heading = Votre adresse de transfert
# MT: pending native review (fr-FR)
admin-channels-forwarding-address-description = Transférez votre boîte de support vers cette adresse.
# MT: pending native review (fr-FR)
admin-channels-forwarding-copy = Copier
# MT: pending native review (fr-FR)
admin-channels-forwarding-copied = Copié
# MT: pending native review (fr-FR)
admin-channels-forwarding-instructions-heading = Comment transférer
# MT: pending native review (fr-FR)
admin-channels-forwarding-instructions-body = Dans votre fournisseur de messagerie, ajoutez une règle qui transfère votre boîte de support vers l'adresse ci-dessus. Les nouveaux messages arrivent alors sous forme de tickets.
# DRAFT: machine-translated, pending native review.
admin-channels-held-heading = Nos propres e-mails, renvoyés
admin-channels-held-description = Ces messages sont revenus sur ce canal depuis une adresse d'envoi à nous, ou portent la marque de nos propres e-mails ; rien n'a donc été créé. En général, une boîte aux lettres nous renvoie nos e-mails. Traitez-en un quand même s'il s'agit d'un vrai message.
admin-channels-held-process = Traiter quand même
admin-channels-held-no-subject = (sans objet)
admin-channels-held-no-sender = (sans expéditeur)
admin-channels-held-reason-origin-marker = Envoyé par cet espace de travail
admin-channels-held-reason-own-address = Depuis notre adresse d'envoi
admin-channels-held-reason-own-address-dmarc-fail = Falsifié depuis notre adresse d'envoi
admin-channels-held-reason-claims-account = Un transfert nomme un membre de l'équipe ou un compte vérifié
admin-channels-held-result-ticket = Ticket n° { $number } ouvert.
admin-channels-held-result-reply = Ajouté en réponse au ticket n° { $number }.
admin-channels-held-result-nothing = Traité ; rien n'a été créé.
admin-channels-held-error = Impossible de traiter le message
# MT: pending native review (fr-FR)
admin-nav-unrouted-inbound-title = Courrier entrant non routé
# MT: pending native review (fr-FR)
admin-nav-unrouted-inbound-description = Courrier transféré ne correspondant à aucune adresse
# MT: pending native review (fr-FR)
admin-unrouted-title = Courrier entrant non routé
# MT: pending native review (fr-FR)
admin-unrouted-description = Courrier transféré ayant passé les analyses anti-spam et antivirus mais ne correspondant à aucune adresse de transfert active, généralement une cible de transfert mal saisie ou obsolète.
# MT: pending native review (fr-FR)
admin-unrouted-count-label = au cours des 7 derniers jours
# MT: pending native review (fr-FR)
admin-unrouted-empty-title = Rien de non routé
# MT: pending native review (fr-FR)
admin-unrouted-empty-description = Tout le courrier transféré a correspondu à une adresse. Un transfert mal configuré apparaîtrait ici.
# MT: pending native review (fr-FR)
admin-unrouted-col-recipient = Envoyé à
# MT: pending native review (fr-FR)
admin-unrouted-col-from = De
# MT: pending native review (fr-FR)
admin-unrouted-col-subject = Objet
# MT: pending native review (fr-FR)
admin-unrouted-col-received = Reçu
# MT: pending native review (fr-FR)
admin-unrouted-no-sender = (aucun expéditeur)
# MT: pending native review (fr-FR)
admin-unrouted-no-subject = (aucun objet)
# MT: pending native review (fr-FR)
admin-unrouted-error-load = Échec du chargement du courrier non routé
admin-channels-status-active = Actif
admin-channels-status-disabled = Désactivé
admin-channels-status-error = Erreur
admin-channels-empty-title = Aucun canal pour le moment
admin-channels-empty-description = Ajoutez un canal pour transformer les messages entrants en tickets.

# Admin : Accès invité.
admin-guest-title = Accès invité
admin-guest-description = Contrôlez ce que les visiteurs non authentifiés peuvent voir et soumettre. Toutes les fonctions sont désactivées par défaut.
admin-guest-loading = Chargement des paramètres invité...
admin-guest-features-title = Fonctions publiques
admin-guest-toggle-tickets-label = Accepter les tickets des invités
admin-guest-toggle-tickets-description = Affiche un formulaire public de ticket à { $url }.
admin-guest-toggle-public-docs-label = Documentation publique
admin-guest-toggle-public-docs-description = Rend accessibles sans connexion les pages marquées « publiques » à { $url }.
admin-guest-toggle-kb-search-label = Recherche dans la base de connaissances publique
admin-guest-toggle-kb-search-description = Recherche dans la documentation publique. Nécessite l'option « Documentation publique » activée.
admin-guest-toggle-help-label = Page d'aide en libre-service
admin-guest-toggle-help-description = Une page d'aide à { $url } avec des liens vers la réinitialisation du mot de passe et l'envoi de tickets.
admin-guest-toggle-share-domain-label = Partager les demandes au sein d'une organisation
admin-guest-toggle-share-domain-description = Les demandeurs voient aussi, sans pouvoir y répondre, les demandes de leurs collègues au même domaine de messagerie vérifié. Les demandes créées par le personnel ne sont partagées que si vous les incluez ci-dessous. Les adresses gmail.com, outlook.com et autres messageries gratuites ne sont jamais partagées.
admin-guest-toggle-share-staff-label = Inclure les demandes créées par le personnel
admin-guest-toggle-share-staff-description = Partage aussi les demandes que les agents et les administrateurs ont créées en leur propre nom. Désactivé par défaut.
# MACHINE TRANSLATION, pending native review
admin-guest-org-domains-label = Domaines de messagerie de l'organisation
admin-guest-org-domains-description = Lorsqu'une personne de l'un de ces domaines met en copie un collègue du même domaine, ce collègue voit la demande en entier. Les domaines de votre fournisseur de connexion sont aussi pris en compte. Les messageries personnelles ne peuvent pas être ajoutées.
admin-guest-org-domains-placeholder = exemple.fr
admin-guest-org-domains-hint = Un domaine par ligne.
admin-guest-org-domains-sign-in = Déjà pris en compte via votre fournisseur de connexion : { $domains }
admin-guest-submissions-title = Soumissions de tickets invités
admin-guest-submissions-description = Comportement pour les tickets soumis via le formulaire public.
admin-guest-toggle-email-verification-label = Exiger la confirmation par e-mail
admin-guest-toggle-email-verification-description = Met les soumissions en attente jusqu'à confirmation. Donne aussi accès au portail.
admin-guest-toggle-attachments-label = Autoriser les pièces jointes
admin-guest-toggle-attachments-description = Les soumissions peuvent inclure des images, PDF et fichiers texte/log (≤10 Mo, max 5 par ticket).
admin-guest-default-priority-label = Priorité par défaut
admin-guest-default-priority-hint = Appliquée à toute soumission d'invité. Les agents peuvent re-trier ensuite.
admin-guest-intro-message-label = Message d'introduction
admin-guest-intro-message-optional = (facultatif)
admin-guest-intro-message-placeholder = ex. Nous répondons sous un jour ouvré, du lundi au vendredi. Pour les pannes urgentes, appelez le 555-1234.
admin-guest-intro-message-hint = Affiché au-dessus du formulaire public. Idéal pour indiquer votre délai de réponse. Texte brut, retours à la ligne conservés.
admin-guest-intro-message-count = { $count } / 500
admin-guest-rate-limit-label = Limite de débit
admin-guest-rate-limit-suffix = par IP / heure
admin-guest-rate-limit-hint = Baissez cette valeur si vous voyez du spam depuis des IP partagées.
admin-guest-unsaved = Modifications non enregistrées
admin-guest-save = Enregistrer les paramètres
admin-guest-saving = Enregistrement...
admin-guest-error-load = Échec du chargement des paramètres invité
admin-guest-error-save = Échec de l'enregistrement des paramètres invité
admin-guest-saved = Paramètres d'accès invité enregistrés

# Admin : Import de données.
admin-data-import-title = Import de données
# MT: pending native review (fr-FR)
admin-data-import-description = Importez une fois les données d'un autre outil, ou gardez-les synchronisées avec un annuaire.
# MT: pending native review (fr-FR)
admin-data-import-notice = Les imports peuvent notifier les personnes concernées. Les imports de feuilles de calcul et les synchronisations d'annuaire mettent à jour les enregistrements correspondants ; les imports de documentation et Nosdesk ne font qu'ajouter.
# MT: pending native review (fr-FR)
admin-data-import-group-once = Importer une fois
# MT: pending native review (fr-FR)
admin-data-import-group-sync = Garder synchronisé
admin-data-import-status-available = Disponible
admin-data-import-status-coming-soon = Bientôt disponible
admin-data-import-status-beta = Bêta
# MT: pending native review (fr-FR)
admin-data-import-status-new = Nouveau
# MT: pending native review (fr-FR)
admin-data-import-docs-title = Documentation
# MT: pending native review (fr-FR)
admin-data-import-docs-description = Des fichiers Markdown, ou un export de BookStack, Confluence, Notion, Obsidian, GitBook ou Nosdesk.
# MT: pending native review (fr-FR)
admin-data-import-microsoft-title = Microsoft Entra ID
# MT: pending native review (fr-FR)
admin-data-import-microsoft-description = Des utilisateurs, des groupes et des appareils depuis Microsoft Entra ID.
# MT: pending native review (fr-FR)
admin-data-import-csv-title = Feuille de calcul
# MT: pending native review (fr-FR)
admin-data-import-csv-description = Des actifs, des utilisateurs, des tickets et des sites depuis un fichier .csv ou .xlsx.
admin-data-import-ad-title = LDAP / Active Directory
# MT: pending native review (fr-FR)
admin-data-import-ad-description = Des utilisateurs et des groupes depuis Active Directory ou un autre annuaire LDAP.

# Admin : Fournisseurs d'authentification.
admin-auth-providers-title = Fournisseurs de connexion
admin-auth-providers-env-notice-prefix = Les fournisseurs d'authentification se configurent via des variables d'environnement dans votre fichier
admin-auth-providers-env-notice-suffix = . Utilisez le bouton « Valider la config » pour vérifier la configuration de chaque fournisseur.
admin-auth-providers-loading = Chargement des fournisseurs...
admin-auth-providers-default-badge = Défaut
admin-auth-providers-configured = Configuré
admin-auth-providers-not-configured = Non configuré
admin-auth-providers-enabled = Activé
admin-auth-providers-client-id = ID client
admin-auth-providers-tenant-id = ID locataire
admin-auth-providers-redirect-uri = URI de redirection
admin-auth-providers-secret = Secret
admin-auth-providers-secret-not-set = Non défini
admin-auth-providers-env-label = Env :
admin-auth-providers-empty-title = Aucun fournisseur d'authentification trouvé
admin-auth-providers-empty-description = Configurez les fournisseurs d'authentification dans vos variables d'environnement
admin-auth-providers-error-load = Échec du chargement des fournisseurs d'authentification
admin-auth-providers-error-validate = Échec de la validation de la configuration

# Admin : Jetons d'API.
admin-api-tokens-title = Jetons d'API
admin-api-tokens-description = Gérez les jetons d'API pour l'accès programmatique
admin-api-tokens-create = Créer un jeton
admin-api-tokens-create-short = Créer
admin-api-tokens-loading = Chargement des jetons...
admin-api-tokens-active-heading = Jetons actifs
admin-api-tokens-revoked-heading = Jetons révoqués
admin-api-tokens-user-prefix = Utilisateur :
admin-api-tokens-created-prefix = Créé { $when }
admin-api-tokens-expires-prefix = Expire { $when }
admin-api-tokens-no-expiration = Sans expiration
admin-api-tokens-last-used-label = Dernière utilisation :
admin-api-tokens-last-used-never = Jamais
admin-api-tokens-revoked-prefix = Révoqué { $when }
admin-api-tokens-revoke-title = Révoquer le jeton
admin-api-tokens-error-load = Échec du chargement des jetons d'API
admin-api-tokens-error-create = Échec de la création du jeton
admin-api-tokens-error-revoke = Échec de la révocation du jeton
admin-api-tokens-error-name-required = Le nom du jeton est requis
admin-api-tokens-error-user-required = Veuillez sélectionner un utilisateur
admin-api-tokens-revoke-success = Jeton révoqué avec succès
admin-api-tokens-modal-create-title = Créer un jeton d'API
admin-api-tokens-modal-name-label = Nom du jeton
admin-api-tokens-modal-name-placeholder = ex. CI/CD Pipeline
admin-api-tokens-modal-name-hint = Un nom descriptif pour identifier ce jeton
admin-api-tokens-modal-user-label = Utilisateur (agit en tant que)
admin-api-tokens-modal-user-placeholder = Sélectionnez un utilisateur...
admin-api-tokens-modal-user-hint = Le jeton aura les mêmes permissions que cet utilisateur
admin-api-tokens-modal-expiration-label = Expiration
admin-api-tokens-modal-no-expiration-label = Sans expiration
admin-api-tokens-modal-expires-days-suffix = jours
admin-api-tokens-modal-expires-hint = Le jeton expirera après { $days } jours
admin-api-tokens-modal-no-expiration-warning = Les jetons sans expiration sont moins sécurisés
admin-api-tokens-modal-cancel = Annuler
admin-api-tokens-modal-creating = Création...
admin-api-tokens-created-title = Jeton créé
admin-api-tokens-created-warning = Copiez ce jeton maintenant, il ne sera plus affiché !
admin-api-tokens-copied = Copié !
admin-api-tokens-copy-title = Copier dans le presse-papiers
admin-api-tokens-bearer-hint-prefix = Utilisez ce jeton avec l'en-tête
admin-api-tokens-bearer-hint-suffix = .
admin-api-tokens-workspace-bound = Ce jeton fonctionne uniquement dans { $workspace }. Créez un jeton distinct pour un autre espace de travail.
admin-api-tokens-done = Terminé
admin-api-tokens-revoke-modal-title = Révoquer le jeton
admin-api-tokens-revoke-confirm-message = Confirmez-vous la révocation du jeton « { $name } » ?
admin-api-tokens-revoke-warning = Cette action est irréversible. Les systèmes utilisant ce jeton perdront l'accès.
admin-api-tokens-revoking = Révocation...
# Portées des jetons API (machine, à relire par un locuteur natif).
admin-api-tokens-modal-scopes-label = Autorisations
admin-api-tokens-scope-access-full = Accès complet
# MACHINE TRANSLATION, pending native review
admin-api-tokens-scope-access-full-desc = Tout ce que l'utilisateur sélectionné peut faire via l'API.
admin-api-tokens-scope-access-read = Lecture seule
# MACHINE TRANSLATION, pending native review
admin-api-tokens-scope-access-read-desc = Lire tous les domaines sauf le journal d'audit.
admin-api-tokens-scope-access-custom = Personnalisé
admin-api-tokens-scope-access-custom-desc = N'accorder que des domaines précis.
admin-api-tokens-scope-level-none = Aucun
admin-api-tokens-scope-level-read = Lecture
admin-api-tokens-scope-level-write = Écriture
admin-api-tokens-scope-level-manage = Gérer
admin-api-tokens-scope-domain-tickets = Tickets
admin-api-tokens-scope-domain-assets = Actifs
admin-api-tokens-scope-domain-docs = Documentation
admin-api-tokens-scope-domain-projects = Projets
admin-api-tokens-scope-domain-users = Utilisateurs
admin-api-tokens-scope-domain-notifications = Notifications
# MACHINE TRANSLATION, pending native review
admin-api-tokens-scope-domain-places = Lieux
admin-api-tokens-scope-domain-analytics = Analytique
admin-api-tokens-scope-domain-admin = Paramètres d'administration
admin-api-tokens-scope-domain-audit = Journal d'audit
# MACHINE TRANSLATION, pending native review
admin-api-tokens-mcp-access = Accès MCP
admin-api-tokens-mcp-endpoint = Point de terminaison MCP
admin-api-tokens-mcp-endpoint-hint = Donnez à un agent IA cette adresse et un jeton avec l'accès MCP. La lecture lui permet de rechercher et de lire ; l'écriture lui permet aussi d'ajouter des notes internes et de modifier ou d'ouvrir des tickets.
admin-api-tokens-scope-mcp-desc = Permet à un agent IA d'utiliser ce jeton. Non inclus dans l'accès complet.
admin-api-tokens-scope-custom-empty = Sélectionnez au moins une autorisation.
admin-api-tokens-scope-chip-full = Accès complet
admin-api-tokens-scope-chip-readonly = Lecture seule
admin-api-tokens-error-scopes-required = Sélectionnez au moins une autorisation pour un jeton personnalisé.
admin-api-tokens-modal-expires-preset-days = { $days } jours
admin-api-tokens-modal-expires-preset-custom = Personnalisé

# Admin : Réponses prédéfinies (CannedResponsesView). Modèles de
# réponse réutilisables que le sélecteur du composeur insère à la
# demande. Bibliothèque partagée au niveau de l'espace de travail ;
# écriture réservée aux administrateurs.
admin-canned-responses-title = Réponses enregistrées
admin-canned-responses-description = Modèles de réponse réutilisables que les agents peuvent insérer dans le composeur de tickets. Les variables {"{{"}variable{"}}"} sont substituées au moment de l'insertion.
admin-canned-responses-loading = Chargement des modèles...
admin-canned-responses-create = Nouvelle réponse enregistrée
admin-canned-responses-create-title = Nouvelle réponse enregistrée
admin-canned-responses-edit-title = Modifier la réponse enregistrée
admin-canned-responses-create-submit = Créer
admin-canned-responses-save = Enregistrer
admin-canned-responses-cancel = Annuler
admin-canned-responses-search-placeholder = Rechercher par titre ou contenu...
admin-canned-responses-search-aria = Rechercher des réponses enregistrées
admin-canned-responses-column-name = Nom
admin-canned-responses-column-updated = Mis à jour
admin-canned-responses-column-inserts = Insertions
admin-canned-responses-column-inserts-title = Nombre d'insertions dans les 30 derniers jours
admin-canned-responses-delete-title = Supprimer le modèle
admin-canned-responses-delete-aria = Supprimer le modèle { $name }
admin-canned-responses-delete-confirm-title = Supprimer la réponse enregistrée
admin-canned-responses-delete-confirm-message = Supprimer définitivement « { $name } » ? Les agents ne la verront plus dans le sélecteur du composeur.
admin-canned-responses-delete-confirm-button = Supprimer
admin-canned-responses-empty-title = Aucune réponse enregistrée pour l'instant
admin-canned-responses-empty-description = Créez votre premier modèle de réponse et les agents pourront l'insérer depuis le composeur en un clic.
admin-canned-responses-no-matches-title = Aucun modèle correspondant
admin-canned-responses-no-matches-description = Rien ne correspond à « { $query } ». Essayez un autre mot.
admin-canned-responses-field-title = Titre
admin-canned-responses-field-title-placeholder = par ex. Réinitialisation du mot de passe
admin-canned-responses-field-body = Contenu
admin-canned-responses-field-body-placeholder = Bonjour {"{{"}customer_name{"}}"}, ...
admin-canned-responses-field-body-hint = Variables prises en charge : { $variables }
admin-canned-responses-warn-unknown-variables = Variables inconnues : { $names }. Elles apparaîtront telles quelles dans les réponses aux clients ; corrigez-les ou supprimez-les.
admin-canned-responses-error-load = Échec du chargement des réponses enregistrées
admin-canned-responses-error-save = Échec de l'enregistrement
admin-canned-responses-error-delete = Échec de la suppression
admin-canned-responses-error-title-required = Le titre est obligatoire
admin-canned-responses-error-body-required = Le contenu est obligatoire
admin-canned-responses-error-unknown-variables = Variables inconnues : { $names }. Supprimez-les ou corrigez-les avant d'enregistrer.
admin-canned-responses-success-created = Réponse enregistrée créée
admin-canned-responses-success-updated = Réponse enregistrée enregistrée
admin-canned-responses-success-deleted = Réponse enregistrée supprimée
admin-canned-responses-browse-starters = Parcourir les réponses de départ
admin-canned-responses-editor-insert-label = Insérer :
admin-canned-responses-edit-back-label = Retour aux réponses enregistrées
admin-canned-responses-editor-variable-aria = Variable : { $name }
admin-canned-responses-editor-insert-variable-aria = Insérer la variable { $name }
admin-canned-responses-edit-not-found = Cette réponse enregistrée est introuvable. Elle a peut-être été supprimée dans un autre onglet.
admin-canned-responses-preview-heading = Aperçu
admin-canned-responses-preview-empty = Le contenu est vide. Commencez à saisir dans l'éditeur pour voir l'aperçu.
admin-canned-responses-preview-hint = Rendu avec des valeurs d'exemple. Les vrais tickets substituent les valeurs disponibles au moment de l'insertion.
admin-canned-responses-starters-title = Partir d'un modèle
admin-canned-responses-starters-description = Choisissez un modèle de départ. Vous pouvez tout modifier avant d'enregistrer.
admin-canned-responses-starters-loading = Chargement des modèles...
admin-canned-responses-starters-error-load = Échec du chargement des modèles de départ
admin-canned-responses-starters-use = Utiliser

# Admin : SLA.
admin-sla-title = SLA
admin-sla-no-calendars-hint = Aucun calendrier. Ajoutez-en un ci-dessous : chaque politique SLA a besoin d’un calendrier pour calculer ses objectifs.
admin-sla-no-policies-hint = Aucune politique SLA. Ajoutez-en une ci-dessous : sans politique, les tickets n’ont pas de pastille SLA.
admin-sla-description = Les calendriers de travail et les politiques SLA alimentent la pastille SLA par ticket. Nosdesk inclut un calendrier par défaut Lun.–Ven. 9 h–17 h UTC et une politique de 4 h de réponse / 24 h de résolution. Modifiez-les ci-dessous ou ajoutez des entrées pour des catégories ou priorités spécifiques.
admin-sla-switch-heading = Suivi des SLA
admin-sla-switch-label = Mesurer les tickets par rapport aux objectifs SLA
admin-sla-switch-on-desc = Chaque nouveau ticket est mesuré selon les politiques ci-dessous, et les agents sont prévenus lorsqu'un objectif est dépassé.
admin-sla-switch-off-desc = Aucun ticket n'est mesuré et aucun dépassement n'est signalé. Vos calendriers et politiques sont conservés pour le jour où vous activerez les SLA.
admin-sla-default-prompt = Les SLA mesurent chaque ticket selon les objectifs par défaut de 4 h et 24 h, sur un calendrier du lundi au vendredi de 9 h à 17 h UTC.
admin-sla-default-prompt-action = Désactiver
admin-sla-turn-on-title = Activer les SLA ?
admin-sla-turn-on-message = Les SLA mesureront les nouveaux tickets à partir de maintenant. Les tickets existants restent sans SLA ; activez-le pour l'un d'eux depuis le ticket.
admin-sla-turn-on-confirm = Activer
admin-sla-turn-off-title = Désactiver les SLA ?
admin-sla-turn-off-message = Les tickets ne sont plus mesurés et aucun dépassement n'est signalé. Vos calendriers et politiques sont conservés. Si vous réactivez les SLA, seuls les nouveaux tickets seront mesurés.
admin-sla-turn-off-confirm = Désactiver
admin-sla-switch-error = Impossible de modifier les SLA. Réessayez.
admin-sla-loading = Chargement…
admin-sla-error-load = Échec du chargement de la configuration SLA
admin-sla-error-create = Échec de la création
admin-sla-error-delete = Échec de la suppression
admin-sla-error-update = Échec de la mise à jour
admin-sla-calendars-heading = Calendriers ouvrés
admin-sla-policies-heading = Politiques SLA
admin-sla-col-name = Nom
admin-sla-col-tz = Fuseau
admin-sla-col-default = Défaut
admin-sla-col-targets = Cibles (temps ouvré)
admin-sla-col-matches = Correspondances
admin-sla-matches-none = aucune
admin-sla-matches-total = { $count } correspond.
admin-sla-matches-at-risk = { $count } à risque
admin-sla-matches-breached = { $count } violé
admin-sla-matches-at-risk-title = Tickets à moins de 25 % de leur cible de réponse.
admin-sla-matches-breached-title = Tickets ayant dépassé leur cible de réponse.
admin-sla-col-calendar = Calendrier
admin-sla-default-badge = Défaut
admin-sla-set-default = Définir par défaut
admin-sla-delete = Supprimer
admin-sla-edit = Modifier
admin-sla-save = Enregistrer
admin-sla-cancel = Annuler
admin-sla-delete-confirm-title = Supprimer ?
admin-sla-calendar-delete-confirm = Supprimer ce calendrier ? Les politiques qui le référencent devront en choisir un autre.
admin-sla-policy-delete-confirm = Supprimer cette politique ? Les tickets qui en dépendent perdront leur pastille SLA jusqu'à ce qu'une autre politique s'applique. Action irréversible.
admin-sla-new-calendar-heading = Nouveau calendrier
admin-sla-new-policy-heading = Nouvelle politique
admin-sla-new-calendar-button = Nouveau calendrier
admin-sla-new-policy-button = Nouvelle politique
admin-sla-new-calendar-title = Nouveau calendrier ouvré
admin-sla-new-policy-title = Nouvelle politique SLA
admin-sla-edit-policy-title = Modifier la politique SLA
admin-sla-error-save = Échec de l'enregistrement
admin-sla-form-conditions-heading = Conditions
admin-sla-form-targets-heading = Cibles
admin-sla-field-name = Nom
admin-sla-field-tz = Fuseau horaire
admin-sla-field-calendar = Calendrier
admin-sla-calendar-workspace-default = Calendrier par défaut de l’espace de travail
admin-sla-field-response = Réponse (minutes ouvrées)
admin-sla-field-resolution = Résolution (minutes ouvrées)
admin-sla-field-priority = Filtre de priorité
admin-sla-field-category = Filtre de catégorie
admin-sla-field-assignee-group = Filtre de groupe d'attribution
admin-sla-placeholder-name = Heures de support UE
admin-sla-placeholder-tz = Choisir un fuseau horaire
admin-sla-tz-search-placeholder = Rechercher des fuseaux...
admin-sla-tz-no-matches = Aucun fuseau correspondant
admin-sla-policy-name-placeholder = Incidents critiques
admin-sla-edit-calendar-title = Modifier le calendrier
admin-sla-field-schedule = Heures ouvrées
admin-sla-schedule-day-mon = Lun
admin-sla-schedule-day-tue = Mar
admin-sla-schedule-day-wed = Mer
admin-sla-schedule-day-thu = Jeu
admin-sla-schedule-day-fri = Ven
admin-sla-schedule-day-sat = Sam
admin-sla-schedule-day-sun = Dim
admin-sla-schedule-remove-range-aria = Supprimer cette plage
admin-sla-schedule-resize-open-aria = Faites glisser pour modifier l'heure d'ouverture
admin-sla-schedule-resize-close-aria = Faites glisser pour modifier l'heure de fermeture
admin-sla-schedule-timeline-hint = Cliquez sur une piste vide pour ajouter des heures ; faites glisser les bords d'une barre pour la redimensionner, ou cliquez sur la barre pour saisir une heure précise.
admin-sla-schedule-edit-range-aria = Modifier la plage horaire
admin-sla-field-holidays = Jours fériés
admin-sla-holidays-empty-hint = Aucun jour férié pour le moment. Ajoutez une date ci-dessous pour la marquer comme non ouvrée.
admin-sla-holiday-date = Date
admin-sla-holiday-label = Libellé
admin-sla-holiday-placeholder = ex. Jour férié
admin-sla-holiday-add = Ajouter
admin-sla-holiday-remove-aria = Supprimer ce jour férié
admin-sla-holiday-annual = Récurrence annuelle
admin-sla-holiday-annual-hint = Répéter la même date (MM-JJ) chaque année (ex. Noël).
admin-sla-holiday-annual-badge = Annuel
admin-sla-holiday-import-label = Importer un préréglage :
admin-sla-holiday-import-placeholder = Choisir un pays...
admin-sla-holiday-import-summary = { $country } : { $added } ajouté(s), { $skipped } ignoré(s) (déjà présent)

sla-explain-aria = Explication SLA
sla-explain-title = Pourquoi ce SLA ?
sla-explain-error = Impossible de charger l'explication SLA.
sla-explain-no-policy = Aucune politique SLA ne correspond à ce ticket, aucune cible ne s'applique.
sla-explain-default-badge = Défaut de l'espace
sla-explain-no-filters = Correspondance par défaut de l'espace (aucun filtre défini).
sla-explain-filter-priority = La priorité est { $value }
sla-explain-filter-category = La catégorie est { $name }
sla-explain-filter-group = L'attributaire est dans { $name }
sla-explain-calendar-label = Calendrier
sla-explain-targets-label = Cibles
sla-explain-targets = { $response } réponse · { $resolution } résolution
sla-explain-state-label = État
sla-explain-state-running = Compteur en cours ({ $state })
sla-explain-state-paused = Compteur en pause ({ $state })
sla-explain-state-stopped = Compteur arrêté ({ $state })
sla-explain-fmt-minutes = { $n }m
sla-explain-fmt-hours = { $n }h
sla-explain-fmt-days = { $n }j

ticket-detail-sla-explain-aria = Montrer pourquoi ce SLA a été choisi

date-picker-prev-month-aria = Mois précédent
date-picker-next-month-aria = Mois suivant
# MACHINE TRANSLATION, pending native review
date-picker-open-calendar-aria = Ouvrir le calendrier
date-segment-day = Jour
date-segment-month = Mois
date-segment-year = Année
date-segment-hour = Heure
date-segment-minute = Minute
date-segment-second = Seconde
date-segment-day-period = AM/PM
date-range-start-segment = { $segment } de début
date-range-end-segment = { $segment } de fin
admin-sla-priority-any = Toutes
admin-sla-category-any = Toutes
admin-sla-assignee-group-any = Tous
admin-sla-workspace-default = Défaut de l'espace de travail
# MACHINE TRANSLATION, pending native review
admin-sla-field-no-sla = Aucun SLA
# MACHINE TRANSLATION, pending native review
admin-sla-field-no-sla-hint = Les tickets correspondant à cette politique n'ont aucun SLA. Restreignez-la avec un filtre ci-dessus pour retirer les SLA d'une catégorie de tickets.
# MACHINE TRANSLATION, pending native review
admin-sla-no-sla-label = Aucun SLA
# MACHINE TRANSLATION, pending native review
admin-sla-field-clock-start = Départ du compteur
# MACHINE TRANSLATION, pending native review
admin-sla-field-clock-start-hint = À l'activation : le compteur démarre lorsque le ticket devient actif pour la première fois, le temps en attente n'est donc pas compté. À la soumission : le compteur part de la création du ticket.
# MACHINE TRANSLATION, pending native review
admin-sla-clock-start-activated = À l'activation
# MACHINE TRANSLATION, pending native review
admin-sla-clock-start-created = À la soumission
admin-sla-create = Créer

# Admin : Marque.
admin-branding-title = Marque
admin-branding-description = Personnalisez l'apparence et la marque de l'application.
admin-branding-loading = Chargement de la configuration de marque...
admin-branding-general-heading = Paramètres généraux
admin-branding-app-name-label = Nom de l'application
admin-branding-app-name-placeholder = Nosdesk
admin-branding-app-name-hint = Ce nom apparaît dans l'en-tête et l'onglet du navigateur
admin-branding-primary-color-label = Couleur principale
admin-branding-primary-color-hint = Code couleur hexadécimal pour les éléments d'accent (ex. #2C80FF)
admin-branding-signature-default-label = Signature e-mail par défaut
admin-branding-signature-default-placeholder = Cordialement, l'équipe Support
admin-branding-signature-default-hint = Utilisée pour les agents qui n'ont pas défini de signature personnelle. Laissez vide pour envoyer les réponses sans signature.
admin-branding-signature-default-variables-hint = Variables (remplies à chaque réponse) :
admin-branding-save = Enregistrer
admin-branding-saving = Enregistrement...
admin-branding-logo-heading = Logo
admin-branding-logo-dark-label = Logo thème sombre
admin-branding-logo-light-label = Logo thème clair (facultatif)
admin-branding-logo-upload = Téléverser le logo
admin-branding-logo-uploading = Téléversement...
admin-branding-logo-remove = Retirer
admin-branding-logo-formats = PNG, JPEG ou WebP. 2 Mo max.
admin-branding-logo-light-hint = Utilisé quand le thème clair est actif. Repli sur le logo principal.
admin-branding-favicon-heading = Favicon
admin-branding-favicon-upload = Téléverser le favicon
admin-branding-favicon-uploading = Téléversement...
admin-branding-favicon-formats = ICO ou PNG. Taille recommandée : 32x32 ou 64x64 pixels.
admin-branding-preview-heading = Aperçu
admin-branding-primary-color-preview = Couleur principale
admin-branding-configured = Marque personnalisée configurée
admin-branding-success-saved = Paramètres de marque enregistrés
admin-branding-success-logo = Logo téléversé
admin-branding-success-logo-light = Logo du thème clair téléversé
admin-branding-success-favicon = Favicon téléversé
admin-branding-success-removed = { $asset } retiré
admin-branding-error-load = Échec du chargement de la configuration de marque
admin-branding-error-save = Échec de l'enregistrement des paramètres de marque
admin-branding-error-invalid-file = Fichier invalide
admin-branding-error-upload-logo = Échec du téléversement du logo
admin-branding-error-upload-logo-light = Échec du téléversement du logo du thème clair
admin-branding-error-upload-favicon = Échec du téléversement du favicon
admin-branding-error-delete = Échec de la suppression de { $asset }
admin-branding-asset-logo = Logo
admin-branding-asset-logo-light = Logo du thème clair
admin-branding-asset-favicon = Favicon
admin-branding-confirm-title = Retirer { $asset } ?
admin-branding-confirm-message = Cela supprime l'image téléversée. Vous pouvez en remettre une, mais le fichier précédent ne sera pas récupérable.
admin-branding-confirm-remove = Retirer
# Aperçu des e-mails sur la page Image de marque (machine, à relire par un locuteur natif).
admin-branding-email-heading = E-mail
admin-branding-email-description = Le haut de chaque e-mail envoyé par cet espace de travail, et la couleur de ses boutons.
admin-branding-email-paper-label = Mode de couleur
admin-branding-email-light = Clair
admin-branding-email-dark = Sombre
admin-branding-email-frame-title = Aperçu de l'e-mail
admin-branding-email-dark-hint = Les applications de messagerie qui suivent le mode sombre, comme Apple Mail, affichent cette version. Gmail et Outlook assombrissent eux-mêmes la version claire.
admin-branding-email-test-description = Vous envoie cet e-mail via la configuration e-mail de cet espace de travail.
admin-branding-email-error-load = Impossible de charger l'aperçu de l'e-mail.

# Admin : Sauvegarde et restauration.
admin-backup-title = Sauvegarde et restauration
admin-backup-description = Exportez et restaurez les données système et les pièces jointes
admin-backup-create-heading = Créer une sauvegarde
admin-backup-create-description = Exporter toutes les données système et pièces jointes dans une archive ZIP
admin-backup-include-sensitive-label = Inclure les données sensibles
# MACHINE TRANSLATION, pending native review
admin-backup-include-sensitive-description = Mots de passe, secrets MFA, jetons et secrets de webhook, chiffrés avec un mot de passe. Sans eux, une instance restaurée exige de réinitialiser les mots de passe et de reconfigurer la MFA, et ses webhooks sont désactivés.
admin-backup-encryption-warning = Les données sensibles seront chiffrées. Si vous perdez le mot de passe, les données seront irrécupérables.
admin-backup-encryption-password-label = Mot de passe de chiffrement
admin-backup-encryption-password-placeholder = Saisissez le mot de passe de chiffrement
admin-backup-confirm-password-label = Confirmer le mot de passe
admin-backup-confirm-password-placeholder = Confirmez le mot de passe de chiffrement
admin-backup-passwords-no-match = Les mots de passe ne correspondent pas
admin-backup-create-button = Créer la sauvegarde
admin-backup-creating = Création de la sauvegarde...
admin-backup-recent-heading = Sauvegardes récentes
admin-backup-refresh = Actualiser
admin-backup-empty = Aucune sauvegarde pour l'instant. Créez votre première sauvegarde ci-dessus.
admin-backup-encrypted-badge = Chiffrée
admin-backup-creating-status = Création...
admin-backup-download-title = Télécharger
admin-backup-delete-title = Supprimer
admin-backup-docs-heading = Exporter la documentation en Markdown
admin-backup-docs-description = Exportez toutes les pages de documentation en fichiers markdown dans une archive ZIP
admin-backup-docs-export = Exporter en Markdown
admin-backup-docs-preparing = Préparation...
admin-backup-docs-error = Échec de l'export de la documentation. Consultez la console pour plus de détails.
admin-backup-restore-heading = Restaurer depuis une sauvegarde
admin-backup-restore-description = Téléversez un fichier de sauvegarde pour restaurer les données système et les pièces jointes
admin-backup-restore-dnd = Glissez-déposez un fichier de sauvegarde ici, ou
admin-backup-restore-browse = parcourez pour sélectionner un fichier
admin-backup-details-heading = Détails de la sauvegarde
admin-backup-detail-created = Créée :
admin-backup-detail-version = Version :
admin-backup-detail-files = Fichiers :
admin-backup-detail-size = Taille :
admin-backup-detail-tables = Tables :
admin-backup-warnings-heading = Avertissements
admin-backup-restore-upgrade = Cette sauvegarde a été créée par Nosdesk { $from }. La restaurer met ses données à niveau vers Nosdesk { $to }.
admin-backup-restore-from-newer = Cette sauvegarde a été créée par une version plus récente de Nosdesk. Mettez ce serveur à niveau, puis restaurez-la.
admin-backup-restore-schema-unknown = Ce serveur ne peut pas restaurer cette sauvegarde. Il restaure les sauvegardes créées par Nosdesk 1.0.0 ou ultérieur, jusqu'à sa propre version.
admin-backup-restore-needs-superuser = Restaurer une sauvegarde d'une version antérieure crée une base temporaire comme le fait une nouvelle installation : le rôle de base de données utilisé doit donc être un superutilisateur, comme pour une nouvelle installation. Rien n'a été modifié. Consultez le guide de sauvegarde et de restauration.
admin-backup-restore-in-progress = Une autre restauration de ce serveur est en cours. Attendez qu'elle se termine, puis vérifiez le résultat avant de restaurer à nouveau.
admin-backup-restore-replaced-tables = Ces tables ont été ajoutées après Nosdesk { $from }, la sauvegarde ne contient donc rien pour elles. La restauration remplace leurs lignes actuelles, et leurs réglages reviennent à leurs valeurs par défaut :
admin-backup-decryption-password-label = Mot de passe de déchiffrement
admin-backup-decryption-password-placeholder = Saisissez le mot de passe de chiffrement de la sauvegarde
admin-backup-restore-warning = La restauration remplacera les fichiers existants. Action irréversible.
# Restauration d'une sauvegarde (machine, à relire par un locuteur natif)
admin-backup-restore-locked = Cette sauvegarde est chiffrée. Saisissez son mot de passe pour voir son contenu.
admin-backup-restore-unlock = Déverrouiller
admin-backup-restore-wrong-password = Ce mot de passe n'ouvre pas cette sauvegarde
admin-backup-restore-unlock-error = Impossible d'ouvrir la sauvegarde
admin-backup-restore-no-credentials = Cette sauvegarde a été faite sans les données sensibles : elle ne contient ni mots de passe ni MFA. La restaurer efface tous les mots de passe et toutes les inscriptions MFA de ce serveur, y compris les vôtres : personne ne peut se connecter avant que son mot de passe soit réinitialisé. Un administrateur peut en réinitialiser un sur le serveur avec nosdesk-cli admin reset-password.
admin-backup-restore-no-credentials-confirm = Je comprends que tout le monde, moi compris, devra choisir un nouveau mot de passe
admin-backup-restore-button = Restaurer les fichiers
admin-backup-restoring = Restauration...
admin-backup-cancel = Annuler
admin-backup-restore-not-zip = Sélectionnez un fichier .zip
admin-backup-upload-error = Échec du téléversement du fichier de sauvegarde
admin-backup-restore-success = Restauration terminée : { $files } fichiers restaurés. { $message }
admin-backup-restore-error = Échec de la restauration. Consultez la console pour plus de détails.
admin-backup-delete-confirm-title = Supprimer cette sauvegarde ?
admin-backup-delete-confirm-message = Le fichier de sauvegarde sera supprimé définitivement.
admin-backup-delete-confirm-label = Supprimer

# Admin: Categories (CategoriesManagementView).
admin-categories-title = Catégories
admin-categories-description = Gérer les catégories de tickets et la visibilité par groupe
admin-categories-new = Nouvelle catégorie
admin-categories-info = Les catégories sans restriction de groupe sont visibles par tous les utilisateurs. Associez des groupes pour restreindre la visibilité.
admin-categories-loading = Chargement des catégories...
admin-categories-search-placeholder = Rechercher des catégories...
admin-categories-filter-all = Toutes les catégories
admin-categories-filter-active = Actives uniquement
admin-categories-filter-inactive = Inactives uniquement
admin-categories-filter-public = Publiques uniquement
admin-categories-filter-restricted = Restreintes uniquement
admin-categories-sort-custom = Ordre personnalisé
admin-categories-sort-name = Nom
admin-categories-sort-ascending = Croissant
admin-categories-sort-descending = Décroissant
admin-categories-drag-handle = Glisser pour réorganiser
admin-categories-badge-public = Publique
admin-categories-badge-groups = { $count ->
    [one] { $count } groupe
   *[other] { $count } groupes
    }
admin-categories-badge-inactive = Inactive
admin-categories-groups-more = +{ $count } de plus
admin-categories-action-deactivate = Désactiver
admin-categories-action-activate = Activer
admin-categories-action-edit = Modifier la catégorie
admin-categories-action-delete = Supprimer la catégorie
admin-categories-no-search-results = Aucune catégorie correspondant à « { $query } »
admin-categories-no-filter-results = Aucune catégorie ne correspond au filtre actuel
admin-categories-empty-action = Créer une catégorie
admin-categories-modal-create-title = Créer une catégorie
admin-categories-modal-edit-title = Modifier la catégorie
admin-categories-modal-name-label = Nom
admin-categories-modal-name-placeholder = Saisir le nom de la catégorie
admin-categories-modal-description-label = Description
admin-categories-modal-description-placeholder = Description facultative
admin-categories-modal-icon-label = Icône
admin-categories-modal-color-label = Couleur
admin-categories-modal-active-label = Active
admin-categories-modal-visibility-label = Visible aux groupes
admin-categories-modal-visibility-hint = (laisser vide pour public)
admin-categories-modal-visibility-toggle-aria = Basculer la visibilité pour { $name }
admin-categories-modal-group-members = { $count } membres
admin-categories-modal-no-groups = Aucun groupe disponible.
admin-categories-modal-create-groups-link = Créer des groupes
admin-categories-modal-create-groups-suffix = d'abord.
admin-categories-modal-cancel = Annuler
admin-categories-modal-save = Enregistrer
admin-categories-modal-create = Créer la catégorie
admin-categories-delete-title = Supprimer la catégorie
admin-categories-delete-message = Confirmez-vous la suppression de la catégorie « { $name } » ? Les tickets utilisant cette catégorie verront leur catégorie effacée.
admin-categories-delete-cancel = Annuler
admin-categories-delete-confirm = Supprimer la catégorie
admin-categories-error-name-required = Le nom de la catégorie est obligatoire
admin-categories-error-load = Échec du chargement des catégories
admin-categories-error-reorder = Échec de la réorganisation des catégories
admin-categories-error-save = Échec de l'enregistrement de la catégorie
admin-categories-error-update = Échec de la mise à jour de la catégorie
admin-categories-error-delete = Échec de la suppression de la catégorie
admin-categories-success-create = Catégorie créée avec succès
admin-categories-success-update = Catégorie mise à jour avec succès
admin-categories-success-delete = Catégorie supprimée avec succès

# Admin: Email channels (ChannelsEmailSettingsView).
admin-channels-email-title = Ingestion des e-mails
admin-channels-email-description = Interrogez une boîte de support en IMAP et transformez les messages entrants en tickets. Les réponses des agents sont relayées dans le même fil.
admin-channels-email-loading = Chargement du canal...
admin-channels-email-status-heading = Statut
admin-channels-email-status-subtitle = Vue en direct de la dernière action du worker d'ingestion.
admin-channels-email-status-enabled = Activé
admin-channels-email-status-disabled = Désactivé
admin-channels-email-status-last-polled = Dernière interrogation
admin-channels-email-status-never = jamais
admin-channels-email-status-last-uid = Dernier UID vu
admin-channels-email-status-uid-validity = UIDVALIDITY
admin-channels-email-status-last-error = Dernière erreur
admin-channels-email-status-last-error-hint = Le worker continuera à réessayer avec un délai exponentiel. Corrigez le problème sous-jacent et il disparaîtra au prochain sondage réussi.
admin-channels-email-form-heading-edit = Configuration
admin-channels-email-form-heading-create = Connecter une boîte aux lettres
admin-channels-email-form-subtitle = IMAP sur TLS uniquement. Pour les serveurs de test auto-hébergés avec un certificat auto-signé, consultez l'option avancée ci-dessous.
admin-channels-email-toggle-enabled-label = Activé
admin-channels-email-toggle-enabled-description = Désactivé, le worker arrête de sonder mais la configuration et les identifiants stockés sont préservés.
admin-channels-email-field-name-label = Nom d'affichage
admin-channels-email-field-name-placeholder = ex. Boîte support
admin-channels-email-field-name-hint = Visible uniquement dans l'interface d'administration. Les clients ne le voient jamais.
admin-channels-email-field-host-label = Hôte IMAP
admin-channels-email-field-host-placeholder = imap.example.com
admin-channels-email-field-port-label = Port
admin-channels-email-field-port-hint = 993 pour IMAPS. 143 nécessite STARTTLS (pas encore pris en charge).
admin-channels-email-field-username-label = Nom d'utilisateur
admin-channels-email-field-username-placeholder = support@example.com
admin-channels-email-field-mailbox-label = Boîte aux lettres
admin-channels-email-field-mailbox-placeholder = INBOX
admin-channels-email-field-mailbox-hint = Les utilisateurs Gmail voudront peut-être « [Gmail]/All Mail ».
admin-channels-email-field-reply-domain-label = Domaine de réponse
admin-channels-email-field-reply-domain-placeholder = example.com
admin-channels-email-field-reply-domain-hint = Utilisé pour estampiller les Message-ID des réponses sortantes afin que la réponse du client revienne dans le même ticket. Généralement le même domaine que le nom d'utilisateur.
admin-channels-email-field-password-label = Mot de passe
admin-channels-email-field-password-keep-existing = (laisser vide pour conserver l'existant)
admin-channels-email-field-password-placeholder-stored = •••••••••• (enregistré)
admin-channels-email-field-password-placeholder-new = Mot de passe d'application ou de compte
admin-channels-email-remove-password = Supprimer le mot de passe enregistré
admin-channels-email-removing-password = Suppression...
admin-channels-email-advanced = Avancé
admin-channels-email-toggle-insecure-label = Ignorer la vérification du certificat TLS
admin-channels-email-toggle-insecure-description = UNIQUEMENT pour Greenmail ou des serveurs de test auto-hébergés avec un certificat auto-signé. À laisser désactivé en production.
admin-channels-email-test = Tester la connexion
admin-channels-email-testing = Test en cours...
admin-channels-email-delete = Supprimer
admin-channels-email-deleting = Suppression...
admin-channels-email-save = Enregistrer les modifications
admin-channels-email-saving = Enregistrement...
admin-channels-email-create = Créer le canal
admin-channels-email-creating = Création...
admin-channels-email-clear-credential-title = Supprimer le mot de passe enregistré ?
admin-channels-email-clear-credential-message = Le worker cessera de s'authentifier jusqu'à l'enregistrement d'un nouveau mot de passe.
admin-channels-email-clear-credential-confirm = Supprimer
admin-channels-email-delete-title = Supprimer ce canal e-mail ?
admin-channels-email-delete-message = Les tickets déjà créés à partir de ce canal restent intacts, mais aucun nouveau message ne sera ingéré. Cette action est irréversible.
admin-channels-email-delete-confirm = Supprimer le canal
admin-channels-email-error-load = Échec du chargement du canal e-mail
admin-channels-email-success-update = Canal mis à jour
admin-channels-email-success-create = Canal créé
admin-channels-email-take-over-title = En faire l'adresse de l'espace de travail ?
admin-channels-email-take-over-person = Une personne de cet espace de travail utilise cette adresse. La connecter en fait l'adresse de l'espace de travail, et le courrier qui en vient sera retenu comme le sien.
admin-channels-email-take-over-staff = Un membre de l'équipe utilise cette adresse. La connecter en fait l'adresse de l'espace de travail, et il ne recevra plus le courrier de cet espace de travail à cette adresse.
admin-channels-email-take-over-confirm = La connecter
admin-channels-email-success-password-removed = Mot de passe supprimé
admin-channels-email-success-delete = Canal supprimé
admin-channels-email-auto-ack-heading = Accusé de réception automatique
admin-channels-email-auto-ack-subtitle = Quand un nouvel e-mail ouvre un ticket, envoyez une brève réponse « message bien reçu » pour que le client sache qu'il est arrivé.
admin-channels-email-auto-ack-toggle-label = Envoyer un accusé de réception
admin-channels-email-auto-ack-toggle-description = Désactivez si votre équipe préfère répondre manuellement en quelques minutes.
admin-channels-email-auto-ack-template-label = Modèle personnalisé
admin-channels-email-auto-ack-template-placeholder = Bonjour {"{{"}customer_name{"}}"}, nous avons bien reçu votre message et reviendrons vers vous rapidement. (réf. #{"{{"}ticket_id{"}}"})
admin-channels-email-auto-ack-template-hint = Laissez vide pour utiliser le modèle par défaut localisé. Texte brut uniquement.
admin-channels-email-auto-ack-variables-hint = Variables (remplies pour chaque ticket) :
admin-channels-email-auto-ack-saving = Enregistrement…
admin-channels-email-auto-ack-save = Enregistrer l'accusé
admin-channels-email-auto-ack-success-saved = Accusé de réception mis à jour
# Accusé de réception déplacé (machine, à relire par un locuteur natif).
admin-channels-email-auto-ack-elsewhere = L'accusé de réception automatique se règle sur la page Distribution des e-mails
admin-email-auto-ack-error-save = Échec de l'enregistrement de l'accusé de réception automatique. Veuillez réessayer.
# MACHINE TRANSLATION, pending native review
admin-requester-ack-heading = Accusé de réception des demandes
admin-requester-ack-subtitle = Quand une demande est déposée via le portail, le formulaire de demande ou l'API, informer le demandeur par e-mail qu'elle est bien arrivée.
admin-requester-ack-toggle-label = Envoyer un accusé de réception
admin-requester-ack-toggle-description = Une intégration peut l'omettre pour une demande en envoyant acknowledge à false.
admin-requester-ack-template-label = Message personnalisé
admin-requester-ack-template-placeholder = Bonjour {"{{"}customer_first_name{"}}"}, nous avons bien reçu votre demande n° {"{{"}ticket_id{"}}"} et reviendrons vers vous.
admin-requester-ack-template-hint = Laissez vide pour le message par défaut, qui désigne la demande par son numéro. Texte brut uniquement.
admin-requester-ack-unproven-hint = Une demande déposée via l'API, ou via le formulaire sans confirmation par e-mail, peut venir de n'importe qui. Tant que le demandeur n'a pas confirmé son adresse, son titre est remplacé par son numéro et le nom est omis.
admin-requester-ack-save = Enregistrer l'accusé de réception
admin-requester-ack-success-saved = Accusé de réception des demandes mis à jour
admin-requester-ack-error-save = Échec de l'enregistrement de l'accusé de réception des demandes. Veuillez réessayer.
# Note de sécurité (machine, à relire par un locuteur natif).
admin-email-security-note-heading = Note de sécurité
# Machine, à relire par un locuteur natif.
admin-email-security-note-subtitle = Ajoutez une ligne anti-hameçonnage à la fin des e-mails de cet espace de travail, réponses comprises, pour que les destinataires distinguent un message authentique d'une usurpation.
admin-email-security-note-toggle-label = Afficher la note de sécurité
admin-email-security-note-toggle-description = Désactivée par défaut. Activez-la une fois votre domaine d'envoi et votre image de marque configurés.
admin-email-security-note-template-label = Note personnalisée
admin-email-security-note-template-placeholder = {"{{"}brand_name{"}}"} ne vous enverra jamais d'e-mail que depuis {"{{"}domain{"}}"}. Nous ne vous demanderons jamais votre mot de passe par e-mail.
admin-email-security-note-template-hint = Laissez vide pour utiliser le texte par défaut. Texte brut uniquement.
admin-email-security-note-variables-hint = Variables :
admin-email-security-note-saving = Enregistrement…
admin-email-security-note-save = Enregistrer la note de sécurité
admin-email-security-note-success-saved = Note de sécurité mise à jour
admin-email-security-note-error-save = Échec de l'enregistrement de la note de sécurité. Veuillez réessayer.

# Admin : Microsoft Graph (import de données)
admin-msgraph-back = Retour à l'import de données
admin-msgraph-title = Microsoft Graph
admin-msgraph-subtitle = Gérer la synchronisation des données depuis les services Microsoft 365
admin-msgraph-sync-action = Synchroniser les données
admin-msgraph-syncing = Synchronisation...
admin-msgraph-api-name = API Microsoft Graph
admin-msgraph-status-connected = Connecté
admin-msgraph-status-disconnected = Non connecté
admin-msgraph-status-connecting = Connexion...
admin-msgraph-status-error = Erreur
admin-msgraph-config-valid = Configuré
admin-msgraph-config-invalid = Non configuré
admin-msgraph-field-client-id = Client ID
admin-msgraph-field-tenant-id = Tenant ID
admin-msgraph-field-secret = Secret
admin-msgraph-field-not-set = Non défini
admin-msgraph-secret-configured = Configuré
admin-msgraph-secret-not-set = Non défini
admin-msgraph-last-synced = Dernière synchronisation :
admin-msgraph-missing-config = Configuration requise manquante :
admin-msgraph-env-label = Env :
admin-msgraph-progress-title = Synchronisation en cours
admin-msgraph-progress-step = Étape { $current } sur { $total }
admin-msgraph-progress-status-running = en cours
admin-msgraph-progress-status-starting = démarrage
admin-msgraph-progress-status-completed = terminée
admin-msgraph-progress-status-completed-with-errors = Terminée avec des erreurs
admin-msgraph-progress-status-cancelling = annulation
admin-msgraph-progress-status-cancelled = annulée
admin-msgraph-progress-status-error = erreur
admin-msgraph-cancel = Annuler
admin-msgraph-monitor = Suivre
admin-msgraph-delta-badge = Delta
admin-msgraph-last-sync-title = Dernière synchronisation
admin-msgraph-last-sync-status-completed = Terminée
admin-msgraph-last-sync-status-completed-with-errors = Terminée avec des erreurs
admin-msgraph-last-sync-status-error = Erreur
admin-msgraph-last-sync-status-cancelled = Annulée
admin-msgraph-last-sync-type = Type
admin-msgraph-last-sync-type-delta = Delta
admin-msgraph-last-sync-type-full = Complète
admin-msgraph-last-sync-started = Démarrée
admin-msgraph-last-sync-duration = Durée
admin-msgraph-last-sync-items-processed = Éléments traités
admin-msgraph-last-sync-cancelled-value = Annulée
admin-msgraph-last-sync-failed-value = Échec
admin-msgraph-modal-title = Synchroniser les données depuis Microsoft Graph
admin-msgraph-modal-description = Sélectionnez les données à importer depuis Microsoft Graph :
admin-msgraph-entity-users-name = Utilisateurs
admin-msgraph-entity-users-description = Importer les comptes utilisateurs et profils depuis Microsoft Entra ID
admin-msgraph-entity-devices-name = Appareils
# TODO native-review fr-FR for the key below.
admin-msgraph-entity-devices-description = Importer les appareils enregistrés dans Microsoft Entra ID
admin-msgraph-entity-groups-name = Groupes
admin-msgraph-entity-groups-description = Importer les groupes de sécurité et de distribution depuis Microsoft Entra ID
admin-msgraph-modal-info = La synchronisation importe les données les plus récentes depuis les services Microsoft. Cela peut prendre plusieurs minutes selon le volume.
admin-msgraph-results-title = Résultats de synchronisation
admin-msgraph-results-items = { $processed } / { $total } éléments
admin-msgraph-results-percent = ({ $percent } %)
admin-msgraph-results-more-errors = ... et { $count } erreurs supplémentaires
admin-msgraph-results-total-processed = Total traité :
admin-msgraph-results-total-processed-value = { $count } éléments
admin-msgraph-results-total-errors = Total des erreurs :
admin-msgraph-full-sync = Synchronisation complète
admin-msgraph-start-sync = Démarrer la synchronisation
admin-msgraph-starting = Démarrage...
admin-msgraph-sync-type-users = Comptes utilisateurs
admin-msgraph-sync-type-profile-photos = Photos de profil
admin-msgraph-sync-type-devices = Appareils gérés
admin-msgraph-sync-type-groups = Groupes de sécurité
admin-msgraph-time-just-now = À l'instant
admin-msgraph-time-minutes = il y a { $count } min
admin-msgraph-time-hours = il y a { $count } h
admin-msgraph-time-days = il y a { $count } j
admin-msgraph-duration-seconds = { $seconds } s
admin-msgraph-duration-minutes = { $minutes } min { $seconds } s
admin-msgraph-duration-hours = { $hours } h { $minutes } min
admin-msgraph-error-validate-config = Échec de la validation de la configuration
admin-msgraph-error-fetch-status = Échec de la récupération du statut de connexion
admin-msgraph-error-start-sync = Échec du démarrage de la synchronisation
admin-msgraph-error-cancel-sync = Échec de l'annulation de la synchronisation
admin-msgraph-success-sync-started = Synchronisation démarrée
admin-msgraph-success-cancel-requested = Annulation de la synchronisation demandée

# Admin: Registre des plugins (parcourir et installer)
admin-plugins-registry-back = Plugins installés
admin-plugins-registry-title = Registre des plugins
admin-plugins-registry-subtitle-before = Parcourez et installez les plugins publiés sur
admin-plugins-registry-subtitle-after = . Les signatures sont vérifiées avec la clé racine Nosdesk avant l'exécution de tout paquet.
admin-plugins-registry-refresh = Actualiser
admin-plugins-registry-refreshing = Actualisation
admin-plugins-registry-loading = Chargement du registre...
admin-plugins-registry-disabled-title = La synchronisation du registre est désactivée
admin-plugins-registry-disabled-description-sideload = Cette instance a NOSDESK_REGISTRY_URL défini sur vide, elle ne récupère donc pas le catalogue de plugins publiés. Vous pouvez toujours installer manuellement un zip signé.
admin-plugins-registry-disabled-description-cli = Cette instance a NOSDESK_REGISTRY_URL défini sur vide, elle ne récupère donc pas le catalogue de plugins publiés. Utilisez la CLI pour installer des plugins signés localement.
admin-plugins-registry-disabled-action = Installer un zip signé
admin-plugins-registry-pending-title = Synchronisation du registre en cours
admin-plugins-registry-pending-description = L'instance récupère le catalogue de plugins publiés. Cela se termine généralement quelques secondes après le démarrage.
admin-plugins-registry-failed-title = Échec de la synchronisation du registre
admin-plugins-registry-failed-description = { $reason }. Réessayez maintenant pour récupérer à nouveau, ou attendez la prochaine tentative planifiée.
admin-plugins-registry-retry-now = Réessayer maintenant
admin-plugins-registry-search-label = Rechercher des plugins
admin-plugins-registry-search-placeholder = Rechercher des plugins
admin-plugins-registry-filter-aria = Filtrer le registre
admin-plugins-registry-trust-tier = Niveau de confiance
admin-plugins-registry-tier-official = Officiel
admin-plugins-registry-tier-verified = Vérifié
admin-plugins-registry-tier-community = Communauté
admin-plugins-registry-tier-local = Local
admin-plugins-registry-reset-filters = Réinitialiser les filtres
admin-plugins-registry-snapshot-fetched = Instantané récupéré { $relative }
admin-plugins-registry-result-count = { $filtered } sur { $total } { $total ->
    [one] plugin
   *[other] plugins
   }
admin-plugins-registry-no-matches = Aucun plugin ne correspond à ces filtres.
admin-plugins-registry-installed-badge = Installé
admin-plugins-registry-manage = Gérer
admin-plugins-registry-install = Installer
admin-plugins-registry-installing = Installation...
admin-plugins-registry-sr-plugin-name = Nom du plugin
admin-plugins-registry-sr-publisher = Éditeur
admin-plugins-registry-sr-homepage = Site web
admin-plugins-registry-by-publisher = par { $publisher }
admin-plugins-registry-homepage-link = Site web
admin-plugins-registry-publisher-nosdesk = Nosdesk
admin-plugins-registry-publisher-unknown = Éditeur inconnu
admin-plugins-registry-modal-title = Installer { $name } ?
admin-plugins-registry-community-warning-strong = Plugin communautaire.
admin-plugins-registry-community-warning-body = Nosdesk ne garantit pas la sécurité des plugins communautaires au-delà de la vérification de la signature de l'éditeur. Examinez le code source avant de lui confier vos données.
admin-plugins-registry-field-publisher = Éditeur
admin-plugins-registry-field-fingerprint = Empreinte
admin-plugins-registry-field-version = Version
admin-plugins-registry-type-to-confirm-before = Saisissez
admin-plugins-registry-type-to-confirm-after = pour confirmer
admin-plugins-registry-cancel = Annuler
admin-plugins-registry-error-load = Échec du chargement du registre.
admin-plugins-registry-error-refresh = Échec de la nouvelle tentative de synchronisation du registre.
admin-plugins-registry-error-confirm-name = Saisissez exactement le nom du plugin pour confirmer l'installation.
admin-plugins-registry-error-install = Échec de l'installation.
admin-plugins-registry-success-installed = { $name } v{ $version } installé
admin-plugins-registry-relative-just-now = à l'instant
admin-plugins-registry-relative-minutes = il y a { $count } min
admin-plugins-registry-relative-hours = il y a { $count } h
admin-plugins-registry-relative-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
   }

# Admin: Webhooks (gestion des envois d'événements sortants)
admin-webhooks-title = Webhooks
admin-webhooks-subtitle = Gérez les webhooks pour les intégrations externes
admin-webhooks-create = Créer un webhook
admin-webhooks-create-short = Créer
admin-webhooks-loading = Chargement des webhooks...
admin-webhooks-section-active = Webhooks actifs
admin-webhooks-section-disabled = Webhooks désactivés
admin-webhooks-status-active = Actif
admin-webhooks-status-warning = Avertissement
admin-webhooks-status-failing = En échec
admin-webhooks-status-disabled = Désactivé
admin-webhooks-failure-count = { $count ->
    [one] { $count } échec
   *[other] { $count } échecs
   }
admin-webhooks-meta-secret = Secret :
admin-webhooks-meta-events = { $count ->
    [one] { $count } événement
   *[other] { $count } événements
   }
admin-webhooks-meta-last-triggered = Dernier déclenchement : { $when }
admin-webhooks-meta-never = Jamais
admin-webhooks-action-send-test = Envoyer un événement de test
admin-webhooks-action-view-deliveries = Voir les livraisons
admin-webhooks-action-edit = Modifier le webhook
admin-webhooks-action-delete = Supprimer le webhook
admin-webhooks-modal-create-title = Créer un webhook
admin-webhooks-modal-edit-title = Modifier le webhook
admin-webhooks-modal-secret-title = Webhook créé
admin-webhooks-modal-regenerate-title = Régénérer le secret
admin-webhooks-modal-delete-title = Supprimer le webhook
admin-webhooks-modal-deliveries-title = Historique des livraisons - { $name }
admin-webhooks-form-name-label = Nom
admin-webhooks-form-name-placeholder = par ex. Notifications Slack
admin-webhooks-form-url-label = URL de la charge utile
admin-webhooks-form-url-placeholder = https://example.com/webhook
admin-webhooks-form-url-hint = Les requêtes POST seront envoyées à cette URL
admin-webhooks-form-events-label = Événements
admin-webhooks-form-events-hint = Sélectionnez les événements qui déclenchent ce webhook
admin-webhooks-form-events-count = { $selected }/{ $total }
admin-webhooks-form-headers-label = En-têtes personnalisés
admin-webhooks-form-headers-add = + Ajouter un en-tête
admin-webhooks-form-headers-name-placeholder = Nom de l'en-tête
admin-webhooks-form-headers-value-placeholder = Valeur
admin-webhooks-form-headers-empty = Aucun en-tête personnalisé
admin-webhooks-form-enabled-label = Activé
admin-webhooks-form-enabled-description = Le webhook reçoit les événements lorsqu'il est activé
admin-webhooks-form-secret-label = Secret
admin-webhooks-form-secret-regenerate = Régénérer
admin-webhooks-form-cancel = Annuler
admin-webhooks-form-create = Créer le webhook
admin-webhooks-form-creating = Création...
admin-webhooks-form-save = Enregistrer les modifications
admin-webhooks-form-saving = Enregistrement...
admin-webhooks-secret-warning = Copiez ce secret maintenant, il ne sera plus affiché !
admin-webhooks-secret-helper-before = Utilisez ce secret pour vérifier les signatures des webhooks via l'en-tête
admin-webhooks-secret-helper-after = { "" }
admin-webhooks-secret-copy = Copier dans le presse-papiers
admin-webhooks-secret-copied = Copié !
admin-webhooks-secret-done = Terminé
admin-webhooks-regenerate-question = Voulez-vous vraiment régénérer le secret de { $name } ?
admin-webhooks-regenerate-warning = Le secret actuel sera invalidé. Vous devrez mettre à jour votre intégration avec le nouveau secret.
admin-webhooks-regenerate-confirm = Régénérer
admin-webhooks-regenerate-running = Régénération...
admin-webhooks-delete-question = Voulez-vous vraiment supprimer le webhook { $name } ?
admin-webhooks-delete-warning = Cette action est irréversible. Tout l'historique des livraisons sera perdu.
admin-webhooks-delete-confirm = Supprimer le webhook
admin-webhooks-delete-running = Suppression...
admin-webhooks-deliveries-loading = Chargement des livraisons...
admin-webhooks-deliveries-empty-title = Aucune livraison pour l'instant
admin-webhooks-deliveries-empty-description = Les livraisons apparaîtront ici une fois les événements déclenchés
admin-webhooks-deliveries-status-error = Erreur
admin-webhooks-deliveries-status-pending = En attente
admin-webhooks-deliveries-attempt = Tentative { $number }
admin-webhooks-deliveries-duration = { $ms } ms
admin-webhooks-deliveries-close = Fermer
admin-webhooks-error-name-required = Le nom du webhook est obligatoire
admin-webhooks-error-url-required = L'URL est obligatoire
admin-webhooks-error-event-required = Sélectionnez au moins un événement
admin-webhooks-error-load = Échec du chargement des webhooks
admin-webhooks-error-create = Échec de la création du webhook
admin-webhooks-error-update = Échec de la mise à jour du webhook
admin-webhooks-error-delete = Échec de la suppression du webhook
admin-webhooks-error-test = Échec de l'envoi de l'événement de test
admin-webhooks-error-regenerate = Échec de la régénération du secret
admin-webhooks-success-update = Webhook mis à jour
admin-webhooks-success-delete = Webhook supprimé
admin-webhooks-success-test = Événement de test envoyé au webhook
admin-webhooks-success-regenerate = Secret régénéré, consultez les livraisons du webhook pour la nouvelle signature
admin-webhooks-category-tickets = Tickets
admin-webhooks-category-comments = Commentaires
admin-webhooks-category-attachments = Pièces jointes
admin-webhooks-category-assets = Appareils
admin-webhooks-category-projects = Projets
admin-webhooks-category-documentation = Documentation
admin-webhooks-category-users = Utilisateurs
# MT: pending native review (fr-FR)
admin-webhooks-category-places = Lieux
admin-webhooks-event-ticket-created = Ticket créé
admin-webhooks-event-ticket-updated = Ticket mis à jour
admin-webhooks-event-ticket-deleted = Ticket supprimé
admin-webhooks-event-ticket-linked = Ticket lié
admin-webhooks-event-ticket-unlinked = Ticket délié
admin-webhooks-event-comment-added = Commentaire ajouté
admin-webhooks-event-comment-deleted = Commentaire supprimé
admin-webhooks-event-attachment-added = Pièce jointe ajoutée
admin-webhooks-event-attachment-deleted = Pièce jointe supprimée
admin-webhooks-event-asset-linked = Appareil lié
admin-webhooks-event-asset-unlinked = Appareil délié
admin-webhooks-event-asset-updated = Appareil mis à jour
admin-webhooks-event-project-assigned = Projet attribué
admin-webhooks-event-project-unassigned = Projet retiré
admin-webhooks-event-documentation-updated = Documentation mise à jour
admin-webhooks-event-user-created = Utilisateur créé
admin-webhooks-event-user-updated = Utilisateur mis à jour
admin-webhooks-event-user-deleted = Utilisateur supprimé
admin-webhooks-event-person-erased = Personne effacée
# TODO native-review fr-FR for the webhook event keys below.
admin-webhooks-event-ticket-sla-breached = SLA du ticket dépassé
admin-webhooks-event-asset-created = Appareil créé
admin-webhooks-event-asset-deleted = Appareil supprimé
admin-webhooks-event-documentation-created = Documentation créée

# Users list (UsersListView): people directory with role filter,
# bulk role change, and bulk delete.
user-mgmt-search-placeholder = Rechercher des utilisateurs...
user-mgmt-item-label = utilisateur
user-mgmt-filter-all-roles = Tous les rôles
user-mgmt-filter-name-label = Name
user-mgmt-filter-role-label = Role
user-mgmt-filter-deleted-label = Deleted
user-mgmt-filter-deleted-on = Show deleted
# user-mgmt-tab-* (machine, à relire par un locuteur natif).
user-mgmt-tab-active = Actifs
user-mgmt-tab-deleted = Supprimés
# machine translation, en attente de relecture
people-tab-team = Équipe
# machine translation, en attente de relecture
people-tab-requesters = Demandeurs
# machine translation, en attente de relecture
people-add-requester-title = Ajouter un demandeur
# machine translation, en attente de relecture
people-add-requester-description = Les demandeurs sont les clients qui ouvrent des tickets. Ils n'utilisent pas de siège d'équipe.
# machine translation, en attente de relecture
people-add-requester-name-label = Nom
# machine translation, en attente de relecture
people-add-requester-name-placeholder = Jean Dupont (ou un nom d'entreprise)
# machine translation, en attente de relecture
people-add-requester-email-label = E-mail
# machine translation, en attente de relecture
people-add-requester-email-placeholder = jean@exemple.com
# machine translation, en attente de relecture
people-add-requester-submit = Ajouter un demandeur
# machine translation, en attente de relecture
people-add-requester-invalid = Saisissez un nom et une adresse e-mail valide.
# machine translation, en attente de relecture
people-add-requester-success = { $name } ajouté comme demandeur.
# machine translation, en attente de relecture
people-add-requester-error = Impossible d'ajouter le demandeur.
user-mgmt-grouping-role = Role
user-mgmt-grouping-status = Status
user-mgmt-grouping-status-active = Active
user-mgmt-grouping-status-deleted = Deleted
user-mgmt-grouping-joined = Joined
user-mgmt-grouping-joined-this-month = Last 30 days
user-mgmt-grouping-joined-this-year = This year
user-mgmt-grouping-joined-older = Earlier
# MT: pending native review (fr-FR)
user-mgmt-role-owner = Propriétaire
user-mgmt-role-admin = Administrateur
user-mgmt-role-technician = Agent
# MT: pending native review (fr-FR)
user-mgmt-role-audit_reviewer = Réviseur d'audit
user-mgmt-role-user = Utilisateur
user-mgmt-column-user = Utilisateur
user-mgmt-column-email = E-mail
user-mgmt-no-email = Aucun e-mail
user-mgmt-column-role = Rôle
user-mgmt-column-tickets = Tickets
user-mgmt-column-assets = Actifs
user-mgmt-column-joined = Inscrit le
user-mgmt-invite-action = Inviter un utilisateur
user-mgmt-mobile-tickets = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
user-mgmt-mobile-assets = { $count ->
    [one] { $count } appareil
   *[other] { $count } appareils
   }
user-mgmt-bulk-role = Rôle
user-mgmt-bulk-delete = Supprimer
user-mgmt-bulk-delete-count = Supprimer { $count }
user-mgmt-bulk-delete-title = { $count ->
    [one] Supprimer l'utilisateur ?
   *[other] Supprimer { $count } utilisateurs ?
}
user-mgmt-bulk-delete-message = { $count ->
    [one] Supprimer un utilisateur ? Il sera restaurable pendant 30 jours, puis définitivement supprimé.
   *[other] Supprimer { $count } utilisateurs ? Ils seront restaurables pendant 30 jours, puis définitivement supprimés.
}
user-mgmt-bulk-action-error = Échec de l'action groupée. Veuillez réessayer.
# TODO native-review fr-FR for the bulk delete outcome keys below.
user-mgmt-bulk-deleted = { $count ->
    [one] Un utilisateur supprimé. Vous pouvez le restaurer depuis Supprimés pendant 30 jours.
   *[other] { $count } utilisateurs supprimés. Vous pouvez les restaurer depuis Supprimés pendant 30 jours.
}
user-mgmt-bulk-skipped-admin = { $count ->
    [one] Un administrateur n'a pas été supprimé. Modifiez d'abord son rôle, puis supprimez-le.
   *[other] { $count } administrateurs n'ont pas été supprimés. Modifiez d'abord leur rôle, puis supprimez-les.
}
user-mgmt-bulk-skipped-staff = { $count ->
    [one] Un membre du personnel est géré dans votre compte Nosdesk et n'a donc pas été supprimé ici.
   *[other] { $count } membres du personnel sont gérés dans votre compte Nosdesk et n'ont donc pas été supprimés ici.
}
user-mgmt-bulk-skipped-elsewhere = { $count ->
    [one] Une personne appartient aussi à d'autres espaces de travail, elle n'a donc pas été supprimée. Retirez-la plutôt de cet espace de travail.
   *[other] { $count } personnes appartiennent aussi à d'autres espaces de travail, elles n'ont donc pas été supprimées. Retirez-les plutôt de cet espace de travail.
}
user-mgmt-bulk-delete-failed = { $count ->
    [one] Un utilisateur n'a pas pu être supprimé. Veuillez réessayer.
   *[other] { $count } utilisateurs n'ont pas pu être supprimés. Veuillez réessayer.
}
# TODO native-review fr-FR for the soft-delete keys below.
user-mgmt-deleted-off = Afficher les supprimés
user-mgmt-deleted-on = Masquer les supprimés
user-mgmt-deleted-badge = Supprimé
user-mgmt-deleted-purges-on = Suppression définitive le { $date }
user-mgmt-restore = Restaurer l'utilisateur
user-mgmt-restored = { $name } restauré
# Traduction automatique, en attente de relecture par un locuteur natif.
user-mgmt-hosted-add-in-control-plane = Le personnel est ajouté dans votre compte Nosdesk, sous Espaces de travail puis Personnel.
user-mgmt-restore-error = Impossible de restaurer cet utilisateur.
user-mgmt-purge-now = Supprimer définitivement
user-mgmt-purged = { $name } supprimé définitivement
user-mgmt-purge-error = Impossible de supprimer définitivement cet utilisateur.
user-mgmt-purge-title = Supprimer définitivement l'utilisateur ?
user-mgmt-purge-message = Supprimer définitivement { $name } ? Cela ignore la fenêtre de restauration de 30 jours et est irréversible.
user-mgmt-purge-confirm = Supprimer définitivement
user-mgmt-role-modal-title = Définir le rôle
user-mgmt-role-modal-body = { $count ->
    [one] Modifier le rôle de { $count } utilisateur
   *[other] Modifier le rôle de { $count } utilisateurs
   }

# Profil utilisateur (UserProfileView) : détail d'un utilisateur,
# formulaire de création, panneaux appareils/groupes et tickets.
user-profile-document-title = Profil de { $name } | Nosdesk
user-profile-back-to-users = Retour aux utilisateurs
user-profile-action-profile-settings = Paramètres du profil
user-profile-action-user-settings = Paramètres utilisateur
# user-profile-action-manage-in-control-plane (machine, à relire par un locuteur natif).
user-profile-action-manage-in-control-plane = Gérer dans le compte Nosdesk
user-profile-create-title = Créer un nouvel utilisateur
user-profile-create-subtitle = Ajoutez un nouvel utilisateur à votre organisation
user-profile-section-basic-info = Informations de base
user-profile-field-name = Nom complet
user-profile-field-name-placeholder = Saisissez le nom complet
user-profile-field-email = Adresse e-mail
user-profile-field-email-placeholder = utilisateur@exemple.com
user-profile-field-role = Rôle
user-profile-field-role-placeholder = Sélectionnez un rôle
user-profile-role-user = Utilisateur
user-profile-role-technician = Agent
user-profile-role-admin = Administrateur
user-profile-field-pronouns = Pronoms
user-profile-field-pronouns-placeholder = ex. il/lui, elle/elle, iel
user-profile-section-account-setup = Configuration du compte
user-profile-smtp-warning-title = E-mail non configuré
user-profile-smtp-warning-body = Vous devez définir un mot de passe manuellement, les invitations par e-mail étant indisponibles.
user-profile-setup-method = Méthode de configuration
user-profile-setup-invite-title = Envoyer une invitation par e-mail
user-profile-setup-invite-body = L'utilisateur recevra un e-mail avec un lien sécurisé pour définir son mot de passe
user-profile-setup-password-title = Définir un mot de passe manuellement
user-profile-setup-password-body = Créez un mot de passe pour l'utilisateur maintenant et partagez-le en toute sécurité
user-profile-field-password = Mot de passe
user-profile-field-password-placeholder = 8 caractères minimum
user-profile-field-confirm-password = Confirmer le mot de passe
user-profile-field-confirm-password-placeholder = Saisissez à nouveau le mot de passe
user-profile-passwords-match = Les mots de passe correspondent
user-profile-passwords-no-match = Les mots de passe ne correspondent pas
user-profile-required-note = Champs obligatoires
user-profile-action-cancel = Annuler
user-profile-action-create = Créer l'utilisateur
user-profile-action-creating = Création...
user-profile-assets-title = Actifs
user-profile-assets-empty = Aucun actif
# Appareils prêtés à la personne (machine, à relire par un locuteur natif).
user-profile-loans-heading = En prêt
user-profile-asset-manufacturer-unknown = Inconnu
user-profile-asset-last-updated = Dernière mise à jour { $when }
user-profile-groups-title = Groupes
user-profile-not-found = Utilisateur introuvable
user-profile-error-no-create-permission = Vous n'avez pas l'autorisation de créer des utilisateurs
user-profile-error-missing-id = L'identifiant de l'utilisateur est manquant
user-profile-error-password-too-short = Le mot de passe doit comporter au moins 8 caractères
user-profile-error-passwords-mismatch = Les mots de passe ne correspondent pas
user-profile-error-created-no-uuid = Utilisateur créé mais la navigation a échoué. Rendez-vous sur la liste des utilisateurs.
user-profile-error-save-generic = Échec de l'enregistrement de l'utilisateur. Veuillez réessayer.
user-profile-error-load = Échec du chargement du profil utilisateur
user-profile-relative-just-now = à l'instant
user-profile-relative-minutes-ago = { $count ->
    [one] il y a { $count } minute
   *[other] il y a { $count } minutes
   }
user-profile-relative-hours-ago = { $count ->
    [one] il y a { $count } heure
   *[other] il y a { $count } heures
   }
user-profile-relative-days-ago = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
   }

# Groups management (GroupsManagementView): list, search/sort,
# create modal, delete confirm, and member/device/group count chips.
groups-mgmt-title = Groupes
groups-mgmt-subtitle = Gérer les groupes d'utilisateurs et leurs membres
groups-mgmt-action-new = Nouveau groupe
groups-mgmt-action-new-short = Nouveau
groups-mgmt-loading = Chargement des groupes...
groups-mgmt-search-placeholder = Rechercher des groupes...
groups-mgmt-sort-name = Nom
groups-mgmt-sort-members = Membres
groups-mgmt-sort-assets = Actifs
groups-mgmt-sort-created = Date d'ajout
groups-mgmt-sort-ascending = Croissant
groups-mgmt-sort-descending = Décroissant
groups-mgmt-chip-members = { $count ->
    [one] { $count } membre
   *[other] { $count } membres
   }
groups-mgmt-chip-devices = { $count ->
    [one] { $count } appareil
   *[other] { $count } appareils
   }
groups-mgmt-chip-groups = { $count ->
    [one] { $count } groupe
   *[other] { $count } groupes
   }
groups-mgmt-action-open-full-page = Ouvrir la page complète
groups-mgmt-action-delete = Supprimer le groupe
groups-mgmt-no-results = Aucun groupe correspondant à « { $query } »
groups-mgmt-empty-action = Créer un groupe
groups-mgmt-modal-create-title = Créer un groupe
groups-mgmt-field-name = Nom
groups-mgmt-field-name-placeholder = Saisir le nom du groupe
groups-mgmt-field-description = Description
groups-mgmt-field-description-placeholder = Description facultative
groups-mgmt-field-color = Couleur
groups-mgmt-action-cancel = Annuler
groups-mgmt-action-create = Créer le groupe
groups-mgmt-modal-delete-title = Supprimer le groupe
groups-mgmt-delete-confirm-body = Voulez-vous vraiment supprimer le groupe <strong class="text-primary">{ $name }</strong> ? Cette action supprimera toutes les associations de membres mais ne supprimera pas les utilisateurs.
groups-mgmt-action-delete-confirm = Supprimer le groupe
groups-mgmt-error-name-required = Le nom du groupe est obligatoire
groups-mgmt-error-load = Échec du chargement des groupes
groups-mgmt-error-create = Échec de la création du groupe
groups-mgmt-error-delete = Échec de la suppression du groupe
groups-mgmt-success-created = Groupe créé avec succès
groups-mgmt-success-deleted = Groupe supprimé avec succès

# Group detail (GroupDetailView): per-group page showing
# sync status, members, devices, and creation metadata.
group-detail-error-invalid-id = Identifiant de groupe invalide
group-detail-error-load = Échec du chargement des détails du groupe
group-detail-sync-source-microsoft = Microsoft Entra ID
group-detail-type-security = Sécurité
group-detail-type-mail-enabled = Messagerie activée
group-detail-type-standard = Standard
group-detail-synced-from = Synchronisé depuis { $source }
group-detail-action-configure = Configurer
group-detail-section-information = Informations sur le groupe
group-detail-field-type = Type
group-detail-field-sync-source = Source de synchronisation
group-detail-field-last-synced = Dernière synchronisation
group-detail-field-created = Créé
group-detail-field-updated = Mis à jour
group-detail-section-members = Membres
group-detail-section-devices = Actifs
group-detail-no-members = Aucun membre
group-detail-no-devices = Aucun actif
group-detail-unknown-device = Actif inconnu
group-detail-not-found = Groupe introuvable

# Devices list (DevicesListView): paginated table with warranty
# filter, sortable columns, bulk delete, and mobile row layout.
assets-list-search-placeholder = Rechercher des actifs...
assets-list-item-label = actif
assets-list-filter-warranty-active = Active
assets-list-filter-warranty-warning = À surveiller
assets-list-filter-warranty-expired = Expirée
assets-list-filter-warranty-unknown = Inconnue
assets-list-filter-warranty-all = Toutes les garanties
assets-list-filter-name-label = Name
assets-list-filter-status-label = Statut
assets-list-filter-warranty-label = Warranty
assets-list-filter-low-stock-label = Low stock
# MACHINE TRANSLATION, pending native review
assets-list-filter-location-label = Emplacement
assets-list-filter-location-count =
    { $count ->
        [one] 1 actif
       *[other] { $count } actifs
    }
assets-list-column-device = Actif
assets-list-column-serial = Numéro de série
assets-list-column-hostname = Nom d'hôte
assets-list-column-model = Modèle
# MACHINE TRANSLATION, pending native review
assets-list-column-location = Emplacement
assets-list-column-user = Utilisateur
assets-list-column-status = Statut
assets-list-column-warranty = Garantie
# MACHINE TRANSLATION, pending native review
assets-list-columns-attributes = Attributs
assets-list-attribute-yes = Oui
assets-list-attribute-no = Non
# MACHINE TRANSLATION, pending native review
assets-list-column-borrower = Emprunteur
assets-list-column-status-changed = Statut modifié
assets-list-status-changed-from = depuis { $status }
assets-list-status-changed-initial = premier statut
assets-list-borrower-unknown = Prêté
assets-list-borrower-unknown-title = Prêté à un compte qui n'existe plus
assets-list-borrower-title = Prêté le { $loaned }
assets-list-borrower-title-due = Prêté le { $loaned }, retour prévu le { $due }
# MT: pending native review
assets-list-user-on-loan-title = Prêté à { $name }
# MT: pending native review
assets-list-user-assigned-title = Attribué à { $name }
assets-list-status-changed-by = { $when } par { $name }
assets-list-status-changed-reason = Motif : { $reason }

assets-list-column-stock = Stock
assets-list-filter-low-stock-all = All stock
assets-list-filter-low-stock-on = Low stock only
assets-list-add-action = Ajouter un actif
assets-list-export-csv = Exporter en CSV
assets-list-export-history = Exporter l'historique
assets-list-export-empty = Aucun actif à exporter. Ajoutez des actifs ou ajustez vos filtres.
assets-list-export-failed = Échec de l'export des actifs. Veuillez réessayer.
assets-list-unassigned = Non attribué
assets-list-warranty-unknown = Inconnue
assets-list-bulk-delete = Supprimer
# Row right-click context menu. Machine-translated, pending native review.
assets-list-context-open = Ouvrir
assets-list-context-open-new-tab = Ouvrir dans un nouvel onglet
assets-list-context-copy-link = Copier le lien
assets-list-context-copy-id = Copier l'ID de l'actif
assets-list-context-rollout = Créer un déploiement
assets-list-context-delete = Supprimer
assets-list-bulk-delete-count = Supprimer { $count }
assets-list-bulk-delete-title = { $count ->
    [one] Supprimer l'appareil ?
   *[other] Supprimer { $count } appareils ?
}
assets-list-bulk-delete-message = { $count ->
    [one] Cela supprimera définitivement un appareil. Cette action est irréversible.
   *[other] Cela supprimera définitivement { $count } appareils. Cette action est irréversible.
}
assets-list-bulk-action-error = Échec de la suppression des actifs. Veuillez réessayer.

# Device detail (DeviceView): per-device page covering name, hostname,
# hardware identifiers, warranty fields, primary user, Microsoft Intune
# integration, and the unmanage / create flows.
asset-detail-back-to-ticket = Retour au ticket n°{ $id }
asset-detail-back-to-devices = Retour
asset-detail-readonly = Lecture seule
# Machine, à relire par un locuteur natif.
asset-detail-sync-source-intune = Synchronisé depuis Intune
asset-detail-sync-source-entra = Synchronisé depuis Microsoft Entra
asset-detail-sync-source-generic = Synchronisé depuis une source externe
asset-detail-delete-item-name = Actif
asset-detail-error-invalid-id = ID d'actif invalide
asset-detail-error-load = Échec du chargement des détails de l'actif
asset-detail-error-create = Échec de la création de l'actif. Veuillez réessayer.
asset-detail-error-delete = Échec de la suppression de l'actif. Veuillez réessayer.
asset-detail-error-unmanage = Échec de la désinscription de l'appareil. Veuillez réessayer.
asset-detail-section-details = Détails de l'actif
asset-detail-section-notes = Notes
asset-detail-notes-placeholder = Ajouter des notes sur cet actif
asset-detail-section-kind = Type d'actif
asset-detail-field-kind = Type
# Machine, à relire par un locuteur natif.
assets-list-create-error = Impossible de créer un nouvel actif. Veuillez réessayer.
asset-detail-field-name = Nom
asset-detail-field-name-placeholder-create = Saisissez le nom de l'actif
asset-detail-field-name-placeholder-edit = Saisir un nom...
asset-detail-field-hostname = Nom d'hôte
asset-detail-field-hostname-placeholder-create = Saisir le nom d'hôte
asset-detail-field-hostname-placeholder-edit = Saisir le nom d'hôte...
asset-detail-field-serial = Numéro de série
asset-detail-field-serial-placeholder-create = Saisir le numéro de série
asset-detail-field-serial-placeholder-edit = Saisir le numéro de série...
asset-detail-field-manufacturer = Fabricant
asset-detail-field-manufacturer-placeholder-create = ex. Dell, HP, Apple
asset-detail-field-manufacturer-placeholder-edit = Saisir le fabricant...
asset-detail-field-model = Modèle
asset-detail-field-model-placeholder-create = Saisissez le modèle de l'actif
asset-detail-field-model-placeholder-edit = Saisir le modèle...
asset-detail-field-warranty-status = Statut de garantie
asset-detail-field-warranty-start = Début de garantie
asset-detail-field-warranty-end = Fin de garantie
asset-detail-field-purchase-date = Date d'achat
# Groupe garantie (machine, à relire par un locuteur natif).
asset-detail-group-warranty = Garantie
asset-detail-field-asset-tag = Étiquette d'inventaire
asset-detail-field-asset-tag-placeholder-create = Saisir l'étiquette d'inventaire
asset-detail-field-asset-tag-placeholder-edit = Saisir l'étiquette d'inventaire...
# MACHINE TRANSLATION, pending native review
asset-detail-field-location = Emplacement
asset-detail-field-location-placeholder-create = ex. Réserve A, baie 3, Lyon
asset-detail-field-location-placeholder-edit = Saisissez un emplacement...
asset-detail-location-suggestions = Connus
asset-detail-warranty-active = Active
asset-detail-warranty-warning = Avertissement
asset-detail-warranty-expired = Expirée
asset-detail-warranty-unknown = Inconnue
asset-detail-section-primary-user = Utilisateur principal
asset-detail-section-managed-by = Géré par
asset-detail-action-assign-managed-by = Attribuer un responsable
asset-detail-clear-managed-by = Retirer le responsable
asset-detail-record-card = Télécharger la fiche
asset-detail-no-user-assigned = Aucun utilisateur assigné à cet actif
asset-detail-action-assign-user = Attribuer un utilisateur
# Machine, à relire par un locuteur natif.
asset-detail-add-property = Ajouter une propriété
# Catalogue de modèles d'actifs (machine, à relire par un locuteur natif).
asset-model-label = Modèle
asset-model-change = Changer
asset-model-clear = Retirer le modèle
asset-model-choose = Choisir un modèle
asset-model-link = Lier au catalogue
asset-model-none = Aucun modèle
asset-model-search-placeholder = Rechercher des modèles...
asset-model-create-new = + Nouveau modèle
asset-model-create-title = Nouveau modèle
asset-model-field-manufacturer = Fabricant
asset-model-field-manufacturer-placeholder = Choisir un fabricant
asset-model-new-manufacturer = + Nouveau fabricant
asset-model-new-manufacturer-placeholder = Nom du fabricant
asset-model-field-name = Nom du modèle
asset-model-field-name-placeholder = ex. Latitude 5540
asset-model-create-submit = Créer le modèle
asset-model-set-failed = Impossible de définir le modèle. Veuillez réessayer.
asset-model-clear-failed = Impossible de retirer le modèle. Veuillez réessayer.
asset-model-create-failed = Impossible de créer le modèle. Veuillez réessayer.
asset-detail-clear-user = Retirer le propriétaire
asset-detail-action-change-user = Changer d'utilisateur
# asset-detail-action-track-stock (machine, à relire par un locuteur natif).
asset-detail-action-track-stock = Suivre le stock
asset-detail-section-device-information = Informations sur l'appareil
asset-detail-field-device-id = ID de l'appareil
# Machine, à relire par un locuteur natif.
asset-detail-section-record = Enregistrement
asset-detail-field-asset-id = ID de l'actif
asset-detail-field-created = Créé
asset-detail-field-last-updated = Dernière mise à jour
asset-detail-manually-managed = Géré manuellement
asset-detail-manually-managed-description = Cet appareil a été créé et est géré manuellement dans Nosdesk
# MT: pending native review
asset-detail-external-sync-note = Les champs synchronisés sont en lecture seule ici et se mettent à jour à chaque synchronisation.
asset-detail-section-microsoft-integration = Intégration Microsoft
asset-detail-field-last-intune-check-in = Dernière connexion Intune
asset-detail-action-view-in-intune = Voir dans Intune
asset-detail-action-view-in-entra = Voir dans Entra
asset-detail-action-unmanage = Désinscrire d'Intune/Entra
asset-detail-action-unmanage-processing = Traitement en cours...
asset-detail-action-unmanage-title = Retirer de la gestion Microsoft Intune/Entra
asset-detail-unmanage-conversion-note = L'appareil passera en gestion manuelle
asset-detail-tech-details-show = Afficher les détails techniques
asset-detail-tech-details-hide = Masquer les détails techniques
asset-detail-field-intune-id = ID Intune
asset-detail-field-entra-id = ID Entra
asset-detail-not-managed-by-intune = Cet appareil n'est pas géré par Microsoft Intune
asset-detail-action-cancel = Annuler
asset-detail-action-create = Créer un actif
asset-detail-action-create-processing = Création en cours...
asset-detail-not-found = Actif introuvable
asset-detail-unmanage-modal-title = Désinscrire l'appareil
asset-detail-unmanage-heading = Désinscrire de Microsoft
asset-detail-unmanage-confirm-body = Confirmez-vous la désinscription de <strong class="text-primary">{ $name }</strong> de Microsoft Intune/Entra ?
asset-detail-unmanage-confirm-note = L'appareil passera en gestion manuelle. Vous pourrez modifier tous les champs, mais il ne sera plus synchronisé avec Microsoft.
asset-detail-unmanage-action-confirm = Désinscrire

# Projects list (ProjectsView): workspace-wide grid of projects
# rendered from the sync engine pool, with status pills and a
# short description per card.
projects-list-heading = Projets
projects-list-subheading = Regroupez les tickets liés et suivez-les ensemble.
projects-list-no-description = Aucune description
# Projets : état vide + création (machine, à relire par un locuteur natif).
projects-empty-title = Aucun projet pour le moment
projects-empty-subtitle = Regroupez des tickets liés dans un projet pour les planifier et les suivre ensemble.
projects-empty-cta = Créer votre premier projet
projects-create-title = Nouveau projet
projects-create-name-label = Nom
projects-create-name-placeholder = ex. Déploiement des portables T3
projects-create-description-label = Description
projects-create-description-placeholder = Facultatif
projects-create-submit = Créer le projet
projects-create-cancel = Annuler
projects-create-error = Impossible de créer le projet. Veuillez réessayer.
projects-filter-status-all = Tous
projects-list-no-results = Aucun projet ne correspond à vos filtres.

# Projects list enrichment (machine translation, pending native review)
projects-no-active-cycle = Aucun cycle actif
projects-progress-done = { $done }/{ $total } terminés
projects-status-summary = { $done } terminés, { $doing } en cours, { $open } ouverts sur { $total }
projects-sort-label = Trier
projects-sort-name = Nom
projects-sort-recent = Récent
projects-sort-progress = Progression
projects-sort-tickets = Tickets
projects-col-project = Projet
projects-col-progress = Progression
projects-col-team = Équipe
projects-col-cycle = Cycle
projects-col-updated = Mis à jour

# Project detail (ProjectDetailView): per-project kanban board
# with a header, status pill, ticket count, and a Group-by
# control on the kanban toolbar.
project-detail-loading-name = Chargement…
# Gestion de projet : menu d'actions + suppression (machine, à relire par un locuteur natif).
project-actions-menu-trigger = Actions du projet
project-context-open = Ouvrir
project-actions-rename = Renommer
project-actions-status-active = Actif
project-actions-status-completed = Terminé
project-actions-status-archived = Archivé
project-actions-delete = Supprimer le projet
project-delete-confirm-title = Supprimer le projet ?
project-delete-confirm-message = Cela supprime définitivement « { $name } » et dissocie ses tickets. Les tickets eux-mêmes sont conservés. Cette action est irréversible.
project-delete-confirm-button = Supprimer
project-detail-ticket-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
project-detail-group-by-label = Grouper par
project-detail-group-by-status = Statut uniquement
project-detail-group-by-assignee = Statut x Assigné
project-detail-group-by-priority = Statut x Priorité
project-detail-loading = Chargement du projet…

# Project Gantt (ProjectGanttView): per-project Gantt timeline
# with a header summary of ticket and dependency-link counts.
project-gantt-fallback-name = Projet
# Bouton d'ajout de tickets au projet (machine, à relire par un locuteur natif).
project-add-tickets = Ajouter des tickets
project-gantt-summary = { $tickets ->
    [one] { $tickets } ticket
   *[other] { $tickets } tickets
   } · { $links ->
    [one] { $links } lien
   *[other] { $links } liens
   }

# Project cycles (ProjectCyclesView): full-page cycles surface
# with active-cycle burndown, create form, and a list of every
# cycle for the project (planned / active / completed).
project-cycles-fallback-name = Projet
project-cycles-count = { $count ->
    [one] { $count } cycle
   *[other] { $count } cycles
   }
project-cycles-new-button = Nouveau cycle
project-cycles-cancel-button = Annuler
project-cycles-date-missing = —
project-cycles-confirm-complete-title = Terminer le cycle ?
project-cycles-confirm-archive-title = Archiver le cycle ?
project-cycles-confirm-complete = Terminer ce cycle ? L'instantané sera figé.
project-cycles-confirm-archive = Archiver ce cycle ?
project-cycles-create-title = Nouveau cycle
project-cycles-field-name = Nom
project-cycles-field-start = Début
project-cycles-field-end = Fin
project-cycles-name-placeholder = par ex. Sprint 14
project-cycles-create-submit = Créer
project-cycles-velocity-hint = Vélocité récente : ~{ $count } tickets par cycle
# Cycles v2 (machine, à relire par un locuteur natif).
project-cycles-upcoming-title = À venir
project-cycles-completed-title = Terminés
project-cycles-empty-title = Aucun cycle pour l'instant
project-cycles-empty-description = Les cycles sont de courtes itérations de travail limitées dans le temps. Créez-en un pour planifier la suite.
project-cycles-no-active-hint = Aucun cycle en cours. Démarrez { $name } pour en faire le cycle actif.
project-cycles-action-start = Démarrer le cycle
project-cycles-confirm-complete-carryover = { $count ->
    [one] Terminer ce cycle ? { $count } ticket ouvert sera déplacé vers { $target }, et l'instantané sera figé.
   *[other] Terminer ce cycle ? { $count } tickets ouverts seront déplacés vers { $target }, et l'instantané sera figé.
}
project-cycles-confirm-complete-backlog = { $count ->
    [one] Terminer ce cycle ? { $count } ticket ouvert retournera au backlog, et l'instantané sera figé.
   *[other] Terminer ce cycle ? { $count } tickets ouverts retourneront au backlog, et l'instantané sera figé.
}
project-cycles-move-to = Déplacer vers { $name }
project-cycles-remove-from-cycle = Retirer du cycle
project-cycles-ticket-menu = Actions du ticket
# Échec de l'ajout d'un ticket à un projet (machine, à relire par un locuteur natif).
project-link-ticket-failed = Impossible d'ajouter ce ticket au projet
project-cycles-promote-blocked-title = Un cycle est déjà actif
project-cycles-promote-blocked = Un seul cycle peut être actif par projet. Terminez ou archivez d'abord le cycle en cours.
project-cycles-promote-blocked-ok = Compris
project-cycles-active-empty = Rien dans ce cycle pour l'instant. Ajoutez des tickets depuis le tableau ou via le menu de cycle d'un ticket.
# machine, à relire par un locuteur natif
# machine, à relire par un locuteur natif
# machine, à relire par un locuteur natif
# machine, à relire par un locuteur natif
# Vue cycle actif (machine, à relire par un locuteur natif).
project-cycles-active-work-title = Travail de ce cycle
project-cycles-ended-warning = Ce cycle s'est terminé le { $date } mais n'est pas encore clôturé.
project-cycles-state-planned = planifié
project-cycles-state-active = actif
project-cycles-state-completed = terminé
project-cycles-action-promote = Activer
project-cycles-action-complete = Terminer
project-cycles-action-archive = Archiver
# machine, à relire par un locuteur natif
project-cycles-health-on-track = Dans les temps
# machine, à relire par un locuteur natif
project-cycles-health-at-risk = À risque
# machine, à relire par un locuteur natif
project-cycles-health-behind = En retard
# machine, à relire par un locuteur natif
project-cycles-health-complete = Terminé
# machine, à relire par un locuteur natif
project-cycles-health-not-started = Non commencé
project-cycles-health-empty = Aucun ticket pour l'instant

# Cycle detail (CycleDetailView): Scrum board scoped to one
# cycle, with a burndown pinned above the kanban toolbar.
cycle-detail-back = ‹ Cycles
cycle-detail-loading-name = Chargement…
cycle-detail-loading = Chargement du cycle…
cycle-detail-error-fallback = Impossible de charger le cycle
cycle-detail-summary = { $state } · { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
# machine, à relire par un locuteur natif
cycle-detail-edit = Modifier le cycle
# machine, à relire par un locuteur natif
cycle-detail-edit-save = Enregistrer
# machine, à relire par un locuteur natif
cycle-detail-edit-saving = Enregistrement…
cycle-detail-group-by-label = Grouper par
cycle-detail-group-by-status = Statut uniquement
cycle-detail-group-by-assignee = Statut x Assigné
cycle-detail-group-by-priority = Statut x Priorité
cycle-detail-state-planned = Planifié
cycle-detail-state-active = Actif
cycle-detail-state-completed = Terminé

# Documentation index (DocumentationIndexView): hub page listing
# recently updated, starred, collections, and status chips.
docs-index-title = Documentation
docs-index-new-page = Nouvelle page

# Docs : barre d'outils de l'index (DocumentationIndexToolbar)
docs-index-toolbar-search = Rechercher dans la documentation
# MACHINE TRANSLATION, pending native review
docs-index-library-heading = Bibliothèque
docs-index-library-count = { $count ->
    [one] { $count } collection
   *[other] { $count } collections
  }
docs-index-library-more-pages = { $count } de plus
docs-index-library-updated = mise à jour { $time }
docs-index-attention-heading = À traiter
docs-index-attention-verification = Vérification à faire
docs-index-attention-empty = Rien à traiter pour le moment.
docs-index-attention-gaps-link = Toutes les lacunes
docs-index-attention-totals = { $gaps } lacunes · { $stale } à vérifier
docs-index-verification-never = jamais vérifiée
docs-index-drafts-strip-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
  }
docs-index-drafts-strip-suffix = { $count ->
    [one] n'est pas encore dans une collection
   *[other] ne sont pas encore dans une collection
  }
docs-index-drafts-strip-review = Passer en revue →
docs-index-toolbar-new-collection = Nouvelle collection
docs-index-toolbar-more-aria = Actions documentation
docs-index-toolbar-scan-gaps = Analyser les lacunes de connaissances
docs-index-toolbar-scan-no-results = Aucune nouvelle lacune trouvée
docs-index-toolbar-scan-success = { $created } nouvelles lacunes · { $updated } mises à jour
docs-index-toolbar-scan-error = Échec de l'analyse. Réessayez.
docs-index-toolbar-publish-heading = Publication
docs-index-toolbar-admin-heading = Administration
docs-index-toolbar-public-site = Voir le site public
docs-index-toolbar-guest-settings = Accès invités
# MT: pending native review (fr-FR)
docs-index-toolbar-import = Importer des documents

# Docs : export de la documentation (DocumentationExportDialog)
# MT: pending native review (fr-FR)
docs-export-menu = Exporter la documentation
docs-export-menu-busy = Préparation de l'export…
docs-export-title = Exporter la documentation
docs-export-intro = Téléchargez la documentation de cet espace de travail sous forme d'archive zip de fichiers Markdown, un par page, avec un manifeste qui conserve leur emplacement.
docs-export-included-heading = Inclus
docs-export-included-pages = { $count ->
    [one] { $count } page de la Bibliothèque et des Brouillons
   *[other] { $count } pages de la Bibliothèque et des Brouillons
  }
docs-export-included-structure = { $count ->
    [0] Imbrication et ordre des pages
    [one] { $count } collection, avec l'imbrication et l'ordre des pages
   *[other] { $count } collections, avec l'imbrication et l'ordre des pages
  }
docs-export-included-images = Les images affichées sur ces pages
docs-export-excluded-heading = Non inclus
docs-export-excluded-archived = { $count ->
    [one] { $count } page archivée
   *[other] { $count } pages archivées
  }
docs-export-excluded-trash = { $count ->
    [one] { $count } page dans la Corbeille
   *[other] { $count } pages dans la Corbeille
  }
docs-export-excluded-history = L'historique des révisions et les règles d'accès aux pages
docs-export-round-trip = L'archive se réimporte dans n'importe quel espace de travail Nosdesk via Importer des documents, et s'ouvre dans n'importe quel éditeur Markdown.
docs-export-preparing-hint = Une grande bibliothèque peut prendre une minute. Vous pouvez fermer cette fenêtre ; le téléchargement démarre dès que l'archive est prête.
docs-export-download = Télécharger le zip
docs-export-preparing = Préparation du zip…
docs-export-close = Fermer
docs-export-done = Documentation exportée
docs-export-error = La documentation n'a pas pu être exportée. Réessayez.
docs-export-forbidden = Seuls les administrateurs et propriétaires de l'espace de travail peuvent exporter la documentation.

# Docs : onglets et actions du bandeau de l'index (machine, à relire par un locuteur natif)
docs-index-tabs-aria = Vues de la documentation
docs-index-tab-library = Bibliothèque
docs-index-tab-drafts = Brouillons
docs-index-tab-archived = Archivées
docs-index-tab-trash = Corbeille
docs-index-toolbar-search-button = Rechercher
docs-index-toolbar-more-actions = Plus d'actions
docs-index-toolbar-knowledge-heading = Connaissances

docs-index-stat-collections = { $count ->
    [one] { $count } collection
   *[other] { $count } collections
}
docs-index-stat-pages = { $count ->
    [one] { $count } page
   *[other] { $count } pages
}
docs-index-stat-starred = { $count ->
    [one] { $count } favori
   *[other] { $count } favoris
}
docs-index-collections-subtitle = Parcourez la documentation par thème, équipe ou audience. Chaque collection regroupe des pages connexes.
docs-index-pages-heading = Pages
docs-index-pages-subtitle = Récemment modifiées, favoris et pages pas encore dans une collection.
docs-index-general-pages = Pages générales
docs-index-general-pages-hint = Pages actives non encore assignées à une collection.
docs-index-general-pages-view-all = Tout voir
docs-index-page-children = { $count ->
    [one] 1 sous-page
   *[other] { $count } sous-pages
}
docs-index-recently-updated = Récemment mises à jour
docs-index-recently-updated-count = Dernières { $count }
docs-index-no-recent-activity = Aucune activité récente.
docs-index-starred = Favoris
docs-index-starred-hint = Marquez une page comme favori depuis son menu pour y accéder rapidement.
docs-index-browse-all = Parcourir toutes les pages
docs-index-chip-drafts = { $count ->
    [one] { $count } brouillon
   *[other] { $count } brouillons
   }
docs-index-chip-uncollected = { $count ->
    [one] { $count } non classée
   *[other] { $count } non classées
}
docs-index-chip-gaps = { $count ->
    [one] { $count } lacune
   *[other] { $count } lacunes
}
docs-index-chip-verification = { $count ->
    [one] { $count } à vérifier
   *[other] { $count } à vérifier
}
docs-index-gaps-heading = Lacunes de connaissance
docs-index-gaps-view-all = Tout voir
docs-index-gaps-loading = Chargement des lacunes…
docs-index-gaps-empty = Aucune lacune ouverte. Signalez un ticket depuis sa barre latérale pour en ajouter une.
docs-index-gap-evidence = { $count ->
    [one] { $count } signal
   *[other] { $count } signaux
}
docs-index-gap-impact-searches = { $count } recherches
docs-index-gap-impact-tickets = { $count } tickets
docs-index-verification-heading = Vérification requise
docs-index-verification-empty = Toutes les pages actives sont vérifiées et à jour.
docs-index-verification-stale-meta = Périmée · vérifiée { $time }
docs-index-uncollected-heading = Non classées
docs-index-uncollected-view-all = Tout voir
docs-index-uncollected-empty = Toutes les pages actives sont assignées à une collection.
docs-index-chip-archived = { $count ->
    [one] { $count } archivée
   *[other] { $count } archivées
   }
docs-index-chip-trash = { $count ->
    [one] { $count } dans la corbeille
   *[other] { $count } dans la corbeille
   }

# Documentation drafts (DocumentationDraftsView): pages not yet
# assigned to a collection.
docs-drafts-title = Hors collection
docs-drafts-heading = Hors collection
docs-drafts-description = Pages non encore assignées à une collection
docs-drafts-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }

# Documentation archived (DocumentationArchivedView): list of
# pages that have been archived, with a restore action.
docs-archived-title = Archivées
docs-archived-heading = Archivées
docs-archived-description = Pages qui ont été archivées
docs-archived-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }
docs-archived-loading = Chargement des pages archivées
docs-archived-archived-at = Archivée le { $date }
docs-archived-restore = Restaurer

# Documentation trash (DocumentationTrashView): deleted pages,
# with restore and permanent-delete actions.
docs-trash-title = Corbeille
docs-trash-heading = Corbeille
docs-trash-description = Les pages supprimées peuvent être restaurées ou supprimées définitivement
docs-trash-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }
docs-trash-loading = Chargement des pages supprimées
docs-trash-deleted-at = Supprimée le { $date }
docs-trash-restore = Restaurer
docs-trash-delete-forever = Supprimer définitivement
docs-trash-confirm-delete = Confirmer la suppression ?

# Documentation gaps (DocumentationGapsView): queue of open
# knowledge gaps with a list pane and detail pane.
docs-gaps-title = Lacunes de connaissances
docs-gaps-heading = Lacunes de connaissances
docs-gaps-back-docs = Docs
docs-gaps-back-list = Lacunes de connaissances
docs-gaps-refresh = Actualiser les signaux
docs-gaps-refreshing = Actualisation
docs-gaps-detect-no-results = Rien de nouveau trouvé
docs-gaps-detect-created = { $count } nouveau(x)
docs-gaps-detect-updated = { $count } mis à jour
# Lacunes : ignorer depuis la liste, recherches comptées (machine, à relire par un locuteur natif).
docs-gaps-detect-retired = { $count } retirée(s)
docs-gaps-impact-search-count = { $count ->
    [one] { $count } recherche
   *[other] { $count } recherches
   }
docs-gaps-impact-ticket-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
   }
docs-gaps-impact-recent-ticket-count = { $count ->
    [one] { $count } ticket récent
   *[other] { $count } tickets récents
   }
docs-gaps-failed-search-people = { $count ->
    [one] { $count } personne
   *[other] { $count } personnes
   }
docs-gaps-selected-count = { $count ->
    [one] { $count } lacune sélectionnée
   *[other] { $count } lacunes sélectionnées
   }
docs-gaps-aria-select = Sélectionner { $title }
docs-gaps-aria-dismiss = Ignorer { $title }
docs-gaps-dismissed-toast = { $count ->
    [one] Lacune ignorée
   *[other] { $count } lacunes ignorées
   }
docs-gaps-dismiss-failed = { $count ->
    [one] Impossible d'ignorer la lacune
   *[other] Impossible d'ignorer les lacunes
   }
docs-gaps-loading = Chargement
docs-gaps-empty = Aucune lacune ouverte. Signalez un ticket depuis sa barre latérale pour en ajouter une. Les groupes de tickets similaires et les recherches qui ne trouvent jamais de doc apparaissent ici d'eux-mêmes.
docs-gaps-select-prompt = Sélectionnez une lacune dans la liste pour voir ses preuves.
docs-gaps-status-label = Statut :
docs-gaps-last-evidence = Dernière preuve : { $time }
docs-gaps-dismiss = Ignorer
docs-gaps-evidence-heading = Preuves
docs-gaps-evidence-empty = Aucune preuve.
docs-gaps-signal-manual-flag = Signalement manuel
docs-gaps-signal-ticket-cluster = Groupe de tickets
docs-gaps-signal-failed-search = Recherche infructueuse
docs-gaps-signal-stale-doc = Document obsolète
docs-gaps-signal-ai-suggested = Suggestion IA
docs-gaps-cluster-fallback = Groupe
docs-gaps-cluster-via = via { $channel }
docs-gaps-cluster-more = { $count ->
    [one] et { $count } de plus
   *[other] et { $count } de plus
   }
docs-gaps-stale-untitled = Document sans titre
docs-gaps-stale-verified = Vérifié { $time }
docs-gaps-stale-verified-no-time = Vérifié
docs-gaps-stale-days-past-due = { $count ->
    [one] { $count } jour de retard
   *[other] { $count } jours de retard
   }
docs-gaps-stale-recent-tickets = { $count ->
    [one] ticket récemment clos cite encore ce document :
   *[other] tickets récemment clos citent encore ce document :
   }
docs-gaps-stale-plus-more = + { $count } de plus
docs-gaps-stale-auto-dismiss = Revérifier le document fermera automatiquement cette lacune.
docs-gaps-failed-search-count = { $count ->
    [one] { $count } recherche sans résultat
   *[other] { $count } recherches sans résultat
   }
docs-gaps-failed-search-range = première { $first }, dernière { $last }
docs-gaps-flagged-by = Signalé par { $name }
docs-gaps-status-open = Ouvert
docs-gaps-status-drafting = En rédaction
docs-gaps-status-resolved = Résolu
docs-gaps-status-dismissed = Écarté
docs-gaps-write-doc = Rédiger cette doc
docs-gaps-write-failed = Impossible de démarrer la doc.
docs-gaps-draft-link = En cours de rédaction dans « { $title } »
docs-gaps-draft-note = La publier résout cette lacune et la lie à chaque ticket ci-dessus.
docs-gaps-resolve-existing = Ou résolvez-la avec une page existante
docs-gaps-resolve-pick = Choisir une page publiée
docs-gaps-resolve-no-pages = Aucune page publiée pour l'instant
docs-gaps-resolve-button = Résoudre
docs-gaps-resolved-toast = Lacune résolue. La page est liée à ses tickets.
docs-gaps-resolve-failed = Impossible de résoudre la lacune.
docs-gaps-detect-schedule = Vérifié toutes les heures. Actualisez pour vérifier maintenant.
docs-gaps-resolve-heading = Résoudre cette lacune
docs-gaps-resolve-body = Rédigez la doc ou choisissez une page qui la couvre déjà. Dans les deux cas, la page est liée comme résolvant chaque ticket ci-dessus.

# Document view (DocumentView): full-page editor for a single doc
# page (or a ticket note). Covers the header toolbar, metadata
# strip, save indicators, verification chips, panels, and toasts.
doc-detail-back-to-documentation = Retour à la documentation
doc-detail-saving = Enregistrement
doc-detail-publish = Publier
doc-detail-star = Mettre en favori
doc-detail-unstar = Retirer des favoris
doc-detail-copy-link = Copier le lien
doc-detail-copied = Copié
doc-detail-untitled = Sans titre
doc-detail-status-draft = Brouillon
doc-detail-status-archived = Archivé
# Machine translation, pending native review
doc-detail-status-published = Publié
doc-detail-draft-strip-title = Brouillon
doc-detail-draft-strip-body = Réservé à l'équipe jusqu'à publication.
doc-detail-needs-verification = Vérification requise
doc-detail-needs-verification-title = Vérifier cette page
doc-detail-verification-stale = Vérification expirée
doc-detail-verification-stale-title = Revérifier cette page
doc-detail-live-active = Mises à jour en direct actives
doc-detail-live-connecting = Connexion en cours
doc-detail-live-disconnected = Déconnecté
doc-detail-history = Historique
doc-detail-history-title = Historique des révisions
doc-detail-editor-placeholder = Saisissez le contenu de la documentation ici
doc-detail-not-found-title = Document introuvable
doc-detail-not-found-body = Le document que vous recherchez n'existe pas ou a été déplacé.
doc-detail-not-found-link = Accéder à l'accueil de la documentation
doc-detail-toast-deleting = Suppression du document
doc-detail-toast-deleted = Document supprimé avec succès
doc-detail-toast-delete-error = Erreur lors de la suppression du document
doc-detail-duplicate-suffix = { $title } (copie)

# déploiements d'équipements, regroupés par famille d'OS, période
# de garantie ou état de conformité. Couvre l'en-tête, les filtres
# latéraux, les colonnes et les puces des cartes.

# Collection view (CollectionView): documentation collection
# detail page with editable name/icon, an overview editor,
# visibility chips, an expandable list of pages with custom
# permissions, and the collection's page tree.
collection-back-to-documentation = Retour à la documentation
collection-load-failed-heading = Impossible de charger cette collection
collection-load-failed-description = Vérifiez votre connexion et réessayez.
collection-load-failed-retry = Réessayer
collection-not-found-title = Collection introuvable
collection-action-delete = Supprimer
collection-action-manage-access = Gérer l'accès
collection-action-new-page = Nouvelle page
collection-new-page-default-title = Nouvelle page
collection-not-found-heading = Collection introuvable
collection-not-found-description = Cette collection a peut-être été déplacée ou supprimée.
collection-badge-system = Système
collection-badge-restricted = Restreinte
collection-badge-public = Tout le monde
collection-overview-heading = Aperçu
collection-overview-placeholder = Rédigez un aperçu pour cette collection...
collection-overrides-summary = { $count ->
    [one] { $count } page avec autorisations personnalisées
   *[other] { $count } pages avec autorisations personnalisées
   }
collection-pages-heading = Pages
collection-page-count = { $count ->
    [one] { $count } page
   *[other] { $count } pages
   }
collection-delete-title = Supprimer { $name } ?
collection-delete-title-fallback = Supprimer la collection ?
collection-delete-confirm = Supprimer

# CSV import (CsvImportView): the back link and the names of the
# import types.
csv-import-back = Retour à l'import de données

csv-import-type-assets = Assets
csv-import-type-users = Users
csv-import-type-tickets = Tickets

# Import wizard (Start, Upload, Map, Review, Done). Field labels
# (import-field-<type>-<id>) name the targets a column maps to; the
# backend sends the key with each field.
# MT: pending native review (fr-FR)
import-title = Importer des données
# MT: pending native review (fr-FR)
import-subtitle = Importez des actifs, des utilisateurs, des tickets ou des sites depuis un tableur.
# MT: pending native review (fr-FR)
import-stepper-label = Étapes de l'import
# MT: pending native review (fr-FR)
import-step-start = Début
# MT: pending native review (fr-FR)
import-step-map = Colonnes
# MT: pending native review (fr-FR)
import-step-review = Vérification
# MT: pending native review (fr-FR)
import-step-done = Terminé
# MT: pending native review (fr-FR)
import-step-values = Valeurs
# MT: pending native review (fr-FR)
import-step-progress = Étape { $current } sur { $total } : { $name }
# MT: pending native review (fr-FR)
import-resuming = Ouverture de l'import
# MT: pending native review (fr-FR)
import-resume-failed = Cet import ne peut pas être repris. Commencez-en un nouveau.
# MT: pending native review (fr-FR)
import-error-generic = L'import a échoué. Vérifiez le fichier et réessayez.
# MT: pending native review (fr-FR)
import-error-commit = Rien n'a été importé. Vérifiez les lignes et réessayez.
# MT: pending native review (fr-FR)
import-review-plan-changed = Quelque chose a changé depuis la vérification, donc rien n'a été importé. Le plan ci-dessous est le nouveau ; vérifiez-le et importez à nouveau.
# MT: pending native review (fr-FR)
import-commit-still-running = Import en cours. Cette page se met à jour à la fin de l'import.
# MT: pending native review (fr-FR)
import-commit-not-finished = L'import ne s'est pas terminé et rien n'a été importé. Vérifiez le plan et importez à nouveau.
# MT: pending native review (fr-FR)
import-commit-still-running-later = L'import prend plus de temps que prévu. Revenez sur cette page plus tard pour voir le résultat.
# MT: pending native review (fr-FR)
import-error-not-csv = { $name } n'est pas un fichier .csv ou .xlsx.
# MT: pending native review (fr-FR)
import-refused-file-empty = Le fichier est vide.
# MT: pending native review (fr-FR)
import-refused-file-too-large = Ce fichier dépasse { $max } Mo. Divisez-le et importez-le en plusieurs fois.
# MT: pending native review (fr-FR)
import-refused-xlsx-protected = Ce fichier semble être un classeur protégé par mot de passe ou un ancien fichier .xls. Enregistrez-le au format .xlsx et réessayez.
# MT: pending native review (fr-FR)
import-refused-xlsx-unreadable = Ce classeur ne peut pas être lu. Ouvrez-le dans Excel, enregistrez-le au format .xlsx et importez-le à nouveau.
# MT: pending native review (fr-FR)
import-refused-xlsx-too-large = Ce classeur est trop volumineux une fois décompressé. Copiez la feuille dont vous avez besoin dans un nouveau classeur et importez celui-ci.
# MT: pending native review (fr-FR)
import-refused-xlsx-too-many-parts = Ce classeur contient plus de { $max } parties et ne peut donc pas être importé. Copiez la feuille dont vous avez besoin dans un nouveau classeur et importez celui-ci.
# MT: pending native review (fr-FR)
import-refused-xlsx-no-rows = Ce classeur ne contient aucune ligne à importer. Vérifiez que les données se trouvent sur une feuille de calcul et sont enregistrées.
# MT: pending native review (fr-FR)
import-refused-sheets-hidden = Les lignes de ce classeur se trouvent sur des feuilles masquées. Affichez la feuille à importer et importez à nouveau le fichier.
# MT: pending native review (fr-FR)
import-refused-sheet-unknown = Ce classeur ne contient aucune feuille portant ce nom.
# MT: pending native review (fr-FR)
import-refused-sheet-hidden = Cette feuille est masquée dans le classeur. Affichez-la et importez à nouveau le fichier.
# MT: pending native review (fr-FR)
import-refused-sheet-already-imported = Cette feuille a déjà été importée depuis ce fichier.
# MT: pending native review (fr-FR)
import-refused-sheet-empty = La feuille « { $sheet } » est vide.
# MT: pending native review (fr-FR)
import-refused-header-row-empty = La ligne { $row } de « { $sheet } » est vide. Choisissez la ligne qui contient les en-têtes de colonnes.
# MT: pending native review (fr-FR)
import-refused-sheet-too-many-rows = La feuille « { $sheet } » contient plus de { $max } lignes sous son en-tête. Divisez-la en feuilles plus petites et importez-les une par une.
# MT: pending native review (fr-FR)
import-refused-sheet-no-rows = Il n'y a aucune ligne sous la ligne d'en-tête (ligne { $row }) de « { $sheet } ».
# MT: pending native review (fr-FR)
import-refused-sheet-too-wide = La feuille « { $sheet } » contient plus de colonnes qu'un import n'en accepte. La limite est de { $max }.
# MT: pending native review (fr-FR)
import-refused-header-too-long = L'en-tête de la colonne { $column } dépasse { $max } caractères.
# MT: pending native review (fr-FR)
import-refused-cell-too-long = Ligne { $row }, colonne « { $column } » : la valeur dépasse { $max } caractères.
# MT: pending native review (fr-FR)
import-refused-csv-unreadable = Ce fichier ne peut pas être lu comme un CSV. Enregistrez-le au format CSV ou .xlsx et importez-le à nouveau.
# MT: pending native review (fr-FR)
import-refused-csv-not-utf8 = Ce CSV n'est pas en UTF-8. Importez plutôt le fichier .xlsx, ou enregistrez le CSV en UTF-8.
# MT: pending native review (fr-FR)
import-refused-no-header = Le fichier n'a pas de ligne d'en-tête.
# MT: pending native review (fr-FR)
import-refused-header-duplicate = La colonne « { $name } » apparaît plusieurs fois dans la ligne d'en-tête. Renommez-en ou supprimez-en une.
# MT: pending native review (fr-FR)
import-refused-header-blank = La colonne { $column } contient des valeurs mais pas d'en-tête. Nommez-la ou supprimez la colonne.
# MT: pending native review (fr-FR)
import-refused-too-many-columns = Le fichier contient { $count } colonnes. La limite est de { $max }.
# MT: pending native review (fr-FR)
import-refused-too-many-rows = Le fichier contient plus de { $max } lignes de données. Divisez-le et importez-le en plusieurs fois.
# MT: pending native review (fr-FR)
import-refused-no-rows = Le fichier contient une ligne d'en-tête mais aucune donnée.
# MT: pending native review (fr-FR)
import-refused-timed-out = La lecture de ce fichier a pris trop de temps. Copiez la feuille dont vous avez besoin dans un nouveau fichier et importez celui-ci.
# MT: pending native review (fr-FR)
import-start-type-heading = Que souhaitez-vous importer ?
# MT: pending native review (fr-FR)
import-start-type-label = Données à importer
# MT: pending native review (fr-FR)
import-start-heading = Importer depuis un tableur
# MT: pending native review (fr-FR)
import-start-reading = Lecture du fichier
# MT: pending native review (fr-FR)
import-template-heading = Partir d'un modèle
# MT: pending native review (fr-FR)
import-template-help = Les en-têtes du modèle sont des noms de champ comme asset_tag. Conservez-les et la correspondance est automatique. Vos propres en-têtes fonctionnent aussi.
# MT: pending native review (fr-FR)
import-template-download = Télécharger le modèle
# MT: pending native review (fr-FR)
import-template-kind-label = Type
# MT: pending native review (fr-FR)
import-template-kind-none = Tous les types (colonnes de base uniquement)
# MT: pending native review (fr-FR)
import-template-kind-help = Choisissez un type pour ajouter ses colonnes d'attributs. Les nouvelles lignes dont le type est vide prennent ce type.
# MT: pending native review (fr-FR)
import-template-format-label = Format
# MT: pending native review (fr-FR)
import-template-format-csv = CSV
# MT: pending native review (fr-FR)
import-template-format-excel = Excel
# MT: pending native review (fr-FR)
import-template-format-help = Le modèle Excel ajoute des listes déroulantes et une feuille Fields qui décrit chaque colonne.
# MT: pending native review (fr-FR)
import-template-failed = Le modèle n'a pas pu être téléchargé. Veuillez réessayer.
# MT: pending native review (fr-FR)
import-drop-idle = Déposez un fichier .csv ou .xlsx ici, ou touchez pour en choisir un
# MT: pending native review (fr-FR)
import-drop-release = Relâchez pour envoyer
# MT: pending native review (fr-FR)
import-drop-hint = .csv ou .xlsx, jusqu'à 10 Mo et 5 000 lignes
# MT: pending native review (fr-FR)
import-sheet-heading = Feuille et ligne d'en-tête
# MT: pending native review (fr-FR)
import-sheet-summary = Feuille : { $sheet } · ligne d'en-tête { $row }
# MT: pending native review (fr-FR)
import-sheet-change = Modifier
# MT: pending native review (fr-FR)
import-sheet-done = Terminé
# MT: pending native review (fr-FR)
import-sheet-legend = Feuille à importer
# MT: pending native review (fr-FR)
import-sheet-rows = { $count ->
    [one] 1 ligne
   *[other] { $count } lignes
   }
# MT: pending native review (fr-FR)
import-sheet-rows-over = Plus de 5 000 lignes
# MT: pending native review (fr-FR)
import-sheet-hidden = Masquée
# MT: pending native review (fr-FR)
import-sheet-header-label = Ligne d'en-tête
# MT: pending native review (fr-FR)
import-sheet-header-help = La ligne qui porte les noms des colonnes. Les lignes au-dessus sont ignorées.
# MT: pending native review (fr-FR)
import-sheet-use-row = Utiliser la ligne { $row }
# MT: pending native review (fr-FR)
import-sheet-preview-caption = Le haut de { $sheet }, avec la ligne d'en-tête en surbrillance. Choisissez un numéro de ligne pour utiliser cette ligne à la place.
# MT: pending native review (fr-FR)
import-sheet-preview-row = Ligne
# MT: pending native review (fr-FR)
import-sheet-preview-use = Utiliser la ligne { $row } comme ligne d'en-tête
# MT: pending native review (fr-FR)
import-sheet-reading = Lecture de la feuille
# MT: pending native review (fr-FR)
import-sheet-help-heading = Comment un classeur est lu
# MT: pending native review (fr-FR)
import-sheet-help-merged = Une cellule fusionnée est importée comme sa cellule en haut à gauche. Les autres cellules qu'elle couvre sont vides.
# MT: pending native review (fr-FR)
import-sheet-help-hidden = Les lignes et colonnes masquées sont importées comme les autres.
# MT: pending native review (fr-FR)
import-sheet-help-zeros = Excel supprime les zéros en tête des nombres avant que le fichier n'arrive dans Nosdesk. Pour garder une étiquette comme 00123, mettez la colonne au format texte dans Excel.
# MT: pending native review (fr-FR)
import-sheet-help-formulas = Les formules sont importées avec la dernière valeur calculée par Excel.
# MT: pending native review (fr-FR)
import-loading-fields = Chargement des champs
# MT: pending native review (fr-FR)
import-map-caption = Correspondance des colonnes : { $count } colonnes de { $file }
# MT: pending native review (fr-FR)
import-map-col-source = Colonne source
# MT: pending native review (fr-FR)
import-map-col-target = Importée comme
# MT: pending native review (fr-FR)
import-map-samples-label = Exemples :
# MT: pending native review (fr-FR)
import-map-blank-sample = (vide)
# MT: pending native review (fr-FR)
import-map-placeholder = Choisir un champ
# MT: pending native review (fr-FR)
import-map-select-label = Importer « { $header } » comme
# MT: pending native review (fr-FR)
import-map-group-core = Principal
# MT: pending native review (fr-FR)
import-map-group-links = Liens
# MT: pending native review (fr-FR)
import-map-group-lifecycle = Cycle de vie
# MT: pending native review (fr-FR)
import-map-group-attribute = Attributs
# MT: pending native review (fr-FR)
import-map-group-attribute-kinds = Attributs : { $kinds }
# MT: pending native review (fr-FR)
import-map-group-ignore = Ne pas importer
# MT: pending native review (fr-FR)
import-map-ignore = Ne pas importer
# MT: pending native review (fr-FR)
import-map-ignore-description = Laisser la colonne hors de l'import
# MT: pending native review (fr-FR)
import-map-required = Obligatoire
# MT: pending native review (fr-FR)
import-map-required-for = Obligatoire à la création pour { $kinds }
# MT: pending native review (fr-FR)
import-map-required-on-create = Obligatoire à la création
# MT: pending native review (fr-FR)
import-map-kind-required = Obligatoire à la création, ou définissez-le pour toutes les lignes ci-dessous
# MT: pending native review (fr-FR)
import-map-mapped-from = Associé à « { $header } »
# MT: pending native review (fr-FR)
import-map-clash = Également associé à { $headers }. Choisissez-en un.
# MT: pending native review (fr-FR)
import-map-summary-mapped = { $mapped } colonnes sur { $total } associées
# MT: pending native review (fr-FR)
import-map-summary-ignored = { $count } non importées
# MT: pending native review (fr-FR)
import-map-summary-problems = { $count ->
    [one] 1 problème
   *[other] { $count } problèmes
   }
# MT: pending native review (fr-FR)
import-map-filter-label = Afficher les colonnes
# MT: pending native review (fr-FR)
import-map-filter-all = Toutes
# MT: pending native review (fr-FR)
import-map-filter-attention = À vérifier
# MT: pending native review (fr-FR)
import-map-filter-ignored = Non importées
# MT: pending native review (fr-FR)
import-map-next-problem = Problème suivant
# MT: pending native review (fr-FR)
import-map-problems-heading = { $count ->
    [one] 1 problème bloque l'import
   *[other] { $count } problèmes bloquent l'import
   }
# MT: pending native review (fr-FR)
import-map-problem-duplicate = { $count } colonnes sont associées à { $field } : { $headers }.
# MT: pending native review (fr-FR)
import-map-problem-required = Aucune colonne n'est associée à { $field }.
# MT: pending native review (fr-FR)
import-map-problem-kind = Rien n'indique le type.
# MT: pending native review (fr-FR)
import-map-warnings-heading = Certaines colonnes sont laissées de côté
# MT: pending native review (fr-FR)
import-map-warning-ignored = { $count ->
    [one] 1 colonne ne sera pas importée.
   *[other] { $count } colonnes ne seront pas importées.
   }
# MT: pending native review (fr-FR)
import-map-required-heading = Certains types exigent des attributs
# MT: pending native review (fr-FR)
import-map-warning-required-none = Les lignes { $kind } exigent { $needed }. Aucune colonne n'y { $count ->
    [one] correspond
   *[other] correspond
   }, donc les nouveaux actifs { $kind } seront signalés à l'étape Vérification.
# MT: pending native review (fr-FR)
import-map-warning-required-some = Les lignes { $kind } exigent { $needed }. Aucune colonne ne correspond à { $missing }, donc les nouveaux actifs { $kind } seront signalés à l'étape Vérification.
# MT: pending native review (fr-FR)
import-map-create-heading-assets = Les nouveaux actifs exigent { $fields }
# MT: pending native review (fr-FR)
import-map-create-heading-users = Les nouvelles personnes exigent { $fields }
# MT: pending native review (fr-FR)
import-map-create-assets = Rien ne { $count ->
    [one] l'indique
   *[other] les indique
   }, donc les lignes qui correspondent à un actif existant le mettent à jour, et les lignes des nouveaux actifs seront signalées à l'étape Vérification.
# MT: pending native review (fr-FR)
import-map-create-users = Rien ne { $count ->
    [one] l'indique
   *[other] les indique
   }, donc les lignes des membres existants les mettent à jour, et les lignes des nouvelles personnes seront signalées à l'étape Vérification.
# MT: pending native review (fr-FR)
import-map-empty-filter = Aucune colonne ne correspond à ce filtre.
# MT: pending native review (fr-FR)
import-map-change-file = Changer de fichier
# MT: pending native review (fr-FR)
import-map-change-file-title = Abandonner ce fichier ?
# MT: pending native review (fr-FR)
import-map-change-file-message = Les colonnes aux mêmes en-têtes seront de nouveau associées automatiquement.
# MT: pending native review (fr-FR)
import-map-change-file-confirm = Abandonner le fichier
# MT: pending native review (fr-FR)
import-discard = Abandonner l'import
# MT: pending native review (fr-FR)
import-discard-title = Abandonner cet import ?
# MT: pending native review (fr-FR)
import-discard-message = Le fichier envoyé et les choix faits jusqu'ici sont supprimés. Rien n'a été importé.
# MT: pending native review (fr-FR)
import-discard-confirm = Abandonner l'import
# MT: pending native review (fr-FR)
import-map-detect-users = Ce fichier contient les colonnes { $headers } et aucune étiquette ni numéro de série. Vous importez des utilisateurs ?
# MT: pending native review (fr-FR)
import-map-detect-assets = Ce fichier contient les colonnes { $headers }. Vous importez des actifs ?
# MT: pending native review (fr-FR)
import-map-switch-users = Passer aux utilisateurs
# MT: pending native review (fr-FR)
import-map-switch-assets = Passer aux actifs
# MT: pending native review (fr-FR)
import-map-switch-users-help = Les colonnes sont de nouveau associées pour les utilisateurs.
# MT: pending native review (fr-FR)
import-map-switch-assets-help = Les colonnes sont de nouveau associées pour les actifs.
# MT: pending native review (fr-FR)
import-map-check = { $count ->
    [one] Vérifier 1 ligne
   *[other] Vérifier { $count } lignes
   }
# MT: pending native review (fr-FR)
import-map-checking = Vérification des lignes
# MT: pending native review (fr-FR)
import-map-pill-guessed = Deviné
# MT: pending native review (fr-FR)
import-map-pill-saved = Correspondance enregistrée
# MT: pending native review (fr-FR)
import-map-saved-you = De votre import du { $date }
# MT: pending native review (fr-FR)
import-map-saved-from = De l'import de { $name } du { $date }
# MT: pending native review (fr-FR)
import-map-saved-unknown = D'un import précédent du { $date }
# MT: pending native review (fr-FR)
import-map-collapsed-you = { $count ->
    [one] 1 colonne associée d'après votre import du { $date }
   *[other] Les { $count } colonnes associées d'après votre import du { $date }
   }
# MT: pending native review (fr-FR)
import-map-collapsed-from = { $count ->
    [one] 1 colonne associée d'après l'import de { $name } du { $date }
   *[other] Les { $count } colonnes associées d'après l'import de { $name } du { $date }
   }
# MT: pending native review (fr-FR)
import-map-collapsed-unknown = { $count ->
    [one] 1 colonne associée d'après un import précédent du { $date }
   *[other] Les { $count } colonnes associées d'après un import précédent du { $date }
   }
# MT: pending native review (fr-FR)
import-map-collapsed-names = { $count ->
    [one] 1 colonne correspond à un nom de champ
   *[other] Les { $count } colonnes correspondent à des noms de champ
   }
# MT: pending native review (fr-FR)
import-map-show-columns = Afficher les colonnes
# MT: pending native review (fr-FR)
import-map-change = Modifier
# MT: pending native review (fr-FR)
import-map-problem-dates = Ces dates commencent-elles par le jour ou par le mois ? Chaque exemple peut se lire des deux façons.
# MT: pending native review (fr-FR)
import-map-summary-match-assets = { $key ->
    [serial_number] Rapprochement par numéro de série
   *[other] Rapprochement par étiquette d'actif
   }
# MT: pending native review (fr-FR)
import-map-summary-match-users = Rapprochement par e-mail
# MT: pending native review (fr-FR)
import-map-summary-match-tickets = Chaque ligne crée un ticket
# MT: pending native review (fr-FR)
import-map-summary-dates = { $order ->
    [dmy] Dates jour en premier
    [mdy] Dates mois en premier
   *[other] Dates année en premier
   }
# MT: pending native review (fr-FR)
import-map-summary-decimal = { $mark ->
    [comma] Décimales avec virgule
   *[other] Décimales avec point
   }
# MT: pending native review (fr-FR)
import-map-blocked = { $count ->
    [one] Corrigez 1 problème pour continuer
   *[other] Corrigez { $count } problèmes pour continuer
   }
# MT: pending native review (fr-FR)
import-options-heading = Options d'import
# MT: pending native review (fr-FR)
import-options-match-label = { $type ->
    [users] Retrouver les utilisateurs existants par
    [tickets] Tickets existants
    [sites] Retrouver le site de chaque ligne par
    [asset_records] Retrouver l'actif de chaque ligne par
   *[other] Retrouver les actifs existants par
   }
# MT: pending native review (fr-FR)
import-options-match-asset-tag = Étiquette d'actif
# MT: pending native review (fr-FR)
import-options-match-serial = Numéro de série
# MT: pending native review (fr-FR)
import-options-match-asset-tag-help = Les lignes dont l'étiquette existe mettent à jour cet actif.
# MT: pending native review (fr-FR)
import-options-match-serial-help = Les lignes dont le numéro de série existe mettent à jour cet actif.
# MT: pending native review (fr-FR)
import-options-match-users = Les lignes sont rapprochées des personnes existantes par adresse e-mail.
# MT: pending native review (fr-FR)
import-options-match-tickets = Chaque ligne crée un nouveau ticket.
# MT: pending native review (fr-FR)
import-options-date-label = Dates dans le fichier
# MT: pending native review (fr-FR)
import-options-date-iso = ISO 2026-03-14
# MT: pending native review (fr-FR)
import-options-date-dmy = Jour en premier 14/03/2026
# MT: pending native review (fr-FR)
import-options-date-mdy = Mois en premier 03/14/2026
# MT: pending native review (fr-FR)
import-options-decimal-label = Séparateur décimal
# MT: pending native review (fr-FR)
import-options-decimal-dot = Point (12.5)
# MT: pending native review (fr-FR)
import-options-decimal-comma = Virgule (12,5)
# MT: pending native review (fr-FR)
import-options-mode-label = Lignes à importer
# MT: pending native review (fr-FR)
import-options-mode-create-update = Créer et mettre à jour
# MT: pending native review (fr-FR)
import-options-mode-create-only = Créer uniquement
# MT: pending native review (fr-FR)
import-options-mode-update-only = Mettre à jour uniquement
# MT: pending native review (fr-FR)
import-options-mode-create-update-help = Les lignes qui correspondent à un actif le mettent à jour. Les autres en créent un.
# MT: pending native review (fr-FR)
import-options-mode-create-only-help = Les lignes dont l'actif existe déjà sont ignorées. Les autres en créent un.
# MT: pending native review (fr-FR)
import-options-mode-update-only-help = Les lignes qui correspondent à un actif le mettent à jour. Les autres sont ignorées comme introuvables.
# MT: pending native review (fr-FR)
import-options-date-fact = { $order ->
    [dmy] jour en premier (14/03/2024)
    [mdy] mois en premier (03/14/2024)
   *[other] année en premier (2024-03-14)
   }
# MT: pending native review (fr-FR)
import-options-decimal-fact = { $mark ->
    [comma] virgule (12,5)
   *[other] point (12.5)
   }
# MT: pending native review (fr-FR)
import-constants-heading = Définir pour toutes les lignes
# MT: pending native review (fr-FR)
import-constants-help = Remplit un champ absent du fichier, sur les nouvelles lignes. N'est pas mémorisé pour le prochain import.
# MT: pending native review (fr-FR)
import-constants-add = Ajouter une valeur pour toutes les lignes
# MT: pending native review (fr-FR)
import-constants-field-label = Champ
# MT: pending native review (fr-FR)
import-constants-field-placeholder = Choisir un champ
# MT: pending native review (fr-FR)
import-constants-pick-field = Choisissez d'abord un champ.
# MT: pending native review (fr-FR)
import-constants-value-label = Valeur
# MT: pending native review (fr-FR)
import-constants-value-placeholder = Choisir une valeur
# MT: pending native review (fr-FR)
import-constants-apply-assets = Appliquer aussi aux actifs existants
# MT: pending native review (fr-FR)
import-constants-remove = Retirer
# MT: pending native review (fr-FR)
import-constants-guessed-role = Le rôle le plus sûr, prérempli.
# MT: pending native review (fr-FR)
import-constants-yes = Oui
# MT: pending native review (fr-FR)
import-constants-no = Non
# MT: pending native review (fr-FR)
import-constants-kind-label = Type pour toutes les lignes
# MT: pending native review (fr-FR)
import-constants-kind-placeholder = Choisir un type
# MT: pending native review (fr-FR)
# MT: pending native review (fr-FR)
import-values-load-failed = Les valeurs du fichier n'ont pas pu être lues. Revenez aux colonnes et vérifiez à nouveau.
# MT: pending native review (fr-FR)
import-values-loading = Lecture des valeurs du fichier
# MT: pending native review (fr-FR)
import-values-card-title = { $header } → { $field }
# MT: pending native review (fr-FR)
import-values-card-title-kind = { $header } → { $field } ({ $kind })
# MT: pending native review (fr-FR)
import-values-group-or = Ou
# MT: pending native review (fr-FR)
import-values-replace = Remplacer par
# MT: pending native review (fr-FR)
import-values-leave-as-is = Laisser tel quel
# MT: pending native review (fr-FR)
import-values-leave-as-is-help = Les biens existants gardent leur type. Les nouvelles lignes sans type sont ignorées.
# MT: pending native review (fr-FR)
import-values-status-leave-help = Les biens existants gardent leur statut. Les nouveaux sont créés en service.
# MT: pending native review (fr-FR)
import-values-status-after-import = Défini par une mise au rebut ou un prêt après l'import
# MT: pending native review (fr-FR)
import-values-leave-blank = Laisser vide
# MT: pending native review (fr-FR)
import-values-keep-text = Conserver comme texte
# MT: pending native review (fr-FR)
import-values-leave-off = Ne pas ajouter
# MT: pending native review (fr-FR)
import-values-skip = Ignorer ces lignes
# MT: pending native review (fr-FR)
import-values-close-to = proche de « { $label } »
# MT: pending native review (fr-FR)
import-values-consequence-skipped = seraient ignorées
# MT: pending native review (fr-FR)
import-values-consequence-blank = laissé vide
# MT: pending native review (fr-FR)
import-values-consequence-as-is = laissé tel quel
# MT: pending native review (fr-FR)
import-values-consequence-text = conservé comme texte
# MT: pending native review (fr-FR)
import-values-consequence-off = non ajouté
# MT: pending native review (fr-FR)
import-values-blank = (vide)
# MT: pending native review (fr-FR)
import-values-filter-no-match = Sans correspondance { $count }
# MT: pending native review (fr-FR)
import-values-filter-guessed = Devinées { $count }
# MT: pending native review (fr-FR)
import-values-filter-all = Toutes
# MT: pending native review (fr-FR)
import-values-filter-label = Filtrer les valeurs
# MT: pending native review (fr-FR)
import-values-bulk-skip = Ignorer les { $count }
# MT: pending native review (fr-FR)
import-values-bulk-blank = Laisser les { $count } vides
# MT: pending native review (fr-FR)
import-values-bulk-as-is = Laisser les { $count } tels quels
# MT: pending native review (fr-FR)
import-values-scale = { $total } valeurs distinctes. Les correspondances exactes sont liées. Choisissez ce qu'il advient des { $rest } autres.
# MT: pending native review (fr-FR)
import-values-scale-label = Ce qu'il advient des autres valeurs
# MT: pending native review (fr-FR)
import-values-scale-download = Télécharger ces valeurs
# MT: pending native review (fr-FR)
import-values-col-value = Valeur dans le fichier
# MT: pending native review (fr-FR)
import-values-col-rows = Lignes
# MT: pending native review (fr-FR)
import-values-col-becomes = Devient
# MT: pending native review (fr-FR)
import-values-col-status = Correspondance et résultat
# MT: pending native review (fr-FR)
import-values-all-matched = { $headers } : toutes les valeurs correspondent.
# MT: pending native review (fr-FR)
import-values-strip-checked = { $count ->
    [one] { $count } ligne vérifiée
   *[other] { $count } lignes vérifiées
}
# MT: pending native review (fr-FR)
import-values-strip-columns = { $count ->
    [one] { $count } colonne attend une réponse
   *[other] { $count } colonnes attendent des réponses
}
# MT: pending native review (fr-FR)
import-values-strip-skipped = { $count ->
    [one] { $count } ligne serait ignorée en l'état
   *[other] { $count } lignes seraient ignorées en l'état
}
# MT: pending native review (fr-FR)
import-values-strip-none-skipped = Aucune ligne ne serait ignorée
# MT: pending native review (fr-FR)
import-values-picker-label = Ce que devient « { $value } »
# MT: pending native review (fr-FR)
import-values-replace-date = Une date, AAAA-MM-JJ
# MT: pending native review (fr-FR)
import-values-replace-number = Un nombre
# MT: pending native review (fr-FR)
import-values-replace-label = Ce qui remplace « { $value } »
# MT: pending native review (fr-FR)
import-values-replace-needed = Saisissez la valeur de remplacement.
# MT: pending native review (fr-FR)
import-values-replace-missing = { $count ->
    [one] { $count } valeur attend son remplacement
   *[other] { $count } valeurs attendent leur remplacement
}
# MT: pending native review (fr-FR)
import-values-pill-no-match = Sans correspondance
# MT: pending native review (fr-FR)
import-values-row-count = { $count ->
    [one] { $count } ligne
   *[other] { $count } lignes
}
# MT: pending native review (fr-FR)
import-values-empty-filter = Aucune valeur ne correspond à ce filtre.
# MT: pending native review (fr-FR)
import-values-show-more = Afficher { $count } de plus
# MT: pending native review (fr-FR)
import-values-matched = { $count ->
    [one] { $count } valeur correspond
   *[other] { $count } valeurs correspondent
}
# MT: pending native review (fr-FR)
import-values-show = Afficher
# MT: pending native review (fr-FR)
import-values-hide = Masquer
# MT: pending native review (fr-FR)
import-values-back = Retour aux colonnes
# MT: pending native review (fr-FR)
import-values-check-again = Vérifier à nouveau
# MT: pending native review (fr-FR)
import-values-create = Créer « { $value } »
# MT: pending native review (fr-FR)
import-values-create-anyway = Créer « { $value } » quand même
# MT: pending native review (fr-FR)
import-values-create-under = Créer « { $value } » sous { $manufacturer }
# MT: pending native review (fr-FR)
import-values-needs-maker = Fabricant requis
# MT: pending native review (fr-FR)
import-values-leave-unassigned = Laisser non attribué
# MT: pending native review (fr-FR)
import-values-consequence-unassigned = laissé non attribué
# MT: pending native review (fr-FR)
import-values-consequence-created = sera créé
# MT: pending native review (fr-FR)
import-values-ambiguous = Correspond à plusieurs entrées : { $labels }. Choisissez-en une.
# MT: pending native review (fr-FR)
import-values-both-new = Les deux seraient créés. Choisissez une orthographe.
# MT: pending native review (fr-FR)
import-values-recomputed = Recalculé d'après vos réponses pour { $header }
# MT: pending native review (fr-FR)
import-values-preview-failed = Impossible de mettre à jour les modèles selon vos réponses pour { $header }. Ils ne sont peut-être pas à jour.
# MT: pending native review (fr-FR)
import-values-preview-retry = Réessayer
# MT: pending native review (fr-FR)
import-values-under = sous { $manufacturer }
# MT: pending native review (fr-FR)
import-values-bulk-keep-text = Conserver les { $count } comme texte
# MT: pending native review (fr-FR)
import-values-bulk-create-models = Créer ces { $count } modèles
# MT: pending native review (fr-FR)
import-values-bulk-create-manufacturers = Créer ces { $count } fabricants
# MT: pending native review (fr-FR)
import-values-bulk-create-groups = Créer ces { $count } groupes
# MT: pending native review (fr-FR)
import-values-bulk-off = Ne pas ajouter les { $count }
# MT: pending native review (fr-FR)
import-values-bulk-unassigned = Laisser les { $count } non attribués
# MT: pending native review (fr-FR)
import-values-scale-create = Tout créer
# MT: pending native review (fr-FR)
import-values-footer = Les réponses sont enregistrées quand vous appuyez sur Importer et utilisées lors du prochain import { $noun }.
# MT: pending native review (fr-FR)
import-values-footer-link = Correspondances enregistrées
# MT: pending native review (fr-FR)
import-matches-noun = { $type ->
    [users] d'utilisateurs
    [tickets] de tickets
    [sites] de sites
    [asset_records] d'historique des interventions
   *[assets] de ressources
}
# MT: pending native review (fr-FR)
import-matches-nouns = { $type ->
    [users] les utilisateurs
    [tickets] les tickets
    [documentation] la documentation
    [sites] les sites
    [asset_records] l'historique des interventions
   *[assets] les ressources
}
# MT: pending native review (fr-FR)
import-matches-title = Correspondances enregistrées
# MT: pending native review (fr-FR)
import-matches-subtitle = Ce que devient une orthographe de votre fichier dans l'espace de travail. Enregistrée la première fois que quelqu'un répond à l'étape Valeurs, puis utilisée à chaque import suivant du même type jusqu'à sa suppression.
# MT: pending native review (fr-FR)
import-matches-back-hub = Retour à l'import de données
# MT: pending native review (fr-FR)
import-matches-back-values = Retour à l'étape Valeurs
# MT: pending native review (fr-FR)
import-matches-type-label = Type d'import
# MT: pending native review (fr-FR)
import-matches-type-option = { $type ->
    [users] Utilisateurs
    [tickets] Tickets
    [sites] Sites
    [asset_records] Historique des interventions
   *[assets] Ressources
} · { $count }
# MT: pending native review (fr-FR)
import-matches-values-title = Valeurs · { $count }
# MT: pending native review (fr-FR)
import-matches-col-file = Dans votre fichier
# MT: pending native review (fr-FR)
import-matches-col-workspace = Dans l'espace de travail
# MT: pending native review (fr-FR)
import-matches-col-saved-by = Enregistrée par
# MT: pending native review (fr-FR)
import-matches-becomes = devient
# MT: pending native review (fr-FR)
import-matches-actions = Actions
# MT: pending native review (fr-FR)
import-matches-created = créée
# MT: pending native review (fr-FR)
import-matches-kept-as-text = Conservée en texte
# MT: pending native review (fr-FR)
import-matches-left-as-is = Laissée telle quelle
# MT: pending native review (fr-FR)
import-matches-left-off = Laissée de côté
# MT: pending native review (fr-FR)
import-matches-left-unassigned = Laissée non attribuée
# MT: pending native review (fr-FR)
import-matches-left-blank = Laissée vide
# MT: pending native review (fr-FR)
import-matches-no-manufacturer = Sans fabricant
# MT: pending native review (fr-FR)
import-matches-saved-by = { $name }, { $date }
# MT: pending native review (fr-FR)
import-matches-former-member = Un ancien membre
# MT: pending native review (fr-FR)
import-matches-open-import = Ouvrir cet import
# MT: pending native review (fr-FR)
import-matches-delete = Supprimer
# MT: pending native review (fr-FR)
import-matches-delete-hint = Le prochain import redemandera cette valeur
# MT: pending native review (fr-FR)
import-matches-search = Rechercher des valeurs et des champs
# MT: pending native review (fr-FR)
import-matches-search-label = Rechercher les correspondances enregistrées
# MT: pending native review (fr-FR)
import-matches-count = { $count } enregistrées
# MT: pending native review (fr-FR)
import-matches-count-filtered = { $shown } sur { $total } affichées
# MT: pending native review (fr-FR)
import-matches-section-filtered = { $shown } sur { $total }
# MT: pending native review (fr-FR)
import-matches-no-results = Aucune correspondance enregistrée ne contient cela.
# MT: pending native review (fr-FR)
import-matches-delete-all = { $count ->
    [one] Supprimer la correspondance enregistrée pour { $nouns }
   *[other] Supprimer les { $count } correspondances enregistrées pour { $nouns }
}
# MT: pending native review (fr-FR)
import-matches-delete-all-hint = Le prochain import { $noun } redemandera chaque valeur.
# MT: pending native review (fr-FR)
import-matches-delete-all-title = { $count ->
    [one] Supprimer la correspondance enregistrée pour { $nouns } ?
   *[other] Supprimer les { $count } correspondances enregistrées pour { $nouns } ?
}
# MT: pending native review (fr-FR)
import-matches-delete-all-body = Le prochain import { $noun } redemandera chaque valeur. La correspondance des colonnes de votre dernier import est conservée ; la carte Colonnes ci-dessous l'affiche, et l'étape Colonnes du prochain import la remplace.
# MT: pending native review (fr-FR)
import-matches-delete-all-confirm = Tout supprimer
# MT: pending native review (fr-FR)
import-matches-deleted-all = Supprimé. Le prochain import { $noun } redemandera chaque valeur.
# MT: pending native review (fr-FR)
import-matches-deleted-one = Supprimé. Le prochain import { $noun } redemandera « { $value } ».
# MT: pending native review (fr-FR)
import-matches-delete-failed = Suppression impossible. Réessayez.
# MT: pending native review (fr-FR)
import-matches-empty = Rien d'enregistré pour l'instant. Quand un import demande ce que signifie une valeur ou une colonne de votre fichier, la réponse est enregistrée ici et utilisée lors du prochain import.
# MT: pending native review (fr-FR)
import-matches-load-failed = Les correspondances enregistrées n'ont pas pu être chargées.
# MT: pending native review (fr-FR)
import-matches-retry = Réessayer
# MT: pending native review (fr-FR)
import-matches-columns-title = Colonnes · { $count }
# MT: pending native review (fr-FR)
import-matches-columns-title-empty = Colonnes
# MT: pending native review (fr-FR)
import-matches-columns-from = { $count } colonnes de { $who } : { $mapped ->
    [one] 1 va vers un champ.
   *[other] { $mapped } vont vers un champ.
}
# MT: pending native review (fr-FR)
import-matches-columns-off = { $count } non importées ({ $list }).
# MT: pending native review (fr-FR)
import-matches-columns-replaces = L'étape Colonnes de votre prochain import { $noun } remplace ceci.
# MT: pending native review (fr-FR)
import-matches-columns-empty = Aucun import { $noun } n'a encore été vérifié. Le plus récent définit comment ses en-têtes de colonnes seront reconnus la prochaine fois.
# MT: pending native review (fr-FR)
import-matches-who = l'import de { $name } du { $date }
# MT: pending native review (fr-FR)
import-matches-who-unknown = un import précédent du { $date }
# MT: pending native review (fr-FR)
import-matches-no-field = Aucun champ
# MT: pending native review (fr-FR)
import-matches-show-columns = Afficher les colonnes
# MT: pending native review (fr-FR)
import-matches-hide-columns = Masquer les colonnes
# MT: pending native review (fr-FR)
import-matches-manage = Gérer
# MT: pending native review (fr-FR)
import-matches-hub-more = et { $count } de plus
# MT: pending native review (fr-FR)
import-matches-hub-line = { $values ->
    [one] 1 valeur
   *[other] { $values } valeurs
} et { $columns ->
    [one] 1 colonne
   *[other] { $columns } colonnes
} pour { $nouns }, la plus récente de { $who }.
# MT: pending native review (fr-FR)
import-matches-hub-line-values = { $values ->
    [one] 1 valeur
   *[other] { $values } valeurs
} pour { $nouns }.
# MT: pending native review (fr-FR)
import-review-values-matched = Toutes les valeurs correspondent automatiquement
# MT: pending native review (fr-FR)
import-review-values-see = Les voir
import-review-checked = { $count ->
    [one] 1 ligne vérifiée.
   *[other] { $count } lignes vérifiées.
   }
# MT: pending native review (fr-FR)
import-review-created = { $count } nouvelles
# MT: pending native review (fr-FR)
import-review-updated = { $count } mises à jour
# MT: pending native review (fr-FR)
import-review-will-import = { $count } seront importées : { $parts }.
# MT: pending native review (fr-FR)
import-review-nothing = Rien ne sera importé.
# MT: pending native review (fr-FR)
import-review-skipped = { $count } ignorées.
# MT: pending native review (fr-FR)
import-review-top-problems = Problèmes principaux
# MT: pending native review (fr-FR)
import-review-problem-rows = { $count ->
    [one] 1 ligne
   *[other] { $count } lignes
   }
# MT: pending native review (fr-FR)
import-review-whole-row = Ligne entière
# MT: pending native review (fr-FR)
import-review-col-row = Ligne
# MT: pending native review (fr-FR)
import-review-unchanged = { $count } inchangées.
# MT: pending native review (fr-FR)
import-review-tile-unchanged = Inchangées
# MT: pending native review (fr-FR)
import-review-notice-no-key = { $count ->
    [one] 1 ligne n'a ni étiquette d'actif ni numéro de série. Importer ce fichier à nouveau la créerait une seconde fois.
   *[other] { $count } lignes n'ont ni étiquette d'actif ni numéro de série. Importer ce fichier à nouveau les créerait une seconde fois.
   }
# MT: pending native review (fr-FR)
import-review-notice-restore-changed-since = { $count ->
    [one] 1 valeur a changé depuis cette importation. Elle reste telle quelle.
   *[other] { $count } valeurs ont changé depuis cette importation. Elles restent telles quelles.
   }
# MT: pending native review (fr-FR)
import-review-notice-location-snapped = { $count ->
    [one] 1 emplacement correspond à une orthographe existante.
   *[other] { $count } emplacements correspondent à une orthographe existante.
   }
# MT: pending native review (fr-FR)
import-review-rows-heading = Lignes
# MT: pending native review (fr-FR)
import-review-download-report = Télécharger le rapport d'erreurs (.csv)
# MT: pending native review (fr-FR)
import-review-filter-label = Afficher les lignes
# MT: pending native review (fr-FR)
import-review-filter-all = Toutes ({ $count })
# MT: pending native review (fr-FR)
import-review-filter-skipped = Ignorées ({ $count })
# MT: pending native review (fr-FR)
import-review-filter-create = Nouvelles ({ $count })
# MT: pending native review (fr-FR)
import-review-filter-update = Mises à jour ({ $count })
# MT: pending native review (fr-FR)
import-review-filter-unchanged = Inchangées ({ $count })
# MT: pending native review (fr-FR)
import-review-col-name = Nom
# MT: pending native review (fr-FR)
import-review-outcome-create = Nouvelle
# MT: pending native review (fr-FR)
import-review-outcome-update = Mise à jour
# MT: pending native review (fr-FR)
import-review-outcome-unchanged = Inchangée
# MT: pending native review (fr-FR)
import-review-outcome-skipped = Ignorée
# MT: pending native review (fr-FR)
import-review-rows-range = Lignes { $from } à { $to } sur { $total }
# MT: pending native review (fr-FR)
import-review-rows-previous = Précédent
# MT: pending native review (fr-FR)
import-review-rows-next = Suivant
# MT: pending native review (fr-FR)
import-review-rows-loading = Chargement des lignes
# MT: pending native review (fr-FR)
import-review-rows-none = Aucune ligne à afficher.
# MT: pending native review (fr-FR)
import-error-report-failed = Le rapport d'erreurs n'a pas pu être téléchargé. Veuillez réessayer.
# MT: pending native review (fr-FR)
import-review-back = Retour à Associer les colonnes
# MT: pending native review (fr-FR)
import-review-skip-reason = { $count } seront ignorées et listées dans le rapport d'erreurs.
# MT: pending native review (fr-FR)
import-review-nothing-to-import = Rien à importer
# MT: pending native review (fr-FR)
import-review-import = { $count ->
    [one] Importer 1 ligne
   *[other] Importer { $count } lignes
   }
# MT: pending native review (fr-FR)
import-review-importing = Import en cours
# MT: pending native review (fr-FR)
import-review-confirm-title = { $count ->
    [one] Importer 1 ligne ?
   *[other] Importer { $count } lignes ?
   }
# MT: pending native review (fr-FR)
import-review-confirm-skipped = { $count ->
    [one] 1 ligne en erreur sera ignorée.
   *[other] { $count } lignes en erreur seront ignorées.
   }
# MT: pending native review (fr-FR)
import-review-tile-new = Nouvelles
# MT: pending native review (fr-FR)
import-review-tile-updated = Mises à jour
# MT: pending native review (fr-FR)
import-review-tile-skipped = Ignorées
# MT: pending native review (fr-FR)
import-review-col-outcome = Résultat
# MT: pending native review (fr-FR)
import-review-col-detail = Détail
# MT: pending native review (fr-FR)
import-review-col-tag = Étiquette
# MT: pending native review (fr-FR)
import-review-col-serial = Numéro de série
# MT: pending native review (fr-FR)
import-review-col-email = E-mail
# MT: pending native review (fr-FR)
import-review-row-number = Ligne { $row }
# MT: pending native review (fr-FR)
import-review-fix-values = Corriger dans Valeurs
# MT: pending native review (fr-FR)
import-review-fix-map = Corriger dans Associer les colonnes
# MT: pending native review (fr-FR)
import-review-download-rows = Télécharger ces lignes
# MT: pending native review (fr-FR)
import-review-ni-title = Non importé depuis ce fichier
# MT: pending native review (fr-FR)
import-review-ni-title-count = { $count ->
    [one] Non importé depuis ce fichier (1 colonne)
   *[other] Non importé depuis ce fichier ({ $count } colonnes)
   }
# MT: pending native review (fr-FR)
import-review-ni-none = Tout le contenu du fichier trouve sa place.
# MT: pending native review (fr-FR)
import-review-ni-unmapped = { $count ->
    [one] 1 colonne sans champ choisi
   *[other] { $count } colonnes sans champ choisi
   }
# MT: pending native review (fr-FR)
import-review-ni-ignored = { $count ->
    [one] 1 valeur · Ne pas importer
   *[other] { $count } valeurs · Ne pas importer
   }
# MT: pending native review (fr-FR)
import-review-ni-attribute-rows = { $count ->
    [one] 1 valeur sur des lignes { $kind }
   *[other] { $count } valeurs sur des lignes { $kind }
   }
# MT: pending native review (fr-FR)
import-review-ni-attribute-reason = les actifs { $kind } n'ont pas de { $header }, laissé de côté
# MT: pending native review (fr-FR)
import-review-ni-group-rows = { $count ->
    [one] '{ $value }' sur 1 ligne
   *[other] '{ $value }' sur { $count } lignes
   }
# MT: pending native review (fr-FR)
import-review-ni-group-reason = groupe inconnu, laissé de côté
# MT: pending native review (fr-FR)
import-review-ni-person-rows = { $values ->
    [one] 1 e-mail
   *[other] { $values } e-mails
   } sur { $count ->
    [one] 1 ligne
   *[other] { $count } lignes
   }
# MT: pending native review (fr-FR)
import-review-ni-person-reason = { $values ->
    [one] pas membre, laissé sans utilisateur
   *[other] pas membres, laissés sans utilisateur
   }
# MT: pending native review (fr-FR)
import-review-new-title = Nouveau dans votre espace de travail
# MT: pending native review (fr-FR)
import-review-new-manufacturers = Fabricants ({ $count })
# MT: pending native review (fr-FR)
import-review-new-models = Modèles ({ $count })
# MT: pending native review (fr-FR)
import-review-new-groups = Groupes ({ $count })
# MT: pending native review (fr-FR)
import-review-new-not-right = Ce n’est pas correct ?
# MT: pending native review (fr-FR)
import-review-new-change = Modifiez les réponses dans Valeurs
# MT: pending native review (fr-FR)
import-review-changes-title = Ce qui change
# MT: pending native review (fr-FR)
import-review-changes-records = { $type ->
    [users] { $count ->
        [one] 1 utilisateur
       *[other] { $count } utilisateurs
       }
    [tickets] { $count ->
        [one] 1 ticket
       *[other] { $count } tickets
       }
    [sites] { $count ->
        [one] 1 lieu
       *[other] { $count } lieux
       }
    [asset_records] { $count ->
        [one] 1 intervention
       *[other] { $count } interventions
       }
   *[other] { $count ->
        [one] 1 actif
       *[other] { $count } actifs
       }
   }
# MT: pending native review (fr-FR)
import-review-changes-constant = défini pour chaque ligne
# MT: pending native review (fr-FR)
import-review-changes-others = { $count ->
    [one] (et 1 autre modification)
   *[other] (et { $count } autres modifications)
   }
# MT: pending native review (fr-FR)
import-review-changes-new = Nouveaux
# MT: pending native review (fr-FR)
import-review-changes-blanks = Une cellule vide ne modifie jamais une valeur existante. Les colonnes réglées sur Ne pas importer ne sont pas touchées.
# MT: pending native review (fr-FR)
import-review-empty-skipped = Aucune ligne ignorée. Toutes les lignes sont valides.
# MT: pending native review (fr-FR)
import-review-empty-new = { $type ->
    [users] Aucun nouvel utilisateur. Chaque ligne correspond à un utilisateur existant.
    [tickets] Aucun nouveau ticket.
    [sites] Aucun nouveau site ni emplacement.
    [asset_records] Aucune nouvelle intervention.
   *[other] Aucun nouvel actif. Chaque ligne correspond à un actif existant.
   }
# MT: pending native review (fr-FR)
import-review-empty-updated = Aucune mise à jour. Chaque ligne correspondante est inchangée.
# MT: pending native review (fr-FR)
import-review-detail-changes = Modifications :
# MT: pending native review (fr-FR)
import-review-detail-none = Aucune modification
# MT: pending native review (fr-FR)
import-review-detail-skipped = Ignorée :
# MT: pending native review (fr-FR)
import-review-detail-left-out = { $fields } laissé de côté
# MT: pending native review (fr-FR)
import-review-blank = vide
# MT: pending native review (fr-FR)
import-review-keyboard = Clavier
# MT: pending native review (fr-FR)
import-review-keyboard-help = j et k déplacent la ligne en surbrillance. Les flèches gauche et droite changent le filtre. Entrée sur un problème principal lance sa correction.
# MT: pending native review (fr-FR)
import-review-confirm-both = { $type ->
    [users] { $created ->
        [one] 1 personne sera ajoutée et { $updated } mises à jour.
       *[other] { $created } personnes seront ajoutées et { $updated } mises à jour.
       }
    [sites] { $created ->
        [one] 1 lieu sera créé et { $updated } mis à jour.
       *[other] { $created } lieux seront créés et { $updated } mis à jour.
       }
    [asset_records] { $created ->
        [one] 1 intervention sera créée et { $updated } mises à jour.
       *[other] { $created } interventions seront créées et { $updated } mises à jour.
       }
   *[other] { $created ->
        [one] 1 actif sera créé et { $updated } mis à jour.
       *[other] { $created } actifs seront créés et { $updated } mis à jour.
       }
   }
# MT: pending native review (fr-FR)
import-review-confirm-created = { $type ->
    [users] { $count ->
        [one] 1 personne sera ajoutée.
       *[other] { $count } personnes seront ajoutées.
       }
    [tickets] { $count ->
        [one] 1 ticket sera créé.
       *[other] { $count } tickets seront créés.
       }
    [sites] { $count ->
        [one] 1 lieu sera créé.
       *[other] { $count } lieux seront créés.
       }
    [asset_records] { $count ->
        [one] 1 intervention sera créée.
       *[other] { $count } interventions seront créées.
       }
   *[other] { $count ->
        [one] 1 actif sera créé.
       *[other] { $count } actifs seront créés.
       }
   }
# MT: pending native review (fr-FR)
import-review-confirm-updated = { $type ->
    [users] { $count ->
        [one] 1 personne sera mise à jour.
       *[other] { $count } personnes seront mises à jour.
       }
    [sites] { $count ->
        [one] 1 lieu sera mis à jour.
       *[other] { $count } lieux seront mis à jour.
       }
    [asset_records] { $count ->
        [one] 1 intervention sera mise à jour.
       *[other] { $count } interventions seront mises à jour.
       }
   *[other] { $count ->
        [one] 1 actif sera mis à jour.
       *[other] { $count } actifs seront mis à jour.
       }
   }
# MT: pending native review (fr-FR)
import-review-confirm-unchanged = { $type ->
    [users] { $count ->
        [one] 1 ligne correspond à un utilisateur existant et reste inchangée.
       *[other] { $count } lignes correspondent à des utilisateurs existants et restent inchangées.
       }
    [sites] { $count ->
        [one] 1 ligne correspond à un lieu existant et reste inchangée.
       *[other] { $count } lignes correspondent à des lieux existants et restent inchangées.
       }
    [asset_records] { $count ->
        [one] 1 ligne correspond à une intervention déjà enregistrée et reste inchangée.
       *[other] { $count } lignes correspondent à des interventions déjà enregistrées et restent inchangées.
       }
   *[other] { $count ->
        [one] 1 ligne correspond à un actif existant et reste inchangée.
       *[other] { $count } lignes correspondent à des actifs existants et restent inchangées.
       }
   }
# MT: pending native review (fr-FR)
import-review-count-manufacturers = { $count ->
    [one] 1 fabricant
   *[other] { $count } fabricants
   }
# MT: pending native review (fr-FR)
import-review-count-models = { $count ->
    [one] 1 modèle
   *[other] { $count } modèles
   }
# MT: pending native review (fr-FR)
import-review-count-groups = { $count ->
    [one] 1 groupe
   *[other] { $count } groupes
   }
# MT: pending native review (fr-FR)
import-review-confirm-catalog = Seront créés : { $list }.
# MT: pending native review (fr-FR)
import-review-confirm-columns = { $count ->
    [one] 1 colonne du fichier ne sera pas importée.
   *[other] { $count } colonnes du fichier ne seront pas importées.
   }
# MT: pending native review (fr-FR)
import-review-plan-changed-more = { $count ->
    [one] Quelque chose a changé depuis la vérification : 1 ligne de plus serait ignorée. Vérifiez le nouveau plan.
   *[other] Quelque chose a changé depuis la vérification : { $count } lignes de plus seraient ignorées. Vérifiez le nouveau plan.
   }
# MT: pending native review (fr-FR)
import-review-plan-changed-fewer = { $count ->
    [one] Quelque chose a changé depuis la vérification : 1 ligne de moins serait ignorée. Vérifiez le nouveau plan.
   *[other] Quelque chose a changé depuis la vérification : { $count } lignes de moins seraient ignorées. Vérifiez le nouveau plan.
   }
# MT: pending native review (fr-FR)
import-done-heading = Import terminé
# MT: pending native review (fr-FR)
import-done-headline = { $count ->
    [one] 1 ligne importée : { $parts }.
   *[other] { $count } lignes importées : { $parts }.
   }
# MT: pending native review (fr-FR)
import-done-created = { $type ->
    [users] { $count ->
        [one] 1 personne ajoutée
       *[other] { $count } personnes ajoutées
       }
    [tickets] { $count ->
        [one] 1 ticket créé
       *[other] { $count } tickets créés
       }
    [sites] { $count ->
        [one] 1 lieu créé
       *[other] { $count } lieux créés
       }
    [asset_records] { $count ->
        [one] 1 intervention créée
       *[other] { $count } interventions créées
       }
   *[other] { $count ->
        [one] 1 actif créé
       *[other] { $count } actifs créés
       }
   }
# MT: pending native review (fr-FR)
import-done-updated = { $count } mis à jour
# MT: pending native review (fr-FR)
import-done-nothing = Rien n'a été importé.
# MT: pending native review (fr-FR)
import-done-fix-hint = Corrigez les lignes dans le rapport et importez-le à nouveau. Les colonnes Row et Errors sont ignorées, et les colonnes portant les mêmes en-têtes sont de nouveau associées automatiquement.
# MT: pending native review (fr-FR)
import-done-imported-event = Les actifs créés affichent « Importé » dans leur historique de statut.
# MT: pending native review (fr-FR)
import-done-created-title = Créé dans votre espace de travail
# MT: pending native review (fr-FR)
import-done-view = { $type ->
    [users] Voir ces utilisateurs
    [tickets] Voir ces tickets
    [sites] Voir les lieux
    [asset_records] Voir les actifs
   *[other] Voir ces actifs
   }
# MT: pending native review (fr-FR)
import-done-another = Importer un autre fichier similaire
# MT: pending native review (fr-FR)
import-done-next-sheet = Importer la feuille suivante : { $sheet }
# MT: pending native review (fr-FR)
import-done-sign-in-pending =
    { $count ->
        [one] Cette personne ne peut pas encore se connecter.
       *[other] Ces { $count } personnes ne peuvent pas encore se connecter.
    }
# MT: pending native review (fr-FR)
import-done-send-invites =
    { $count ->
        [one] Envoyer l'invitation
       *[other] Envoyer les invitations
    }
# MT: pending native review (fr-FR)
import-done-sign-in-sso = Elles se connectent avec { $provider } une fois leurs comptes créés là-bas.
# MT: pending native review (fr-FR)
import-done-invites-sent =
    { $count ->
        [one] Invitation envoyée à 1 personne.
       *[other] Invitations envoyées à { $count } personnes.
    }
# MT: pending native review (fr-FR)
import-done-invites-email-off = L'e-mail n'est pas configuré, les invitations ne peuvent donc pas être envoyées.
# MT: pending native review (fr-FR)
import-done-invites-failed =
    { $count ->
        [one] 1 invitation n'a pas été envoyée. Réessayez.
       *[other] { $count } invitations n'ont pas été envoyées. Réessayez.
    }
# MT: pending native review (fr-FR)
import-done-invites-error = Impossible d'envoyer les invitations. Réessayez.
# MT: pending native review (fr-FR)
import-history-title = Imports récents
# MT: pending native review (fr-FR)
import-history-empty = Aucun import pour le moment. Votre premier import apparaîtra ici avec ses chiffres, et vous pourrez y revenir pendant 30 jours.
# MT: pending native review (fr-FR)
import-history-load-failed = Les imports récents ne se sont pas chargés.
# MT: pending native review (fr-FR)
import-history-state-draft = Brouillon
# MT: pending native review (fr-FR)
import-history-state-imported = Importé
# MT: pending native review (fr-FR)
import-history-state-expired = Expiré
# MT: pending native review (fr-FR)
import-history-state-removed = Retiré
# MT: pending native review (fr-FR)
import-history-count-removed-pages = { $deleted } retirées · { $kept } conservées
# MT: pending native review (fr-FR)
import-history-draft-on-map = Brouillon à l'étape Colonnes
# MT: pending native review (fr-FR)
import-history-draft-on-review = Brouillon à l'étape Vérification
# MT: pending native review (fr-FR)
import-history-draft-on-pages = Brouillon à l'étape Pages
# MT: pending native review (fr-FR)
import-history-docs-importing = Import en cours
# MT: pending native review (fr-FR)
import-history-count-new = { $count } nouvelles
# MT: pending native review (fr-FR)
import-history-count-updated = { $count } mises à jour
# MT: pending native review (fr-FR)
import-history-count-unchanged = { $count } inchangées
# MT: pending native review (fr-FR)
import-history-count-skipped = { $count } ignorées
# MT: pending native review (fr-FR)
import-history-count-none = Rien d'importé
# MT: pending native review (fr-FR)
import-history-resume = Reprendre
# MT: pending native review (fr-FR)
import-history-view = Voir
# MT: pending native review (fr-FR)
import-history-cannot-resume = Reprise impossible
# MT: pending native review (fr-FR)
import-history-expired-resume = Ce brouillon a expiré 30 jours après sa dernière modification et ne peut pas être repris. Importez à nouveau le fichier.
# MT: pending native review (fr-FR)
import-file-missing = Le fichier de cette importation n'est plus disponible. Importez à nouveau le fichier.
# MT: pending native review (fr-FR)
import-history-options-constants = { $count ->
    [one] 1 valeur définie pour chaque ligne
   *[other] { $count } valeurs définies pour chaque ligne
   }
# MT: pending native review (fr-FR)
import-detail-title = Import du { $date }
# MT: pending native review (fr-FR)
import-detail-state = État
# MT: pending native review (fr-FR)
import-detail-options = Options
# MT: pending native review (fr-FR)
import-detail-mapping = Correspondance
# MT: pending native review (fr-FR)
import-detail-kept-30-days = Détails conservés pendant 30 jours. Les chiffres, les options et la correspondance restent.
# MT: pending native review (fr-FR)
import-detail-restores = Rétablit
# MT: pending native review (fr-FR)
import-detail-restored-by = Rétablie par
# MT: pending native review (fr-FR)
import-detail-expired = Ce brouillon n'a pas été importé et ne peut pas être repris.
# MT: pending native review (fr-FR)
import-detail-load-failed = Cet import ne s'est pas chargé.
# MT: pending native review (fr-FR)
import-review-changes-blank-before = { $count ->
    [one] 1 champ était vide avant.
   *[other] { $count } champs étaient vides avant.
   }
# MT: pending native review (fr-FR)
import-history-count-removed = { $created ->
    [one] { $deleted } actif supprimé sur 1
   *[other] { $deleted } actifs supprimés sur { $created }
   }
# MT: pending native review (fr-FR)
import-detail-state-removed = { $created ->
    [one] Importé · { $deleted } actif supprimé sur 1
   *[other] Importé · { $deleted } actifs supprimés sur { $created }
   }
# MT: pending native review (fr-FR)
import-remove-button = Supprimer les actifs importés
# MT: pending native review (fr-FR)
import-remove-window = Uniquement les actifs que personne n'a modifiés depuis. Jusqu'au { $date }.
# MT: pending native review (fr-FR)
import-remove-window-closed = Délai de suppression clos le { $date }.
# MT: pending native review (fr-FR)
import-remove-load-failed = Impossible de vérifier les actifs importés. Réessayez.
# MT: pending native review (fr-FR)
import-remove-failed = La suppression des actifs importés a échoué et rien n'a été supprimé.
# MT: pending native review (fr-FR)
import-remove-already-removed = Les actifs créés par cet import ont déjà été supprimés.
# MT: pending native review (fr-FR)
import-remove-nothing-none-created = Cet import n'a créé aucun actif, il n'y a donc rien à supprimer.
# MT: pending native review (fr-FR)
import-remove-nothing-all-gone = Les actifs créés par cet import ont déjà été supprimés.
# MT: pending native review (fr-FR)
import-remove-nothing-all-changed = Chaque actif créé par cet import a été modifié depuis, donc rien n'a été supprimé.
# MT: pending native review (fr-FR)
import-remove-not-committed = Cet import n'a pas été validé, il n'a donc rien créé à supprimer.
# MT: pending native review (fr-FR)
import-remove-still-running = Suppression en cours. Cette page se met à jour une fois terminée.
# MT: pending native review (fr-FR)
import-remove-still-running-later = La suppression prend plus de temps que prévu. Revenez sur cette page plus tard pour voir le résultat.
# MT: pending native review (fr-FR)
import-remove-title = { $count ->
    [one] Supprimer 1 actif ?
   *[other] Supprimer { $count } actifs ?
   }
# MT: pending native review (fr-FR)
import-remove-title-none = Rien à supprimer
# MT: pending native review (fr-FR)
import-remove-confirm = { $count ->
    [one] Supprimer 1 actif
   *[other] Supprimer { $count } actifs
   }
# MT: pending native review (fr-FR)
import-remove-created = { $count ->
    [one] Cet import a créé 1 actif.
   *[other] Cet import a créé { $count } actifs.
   }
# MT: pending native review (fr-FR)
import-remove-deletable = { $count ->
    [one] 1 n'a pas été modifié depuis et sera supprimé.
   *[other] { $count } n'ont pas été modifiés depuis et seront supprimés.
   }
# MT: pending native review (fr-FR)
import-remove-kept = { $count ->
    [one] 1 a été modifié depuis et sera conservé : { $reasons }.
   *[other] { $count } ont été modifiés depuis et seront conservés : { $reasons }.
   }
# MT: pending native review (fr-FR)
import-remove-gone = { $count ->
    [one] 1 était déjà supprimé.
   *[other] { $count } étaient déjà supprimés.
   }
# MT: pending native review (fr-FR)
import-remove-catalog = { $list } créés par cet import seront supprimés si rien d'autre ne les utilise.
# MT: pending native review (fr-FR)
import-remove-which-kept = { $count ->
    [one] Lequel est conservé
   *[other] Lesquels des { $count } sont conservés
   }
# MT: pending native review (fr-FR)
import-remove-group-edited = { $count } modifiés
# MT: pending native review (fr-FR)
import-remove-group-photos = { $count } avec des photos
# MT: pending native review (fr-FR)
import-remove-group-files = { $count } avec des fichiers
# MT: pending native review (fr-FR)
import-remove-group-ticket = { $count ->
    [one] 1 lié à un ticket
   *[other] { $count } liés à des tickets
   }
# MT: pending native review (fr-FR)
import-remove-group-status-changed = { $count } avec un changement de statut
# MT: pending native review (fr-FR)
import-remove-group-loan = { $count } avec un prêt enregistré
# MT: pending native review (fr-FR)
import-remove-group-disposed = { $count } mis au rebut
# MT: pending native review (fr-FR)
import-remove-group-audited = { $count } inventoriés
# MT: pending native review (fr-FR)
import-remove-group-usage = { $count } avec une utilisation enregistrée
# MT: pending native review (fr-FR)
import-remove-group-group-added = { $count } ajoutés à un groupe
# MT: pending native review (fr-FR)
import-remove-group-directory = { $count } dans un groupe d'annuaire
# MT: pending native review (fr-FR)
import-remove-group-synced = { $count } désormais synchronisés
# MT: pending native review (fr-FR)
import-remove-group-referenced = { $count } référencés par un autre actif
# MT: pending native review (fr-FR)
import-remove-reason-edited = Modifié le { $date }
# MT: pending native review (fr-FR)
import-remove-reason-edited-by = Modifié le { $date } par { $name }
# MT: pending native review (fr-FR)
import-remove-reason-status-changed = Statut modifié depuis
# MT: pending native review (fr-FR)
import-remove-reason-loan = A un prêt enregistré
# MT: pending native review (fr-FR)
import-remove-reason-disposed = Mis au rebut
# MT: pending native review (fr-FR)
import-remove-reason-photos = { $count ->
    [one] A 1 photo
   *[other] A { $count } photos
   }
# MT: pending native review (fr-FR)
import-remove-reason-files = { $count ->
    [one] A 1 fichier
   *[other] A { $count } fichiers
   }
# MT: pending native review (fr-FR)
import-remove-reason-audited = Inventorié le { $date }
# MT: pending native review (fr-FR)
import-remove-reason-usage = Utilisation enregistrée
# MT: pending native review (fr-FR)
import-remove-reason-group-added = Ajouté à un groupe depuis
# MT: pending native review (fr-FR)
import-remove-reason-ticket = Lié au ticket n° { $id }
# MT: pending native review (fr-FR)
import-remove-reason-directory = Dans un groupe d'annuaire
# MT: pending native review (fr-FR)
import-remove-reason-synced-intune = Désormais synchronisé depuis Intune
# MT: pending native review (fr-FR)
import-remove-reason-synced-entra = Désormais synchronisé depuis Microsoft Entra
# MT: pending native review (fr-FR)
import-remove-reason-synced-generic = Désormais synchronisé depuis une source externe
# MT: pending native review (fr-FR)
import-remove-reason-referenced = Référencé par « { $name } »
# MT: pending native review (fr-FR)
import-remove-result = { $count ->
    [one] 1 actif supprimé le { $date } par { $name }.
   *[other] { $count } actifs supprimés le { $date } par { $name }.
   }
# MT: pending native review (fr-FR)
import-remove-result-anonymous = { $count ->
    [one] 1 actif supprimé le { $date }.
   *[other] { $count } actifs supprimés le { $date }.
   }
# MT: pending native review (fr-FR)
import-remove-result-kept = { $count } conservés.
# MT: pending native review (fr-FR)
import-previous-download = Télécharger les valeurs précédentes (.csv)
# MT: pending native review (fr-FR)
import-previous-help = Importez ce fichier pour rétablir les valeurs précédentes. Un champ vide auparavant ne peut pas être rétabli ainsi, car une cellule vide ne modifie jamais une valeur.
# MT: pending native review (fr-FR)
import-previous-help-blank = { $count ->
    [one] Importez ce fichier pour rétablir les valeurs précédentes. Un champ vide auparavant ne peut pas être rétabli ainsi, car une cellule vide ne modifie jamais une valeur ; 1 champ de ce type figure dans la carte Ce qui change de l'import.
   *[other] Importez ce fichier pour rétablir les valeurs précédentes. Un champ vide auparavant ne peut pas être rétabli ainsi, car une cellule vide ne modifie jamais une valeur ; { $count } champs de ce type figurent dans la carte Ce qui change de l'import.
   }
# MT: pending native review (fr-FR)
import-previous-none = Aucune mise à jour dans cet import
# MT: pending native review (fr-FR)
import-previous-failed = Impossible de télécharger les valeurs précédentes.
# MT: pending native review (fr-FR)
import-restore = Rétablir les valeurs précédentes
# MT: pending native review (fr-FR)
import-restore-failed = Impossible de lancer le rétablissement.
# MT: pending native review (fr-FR)
import-restore-nothing = Rien à rétablir. Chaque valeur écrite par cette importation a changé depuis, ou était vide auparavant.
# MT: pending native review (fr-FR)
import-restore-assets-only = Les valeurs précédentes ne sont conservées que pour les importations d'actifs.
# MT: pending native review (fr-FR)
import-restore-not-committed = Cette importation n'a pas été validée, elle n'a donc rien modifié.
# MT: pending native review (fr-FR)
import-restore-busy = Cette importation est en cours de modification. Réessayez dans un instant.
# MT: pending native review (fr-FR)
import-field-assets-name = Nom
# MT: pending native review (fr-FR)
import-field-assets-kind = Type
# MT: pending native review (fr-FR)
import-field-assets-asset-tag = Étiquette d'actif
# MT: pending native review (fr-FR)
import-field-assets-serial-number = Numéro de série
# MT: pending native review (fr-FR)
import-field-assets-status = Statut
# MT: pending native review (fr-FR)
import-field-assets-status-label = Nom du statut
# MT: pending native review (fr-FR)
import-field-assets-location = Emplacement
# MT: pending native review (fr-FR)
import-field-assets-notes = Notes
# MT: pending native review (fr-FR)
import-field-assets-quantity = Quantité
# MT: pending native review (fr-FR)
import-field-assets-unit = Unité
# MT: pending native review (fr-FR)
import-field-assets-low-stock-threshold = Seuil de stock bas
# MT: pending native review (fr-FR)
import-field-assets-purchase-date = Date d'achat
# MT: pending native review (fr-FR)
import-field-assets-purchase-cost = Coût d'achat
# MT: pending native review (fr-FR)
import-field-assets-purchase-currency = Devise d'achat
# MT: pending native review (fr-FR)
import-field-assets-site = Site
# MT: pending native review (fr-FR)
import-field-assets-site-location = Emplacement dans le site
# MT: pending native review (fr-FR)
import-field-assets-usual-site = Site habituel
# MT: pending native review (fr-FR)
import-field-assets-usual-site-location = Emplacement habituel dans le site
# MT: pending native review (fr-FR)
import-field-assets-primary-user = Utilisateur principal
# MT: pending native review (fr-FR)
import-field-assets-manufacturer = Fabricant
# MT: pending native review (fr-FR)
import-field-assets-model = Modèle
# MT: pending native review (fr-FR)
import-field-assets-groups = Groupes
# MT: pending native review (fr-FR)
import-field-users-email = E-mail
# MT: pending native review (fr-FR)
import-field-users-name = Nom
# MT: pending native review (fr-FR)
import-field-users-first-name = Prénom
# MT: pending native review (fr-FR)
import-field-users-last-name = Nom de famille
# MT: pending native review (fr-FR)
import-field-users-role = Rôle
# MT: pending native review (fr-FR)
import-field-users-pronouns = Pronoms
# MT: pending native review (fr-FR)
import-field-tickets-title = Titre
# MT: pending native review (fr-FR)
import-field-tickets-workflow-state = Statut
# MT: pending native review (fr-FR)
import-field-tickets-priority = Priorité
# MT: pending native review (fr-FR)
import-field-tickets-due-date = Date d'échéance
# MT: pending native review (fr-FR)
import-field-tickets-requester-email = E-mail du demandeur
# MT: pending native review (fr-FR)
import-field-tickets-assignee-email = E-mail de l'assigné
# MT: pending native review (fr-FR)
import-field-tickets-category = Catégorie

# Error page (ErrorView)
error-page-default-code = 404
error-page-default-message = Page introuvable
error-page-description = La page que vous cherchez n'existe pas ou vous n'y avez peut-être pas accès.
error-page-go-back = Retour
error-page-go-home = Aller au tableau de bord
# No workspace access (machine, à relire par un locuteur natif).
# MACHINE TRANSLATION, pending native review
no-workspace-access-title = Pas encore d'espace de travail
no-workspace-access-message = Vous êtes connecté, mais ce compte n'a pas encore été ajouté à un espace de travail sur ce serveur.
no-workspace-access-account-label = Compte
no-workspace-access-server-label = Serveur
no-workspace-access-description = Un administrateur ajoute les personnes aux espaces de travail. Une fois ajouté, vérifiez à nouveau pour ouvrir le vôtre.
no-workspace-access-check-again = Vérifier à nouveau
no-workspace-access-wrong-account = Ce n'est pas votre compte ?
no-workspace-access-sign-out = Se déconnecter
# Où les demandeurs trouvent leurs demandes, depuis l'application (machine, à relire par un locuteur natif)
requester-portal-link-toggle = Vous cherchez vos demandes ?
requester-portal-link-help = Si vous demandez de l'aide à votre organisation, vos demandes se trouvent sur son portail d'assistance. Saisissez son adresse, ou son nom sur Nosdesk.
requester-portal-link-label = Portail d'assistance
requester-portal-link-placeholder = acme ou support.acme.com
requester-portal-link-invalid = Cela ne ressemble pas à une adresse.
requester-portal-link-open = Ouvrir dans le navigateur
requester-portal-title = Vos demandes sont sur le portail
# MACHINE TRANSLATION, pending native review
requester-portal-message = Cette application est destinée à votre équipe d'assistance. Vos demandes et réponses se trouvent sur le portail d'assistance de votre organisation, qui s'est ouvert dans votre navigateur, déjà connecté.
requester-portal-open = Ouvrir le portail
# MACHINE TRANSLATION, pending native review
requester-portal-another-account = Utiliser un autre compte
requester-portal-open-failed = Le portail n'a pas pu s'ouvrir. Réessayez.
route-title-requester-portal = Vos demandes
route-title-no-workspace-access = Pas encore d'espace de travail
error-page-debug-title = Contrôles de débogage (appuyez sur « d » pour basculer)
error-page-debug-master-toggle = Activation générale des effets

# PDF viewer (PDFViewerView)
pdf-viewer-default-filename = Document
# Superposition du lecteur PDF (machine, à relire par un locuteur natif)
pdf-viewer-close = Fermer
pdf-viewer-copy-link = Copier le lien
pdf-viewer-link-copied = Lien copié
pdf-viewer-link-copy-failed = Impossible de copier le lien
# Erreurs et mot de passe du lecteur PDF (machine, à relire par un locuteur natif)
pdf-viewer-error-title = Impossible d'ouvrir le PDF
pdf-viewer-error-body = Une erreur s'est produite à l'ouverture. Réessayez, ou revenez en arrière pour télécharger le fichier.
pdf-viewer-error-no-source = Ce lien n'indique aucun fichier à ouvrir.
pdf-viewer-not-found-title = Ce PDF n'est pas disponible
pdf-viewer-not-found-body = Il a peut-être été supprimé, ou vous n'y avez pas accès.
pdf-viewer-invalid-title = Ce fichier ne peut pas être affiché
pdf-viewer-invalid-body = Ce n'est pas un PDF valide, ou il est endommagé. Revenez en arrière et téléchargez-le pour l'ouvrir dans une autre application.
pdf-viewer-network-title = Impossible de télécharger le PDF
pdf-viewer-network-body = Vérifiez votre connexion, puis réessayez.
pdf-viewer-try-again = Réessayer
pdf-viewer-locked-title = Ce PDF est protégé par un mot de passe
pdf-viewer-locked-body = Saisissez son mot de passe pour l'ouvrir.
pdf-viewer-locked-enter-password = Saisir le mot de passe
pdf-viewer-password-title = Mot de passe requis
pdf-viewer-password-description = Saisissez le mot de passe de { $filename }.
pdf-viewer-password-label = Mot de passe
pdf-viewer-password-incorrect = Ce mot de passe est incorrect. Réessayez.
pdf-viewer-password-cancel = Annuler
pdf-viewer-password-open = Ouvrir

# Settings: MFA (MFASettings) - configuration, vérification, codes de secours et désactivation de la double authentification
settings-mfa-title = Authentification à deux facteurs
settings-mfa-title-success = L’authentification à deux facteurs est configurée
settings-mfa-toggle-label = Activer l'authentification à deux facteurs
settings-mfa-toggle-description-enabled = Votre compte est protégé par l'A2F
settings-mfa-toggle-description-disabled = Sécurisez votre compte avec une application d'authentification
settings-mfa-admin-status-enabled = Activée
settings-mfa-admin-status-disabled = Désactivée
settings-mfa-admin-backup-codes-generated = · Codes de secours générés
settings-mfa-admin-disable = Désactiver
settings-mfa-admin-disabling = Désactivation...
settings-mfa-admin-note = La configuration de l'A2F nécessite l'application d'authentification du titulaire du compte.
settings-mfa-admin-disable-success = L'authentification à deux facteurs a été désactivée pour cet utilisateur
settings-mfa-admin-disable-error = Échec de la désactivation de l'A2F
settings-mfa-admin-load-error = Échec du chargement du statut A2F de cet utilisateur
settings-mfa-setup-init-error = Échec de l'initialisation de la configuration A2F
settings-mfa-setup-not-ready = La configuration A2F n'est pas correctement initialisée
settings-mfa-manual-toggle = Impossible de scanner ? Saisissez le code manuellement
settings-mfa-manual-instructions = Saisissez cette clé secrète dans votre application d'authentification :
settings-mfa-copy-button = Copier
settings-mfa-copied-button = Copié !
settings-mfa-copy-tooltip = Copier dans le presse-papiers
settings-mfa-copied-tooltip = Copié dans le presse-papiers !
settings-mfa-copy-error = Échec de la copie dans le presse-papiers
settings-mfa-verify-heading = Saisissez le code de vérification
settings-mfa-verify-instructions = Saisissez le code à 6 chiffres de votre application d'authentification :
settings-mfa-verify-aria-label = Code de vérification A2F
settings-mfa-verify-button = Vérifier
settings-mfa-verifying-button = Vérification...
settings-mfa-verify-invalid-length = Veuillez saisir un code valide à 6 chiffres
settings-mfa-verify-missing-secret = La clé secrète A2F est manquante. Veuillez recommencer la configuration.
settings-mfa-verify-invalid-code = Code de vérification invalide. Veuillez réessayer.
settings-mfa-verify-incomplete-login = A2F activée, mais la réponse de connexion est incomplète
settings-mfa-qr-alt = Code QR A2F
settings-mfa-verifying-heading = Vérification du code
settings-mfa-verifying-message = Veuillez patienter pendant la vérification de votre code d'authentification...
settings-mfa-disable-password-prompt = Veuillez saisir votre mot de passe pour désactiver l'A2F :
settings-mfa-backup-codes-heading = Codes de secours
settings-mfa-backup-codes-description = Conservez ces codes de secours en lieu sûr. Vous pouvez les utiliser pour accéder à votre compte en cas de perte de votre appareil d'authentification.
settings-mfa-backup-codes-download = Télécharger
settings-mfa-backup-codes-download-tooltip = Télécharger les codes de secours au format texte
settings-mfa-backup-codes-download-success = Codes de secours téléchargés avec succès
# Export .txt des codes de récupération, partagé par la configuration MFA et passkey (machine, à relire par un locuteur natif).
recovery-codes-file-title = Codes de récupération Nosdesk
recovery-codes-file-warning = IMPORTANT : conservez ces codes de récupération en lieu sûr.
recovery-codes-file-usage = Chaque code ne peut être utilisé qu'une seule fois pour accéder à votre compte en cas de perte de votre appareil d'authentification ou de votre passkey.
recovery-codes-file-codes-heading = Codes de récupération :
recovery-codes-file-generated = Généré le : { $date }
settings-mfa-success-heading = L’authentification à deux facteurs est activée
settings-mfa-success-message = Votre compte est désormais protégé par l'A2F. Vous devrez saisir un code de votre application d'authentification à chaque connexion.
settings-mfa-success-cta = Commencer à utiliser Nosdesk !

# Settings: auth methods (AuthMethodsSettings) - fournisseurs de connexion liés et gestion des sessions actives
settings-auth-methods-section-title = Méthodes de connexion
settings-auth-methods-type-local = E-mail / Mot de passe
settings-auth-methods-type-microsoft = Microsoft
settings-auth-methods-primary-badge = Principale
settings-auth-methods-added-suffix = · Ajoutée le { $date }
settings-auth-methods-remove = Supprimer
settings-auth-methods-connect-microsoft = Connecter un compte Microsoft
settings-auth-methods-connect-microsoft-already = Déjà connecté
settings-auth-methods-connect-microsoft-provider = Azure AD / Entra ID
settings-auth-methods-link-success = Compte { $provider } associé avec succès
settings-auth-methods-link-error = Échec de l'association du compte { $provider }
settings-auth-methods-remove-success = Méthode d'authentification supprimée avec succès
settings-auth-methods-remove-error = Échec de la suppression de la méthode d'authentification

# Habillage commun.
common-modal-close = Fermer la fenêtre
form-textarea-resize-grip-label = Glisser pour redimensionner

# Éditeur : barre d'outils (CollaborativeEditor)
editor-toolbar-text-style = Style de texte
editor-toolbar-bold = Gras
editor-toolbar-italic = Italique
editor-toolbar-bullet-list = Liste à puces
editor-toolbar-numbered-list = Liste numérotée
editor-toolbar-insert = Insérer
editor-toolbar-undo = Annuler
editor-toolbar-redo = Rétablir
# Machine translation, pending native review
editor-toolbar-done = Terminé
editor-toolbar-label = Mise en forme
editor-toolbar-revision-history = Historique des révisions
editor-toolbar-editing-with = Modification avec :
editor-toolbar-connection-connecting = Connexion...
# Connexion perdue, nouvelle tentative (machine, à relire par un locuteur natif).
editor-toolbar-connection-reconnecting = Reconnexion...
editor-toolbar-connection-disconnected = Déconnecté
# Refused collab connection (machine, pending native review)
editor-toolbar-connection-signed-out = Déconnecté. Reconnectez-vous pour enregistrer les modifications.
editor-toolbar-connection-no-access = Aucun accès. Les modifications ici ne seront pas enregistrées.
editor-toolbar-connection-gone = Supprimé. Les modifications ici ne seront pas enregistrées.
# Page refused for an outdated editor (machine, pending native review)
editor-outdated-reload = Cette page utilise une version plus récente de Nosdesk. Rechargez pour continuer à la modifier.
editor-outdated-reload-button = Recharger
editor-outdated-update-app = Mettez à jour l'application Nosdesk pour modifier cette page.
editor-toolbar-user-title = { $name }
editor-toolbar-user-title-uuid = { $name } (UUID : { $uuid })

# Éditeur : menu de style de texte (CollaborativeEditor)
editor-type-menu-plain = Texte simple
editor-type-menu-heading-1 = Titre 1
editor-type-menu-heading-2 = Titre 2
editor-type-menu-heading-3 = Titre 3
editor-type-menu-blockquote = Citation
editor-type-menu-code-block = Bloc de code

# Éditeur : menu d'insertion (CollaborativeEditor)
editor-insert-menu-bullet-list = Liste à puces
editor-insert-menu-numbered-list = Liste numérotée
editor-insert-menu-blockquote = Citation
editor-insert-menu-code-block = Bloc de code
editor-insert-menu-link = Lien
editor-insert-menu-embed-document = Intégrer un document
editor-insert-menu-image = Image
editor-insert-menu-take-photo = Prendre une photo

# Éditeur : commandes de tableau (machine, à relire par un locuteur natif).
editor-toolbar-table = Tableau
editor-insert-menu-table = Tableau
editor-table-actions = Actions du tableau
editor-table-add-row = Ajouter une ligne
editor-table-add-column = Ajouter une colonne
editor-table-insert-row-here = Insérer une ligne ici
editor-table-insert-column-here = Insérer une colonne ici
editor-table-row-actions = Actions de la ligne { $row }
editor-table-column-actions = Actions de la colonne { $column }
editor-table-menu-row = Ligne { $row }
editor-table-menu-column = Colonne { $column }
editor-table-menu-table = Tableau
editor-table-menu-cells = Cellules sélectionnées
editor-table-insert-row-above = Insérer une ligne au-dessus
editor-table-insert-row-below = Insérer une ligne en dessous
editor-table-insert-column-left = Insérer une colonne à gauche
editor-table-insert-column-right = Insérer une colonne à droite
editor-table-move-up = Monter
editor-table-move-down = Descendre
editor-table-move-left = Déplacer à gauche
editor-table-move-right = Déplacer à droite
editor-table-header-row = Ligne d'en-tête
editor-table-header-column = Colonne d'en-tête
editor-table-align-left = Aligner à gauche
editor-table-align-center = Centrer
editor-table-align-right = Aligner à droite
editor-table-reset-width = Réinitialiser la largeur
editor-table-reset-widths = Réinitialiser les largeurs de colonne
editor-table-clear = Effacer le contenu
editor-table-delete-row = Supprimer la ligne
editor-table-delete-column = Supprimer la colonne
editor-table-delete-table = Supprimer le tableau
editor-table-merge = Fusionner les cellules
editor-table-split = Scinder la cellule
editor-table-copy-markdown = Copier en Markdown
editor-table-bar-merge = Fusionner
editor-table-bar-split = Scinder
editor-table-bar-clear = Effacer
editor-table-bar-clear-title = Effacer le contenu (Retour arrière)
editor-table-bar-more = Plus
editor-table-deleted = Tableau supprimé
editor-table-undo = Annuler
editor-table-copied-markdown = Copié en Markdown
editor-table-copied-html = Copié en HTML
editor-table-copied-html-detail = Ce tableau contient plus qu'un tableau Markdown ne peut en contenir, comme des cellules fusionnées ou une colonne d'en-tête, il est donc copié en tableau HTML.
editor-table-copy-failed = Impossible de copier le tableau dans le presse-papiers.

# Éditeur : invite de langage du bloc de code (CollaborativeEditor)
editor-code-block-language-prompt = Langage pour la coloration syntaxique (facultatif) :

# Éditeur : menu de mentions (CollaborativeEditor)
editor-mention-searching = Recherche de « { $query } »
editor-mention-no-results = Aucun utilisateur trouvé
editor-mention-hint-navigate = Naviguer
editor-mention-hint-select = Sélectionner
editor-mention-hint-close = Fermer

# Éditeur : info-bulle de lien (LinkTooltip)
editor-link-tooltip-placeholder = Saisir une URL...
editor-link-tooltip-apply = Appliquer
editor-link-tooltip-cancel = Annuler
editor-link-tooltip-edit = Modifier le lien
editor-link-tooltip-remove = Supprimer le lien
# (machine, à relire par un locuteur natif)
editor-link-tooltip-refused = Un lien peut mener à une adresse web, e-mail ou téléphone.

# Éditeur : sélecteur de document (DocumentPicker)
editor-doc-picker-title = Intégrer un document
editor-doc-picker-close = Fermer
editor-doc-picker-search-placeholder = Rechercher des documents...
editor-doc-picker-empty = Aucun document trouvé.

# Éditeur : panneau d'historique (RevisionHistory)
editor-revision-history-title = Historique des révisions

# Éditeur : liste des révisions (RevisionList)
editor-revisions-empty-title = Aucune révision pour l'instant
editor-revisions-empty-hint = Les révisions sont créées lorsque vous apportez des modifications
editor-revisions-current-version = Version actuelle
editor-revisions-by = Par :
editor-revisions-more-contributors = +{ $count }
editor-revisions-word-count = { $count } { $count ->
    [one] mot
   *[other] mots
  }
editor-revisions-restore-button = Restaurer cette version
editor-revisions-restoring = Restauration...
editor-revisions-unknown-user = Inconnu
editor-revisions-load-error = Échec du chargement des révisions
editor-revisions-restore-error = Échec de la restauration de la révision
editor-revisions-just-now = À l'instant
editor-revisions-minutes-ago = il y a { $minutes } min
editor-revisions-hours-ago = il y a { $hours } h
editor-revisions-days-ago = il y a { $days } j
editor-revisions-confirm-title = Restaurer la révision ?
editor-revisions-confirm-body = Le ticket sera restauré à la révision { $revision }. Cette action remplacera le contenu actuel par celui de la révision sélectionnée.
editor-revisions-confirm-note = Remarque : une nouvelle révision sera créée afin que vous puissiez toujours annuler cette opération.
editor-revisions-confirm-cancel = Annuler
editor-revisions-confirm-restore = Restaurer
# Ticket media: aperçu de pièce jointe (AttachmentPreview)
ticket-media-attachment-voice-message = Message vocal
ticket-media-attachment-file-fallback = Fichier
ticket-media-attachment-pdf-document = Document PDF.{ $ext }
ticket-media-attachment-video = Vidéo.{ $ext }
ticket-media-attachment-audio = Audio.{ $ext }
ticket-media-attachment-image = Image.{ $ext }
ticket-media-attachment-file = Fichier.{ $ext }
ticket-media-attachment-download = Télécharger la pièce jointe
# Ouvrir une pièce jointe (machine, à relire par un locuteur natif)
ticket-media-attachment-open = Ouvrir { $name }
ticket-media-attachment-download-image = Télécharger l'image
ticket-media-attachment-download-animated = Télécharger l'image animée
ticket-media-attachment-download-pdf = Télécharger le PDF
ticket-media-attachment-delete-audio = Supprimer l'audio
ticket-media-attachment-delete-video = Supprimer la vidéo
ticket-media-attachment-delete-image = Supprimer l'image
ticket-media-attachment-delete-pdf = Supprimer le PDF
ticket-media-attachment-delete-file = Supprimer le fichier
ticket-media-attachment-format-unsupported = Ce format d'image n'est pas pris en charge par votre navigateur
ticket-media-attachment-loading-pdf = Chargement du PDF
ticket-media-attachment-animated-badge = ANIMÉ
ticket-media-attachment-preview-title-animated = Aperçu de l'image animée
ticket-media-attachment-preview-title-image = Aperçu de l'image
# MT: pending native review (fr-FR)
ticket-media-attachment-preview-title-video = Aperçu de la vidéo

# Ticket media: lecteur audio (AudioPlayer)
ticket-media-audio-play = Lecture
ticket-media-audio-pause = Pause
ticket-media-audio-loading = Chargement...
ticket-media-audio-transcription = Transcription

# Ticket media: dictaphone (VoiceRecorder)
ticket-media-voice-recording = Enregistrement
ticket-media-voice-cancel = Annuler
ticket-media-voice-stop = Arrêter l'enregistrement
ticket-media-voice-mic-error = Impossible d'accéder au microphone. Veuillez vérifier vos autorisations.

# Ticket media: lecteur vidéo (VideoPlayer)
ticket-media-video-play = Lecture
ticket-media-video-pause = Pause
ticket-media-video-mute = Muet
ticket-media-video-unmute = Réactiver le son
ticket-media-video-fullscreen-enter = Passer en plein écran
ticket-media-video-fullscreen-exit = Quitter le plein écran

# Ticket media: visionneuse PDF (PDFViewer)
ticket-media-pdf-aria = Visionneuse PDF
ticket-media-pdf-loading = Chargement du PDF...
ticket-media-pdf-zoom-out = Zoom arrière
ticket-media-pdf-zoom-in = Zoom avant
ticket-media-pdf-download = Télécharger le PDF
# Barre d'outils du lecteur PDF (machine, à relire par un locuteur natif)
ticket-media-pdf-toolbar = Commandes du PDF
ticket-media-pdf-page-input = Page
ticket-media-pdf-page-total = sur { $total }
ticket-media-pdf-page-status = Page { $page } sur { $total }
ticket-media-pdf-zoom = Zoom
ticket-media-pdf-zoom-auto = Automatique
ticket-media-pdf-zoom-page-width = Largeur de la page
ticket-media-pdf-zoom-page-fit = Page entière
ticket-media-pdf-rotate = Faire pivoter
# Recherche, impression et téléchargement du PDF (machine, à relire par un locuteur natif)
ticket-media-pdf-find = Rechercher dans le document
ticket-media-pdf-find-placeholder = Rechercher
ticket-media-pdf-find-count = { $current } sur { $total }
ticket-media-pdf-find-none = Aucun résultat
ticket-media-pdf-find-previous = Résultat précédent
ticket-media-pdf-find-next = Résultat suivant
ticket-media-pdf-find-match-case = Respecter la casse
ticket-media-pdf-find-close = Fermer la recherche
ticket-media-pdf-print = Imprimer
ticket-media-pdf-print-preparing = Préparation de l'impression : page { $done } sur { $total }
ticket-media-pdf-print-cancel = Annuler
ticket-media-pdf-print-failed = Impossible d'imprimer le PDF
ticket-media-pdf-downloading-percent = Téléchargement : { $percent } %
ticket-media-pdf-downloading-size = Téléchargement : { $size } Mo
# Libellés des pages et annotations PDF (machine, à relire par un locuteur natif)
ticket-media-pdf-page-landmark = Page { $page }
ticket-media-pdf-annotation-type = Annotation { $type }
ticket-media-pdf-show-comment = Afficher le commentaire
# Partage du PDF dans l'application (machine, à relire par un locuteur natif)
ticket-media-pdf-share = Partager ou enregistrer
ticket-media-pdf-share-failed = Impossible d'ouvrir le menu de partage

# Ticket media: aperçu de fichier (FilePreview)
ticket-media-file-fallback = Fichier
ticket-media-file-pdf = Document PDF.{ $ext }
ticket-media-file-word = Document Word.{ $ext }
ticket-media-file-excel = Feuille Excel.{ $ext }
ticket-media-file-powerpoint = Présentation.{ $ext }
ticket-media-file-image = Image.{ $ext }
ticket-media-file-archive = Archive.{ $ext }
ticket-media-file-text = Document texte.{ $ext }
ticket-media-file-generic = Fichier.{ $ext }
ticket-media-file-delete = Supprimer le fichier
ticket-media-file-download = Télécharger
ticket-media-file-image-error = Échec du chargement de l'image
ticket-media-file-animated-badge = ANIMÉ

# Ticket picker: sélecteur d'utilisateur (UserPicker)
ticket-picker-user-placeholder-assignee = Attribuer à...
ticket-picker-user-placeholder-requester = Trouver un utilisateur...
ticket-picker-user-search-staff = Rechercher du personnel...
ticket-picker-user-search-users = Rechercher des utilisateurs...
ticket-picker-user-sheet-title-assignee = Attribuer à
ticket-picker-user-sheet-title-requester = Trouver un utilisateur
ticket-picker-user-listbox-assignees = Utilisateurs assignables
ticket-picker-user-listbox-users = Utilisateurs
ticket-picker-user-loading-assignee = Chargement des assignataires
ticket-picker-user-loading-requester = Chargement des demandeurs
ticket-picker-user-view-profile = Voir le profil de { $name }
ticket-picker-user-clear = Effacer la sélection
ticket-picker-user-empty-assignees = Aucun utilisateur assignable pour le moment.
ticket-picker-user-empty-users = Aucun utilisateur trouvé.
ticket-picker-user-empty-search = Aucun utilisateur ne correspond à "{ $query }"
ticket-picker-user-section-selected-assignee = Actuellement assigné
ticket-picker-user-section-selected-requester = Demandeur actuel
ticket-picker-user-section-you = Vous
ticket-picker-user-section-recent = Récents
ticket-picker-user-section-results = Résultats
ticket-picker-user-section-staff = Personnel
ticket-picker-user-section-all = Tous les utilisateurs
ticket-picker-user-you-suffix = (vous)

# Ticket picker: modale de ticket lié (LinkedTicketModal)
ticket-picker-linked-col-id = ID
ticket-picker-linked-col-title = Titre
ticket-picker-linked-col-status = Statut
ticket-picker-linked-col-requester = Demandeur
ticket-picker-linked-col-updated = Mis à jour
ticket-picker-linked-count = { $count ->
    [one] { $count } ticket
   *[other] { $count } tickets
}

# Ticket picker: réponses préenregistrées (CannedResponsePicker)
ticket-picker-canned-trigger-aria = Insérer une réponse enregistrée
ticket-picker-canned-trigger-title = Insérer une réponse enregistrée ({ $shortcut })
ticket-picker-canned-listbox-aria = Réponses enregistrées
ticket-picker-canned-loading = Chargement…
ticket-picker-canned-empty-title = Aucune réponse enregistrée pour le moment.
ticket-picker-canned-empty-hint = Les administrateurs peuvent ajouter des modèles dans la zone d'administration.
ticket-picker-canned-empty-browse = Parcourir les réponses de départ
ticket-picker-canned-load-error = Échec du chargement des modèles
ticket-picker-canned-search-placeholder = Rechercher une réponse…
ticket-picker-canned-search-aria = Rechercher une réponse enregistrée
ticket-picker-canned-no-matches = Aucun résultat pour « { $query } »
ticket-picker-canned-missing-vars = Ce modèle utilise {"{{"}{ $names }{"}}"} pour lesquels le ticket actuel n'a pas de valeur. Ces emplacements resteront vides.

# Ticket picker: modale d'appareil (DeviceModal)
ticket-picker-device-title = Ajouter un actif
ticket-picker-device-name-label = Nom
ticket-picker-device-name-placeholder = Saisissez le nom de l'actif
ticket-picker-device-hostname-label = Nom d'hôte
ticket-picker-device-hostname-placeholder = Entrez le nom d'hôte
ticket-picker-device-serial-label = Numéro de série
ticket-picker-device-serial-placeholder = Entrez le numéro de série
ticket-picker-device-model-label = Modèle
ticket-picker-device-model-placeholder = Entrez le modèle
ticket-picker-device-warranty-label = État de la garantie
ticket-picker-device-warranty-active = Active
ticket-picker-device-warranty-warning = Avertissement
ticket-picker-device-warranty-expired = Expirée
ticket-picker-device-warranty-unknown = Inconnu
ticket-picker-device-cancel = Annuler
ticket-picker-device-add = Ajouter un actif

# Sélecteur d'icône de document (DocumentIconSelector)
doc-icon-selector-trigger-aria = Sélectionner une icône de document
doc-icon-selector-search-placeholder = Rechercher des icônes...
doc-icon-selector-empty = Aucune icône trouvée
doc-icon-selector-footer-hint = Cliquez sur une icône pour la sélectionner
doc-icon-selector-random = Aléatoire
doc-icon-selector-scroll-dot-aria = Faire défiler vers la section { $index }
doc-icon-selector-category-suggested = Suggéré
doc-icon-selector-category-documents = Documents
doc-icon-selector-category-objects = Objets
doc-icon-selector-category-symbols = Symboles
doc-icon-selector-category-nature = Nature
doc-icon-selector-category-animals = Animaux
doc-icon-selector-category-people = Personnes
doc-icon-selector-category-travel = Voyage
doc-icon-selector-category-food = Nourriture
doc-icon-selector-category-activities = Activités
# Paramètres : profil (UserProfileCard)
settings-profile-banner-alt = Bannière de profil
# MACHINE TRANSLATION, pending native review
settings-profile-banner-change = Changer l'image de bannière
settings-profile-avatar-change = Changer la photo de profil
settings-profile-change-photo = Changer la photo
settings-profile-name-placeholder = Saisissez un nom...
settings-profile-pronouns-label = Pronoms
settings-profile-pronouns-placeholder = Ajouter des pronoms (par ex. il/lui, elle/elle, iel)
settings-profile-save = Enregistrer
settings-profile-signature-label = Signature e-mail
settings-profile-signature-hint = Ajoutée à vos réponses sortantes par e-mail, sous le séparateur de signature standard :
settings-profile-signature-variables-hint = Variables (remplies à chaque réponse) :
settings-profile-signature-placeholder = Nom de l'agent
    Support informatique
settings-profile-unknown-user = Utilisateur inconnu
settings-profile-role-developer = Développeur
# MT: pending native review (fr-FR)
settings-profile-role-owner = Propriétaire
settings-profile-role-admin = Administrateur
settings-profile-role-technician = Agent
settings-profile-role-user = Utilisateur
settings-profile-error-invalid-file = Fichier non valide
settings-profile-error-process-image = Impossible de traiter l'image
settings-profile-error-user-uuid-missing = UUID utilisateur introuvable
settings-profile-error-not-authenticated = Utilisateur non authentifié
settings-profile-avatar-upload-success = Photo de profil mise à jour avec succès
settings-profile-banner-upload-success = Image de couverture mise à jour avec succès
settings-profile-avatar-upload-error = Échec du téléversement de l'avatar
settings-profile-banner-upload-error = Échec du téléversement de la bannière
settings-profile-avatar-update-error = Échec de la mise à jour de l'avatar
settings-profile-banner-update-error = Échec de la mise à jour de la bannière
# MT: pending native review (fr-FR)
settings-profile-image-too-large = Cette image dépasse { $limit } Mo. Choisissez-en une plus petite.
# MT: pending native review (fr-FR)
settings-profile-image-type-not-allowed = Utilisez une image JPEG, PNG, GIF ou WebP.
# MT: pending native review (fr-FR)
upload-file-too-large = Ce fichier dépasse { $limit } Mo. Choisissez-en un plus petit.
# MT: pending native review (fr-FR)
upload-file-type-not-allowed = Ce type de fichier n'est pas accepté ici.
settings-profile-name-update-success = Nom mis à jour avec succès
settings-profile-name-update-error = Échec de la mise à jour du nom
settings-profile-pronouns-update-success = Pronoms mis à jour avec succès
settings-profile-pronouns-update-error = Échec de la mise à jour des pronoms
settings-profile-signature-update-success = Signature mise à jour
settings-profile-signature-update-error = Échec de la mise à jour de la signature

# Paramètres : notifications (NotificationSettings)
settings-notifications-category-ticket-label = Tickets
settings-notifications-category-ticket-description = Notifications concernant les attributions et changements de statut des tickets
settings-notifications-category-comment-label = Commentaires
settings-notifications-category-comment-description = Notifications lorsque quelqu'un commente vos tickets
settings-notifications-category-mention-label = Mentions
settings-notifications-category-mention-description = Notifications lorsque quelqu'un vous mentionne
settings-notifications-category-documentation-label = Documentation
settings-notifications-category-documentation-description = Notifications concernant les mises à jour des pages de documentation
settings-notifications-channel-in-app-name = Dans l'application
settings-notifications-channel-in-app-description = Notifications toast pendant l'utilisation de l'application
settings-notifications-channel-email-name = E-mail
settings-notifications-channel-email-description = Notifications par e-mail (limitées en fréquence)
settings-notifications-type-ticket-assigned-name = Ticket attribué
settings-notifications-type-ticket-assigned-description = Lorsqu'un ticket vous est attribué
settings-notifications-type-ticket-status-changed-name = Statut modifié
settings-notifications-type-ticket-status-changed-description = Lorsqu'un ticket auquel vous participez change de statut
settings-notifications-type-comment-added-name = Nouveau commentaire
settings-notifications-type-comment-added-description = Lorsque quelqu'un commente votre ticket
settings-notifications-type-mentioned-name = Mention
settings-notifications-type-mentioned-description = Lorsque quelqu'un vous mentionne dans un commentaire
settings-notifications-type-ticket-referenced-name = Ticket mentionné
settings-notifications-type-ticket-referenced-description = Lorsqu'un ticket qui vous est assigné est mentionné dans un commentaire
settings-notifications-type-ticket-created-requester-name = Ticket créé
settings-notifications-type-ticket-created-requester-description = Lorsqu'un ticket est créé en votre nom
settings-notifications-type-doc-page-updated-name = Page mise à jour
settings-notifications-type-doc-page-updated-description = Lorsqu'une page de documentation à laquelle vous êtes abonné est modifiée
# Textes revus des paramètres de notification par défaut (machine, à relire par un locuteur natif).
settings-notifications-type-asset-low-stock-name = Stock faible
settings-notifications-type-asset-low-stock-description = Lorsqu'une ressource suivie en stock atteint ou passe sous son seuil de stock faible
settings-notifications-browser-banner-title = Activer les notifications du navigateur
settings-notifications-browser-banner-description = Autorisez les notifications du navigateur pour recevoir des alertes même lorsque l'application n'est pas active.
settings-notifications-browser-banner-enable = Activer les notifications
settings-notifications-browser-enabled-success = Notifications du navigateur activées
settings-notifications-browser-denied-error = Autorisation de notification du navigateur refusée
settings-notifications-push-banner-title = Notifications push
settings-notifications-push-prompt-description = Recevez des alertes sur cet appareil lorsque quelque chose requiert votre attention, même quand l'application est fermée.
settings-notifications-push-prompt-enable = Activer les notifications
settings-notifications-push-granted-description = Cet appareil est configuré pour les notifications. Choisissez ci-dessous ce qui doit vous alerter.
settings-notifications-push-register-error = Les notifications sont autorisées, mais cet appareil n'a pas pu être enregistré. Vérifiez votre connexion et réessayez.
settings-notifications-push-denied-description = Les notifications sont désactivées pour Nosdesk dans les réglages de votre appareil. Réactivez-les depuis ces réglages pour recevoir des alertes.
settings-notifications-push-denied-open-settings = Ouvrir les réglages de l'appareil
settings-notifications-push-enabled-success = Notifications activées sur cet appareil
settings-notifications-push-denied-error = L'autorisation de notification a été refusée
settings-notifications-interrupt-origin-description-native = M'alerter uniquement pour les actions effectuées par des personnes. Les notifications automatiques (dépassements de SLA, prêts en retard, attribution automatique) restent visibles dans la cloche.
settings-notifications-quick-settings-title = Réglages rapides
# MACHINE TRANSLATION, pending native review
settings-notifications-interrupt-origin-title = Interruptions
# MACHINE TRANSLATION, pending native review
settings-notifications-interrupt-origin-label = M'interrompre uniquement pour les personnes
# MACHINE TRANSLATION, pending native review
settings-notifications-interrupt-origin-description = Afficher une notification et une alerte bureau uniquement pour les actions effectuées par des personnes. Les notifications automatiques (dépassements de SLA, prêts en retard, attribution automatique) restent visibles dans la cloche.
settings-notifications-channel-toggle-all-label = Toutes les notifications { $channel }
settings-notifications-column-header = Notification
settings-notifications-load-error = Échec du chargement des préférences de notification
settings-notifications-preference-update-success = Préférence mise à jour
settings-notifications-preference-update-error = Échec de la mise à jour de la préférence
settings-notifications-channel-bulk-success = Toutes les notifications { $channel } { $state ->
    [enabled] activées
   *[disabled] désactivées
}
settings-notifications-info-footer = Les notifications par e-mail sont limitées en fréquence pour éviter de saturer votre boîte de réception. Vous recevrez au plus un e-mail par ticket toutes les 5 minutes.

# Fréquence de notification, canal push + valeurs par défaut admin (2026-07-16)
settings-notifications-frequency-instant = Instantané
# MACHINE TRANSLATION, pending native review
settings-notifications-frequency-quiet = Discret (sans pop-up)
settings-notifications-frequency-digest = Résumé quotidien
settings-notifications-frequency-off = Désactivé
settings-notifications-frequency-mixed = Mixte
settings-notifications-channel-push-name = Push
settings-notifications-channel-push-description = Notifications push mobiles
settings-notifications-channel-bulk-applied = Toutes les notifications { $channel } ont été mises à jour
settings-notifications-locked-hint = Défini par l'administrateur de votre espace de travail
settings-notifications-push-footer = Les notifications push sont envoyées à l'application mobile Nosdesk une fois que vous êtes connecté sur un appareil. Définissez votre préférence dès maintenant, elle s'appliquera automatiquement.
settings-notifications-category-asset-label = Ressources
settings-notifications-category-asset-description = Notifications concernant les ressources, les niveaux de stock et les prêts d'appareils
settings-notifications-type-sla-breached-name = SLA non respecté
settings-notifications-type-sla-breached-description = Lorsqu'un objectif de SLA de réponse ou de résolution d'un ticket n'est pas atteint
settings-notifications-type-loan-due-soon-name = Prêt à rendre bientôt
settings-notifications-type-loan-due-soon-description = Lorsqu'un appareil que vous avez en prêt doit être rendu prochainement
settings-notifications-type-loan-overdue-name = Prêt en retard
settings-notifications-type-loan-overdue-description = Lorsqu'un appareil que vous avez en prêt est en retard
# Notifications d'approbation (machine, à relire par un locuteur natif).
settings-notifications-type-approval-requested-name = Approbation demandée
settings-notifications-type-approval-requested-description = Lorsqu'une demande attend votre approbation
settings-notifications-type-approval-decided-name = Décision d'approbation
settings-notifications-type-approval-decided-description = Lorsque votre demande est approuvée ou refusée
# MACHINE TRANSLATION, pending native review
settings-notifications-type-ticket-awaiting-triage-name = Nouvelle demande
# MACHINE TRANSLATION, pending native review
settings-notifications-type-ticket-awaiting-triage-description = Lorsqu'une nouvelle demande arrive et que personne n'est encore assigné. Pour les propriétaires et les administrateurs.
admin-notification-defaults-title = Paramètres de notification par défaut
# Textes revus des paramètres de notification par défaut (machine, à relire par un locuteur natif).
admin-notification-defaults-description = Définissez comment les membres de cet espace de travail sont notifiés par défaut.
admin-notification-defaults-back-label = Retour à l'administration
admin-notification-defaults-lock-explainer-title = Verrouiller un paramètre par défaut
admin-notification-defaults-lock-explainer-body = Les membres peuvent modifier tout paramètre par défaut que vous laissez déverrouillé. Un paramètre verrouillé s'applique à tous, même aux membres qui l'ont modifié, et apparaît en lecture seule dans leurs paramètres de notification.
admin-notification-defaults-locked-title = Verrouillé. Les membres ne peuvent pas le modifier. Cliquez pour déverrouiller.
admin-notification-defaults-unlocked-title = Déverrouillé. Les membres peuvent le modifier. Cliquez pour verrouiller.
admin-notification-defaults-saved = Paramètre par défaut mis à jour
admin-notification-defaults-error-save = Impossible de mettre à jour le paramètre par défaut
admin-notification-defaults-error-load = Impossible de charger les paramètres de notification par défaut
admin-nav-notification-defaults-title = Paramètres de notification par défaut
admin-nav-notification-defaults-description = Définir les paramètres de notification par défaut de l'espace de travail dont héritent les membres
route-title-admin-notification-defaults = Paramètres de notification par défaut
admin-notification-content-title = Détail des notifications push
admin-notification-content-description = Détaillé affiche le sujet du ticket et l'auteur de l'action. Privé n'affiche que le type de notification, et les membres appuient dessus pour en voir plus. Aucun des deux n'inclut le texte du message.
admin-notification-content-detailed = Détaillé
admin-notification-content-private = Privé
admin-notification-content-saved = Détail des notifications mis à jour
admin-notification-content-error = Impossible de mettre à jour le détail des notifications

# Paramètres : clés d'accès (PasskeySettings)
settings-passkey-section-title = Clés d'accès
settings-passkey-empty-title = Aucune clé d'accès enregistrée
settings-passkey-empty-admin-description = Cet utilisateur n'a enregistré aucune clé d'accès.
settings-passkey-empty-self-description = Connectez-vous avec la biométrie ou une clé de sécurité au lieu d'un mot de passe
settings-passkey-add-button = Ajouter une clé d'accès
settings-passkey-add-another-button = Ajouter une autre clé d'accès
settings-passkey-synced-badge = Synchronisée
settings-passkey-last-used = Dernière utilisation { $date }
settings-passkey-never-used = Jamais utilisée
settings-passkey-rename-tooltip = Renommer la clé d'accès
settings-passkey-delete-tooltip = Supprimer la clé d'accès
settings-passkey-admin-info = L'enregistrement d'une clé d'accès requiert la biométrie ou la clé de sécurité du propriétaire du compte.
settings-passkey-unsupported-title = Navigateur non pris en charge
settings-passkey-unsupported-description = Votre navigateur ne prend pas en charge les clés d'accès (WebAuthn). Veuillez utiliser un navigateur récent comme Chrome, Safari, Firefox ou Edge.
settings-passkey-admin-load-error = Échec du chargement des clés d'accès pour cet utilisateur
settings-passkey-admin-delete-success = Clé d'accès supprimée
settings-passkey-admin-delete-error = Échec de la suppression de la clé d'accès
settings-passkey-add-modal-title = Ajouter une clé d'accès
settings-passkey-add-modal-description = Donnez un nom à votre clé d'accès pour la retrouver plus tard. Votre appareil vous invitera à créer la clé d'accès.
settings-passkey-add-modal-name-label = Nom de la clé d'accès (facultatif)
settings-passkey-add-modal-name-placeholder = par ex. MacBook Pro, iPhone
settings-passkey-modal-cancel = Annuler
settings-passkey-add-modal-create = Créer la clé d'accès
settings-passkey-add-modal-creating = Création...
settings-passkey-rename-modal-title = Renommer la clé d'accès
settings-passkey-rename-modal-name-label = Nom de la clé d'accès
settings-passkey-rename-modal-placeholder = Saisissez un nouveau nom
settings-passkey-rename-modal-save = Enregistrer
settings-passkey-delete-modal-title = Supprimer la clé d'accès
settings-passkey-delete-modal-confirm-prefix = Voulez-vous vraiment supprimer
settings-passkey-delete-modal-confirm-suffix = ? Vous ne pourrez plus utiliser cette clé d'accès pour vous connecter.
settings-passkey-delete-modal-password-label = Saisissez votre mot de passe pour confirmer
settings-passkey-delete-modal-password-placeholder = Votre mot de passe
settings-passkey-delete-modal-confirm = Supprimer la clé d'accès
settings-passkey-admin-delete-modal-confirm-prefix = Voulez-vous vraiment supprimer
settings-passkey-admin-delete-modal-confirm-suffix = ? Cet utilisateur ne pourra plus se connecter avec cette clé d'accès.
settings-passkey-admin-delete-modal-deleting = Suppression...

# Paramètres : sessions actives (SessionsSettings) (machine, à relire par un locuteur natif).
settings-sessions-section-title = Sessions actives
settings-sessions-empty = Aucune session active trouvée.
settings-sessions-unknown-device = Appareil inconnu
settings-sessions-device-label = { $browser } sur { $os }
settings-sessions-current-badge = Cette session
settings-sessions-native-app-badge = Appli
settings-sessions-last-active = Active { $time }
settings-sessions-signed-in = Connexion { $date }
settings-sessions-expires-soon = Expire { $time }
settings-sessions-revoke = Déconnecter
settings-sessions-revoke-aria = Déconnecter { $device }
settings-sessions-revoke-success = Session déconnectée.
settings-sessions-revoke-error = Impossible de déconnecter cette session. Réessayez.
settings-sessions-revoke-others-button = Déconnecter toutes les autres sessions
settings-sessions-revoke-others-modal-title = Déconnecter toutes les autres sessions ?
settings-sessions-revoke-others-modal-description = Cela déconnecte tous les appareils sauf celui-ci.
settings-sessions-modal-cancel = Annuler
settings-sessions-revoke-others-confirm = Déconnecter les autres
settings-sessions-revoke-others-success = Toutes les autres sessions ont été déconnectées.
settings-sessions-revoke-others-success-remembered-kept = Toutes les autres sessions ont été déconnectées. Les navigateurs connectés à votre compte Nosdesk peuvent encore se reconnecter pendant 8 heures au maximum. Pour les en empêcher dès maintenant, déconnectez les autres sessions dans votre compte Nosdesk.
settings-sessions-revoke-others-error = Impossible de déconnecter les autres sessions. Réessayez.

# Confirmer que c'est vous avant une action sensible (ConfirmIdentity, /auth/confirmed) (machine, à relire par un locuteur natif)
step-up-lead = Confirmez que c'est bien vous pour continuer.
step-up-confirmed = Vous avez confirmé que c'est bien vous il y a quelques minutes.
step-up-password-label = Mot de passe
step-up-code-label = Code d'authentification ou code de secours
step-up-passkey-button = Utiliser une clé d'accès
step-up-provider-button = Continuer avec { $name }
step-up-provider-help = Une fenêtre s'ouvre pour vous reconnecter. Revenez ici une fois terminé.
step-up-waiting = En attente de votre connexion…
step-up-try-again = Réessayer
step-up-use-another-way = Utiliser une autre méthode
step-up-choice-password = Utiliser votre mot de passe
step-up-choice-code = Utiliser un code d'authentification ou de secours
step-up-result-cancelled = La connexion a été annulée.
step-up-result-wrong-account = C'était un autre compte. Connectez-vous avec { $email } pour continuer.
step-up-result-wrong-account-no-email = C'était un autre compte. Connectez-vous avec le compte que vous utilisez ici pour continuer.
step-up-result-not-fresh = Votre fournisseur de connexion n'a pas confirmé une connexion récente. Réessayez.
step-up-result-signed-out = Ce navigateur est déconnecté. Reconnectez-vous, puis réessayez.
step-up-result-failed = Impossible de confirmer que c'est bien vous. Réessayez.
step-up-no-methods = Déconnectez-vous, reconnectez-vous, puis réessayez dans les { $minutes ->
    [one] { $minutes } minute
   *[other] { $minutes } minutes
}.
step-up-popup-confirmed = Confirmé. Vous pouvez fermer cette fenêtre.
step-up-popup-close = Vous pouvez fermer cette fenêtre.

# Paramètres : avertissement de modifications non enregistrées (partagé) (machine, à relire par un locuteur natif).
settings-unsaved-leave-title = Abandonner les modifications non enregistrées ?
settings-unsaved-leave-message = Vous avez des modifications non enregistrées sur cette page. Quitter sans enregistrer ?
settings-unsaved-leave-confirm = Abandonner
settings-unsaved-leave-cancel = Continuer la modification

# Authentification : configuration de clé d'accès (PasskeySetup)
auth-passkey-setup-unsupported-title = Clés d'accès indisponibles
auth-passkey-setup-unsupported-insecure = Les clés d'accès nécessitent une connexion sécurisée (HTTPS). Vous êtes actuellement sur une connexion non sécurisée.
auth-passkey-setup-unsupported-browser = Votre navigateur ne prend pas en charge les clés d'accès. Veuillez utiliser un navigateur récent comme Chrome, Safari, Firefox ou Edge, ou choisir l'option application d'authentification à la place.
auth-passkey-setup-heading = Configurer une clé d'accès
auth-passkey-setup-description = Connectez-vous en toute sécurité avec Face ID, Touch ID, Windows Hello ou une clé de sécurité.
auth-passkey-setup-name-label = Nom de la clé d'accès
auth-passkey-setup-name-placeholder = par ex. MacBook Pro, iPhone
auth-passkey-setup-name-hint = Un nom pour identifier cette clé d'accès plus tard
auth-passkey-setup-create-button = Créer la clé d'accès
auth-passkey-setup-creating-button = Création de la clé d'accès...
auth-passkey-setup-device-iphone = iPhone
auth-passkey-setup-device-ipad = iPad
auth-passkey-setup-device-mac = Mac
auth-passkey-setup-device-windows = PC Windows
auth-passkey-setup-device-android = Appareil Android
auth-passkey-setup-device-linux = PC Linux
auth-passkey-setup-device-generic = Cet appareil
auth-passkey-setup-error-session-expired = Session expirée. Veuillez vous reconnecter.
auth-passkey-setup-error-cancelled = L'enregistrement a été annulé ou n'est pas autorisé
auth-passkey-setup-error-already-registered = Cette clé d'accès est déjà enregistrée
auth-passkey-setup-error-cancelled-generic = L'enregistrement a été annulé
auth-passkey-setup-error-generic = Échec de l'enregistrement de la clé d'accès
auth-passkey-setup-success-message = Clé d'accès créée avec succès
auth-passkey-setup-backup-codes-title = Enregistrez vos codes de récupération
auth-passkey-setup-backup-codes-description = Si vous perdez l'accès à votre clé d'accès, vous pouvez utiliser l'un de ces codes pour vous connecter. Chaque code ne peut être utilisé qu'une seule fois.
auth-passkey-setup-backup-codes-copy = Copier
auth-passkey-setup-backup-codes-copied = Copié !
auth-passkey-setup-backup-codes-download = Télécharger
auth-passkey-setup-backup-codes-acknowledge = J'ai enregistré mes codes de récupération
auth-passkey-setup-success-heading = Clé d'accès créée !
auth-passkey-setup-success-description = Votre clé d'accès « { $name } » est prête à être utilisée.
auth-passkey-setup-success-protected-title = Votre compte est protégé
auth-passkey-setup-success-protected-description = La prochaine fois que vous vous connecterez, utilisez simplement votre empreinte, votre visage ou votre clé de sécurité au lieu d'un mot de passe.
auth-passkey-setup-success-cta = Commencer à utiliser Nosdesk !

# Paramètres : adresses e-mail (UserEmailsCard)
settings-emails-section-title = Adresses e-mail
settings-emails-add-button = Ajouter un e-mail
settings-emails-add-form-title = Ajouter une nouvelle adresse e-mail
settings-emails-add-placeholder = email@exemple.com
settings-emails-add-submit = Ajouter
settings-emails-add-submitting = Ajout...
settings-emails-add-cancel = Annuler
settings-emails-empty = Aucune adresse e-mail trouvée
settings-emails-primary-badge = Principale
settings-emails-verified-badge = Vérifiée
settings-emails-unverified-badge = Non vérifiée
settings-emails-type-personal = personnel
settings-emails-source-manual = Ajoutée manuellement
settings-emails-source-microsoft = Microsoft
settings-emails-source-ldap = LDAP
settings-emails-source-sso = Authentification unique
settings-emails-set-primary = Définir comme principale
settings-emails-remove = Supprimer
settings-emails-confirm-title = Supprimer l'adresse e-mail ?
settings-emails-confirm-message = { $email } ne sera plus associée à ce compte.
settings-emails-confirm-label = Supprimer
settings-emails-error-required = L'adresse e-mail est requise
settings-emails-error-invalid-format = Format d'e-mail non valide
settings-emails-add-success = Adresse e-mail ajoutée avec succès
settings-emails-add-error = Échec de l'ajout de l'adresse e-mail
settings-emails-set-primary-success = { $email } définie comme e-mail principal
settings-emails-set-primary-error = Échec de la définition de l'e-mail principal
settings-emails-delete-success = Adresse e-mail supprimée avec succès
settings-emails-delete-error = Échec de la suppression de l'adresse e-mail
# Docs : carte d'article (ArticleCard)
docs-article-card-updated = Mis à jour le { $date }
docs-article-card-edit = Modifier l'article

# Docs : gestion des collections (CollectionManager)
docs-collection-manager-title = Gérer les collections
docs-collection-manager-empty = Aucune collection disponible.
docs-collection-manager-pages = { $count ->
    [one] { $count } page
   *[other] { $count } pages
}
docs-collection-manager-system-badge = Système
docs-collection-manager-cancel = Annuler
docs-collection-manager-save = Enregistrer
docs-collection-manager-saving = Enregistrement...

# Docs : navigateur de collections (CollectionBrowser)
docs-collection-browser-heading = Collections
docs-collection-browser-name-placeholder = Nom de la collection...
docs-collection-browser-cancel = Annuler
docs-collection-browser-create = Créer
docs-collection-browser-pages = { $count ->
    [one] { $count } page
   *[other] { $count } pages
}
docs-collection-browser-groups-count = { $count ->
    [one] { $count } groupe
   *[other] { $count } groupes
}
docs-collection-browser-members-count = { $count ->
    [one] { $count } membre
   *[other] { $count } membres
}
docs-collection-browser-audience-mixed = { $groups } groupes · { $users } membres
docs-collection-browser-system-badge = Système
docs-collection-browser-restricted-badge = Restreinte
docs-collection-browser-empty = Aucune collection pour le moment.

# Docs : élément d'arborescence (CollectionTreeItem)
docs-collection-tree-item-untitled = Sans titre
docs-collection-tree-item-draft = Brouillon
docs-collection-tree-item-override-title = Permissions personnalisées

# Docs : arborescence (CollectionTreeList)
docs-collection-tree-list-empty = Aucune page dans cette collection pour le moment.

# Docs : visibilité de la collection (CollectionVisibilityModal)
docs-collection-visibility-title = Accès à la collection
docs-collection-visibility-description = Choisissez qui peut ouvrir cette collection.
docs-collection-visibility-public = Publique, visible par tous les utilisateurs
docs-collection-visibility-picker-placeholder = Rechercher des utilisateurs et groupes...
docs-collection-visibility-cancel = Annuler
docs-collection-visibility-save = Enregistrer
docs-collection-visibility-saving = Enregistrement...
docs-access-label = Qui peut l'ouvrir
docs-access-everyone = Tout l'espace de travail
docs-access-chosen = Seulement les personnes et groupes choisis
docs-access-admins-only = Seuls les administrateurs peuvent l'ouvrir tant que vous n'ajoutez ni personne ni groupe.

# Sélecteur d'affectation partagé (AssignmentPicker)
assignment-picker-loading = Recherche…
assignment-picker-no-results = Aucun résultat trouvé
assignment-picker-all-selected = Tous les utilisateurs et groupes disponibles sont déjà sélectionnés. Retirez quelqu'un pour en ajouter un autre.
assignment-picker-empty-none = Aucun utilisateur ou groupe disponible
assignment-picker-section-groups = Groupes
assignment-picker-section-users = Utilisateurs

# Docs : menu d'actions (DocumentActionsMenu)
docs-actions-menu-subscribe = S'abonner
docs-actions-menu-unsubscribe = Se désabonner
docs-actions-menu-insights = Statistiques
docs-actions-menu-history = Historique des révisions
docs-actions-menu-verify = Vérification…
docs-actions-menu-print = Imprimer
docs-actions-menu-duplicate = Dupliquer
docs-actions-menu-export = Télécharger en Markdown
docs-actions-menu-move = Déplacer vers...
docs-actions-menu-collections = Collections
docs-actions-menu-archive = Archiver
docs-actions-menu-unarchive = Désarchiver
docs-actions-menu-permissions = Permissions
docs-actions-menu-publish = Publier
docs-actions-menu-unpublish = Dépublier
docs-actions-menu-trash = Mettre à la corbeille
docs-actions-menu-trash-confirm = Confirmer la mise à la corbeille ?
docs-actions-menu-trigger = Actions de la page

# Docs : fil d'Ariane (DocumentationBreadcrumb)
docs-breadcrumb-root = Documentation
docs-breadcrumb-aria = Fil d'Ariane

# Docs : carte (DocumentationCard)
docs-card-children-more = +{ $count } de plus
docs-card-relative-unknown = Inconnu
docs-card-relative-today = Aujourd'hui
docs-card-relative-yesterday = Hier
docs-card-relative-days = il y a { $count }j
docs-card-relative-weeks = il y a { $count }sem.
docs-card-freshness-fresh = Mise à jour récente
docs-card-freshness-recent = Mise à jour cette semaine
docs-card-freshness-stale = Pas de mise à jour récente

# Docs : squelette de carte (DocumentationCardSkeleton)
docs-card-skeleton-label = Chargement des pages

# Docs : squelette de ligne (DocumentationRowSkeleton)
docs-row-skeleton-label = Chargement des pages

# Docs : navigation (DocumentationNav)
docs-nav-starred = Favoris
docs-nav-drafts = Brouillons
docs-nav-empty = Aucun document pour le moment
docs-nav-sort-manual = Manuel
docs-nav-sort-alpha = Alphabétique
docs-nav-sort-recent = Récemment mis à jour
docs-nav-untitled = Sans titre
docs-nav-duplicate-suffix = { $title } (copie)
docs-nav-confirm-delete-collection-title = Supprimer { $name } ?
docs-nav-confirm-delete-collection-fallback = Supprimer la collection ?
docs-nav-confirm-delete-collection-message = Les pages de cette collection seront déplacées vers la corbeille. Vous pouvez les restaurer depuis là.
docs-nav-confirm-delete = Supprimer
docs-nav-menu-open-new-tab = Ouvrir dans un nouvel onglet
docs-nav-menu-copy-link = Copier le lien
docs-nav-menu-copy-md = Copier en Markdown
docs-nav-menu-copy-text = Copier en texte brut
docs-nav-menu-add-child = Ajouter une page enfant
docs-nav-menu-star = Mettre en favori
docs-nav-menu-unstar = Retirer des favoris
docs-nav-menu-subscribe = S'abonner
docs-nav-menu-duplicate = Dupliquer
docs-nav-menu-move = Déplacer vers...
docs-nav-menu-history = Historique des révisions
docs-nav-menu-insights = Statistiques
docs-nav-menu-export-md = Télécharger en Markdown
docs-nav-menu-print = Imprimer
docs-nav-menu-permissions = Permissions
docs-nav-menu-archive = Archiver
docs-nav-menu-restore = Restaurer
docs-nav-menu-trash = Mettre à la corbeille
docs-nav-col-edit = Modifier la collection
docs-nav-col-sort-heading = Trier par
docs-nav-col-permissions = Permissions
docs-nav-col-delete = Supprimer

# Docs : actions de ligne (NavRowActions)
docs-nav-row-more = Plus d'actions pour { $label }
docs-nav-row-add = Ajouter une nouvelle page à { $label }

# Docs : élément de navigation (DocumentationNavItem)
docs-nav-item-draft = Brouillon

# Docs : élément d'arborescence (DocumentationTreeItem)
docs-tree-item-expand = Développer
docs-tree-item-collapse = Réduire

# Docs : élément de sommaire (DocumentationTocItem)
docs-toc-item-untitled = Page sans titre

# Docs : panneau d'aperçu (DocumentInsightsPanel)
docs-insights-title = Aperçu
docs-insights-source-heading = Source
docs-insights-stats-heading = Statistiques
docs-insights-contributors-heading = Contributeurs
docs-insights-created = Créée { $relative }
docs-insights-updated = Mise à jour { $relative }
docs-insights-reading-time = { $minutes ->
    [one] { $minutes } minute de lecture
   *[other] { $minutes } minutes de lecture
}
docs-insights-word-count = { $count } mots
docs-insights-char-count = { $count } caractères
docs-insights-emoji-count = { $count } emoji
docs-insights-contributors-loading = Chargement des contributeurs...
docs-insights-contributors-empty = Aucun contributeur pour le moment.
docs-insights-contributor-role = Contributeur
docs-insights-unknown-user = Utilisateur inconnu
docs-insights-relative-unknown = inconnu
docs-insights-relative-just-now = à l'instant
docs-insights-relative-minutes = il y a { $count } min
docs-insights-relative-hours = il y a { $count } h
docs-insights-relative-days = { $count ->
    [one] il y a { $count } jour
   *[other] il y a { $count } jours
}
docs-insights-relative-months = { $count ->
    [one] il y a { $count } mois
   *[other] il y a { $count } mois
}
docs-insights-relative-years = { $count ->
    [one] il y a { $count } an
   *[other] il y a { $count } ans
}

# Docs : nouvelle collection (CreateCollectionModal)
docs-create-collection-title = Nouvelle collection
docs-create-collection-access-heading = Accès
docs-create-collection-submit = Créer la collection
docs-create-collection-creating = Création…
docs-create-collection-error = Échec de la création. Réessayez.
docs-create-collection-slug-auto-help = Généré à partir du nom. Modifiez pour personnaliser.
docs-create-collection-slug-required = Obligatoire.
docs-create-collection-slug-taken = Cet identifiant URL est déjà utilisé. Choisissez-en un autre.

# Docs : édition de collection (EditCollectionModal)
docs-edit-collection-title = Modifier la collection
docs-edit-collection-name = Nom
docs-edit-collection-slug = Identifiant URL
docs-edit-collection-slug-help = Fragment d'URL pour cette collection. Minuscules, chiffres et tirets uniquement.
docs-edit-collection-icon = Icône
docs-edit-collection-color = Couleur
docs-collection-appearance-title = Apparence de la collection
docs-collection-appearance-preview = Aperçu
docs-collection-appearance-open-aria = Modifier l'icône et la couleur de la collection
docs-edit-collection-description = Description courte
docs-edit-collection-description-placeholder = Slogan facultatif affiché au-dessus de l'aperçu de la collection
docs-edit-collection-description-help = L'aperçu complet se modifie directement sur la page d'accueil de la collection.
docs-edit-collection-require-verification-aria = Exiger la vérification des pages de cette collection
docs-edit-collection-require-verification-label = Exiger la vérification
docs-edit-collection-require-verification-help = Les pages non vérifiées affichent une invite « vérification requise ». À utiliser pour le contenu de conformité comme les politiques et les procédures. Désactivé par défaut, une page non vérifiée reste neutre.
docs-edit-collection-name-required = Le nom est requis.
docs-edit-collection-save-error = Échec de l'enregistrement. Réessayez.
docs-edit-collection-cancel = Annuler
docs-edit-collection-save = Enregistrer les modifications
docs-edit-collection-saving = Enregistrement...

# Docs : déplacement de document (MoveDocumentModal)
docs-move-title = Déplacer le document
docs-move-search-placeholder = Rechercher des pages...
docs-move-root-label = Niveau racine (sans parent)
docs-move-current-badge = Actuel
docs-move-empty-search = Aucune page correspondante.
docs-move-empty = Aucune page disponible.
docs-move-cancel = Annuler
docs-move-action = Déplacer
docs-move-moving = Déplacement...

# Docs : permissions de page (PagePermissionsModal)
docs-page-permissions-title = Permissions de la page
docs-page-permissions-mode-inherit = Hériter des collections
docs-page-permissions-mode-custom = Accès personnalisé
docs-page-permissions-inherit-description = Cette page hérite de la visibilité de ses collections. Les utilisateurs ayant accès à l'une des collections de la page peuvent voir cette page.
docs-page-permissions-no-collections = Dans aucune collection, visible par tous.
docs-page-permissions-custom-description = Sélectionnez les groupes et utilisateurs autorisés à accéder à cette page. Cela remplace les permissions au niveau collection.
docs-page-permissions-picker-placeholder = Rechercher des utilisateurs et groupes...
docs-page-permissions-no-selection-warning = Aucun groupe ni utilisateur sélectionné, seuls les administrateurs pourront voir cette page.
# (machine, à relire par un locuteur natif)
docs-page-permissions-public-label = Afficher aux invités
docs-page-permissions-public-description = Lorsque la documentation publique est activée, tout le monde peut lire cette page dans l'onglet Aide du portail, si elle est publiée et ouverte à tous.
docs-page-permissions-cancel = Annuler
docs-page-permissions-save = Enregistrer
docs-page-permissions-saving = Enregistrement...

# Docs : tickets liés (PageTicketLinksPanel)
docs-page-tickets-heading = Tickets liés
docs-page-tickets-add = Lier un ticket
docs-page-tickets-loading = Chargement...
docs-page-tickets-empty = Aucun ticket lié à cette page pour le moment.
docs-page-tickets-resolved-heading = Résolus
docs-page-tickets-referenced-heading = Référencés
docs-page-tickets-fallback-title = Ticket nº{ $id }
docs-page-tickets-unlink = Délier le ticket nº{ $id }

# Docs : badge d'auteur (DocumentAuthorBadge)
docs-author-badge-fallback-name = Inconnu
docs-author-badge-verifier-fallback = Quelqu'un
docs-author-badge-title-verified = Rédigé par { $author } · vérifié { $relative }
docs-author-badge-title-basic = Rédigé par { $author }
docs-author-badge-popover-aria = Auteur et vérification du document
docs-author-badge-created = Créé
docs-author-badge-author = Auteur
docs-author-badge-last-edited-by = Dernière modification par
docs-author-badge-verification = Vérification
docs-author-badge-state-verified = Vérifié
docs-author-badge-state-stale = Obsolète
docs-author-badge-state-never = Non vérifié
docs-author-badge-last-verified = Dernière vérification
docs-author-badge-verify-prompt-never = Marquer comme vérifié, revérifier tous les :
docs-author-badge-verify-prompt-again = Revérifier tous les :
docs-author-badge-interval-30d = 30 j
docs-author-badge-interval-90d = 90 j
docs-author-badge-interval-180d = 180 j
docs-author-badge-interval-1y = 1 an
docs-author-badge-interval-never = Jamais
docs-author-badge-clear = Effacer la vérification
# Ticket : champs latéraux du détail & en-tête d'impression (TicketDetails).
ticket-detail-title-label = Titre
ticket-detail-source-label = Source
ticket-detail-source-tooltip = Ouvert via { $provider }. Les réponses sont relayées dans le fil.
ticket-detail-source-email = E-mail
# Sources de messagerie hébergées (machine, à relire par un locuteur natif).
ticket-detail-source-email-forward = E-mail (transféré)
ticket-detail-source-email-managed = E-mail (adresse de support)
ticket-detail-source-slack = Slack
ticket-detail-source-teams = Microsoft Teams
ticket-detail-clear-requester = Effacer le demandeur
ticket-detail-add-requester = Ajouter un demandeur
ticket-detail-find-user-placeholder = Rechercher un utilisateur...
ticket-detail-assign-to-placeholder = Attribuer à...
ticket-detail-clear-assignee = Effacer l'attribution
ticket-detail-add-assignee = Ajouter un destinataire
ticket-detail-claim = Prendre
ticket-detail-claim-title = M'attribuer ce ticket
ticket-detail-sla-label = SLA
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-remove = Retirer
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-remove-title = Retirer le SLA pour ce ticket
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-removed = Aucun SLA (retiré)
# MACHINE TRANSLATION, pending native review
ticket-detail-sla-restore = Rétablir
ticket-detail-sla-untimed = Non mesuré
ticket-detail-sla-turn-on = Activer
ticket-detail-sla-paused-target = échéance { $target }
ticket-detail-scheduling-label = Planification
ticket-detail-scheduling-none = Aucune
ticket-detail-scheduling-due-date = Échéance
ticket-detail-scheduling-due-prefix = Échéance { $date }
ticket-detail-scheduling-clear-due = Effacer l'échéance
# Date de début (machine, à relire par un locuteur natif).
ticket-detail-scheduling-start-date = Date de début
ticket-detail-scheduling-start-prefix = Débute { $date }
ticket-detail-scheduling-clear-start = Effacer la date de début
ticket-detail-scheduling-recurrence = Récurrence
ticket-detail-recurrence-none = Non récurrent
ticket-detail-recurrence-daily = Quotidien
ticket-detail-recurrence-weekly = Hebdomadaire
ticket-detail-recurrence-weekdays = Jours ouvrés
ticket-detail-recurrence-monthly = Mensuel
ticket-detail-recurrence-yearly = Annuel
ticket-detail-recurrence-recurring = Récurrent
ticket-detail-recurrence-custom-note = Règle RRULE personnalisée ({ $rule }). Modifiez via l'API.
ticket-detail-recurrence-respawn-note = La clôture de ce ticket génère la prochaine occurrence.
ticket-detail-category-placeholder = Sélectionner une catégorie...
ticket-detail-cycle-label = Cycle
ticket-detail-cycle-tooltip = Cycle { $name } ({ $state })
ticket-detail-resolution-label = Résolution
ticket-detail-resolution-closed = Fermé
ticket-detail-resolution-draft-from-notes = Brouillon depuis les notes
ticket-detail-resolution-draft-from-notes-title = { $count ->
    [one] Ajouter { $count } note interne au brouillon de résolution
   *[other] Ajouter { $count } notes internes au brouillon de résolution
  }
ticket-detail-resolution-placeholder = Qu'est-ce qui a résolu le problème ?
ticket-detail-audit-created = Créé
ticket-detail-audit-created-by = Créé par { $name }
ticket-detail-audit-modified = Mis à jour
ticket-detail-audit-closed = Fermé
ticket-detail-audit-closed-by = Fermé par { $name }
ticket-detail-print-status = Statut
ticket-detail-print-priority = Priorité
ticket-detail-print-category = Catégorie
ticket-detail-print-requester = Demandeur
ticket-detail-print-assignee = Attribué à
ticket-detail-print-created = Créé
ticket-detail-print-modified = Modifié
ticket-detail-print-unassigned = Non attribué
ticket-detail-print-unknown = Inconnu
ticket-detail-print-logo-alt = Logo
ticket-detail-print-qr-alt = QR Code du ticket
ticket-detail-print-qr-label = Scannez pour ouvrir
# Étiquettes d'impression du ticket (machine, à relire par un locuteur natif).
ticket-detail-print-due = Échéance
ticket-detail-print-closed = Clôturé
ticket-detail-print-sla = SLA
ticket-detail-print-cycle = Cycle
ticket-detail-print-source = Source
ticket-detail-print-tags = Étiquettes
ticket-detail-print-watchers = Observateurs
ticket-detail-print-resolution = Résolution
ticket-detail-print-projects = Projets
ticket-detail-print-assets = Équipements
ticket-detail-print-linked = Tickets liés
ticket-detail-print-docs = Documentation
ticket-detail-print-asset-fallback = Équipement sans nom

# Ticket : commentaires & pièces jointes (CommentsAndAttachments).
ticket-comments-section-title = Commentaires et pièces jointes
ticket-comments-drop-files = Déposez les fichiers ici
ticket-comments-unknown-author = Inconnu
ticket-comments-internal-banner = Visible par l'équipe uniquement. Non transmis via le canal du ticket.
ticket-comments-placeholder-public = Répondre au demandeur... (@ pour mentionner, # pour un ticket)
ticket-comments-placeholder-internal = Ajouter une note interne... (@ pour mentionner, # pour un ticket)
ticket-comments-record-voice = Enregistrer une note vocale
ticket-comments-upload-file = Téléverser un fichier
ticket-comments-visibility-group = Visibilité de la réponse
ticket-comments-public-reply = Public
ticket-comments-public-reply-title = Envoyé au demandeur via le canal du ticket
ticket-comments-internal-note = Interne
ticket-comments-internal-note-title = Visible uniquement par les agents ; jamais transmis via le canal du ticket
ticket-comments-submit-reply = Envoyer la réponse
# MACHINE TRANSLATION, pending native review
ticket-comments-link-suggestion = Lier { $ticket } comme ticket associé ?
ticket-comments-link-suggestion-accept = Lier
ticket-comments-link-suggestion-dismiss = Ignorer
ticket-comments-submit-note = Ajouter la note
ticket-comments-voice-note-filename = Note vocale { $date }
ticket-comments-filter-group = Filtre de visibilité des commentaires
ticket-comments-filter-all = Tous ({ $count })
ticket-comments-filter-public = Publics ({ $count })
ticket-comments-filter-internal = Internes ({ $count })
ticket-comments-badge-internal = Interne
# Réponse en cours d'envoi ou non envoyée (machine, à relire par un locuteur natif).
ticket-comments-sending = Envoi…
ticket-comments-send-failed =
    { $kind ->
        [note] Votre note n'a pas été envoyée. Réessayez.
       *[reply] Votre réponse n'a pas été envoyée. Réessayez.
    }
# Réponse envoyée sans certains fichiers (machine, à relire par un locuteur natif).
ticket-comments-attachments-missing =
    { $kind ->
        [note] Votre note a été envoyée, mais certains de ses fichiers n'ont pas été joints.
       *[reply] Votre réponse a été envoyée, mais certains de ses fichiers n'ont pas été joints.
    }
# Réponse non envoyée et non conservée après un changement d'espace (machine, à relire par un locuteur natif).
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-too-large =
    { $kind ->
        [note] Votre note n'a pas été envoyée : ses pièces jointes sont trop volumineuses. Retirez-en et réessayez.
       *[reply] Votre réponse n'a pas été envoyée : ses pièces jointes sont trop volumineuses. Retirez-en et réessayez.
    }
# MACHINE TRANSLATION, pending native review
ticket-comments-attachment-too-large = { $name } est trop volumineux pour être joint. Les fichiers peuvent faire jusqu'à { $limit } Mo.
# MACHINE TRANSLATION, pending native review
# MACHINE TRANSLATION, pending native review
ticket-comments-attachment-type-not-allowed = { $name } ne peut pas être joint : ce type de fichier n'est pas autorisé.
# MT: pending native review (fr-FR)
ticket-comments-upload-waiting = En attente d'envoi
# MT: pending native review (fr-FR)
ticket-comments-upload-uploading = Envoi en cours
# MT: pending native review (fr-FR)
ticket-comments-upload-percent = Envoi : { $percent } %
# MT: pending native review (fr-FR)
ticket-comments-upload-progress-label = Envoi de { $name }
# MT: pending native review (fr-FR)
ticket-comments-upload-cancel-label = Annuler l'envoi de { $name }
# MT: pending native review (fr-FR)
ticket-comments-upload-retry = Réessayer
# MT: pending native review (fr-FR)
ticket-comments-upload-too-large = { $name } est trop volumineux pour être joint.
# MT: pending native review (fr-FR)
ticket-comments-upload-invalid-name = Le nom de { $name } ne peut pas être utilisé. Renommez-le et réessayez.
# MT: pending native review (fr-FR)
ticket-comments-upload-busy = Le serveur est occupé par d'autres envois. Réessayez dans un instant.
# MT: pending native review (fr-FR)
ticket-comments-upload-offline = { $name } n'a pas été envoyé : le serveur est injoignable. Vérifiez votre connexion et réessayez.
# MT: pending native review (fr-FR)
ticket-comments-upload-failed = { $name } n'a pas été envoyé. Réessayez.
# MT: pending native review (fr-FR)
ticket-comments-submit-waiting-uploads = En attente de la fin de l'envoi des fichiers
# MT: pending native review (fr-FR)
ticket-comments-submit-failed-uploads = Réessayez ou retirez les fichiers qui n'ont pas été envoyés
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-file-type =
    { $kind ->
        [note] Votre note n'a pas été envoyée : { $name } ne peut pas être joint, car ce type de fichier n'est pas autorisé. Retirez-le et réessayez.
       *[reply] Votre réponse n'a pas été envoyée : { $name } ne peut pas être joint, car ce type de fichier n'est pas autorisé. Retirez-le et réessayez.
    }
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-file-name =
    { $kind ->
        [note] Votre note n'a pas été envoyée : le nom de { $name } ne peut pas être utilisé. Renommez le fichier et réessayez.
       *[reply] Votre réponse n'a pas été envoyée : le nom de { $name } ne peut pas être utilisé. Renommez le fichier et réessayez.
    }
# MACHINE TRANSLATION, pending native review
ticket-comments-send-failed-offline =
    { $kind ->
        [note] Votre note n'a pas été envoyée : le serveur est injoignable. Vérifiez votre connexion et réessayez.
       *[reply] Votre réponse n'a pas été envoyée : le serveur est injoignable. Vérifiez votre connexion et réessayez.
    }
ticket-comments-send-failed-not-kept =
    { $kind ->
        [note] Votre note n'a pas été envoyée. Elle n'a pas pu être conservée, car vous avez changé d'espace de travail.
       *[reply] Votre réponse n'a pas été envoyée. Elle n'a pas pu être conservée, car vous avez changé d'espace de travail.
    }
ticket-comments-badge-forwarded = Transféré
ticket-comments-badge-forwarded-title = Un agent a transféré cet e-mail dans le helpdesk
# Répondu à la source, import d'un helpdesk (machine, à relire par un locuteur natif)
ticket-comments-imported-as = en tant que { $name } sur { $source }
ticket-comments-action-download = Télécharger
ticket-comments-action-delete-comment = Supprimer le commentaire
ticket-comments-action-delete-voice = Supprimer le message vocal
ticket-comments-audio-default = Audio
ticket-comments-audio-voice-message = Message vocal
ticket-comments-show-quoted-thread = Afficher le fil cité
ticket-comments-show-quoted-reply = { $lines ->
    [one] Afficher la réponse citée ({ $lines } ligne)
   *[other] Afficher la réponse citée ({ $lines } lignes)
  }
ticket-comments-show-original = Afficher le message d'origine
ticket-comments-show-original-title = Ouvrir la source RFC-822 brute dans un nouvel onglet

# Ticket : journal d'activité (TicketActivity).
ticket-activity-section-title = Activité
ticket-activity-load-error = Échec du chargement de l'activité
ticket-activity-load-more-error = Échec du chargement d'activité supplémentaire
ticket-activity-empty = Aucune activité pour l'instant.
ticket-activity-load-more = Charger l'historique plus ancien
ticket-activity-loading = Chargement…
# MT: pending native review
ticket-activity-show-more = Afficher { $count } de plus
# MT: pending native review
ticket-activity-show-less = Afficher moins
ticket-activity-actor-someone = Quelqu'un
ticket-activity-actor-system = Système
# MT: pending native review
actor-via-mcp = via MCP
actor-via-mcp-title = Effectué par un agent IA connecté à Nosdesk avec l'accès de cette personne
ticket-activity-actor-support = Support Nosdesk
ticket-activity-actor-sender = Expéditeur
ticket-activity-actor-email-aria = Expéditeur de l'e-mail
ticket-activity-actor-portal-aria = Soumission via le portail public
ticket-activity-actor-portal-label = le portail public
ticket-activity-channel-email = e-mail
ticket-activity-channel-slack = Slack
ticket-activity-channel-teams = Microsoft Teams
ticket-activity-channel-discord = Discord
ticket-activity-actor-title-subject = { $name } — Objet : { $subject }
ticket-activity-to-assignee = à { $name }
# MACHINE TRANSLATION, pending native review
ticket-activity-made-changes = a effectué { $count } { $count ->
    [one] modification
   *[other] modifications
}
ticket-activity-phrase-created = a créé ce ticket
ticket-activity-phrase-opened-via = a ouvert ce ticket via { $channel }
ticket-activity-phrase-submitted-via = a soumis ce ticket via { $channel }
ticket-activity-phrase-deleted = a supprimé ce ticket
ticket-activity-phrase-status-set = a défini le statut sur { $name }
ticket-activity-phrase-status-changed = a changé le statut
ticket-activity-phrase-reassigned = a réattribué ce ticket
ticket-activity-phrase-unassigned = a retiré l'attribution de ce ticket
ticket-activity-phrase-priority-set = a défini la priorité sur { $priority }
ticket-activity-phrase-priority-changed = a changé la priorité
ticket-activity-phrase-renamed = a renommé le ticket en « { $title } »
ticket-activity-phrase-renamed-plain = a renommé le ticket
ticket-activity-phrase-category-changed = a changé la catégorie
ticket-activity-phrase-verification-changed = a mis à jour l'état de vérification
ticket-activity-phrase-tags-added = { $count ->
    [one] a ajouté une étiquette
   *[other] a ajouté { $count } étiquettes
  }
ticket-activity-phrase-tags-removed = { $count ->
    [one] a retiré une étiquette
   *[other] a retiré { $count } étiquettes
  }
ticket-activity-phrase-tags-updated = a mis à jour les étiquettes
ticket-activity-phrase-resolution-changed = a mis à jour les notes de résolution
ticket-activity-phrase-rated-fixed = a indiqué que c'est réglé
ticket-activity-phrase-rated-not-fixed = a indiqué avoir encore besoin d'aide
ticket-activity-phrase-watcher-self-start = a commencé à suivre ce ticket
ticket-activity-phrase-watcher-self-auto = a commencé à suivre (abonnement automatique à la première réponse)
ticket-activity-phrase-watcher-self-stop = a arrêté de suivre ce ticket
ticket-activity-phrase-watcher-added-named = a ajouté { $name } comme observateur
ticket-activity-phrase-watcher-added = a ajouté un observateur
ticket-activity-phrase-watcher-removed-named = a retiré { $name } des observateurs
ticket-activity-phrase-watcher-removed = a retiré un observateur
ticket-activity-phrase-updated = a mis à jour le ticket
ticket-activity-phrase-internal-note = a ajouté une note interne
ticket-activity-phrase-replied-via = a répondu via { $channel }
ticket-activity-phrase-comment-via = a ajouté un commentaire via { $channel }
ticket-activity-phrase-commented = a commenté ce ticket
ticket-activity-phrase-comment-deleted = a supprimé un commentaire
# MT: pending native review
ticket-activity-phrase-loan-issued = a prêté un appareil à { $borrower }
# MT: pending native review
ticket-activity-phrase-loan-issued-plain = a prêté un appareil
# MT: pending native review
ticket-activity-phrase-loan-returned = a retourné un appareil prêté
ticket-activity-phrase-referenced = a mentionné ce ticket dans
ticket-activity-phrase-referenced-internal = a mentionné ce ticket dans une note interne sur
# MT: pending native review
ticket-activity-phrase-place-set = a défini le lieu
# MT: pending native review
ticket-activity-phrase-place-changed = a modifié le lieu
# MT: pending native review
ticket-activity-phrase-place-removed = a retiré le lieu
ticket-activity-phrase-generic = a effectué une modification

# Ticket : sélecteur d'étiquettes (TicketTagsField).
ticket-field-tags-label = Étiquettes
ticket-field-tags-add = Ajouter une étiquette
ticket-field-tags-remove = Retirer { $name }
ticket-field-tags-picker-placeholder = Rechercher ou créer une étiquette…
ticket-field-tags-loading = Chargement…
ticket-field-tags-no-match = Aucune étiquette correspondante.
ticket-field-tags-create = Créer « { $name } »
ticket-field-tags-creating = Création…
ticket-field-tags-done = Terminé

# Ticket : observateurs (TicketWatchersField).
ticket-field-watchers-label = Observateurs
ticket-field-watchers-watching = Suivi
ticket-field-watchers-watch = Suivre
ticket-field-watchers-watch-title = Suivre ce ticket pour recevoir les mises à jour
ticket-field-watchers-unwatch-title = Arrêter de suivre ce ticket
ticket-field-watchers-notify-internal = Notifier sur les notes internes
ticket-field-watchers-notify-internal-hint = Recevoir une alerte sur les réponses privées du personnel
ticket-field-watchers-public-only = Réponses publiques uniquement
ticket-field-watchers-prefs-title = Préférences de notification
ticket-field-watchers-toggle-on = ACTIVÉ
ticket-field-watchers-toggle-off = DÉSACTIVÉ
ticket-field-watchers-pref-load-error = Échec du chargement de la préférence
ticket-field-watchers-pref-save-error = Échec de l'enregistrement de la préférence
ticket-field-watchers-overflow-title = { $count ->
    [one] { $count } de plus
   *[other] { $count } de plus
  }
ticket-field-watchers-manage = Ajouter ou retirer des observateurs
ticket-field-watchers-add-placeholder = Ajouter un observateur…
ticket-field-watchers-remove = Retirer l'observateur
ticket-field-watchers-empty = Personne ne suit ce ticket.
ticket-field-watchers-done = Terminé
ticket-field-watchers-add-failed = L'observateur n'a pas été ajouté.
ticket-field-watchers-remove-failed = L'observateur n'a pas été retiré.

# Ticket : ligne d'appareils (TicketDevicesField).
ticket-field-devices-label = Actifs
ticket-field-devices-add = Ajouter un actif
ticket-field-devices-detach = Détacher l'actif
ticket-field-devices-fallback-name = Actif n°{ $id }
ticket-field-devices-title-with-model = { $hostname } · { $model }

ticket-asset-usage-heading = Asset usage
ticket-asset-usage-empty-no-stock = No stock-tracked assets linked to this ticket.
ticket-asset-usage-empty-no-history = No usage recorded yet.
ticket-asset-usage-quantity-placeholder = Used (in { $unit })
ticket-asset-usage-notes-placeholder = Notes (optional)
ticket-asset-usage-load-failed = Failed to load usage history
ticket-asset-usage-record-failed = Failed to record usage
# MACHINE TRANSLATION, pending native review
ticket-asset-usage-record = Enregistrer l'utilisation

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
asset-detail-stock-not-tracked = Non suivi
asset-detail-section-physical-context = Contexte physique
asset-detail-physical-context-help = Utilisez l'emplacement, les champs de stock et les attributs propres au type pour décrire où se trouve cet actif et comment il est géré.
asset-detail-photo-placeholder-title = Ajoutez des photos après la création
asset-detail-photo-placeholder-description = Enregistrez d'abord l'actif, puis joignez des photos depuis sa page de détail.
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
asset-detail-kind-change-title = Changer le type d'actif ?
asset-detail-kind-change-confirm-label = Changer le type
asset-detail-kind-change-failed = Failed to change kind
asset-detail-low-stock-warning = Low stock: { $quantity } { $unit } remaining (threshold { $threshold }).
asset-low-stock-toast-title = Low stock: { $name }
asset-low-stock-toast-body = { $quantity } { $unit } remaining (threshold { $threshold }).
# MACHINE TRANSLATION, pending native review
asset-media-heading = Photos et fichiers
asset-media-description = Les photos sont rattachées à cet actif et visibles par les membres de l'espace de travail.
asset-media-add = Ajouter des photos ou des fichiers
asset-media-loading = Chargement des photos…
asset-media-empty-title = Aucune photo ni aucun fichier joint
asset-media-empty-description = Ajoutez des photos de référence, ou des documents comme des rapports d'intervention, des factures et des manuels (PDF, Office, texte).
asset-media-load-failed = Échec du chargement des photos de l'actif
asset-media-upload-failed = Échec de l'envoi des fichiers de l'actif
asset-media-delete-failed = Échec de la suppression du fichier de l'actif
asset-media-delete-aria = Supprimer { $name }
asset-media-download-aria = Télécharger { $name }
asset-media-files-heading = Fichiers

# Asset lifecycle status labels. DRAFT: machine-translated, pending native review.
asset-status-in-service = En service
asset-status-in-stock = En stock
asset-status-on-order = En commande
asset-status-in-transit = En transit
asset-status-in-repair = En réparation
asset-status-on-loan = En prêt
asset-status-retired = Retiré
asset-status-lost = Perdu
asset-status-disposed = Éliminé
asset-status-unknown = Inconnu
# MACHINE TRANSLATION, pending native review
asset-move-refused-same-status = La ressource a déjà le statut demandé
asset-move-refused-terminal = Une ressource éliminée ne peut plus changer de statut ; l'élimination est définitive
asset-move-refused-loan-owned = La ressource est en prêt ; retournez le prêt pour changer son statut
asset-move-refused-needs-active-loan = Le statut En prêt est défini en émettant un prêt ; aucun prêt actif n'est à rétablir
asset-move-refused-not-loanable = Une ressource au statut { $status } ne peut pas être prêtée
asset-move-refused-not-on-loan = La ressource n'est pas en prêt, le prêt ne peut donc pas être retourné
asset-move-refused-needs-disposal = L'élimination d'une ressource exige un enregistrement d'élimination
asset-move-refused-disposal-not-allowed = Un enregistrement d'élimination n'est accepté que lors de l'élimination d'une ressource
asset-move-refused-start-only = Le statut { $status } n'est défini qu'à la création d'une ressource ; une ressource ne peut pas y revenir
asset-move-refused-start-on-loan = Une ressource ne peut pas être créée en prêt ; prêtez-la après l'avoir créée
asset-move-refused-wrong-category = Ce statut nommé n'appartient pas à { $status }
asset-move-refused-status-archived = Ce statut nommé est archivé ; restaurez-le pour y déplacer des ressources
asset-move-refused-status-not-for-kind = Ce statut nommé n'est pas proposé pour ce type de ressource

asset-lifecycle-heading = Historique des statuts
asset-lifecycle-description = Suivez les changements de statut opérationnel tels que les réparations, les prêts et la mise hors service.
asset-lifecycle-current-label = Statut actuel
asset-lifecycle-change-status = Changer le statut
# MT: pending native review
asset-lifecycle-disposed-final = La mise au rebut est définitive
# MT: pending native review
asset-state-label = État actuel
# MT: pending native review
asset-state-since = Depuis le { $date }
# MT: pending native review
asset-loan-heading = Prêts
# MT: pending native review
asset-loan-loan-out = Prêter
# MT: pending native review
asset-loan-return = Retourner
# MT: pending native review
asset-loan-borrower = Emprunteur
# MT: pending native review
asset-loan-select-borrower = Sélectionner un emprunteur
# MT: pending native review
asset-loan-due-back-optional = Date de retour (facultatif)
# Dates de prêt (machine, à relire par un locuteur natif).
# Période de prêt (machine, à relire par un locuteur natif).
asset-loan-period-label = Période de prêt
asset-loan-period-hint = Quand l'appareil a été remis, et quand il doit être rendu. Laissez la date de retour vide pour un prêt sans échéance.
# MT: pending native review
asset-loan-ticket-field = Ticket
# MT: pending native review
asset-loan-ticket-field-placeholder = ex. 1234
# Sélecteur de ticket (machine, à relire par un locuteur natif).
asset-loan-ticket-link = Associer un ticket
asset-loan-ticket-clear = Retirer le ticket
ticket-picker-title = Sélectionner un ticket
ticket-picker-search-placeholder = Rechercher des tickets…
ticket-picker-create-new = Créer un ticket
ticket-picker-empty = Aucun ticket
ticket-picker-empty-search = Aucun ticket ne correspond à votre recherche
ticket-picker-error = Échec du chargement des tickets
ticket-picker-create-failed = Échec de la création du ticket
ticket-picker-untitled = Ticket sans titre
# MT: pending native review
asset-loan-notes = Notes
# MT: pending native review
asset-loan-issue-title = Prêter l'appareil
# MT: pending native review
asset-loan-return-title = Retourner l'appareil
# MT: pending native review
asset-loan-return-body = Retourner cet appareil de { $name } ?
# MT: pending native review
asset-loan-return-notes = Notes de retour (facultatif)
# MT: pending native review
asset-loan-cancel = Annuler
# MT: pending native review
asset-loan-loaned-relative = Prêté { $when }
# MT: pending native review
asset-loan-ticket = Ticket n°{ $id }
# MT: pending native review
asset-loan-unknown-borrower = Emprunteur inconnu
# MT: pending native review
asset-loan-deleted-borrower = Utilisateur supprimé
# MT: pending native review
asset-loan-due-overdue = En retard de { $days } { $days ->
    [one] jour
   *[other] jours
}
# MT: pending native review
asset-loan-due-today = À rendre aujourd'hui
# MT: pending native review
asset-loan-due-soon = À rendre dans { $days } jours
# MT: pending native review
asset-loan-due-on = À rendre le { $date }
# MT: pending native review
asset-loan-range = { $from } à { $to }
# asset-loan-fact-loaned (machine, à relire par un locuteur natif).
asset-loan-fact-loaned = Prêté le
# MT: pending native review
asset-loan-failed = Une erreur s'est produite. Veuillez réessayer.
# MT: pending native review
asset-loan-ticket-heading = Appareils prêtés
# MT: pending native review
asset-loan-device-fallback = Appareil n°{ $id }
# MT: pending native review
asset-loan-returned-on = retourné le { $date }
# MT: pending native review
asset-loan-device = Appareil
# MT: pending native review
asset-loan-device-search = Rechercher des appareils…
# MT: pending native review
asset-loan-change = Modifier
# MT: pending native review
asset-loan-loading = Chargement…
# MT: pending native review
asset-loan-no-loanable = Aucun appareil disponible
# MT: pending native review
asset-loan-load-error = Impossible de charger les prêts.
asset-lifecycle-empty-title = Aucune transition pour le moment
asset-lifecycle-empty-description = Les changements de statut apparaîtront ici une fois enregistrés.
asset-lifecycle-transition-failed = Échec du changement de statut de l'actif

asset-lifecycle-modal-title = Changer le statut de l'actif
asset-lifecycle-modal-to-status = Nouveau statut
asset-lifecycle-modal-reason = Motif
asset-lifecycle-modal-reason-placeholder = Note facultative sur ce changement
asset-lifecycle-modal-ticket = Ticket lié
asset-lifecycle-modal-ticket-placeholder = N° de ticket (facultatif)
asset-lifecycle-modal-submit = Enregistrer la transition
asset-lifecycle-modal-cancel = Annuler

asset-lifecycle-meta-vendor = Prestataire de réparation
asset-lifecycle-meta-rma = Numéro RMA
asset-lifecycle-meta-offsite = Envoyé hors site
asset-lifecycle-meta-expected-return = Retour prévu

# Asset disposal fields. DRAFT: machine-translated, pending native review.
asset-disposal-method = Méthode d'effacement
asset-disposal-method-clear = Effacement
asset-disposal-method-purge = Purge
asset-disposal-method-destroy = Destruction
asset-disposal-method-none = Aucune
asset-disposal-data-bearing = Contient des données
asset-disposal-itad-vendor = Prestataire ITAD
asset-disposal-notes = Notes
asset-disposal-record-heading = Fiche d'élimination
asset-disposal-data-bearing-yes = Oui
asset-disposal-data-bearing-no = Non
asset-lifecycle-meta-loaned-to = Prêté à
asset-lifecycle-meta-due-back = Date de retour

asset-lifecycle-timeline-transition = { $from } vers { $to }
asset-lifecycle-timeline-initial = Défini sur { $to }
# MT: pending native review (fr-FR)
asset-lifecycle-timeline-imported = Importé avec le statut { $to }
asset-lifecycle-timeline-actor = par { $name }
asset-lifecycle-timeline-unknown-actor = Inconnu
asset-lifecycle-timeline-ticket = Ticket n°{ $id }
asset-lifecycle-timeline-vendor = Prestataire : { $vendor }
asset-lifecycle-timeline-rma = RMA : { $rma }
asset-lifecycle-timeline-offsite = Envoyé hors site
asset-lifecycle-timeline-expected-return = Retour prévu : { $date }
asset-lifecycle-timeline-loaned-to = Prêté à : { $name }
asset-lifecycle-timeline-due-back = Date de retour : { $date }

asset-media-lightbox-previous = Photo précédente
asset-media-lightbox-next = Photo suivante
asset-media-caption-edit-aria = Modifier la légende de { $name }
asset-media-caption-placeholder = Légende (facultatif)
asset-media-caption-save = Enregistrer
asset-media-caption-cancel = Annuler
asset-media-caption-failed = Échec de l'enregistrement de la légende
asset-media-reorder-failed = Échec du réordonnancement des photos

# Asset list: low-stock badge surfaced on each row.
assets-list-low-stock-badge = Low stock
assets-list-low-stock-tooltip = { $quantity } { $unit } remaining (threshold { $threshold }).

# Ticket : tickets liés (TicketLinkedTicketsField).
ticket-field-linked-tickets-label = Tickets liés
ticket-field-linked-tickets-add = Lier un ticket
ticket-field-linked-tickets-drop = Déposer pour lier

# Ticket : projets (TicketProjectsField).
ticket-field-projects-label = Projets
ticket-field-projects-add = Ajouter à un projet
ticket-field-projects-remove = Retirer du projet
ticket-field-projects-fallback = Projet n°{ $id }

# Ticket : documentation liée (TicketLinkedDocs).
ticket-field-docs-label = Documentation
ticket-field-docs-add = Enregistrer comme doc
ticket-field-docs-resolves-title = { $title } · résout ce ticket

# Ticket : puces / badges.
ticket-chip-remove = Retirer { $label }
ticket-chip-sidebar-remove = Retirer
ticket-chip-linked-ticket-fallback = Ticket n°{ $id }
ticket-chip-linked-ticket-title = n°{ $id } · { $title }
ticket-chip-unlink-ticket = Délier le ticket
ticket-chip-gap-flagged = Signalé pour documentation
ticket-chip-gap-view-queue = Voir la file →
ticket-chip-gap-remove-flag = Retirer le signalement
ticket-chip-preview-priority = Priorité
ticket-chip-preview-created = Créé
ticket-chip-preview-requester = Demandeur
ticket-chip-preview-assignee = Attribué à
ticket-chip-preview-unassigned = Non attribué
ticket-chip-preview-unlink = Délier le ticket
ticket-chip-device-warranty-active = Active
ticket-chip-device-warranty-warning = Avertissement
ticket-chip-device-warranty-expired = Expirée
ticket-chip-device-remove = Supprimer l'actif
ticket-chip-device-view-title = Voir l'actif
ticket-chip-device-unnamed = Actif sans nom
ticket-chip-device-field-serial = N° de série
ticket-chip-device-field-model = Modèle
ticket-chip-device-field-manufacturer = Fabricant
ticket-chip-device-field-hostname = Nom d'hôte
ticket-chip-device-value-na = N/D
ticket-chip-device-value-unknown = Inconnu
ticket-chip-device-copy-tooltip = Cliquez pour copier
ticket-chip-device-copied = Copié !

# Ticket : sélecteur statut/priorité/catégorie (CustomDropdown).
ticket-chip-dropdown-select = Sélectionner...
ticket-chip-dropdown-status = Sélectionner un statut
ticket-chip-dropdown-priority = Sélectionner une priorité
ticket-chip-dropdown-category = Sélectionner une catégorie
ticket-chip-dropdown-option = Sélectionner une option
# Admin : notice de configuration par variables d'environnement
admin-env-notice-title = Configuration par variables d'environnement
admin-env-notice-prefix = Les paramètres sont configurés via des variables d'environnement dans votre fichier
admin-env-notice-suffix = ou l'environnement Docker.

# Admin : carte d'informations système (SystemInfoCard)
admin-system-info-title = Informations système
admin-system-info-version = Version
admin-system-info-environment = Environnement
admin-system-info-uptime = Disponibilité
admin-system-info-update-to = Mettre à jour vers { $version }
admin-system-info-uptime-days = { $count } j
admin-system-info-uptime-hours = { $count } h
admin-system-info-uptime-minutes = { $count } min
admin-system-info-uptime-seconds = { $count } s

# Admin : éditeur de catégories (CategoryEditPanel)
admin-categories-edit-title-edit = Modifier la catégorie
admin-categories-edit-title-create = Créer une catégorie
admin-categories-edit-delete-tooltip = Supprimer la catégorie
admin-categories-edit-close-tooltip = Fermer le panneau
admin-categories-edit-name-label = Nom
admin-categories-edit-name-placeholder = Saisir le nom de la catégorie
admin-categories-edit-description-label = Description
admin-categories-edit-description-placeholder = Description facultative
admin-categories-edit-icon-label = Icône
admin-categories-edit-icon-folder = Dossier
admin-categories-edit-icon-tag = Étiquette
admin-categories-edit-icon-bug = Anomalie
admin-categories-edit-icon-settings = Paramètres
admin-categories-edit-icon-idea = Idée
admin-categories-edit-icon-question = Question
admin-categories-edit-icon-alert = Alerte
admin-categories-edit-icon-star = Étoile
admin-categories-edit-color-label = Couleur
admin-categories-edit-active-label = Actif
admin-categories-requester-visible-label = Proposer comme type de demande
admin-categories-requester-visible-hint = Les demandeurs peuvent le choisir en ouvrant une demande. La description les aide à choisir.
admin-categories-edit-visibility-label = Visible aux groupes
admin-categories-edit-visibility-hint = (laisser vide pour public)
admin-categories-edit-visibility-toggle-aria = Basculer la visibilité pour { $name }
admin-categories-edit-member-count = { $count ->
    [one] { $count } membre
   *[other] { $count } membres
    }
admin-categories-edit-no-groups = Aucun groupe disponible. Créez d'abord des groupes.
admin-categories-edit-cancel = Annuler
admin-categories-edit-save = Enregistrer les modifications
admin-categories-edit-create = Créer la catégorie

# Admin : configuration des groupes (GroupConfigurationPanel)
admin-groups-config-subtitle = Configuration du groupe
admin-groups-config-delete-tooltip = Supprimer le groupe
admin-groups-config-close-tooltip = Fermer le panneau
admin-groups-config-source-microsoft = Microsoft Entra ID
admin-groups-config-managed-by = Géré par { $source }
admin-groups-config-last-synced = Dernière synchronisation le { $date }
admin-groups-config-unmanage = Reprendre la gestion
admin-groups-config-unmanage-processing = Traitement...
admin-groups-config-sync-settings = Paramètres de synchronisation
admin-groups-config-general = Informations générales
admin-groups-config-name-label = Nom
admin-groups-config-name-placeholder = Saisir le nom du groupe
admin-groups-config-description-label = Description
admin-groups-config-description-placeholder = Description facultative
admin-groups-config-color-label = Couleur
admin-groups-config-save-changes = Enregistrer les modifications
admin-groups-config-members = Membres
admin-groups-config-no-members = Aucun membre
admin-groups-config-devices = Actifs
admin-groups-config-device-sn = N° de série : { $sn }
admin-groups-config-no-devices = Aucun actif
admin-groups-config-included-in = Inclus dans
admin-groups-config-included-groups = Groupes inclus
admin-groups-config-includes-hint = Les membres des groupes inclus sont considérés comme membres de ce groupe pour la visibilité, l'accès et l'attribution.
admin-groups-config-source-direct = Direct
admin-groups-config-source-via = via
admin-groups-config-source-also-via = également via
admin-groups-config-section-assigned = Affectés
admin-groups-config-section-included-via = Inclus via les groupes
admin-groups-config-section-not-assigned = Non affectés
admin-groups-config-search-users = Rechercher des utilisateurs...
admin-groups-config-search-devices = Rechercher des actifs par nom, hôte, numéro de série...
admin-groups-config-search-groups = Rechercher des groupes...
admin-groups-config-no-users-found = Aucun utilisateur trouvé
admin-groups-config-no-devices-found = Aucun actif trouvé
admin-groups-config-no-groups-found = Aucun groupe trouvé
admin-groups-config-synced-badge = Synchronisé
# TODO native-review fr-FR for the key below.
admin-groups-config-synced-intune-tooltip = Synchronisé depuis Microsoft Entra ID
admin-groups-config-selected-count = { $count } sélectionné(s)
admin-groups-config-member-count = { $count ->
    [one] { $count } membre
   *[other] { $count } membres
    }
admin-groups-config-save-members = Enregistrer les membres
admin-groups-config-save-devices = Enregistrer les actifs
admin-groups-config-save-includes = Enregistrer les groupes inclus
admin-groups-config-not-found = Groupe introuvable
admin-groups-config-cancel = Annuler
admin-groups-config-delete-title = Supprimer le groupe
admin-groups-config-delete-confirm = Supprimer le groupe
admin-groups-config-delete-prompt-prefix = Êtes-vous sûr de vouloir supprimer le groupe
admin-groups-config-delete-prompt-suffix = ? Toutes les associations de membres seront supprimées, mais pas les utilisateurs.
admin-groups-config-unmanage-title = Reprendre la gestion du groupe ?
admin-groups-config-unmanage-title-named = Reprendre la gestion de { $name } ?
admin-groups-config-unmanage-message = Le groupe ne sera plus synchronisé avec Microsoft Entra ID. Les modifications manuelles seront autorisées, mais l'historique de synchronisation est conservé.
admin-groups-config-error-invalid-id = Identifiant de groupe invalide
admin-groups-config-error-load = Échec du chargement des détails du groupe
admin-groups-config-error-name-required = Le nom du groupe est requis
admin-groups-config-error-save = Échec de l'enregistrement du groupe
admin-groups-config-error-members = Échec de la mise à jour des membres
admin-groups-config-error-devices = Échec de la mise à jour des actifs
admin-groups-config-error-includes = Échec de la mise à jour des groupes inclus
admin-groups-config-error-delete = Échec de la suppression du groupe
admin-groups-config-error-unmanage = Échec de la reprise de gestion
admin-groups-config-success-updated = Groupe mis à jour
admin-groups-config-success-members = Membres mis à jour
admin-groups-config-success-devices = Actifs mis à jour avec succès
admin-groups-config-success-includes = Groupes inclus mis à jour
admin-groups-config-success-unmanage = Le groupe est désormais géré localement

# Chrome de la table des tickets (TicketsTable, TicketRow, TicketPreviewPane)
views-tickets-table-select-all-aria = Sélectionner tous les tickets visibles
views-tickets-table-resize-handle-tooltip = Glisser pour redimensionner · double-clic pour ajuster
views-ticket-row-select-aria = Sélectionner le ticket n°{ $id }
views-ticket-row-recurring-tooltip = Ticket récurrent
views-ticket-row-sla-badge = SLA
# MT: pending native review (fr-FR)
views-ticket-row-spam-badge = Spam
# MT: pending native review (fr-FR)
views-ticket-row-spam-tooltip = Signalé comme spam potentiel par le filtre de messagerie
# MT: pending native review (fr-FR)
ticket-spam-banner-text = Ce ticket a été signalé comme spam potentiel par le filtre de messagerie.
# MT: pending native review (fr-FR)
ticket-spam-not-spam = Pas un spam
# MT: pending native review (fr-FR)
ticket-spam-delete = Supprimer
# MACHINE TRANSLATION, pending native review
ticket-triage-banner-text = Cette demande attend d'être triée. L'attribuer ou changer son statut la sort du tri.
ticket-triage-mark-triaged = Marquer comme trié
views-ticket-row-sla-breached-tooltip = SLA dépassé
views-ticket-row-sla-breached = Dépassé
views-ticket-row-sla-paused = En pause
views-ticket-row-sla-on-track = Dans les temps
views-ticket-row-cycle-tooltip = Appartient à un cycle
views-ticket-row-cycle-label = cycle n°{ $id }
views-ticket-row-no-due-date = Aucune échéance
views-ticket-row-kb-badge = KB
views-ticket-row-kb-gap-tooltip = Signal de lacune de connaissance : { $signal }
views-ticket-row-devices-count = { $count ->
    [one] { $count } appareil
   *[other] { $count } appareils
    }

# Volet d'aperçu du ticket (TicketPreviewPane)
views-ticket-preview-aria = Aperçu du ticket
views-ticket-preview-empty-title = Aucun ticket sélectionné
views-ticket-preview-empty-prefix = Cliquez sur une ligne, ou parcourez avec
views-ticket-preview-empty-suffix = pour afficher l'aperçu.
views-ticket-preview-open = Ouvrir
# MACHINE TRANSLATION, pending native review
views-ticket-preview-triage = Tri
views-ticket-preview-status = Statut
views-ticket-preview-priority = Priorité
views-ticket-preview-title-placeholder = Ajouter un titre…
views-ticket-preview-assignee-placeholder = Attribuer à…
views-ticket-preview-close-tooltip = Fermer l'aperçu (Échap)
views-ticket-preview-close-aria = Fermer l'aperçu
views-ticket-preview-kb-gap = Lacune KB
views-ticket-preview-recurring = Récurrent
views-ticket-preview-properties = Propriétés
views-ticket-preview-assignee = Assigné à
views-ticket-preview-requester = Demandeur
views-ticket-preview-due-date = Échéance
views-ticket-preview-not-set = Non définie
views-ticket-preview-cycle = Cycle
views-ticket-preview-cycle-label = Cycle n°{ $id }
views-ticket-preview-category = Catégorie
views-ticket-preview-sla = SLA
# MACHINE TRANSLATION, pending native review
views-ticket-preview-sla-response = Réponse
views-ticket-preview-sla-resolution = Résolution
views-ticket-preview-activity = Activité
views-ticket-preview-last-activity = Dernière activité
views-ticket-preview-created = Créé
views-ticket-preview-affected-devices = Actifs concernés
views-ticket-preview-more-devices = { $count ->
    [one] +{ $count } autre
   *[other] +{ $count } autres
    }
views-ticket-preview-view-full = Voir la description, les commentaires et les actifs

# Carte thermique des tickets (TicketHeatmap)
# Travail terminé : la carte ne compte que les tickets terminés, de la personne choisie (machine, à relire par un locuteur natif).
ticket-heatmap-scope-label = Afficher le travail de
ticket-heatmap-scope-mine = Moi
ticket-heatmap-scope-everyone = Tout le monde
ticket-heatmap-day-done = { $count ->
    [0] { $date } : aucune tâche terminée
    [one] { $date } : 1 tâche terminée
   *[other] { $date } : { $count } tâches terminées
    }
ticket-heatmap-days-with-activity = { $count ->
    [one] { $count } jour avec des tâches terminées
   *[other] { $count } jours avec des tâches terminées
    }
dashboard-widget-activity-heatmap-title = Travail terminé
dashboard-widget-activity-heatmap-description = Une année de tâches terminées, chacune au jour où elle l'a été.
dashboard-widget-activity-heatmap-prop-title = Travail terminé
ticket-heatmap-day-sun = Dim
ticket-heatmap-day-mon = Lun
ticket-heatmap-day-tue = Mar
ticket-heatmap-day-wed = Mer
ticket-heatmap-day-thu = Jeu
ticket-heatmap-day-fri = Ven
ticket-heatmap-day-sat = Sam
ticket-heatmap-legend-less = Moins
ticket-heatmap-legend-more = Plus

# Vues : menu d'ajout de filtre (AddFilterMenu)
views-add-filter-trigger = Ajouter un filtre
views-add-filter-back-tooltip = Retour (Retour arrière)
# MACHINE TRANSLATION, pending native review
views-add-filter-search-title-placeholder = Rechercher un titre, un numéro ou un demandeur…
views-add-filter-no-matches = Aucune valeur correspondante
views-add-filter-facet-title = Titre
views-add-filter-facet-status = Statut
views-add-filter-facet-priority = Priorité
views-add-filter-facet-assignee = Assigné à
# MACHINE TRANSLATION, pending native review
views-add-filter-facet-requester = Demandeur
views-add-filter-facet-sla = SLA
views-add-filter-facet-cycle = Cycle

# Vues : liste de valeurs de filtre (FilterValueList)
views-filter-value-search-placeholder = Rechercher…
views-filter-value-no-matches = Aucun résultat
views-filter-value-no-options = Aucune option
views-filter-value-clear = Effacer

# Vues : menu d'affichage (DisplayMenu)
views-display-menu-trigger = Affichage
views-display-menu-trigger-tooltip = Options d'affichage
views-display-menu-grouping = Regroupement
views-display-menu-density = Densité
views-display-menu-density-aria = Densité des lignes
views-display-menu-density-compact = Compact
views-display-menu-density-cosy = Confortable
views-display-menu-density-comfortable = Spacieux
views-display-menu-group-none = Aucun
views-display-menu-group-status = Statut
views-display-menu-group-priority = Priorité
views-display-menu-group-assignee = Assigné
views-display-menu-group-sla = SLA
views-display-menu-group-cycle = Cycle
views-display-menu-properties = Propriétés
views-display-menu-column-ticket-id = N° ticket
views-display-menu-reset = Réinitialiser les colonnes
views-display-menu-reset-tooltip = Restaurer l'ordre, la largeur et la visibilité par défaut
views-display-menu-save-to-view = Enregistrer dans la vue

# Vues : barres d'onglets
views-tab-bar-aria = Vue
views-project-tab-aria = Vue du projet
views-project-tab-board = Tableau
views-project-tab-gantt = Gantt
views-project-tab-cycles = Cycles

# Vues : modale d'édition de vue enregistrée (SavedViewEditorModal)
views-saved-editor-title = Modifier la vue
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
views-saved-editor-name-label = Nom
views-saved-editor-delete = Supprimer la vue
views-saved-editor-cancel = Annuler
views-saved-editor-save = Enregistrer
views-saved-editor-saving = Enregistrement
views-saved-editor-confirm-title = Supprimer la vue ?
views-saved-editor-confirm-message = Supprimer « { $name } » ? Action irréversible, recréez la vue si besoin.

# Vues : pastille de filtre (FilterPill)
views-filter-pill-remove-tooltip = Supprimer le filtre { $label }
views-filter-pill-search-title-placeholder = Rechercher un titre…

# Vues : sélecteur de vue (ViewSwitcher)
views-view-switcher-placeholder = Vue
views-view-switcher-edit-view = Modifier la vue…

# Tableau de bord : widget tickets assignés (UserAssignedTickets)
user-assigned-tickets-title-assigned = Tickets assignés
user-assigned-tickets-title-requested = Tickets demandés
user-assigned-tickets-empty-title-assigned = Aucun ticket assigné
user-assigned-tickets-empty-title-requested = Aucun ticket demandé
user-assigned-tickets-empty-current = Tout est à jour !
user-assigned-tickets-error-assigned = Échec du chargement des tickets assignés
user-assigned-tickets-error-requested = Échec du chargement des tickets demandés
user-assigned-tickets-status-active = Actifs
user-assigned-tickets-status-active-desc = Ouverts + En cours
user-assigned-tickets-status-open = Ouverts
user-assigned-tickets-status-in-progress = En cours
user-assigned-tickets-status-closed = Clôturés
user-assigned-tickets-status-all = Tous
user-assigned-tickets-status-all-desc = Tous les statuts
user-assigned-tickets-status-filter-aria = Filtre de statut { $title }
user-assigned-tickets-sort-priority = Priorité
user-assigned-tickets-sort-priority-desc = Priorité, puis récents
user-assigned-tickets-sort-recent = Récents
user-assigned-tickets-sort-recent-desc = Modifiés en dernier
user-assigned-tickets-sort-oldest = Anciens
user-assigned-tickets-sort-oldest-desc = Les plus anciens d'abord, pour le tri
user-assigned-tickets-filter-high-priority = Priorité élevée uniquement
user-assigned-tickets-filter-new-activity = Nouvelle activité uniquement

# Tableau de bord : widget tickets récents (RecentTickets)
recent-tickets-empty = Aucun ticket récent
recent-tickets-context-open-new-tab = Ouvrir dans un nouvel onglet
recent-tickets-context-copy-link = Copier le lien
recent-tickets-context-remove = Retirer des récents
# Machine-translated, pending native review.
recent-tickets-context-clear-done = Effacer terminés et annulés ({ $count })

# Plugin admin: lifecycle state pills (PluginStateBadge)
plugin-state-active = Actif
plugin-state-disabled = Désactivé
plugin-state-quarantined = En quarantaine
plugin-state-uninstalled = Désinstallé
# MACHINE TRANSLATION, pending native review
plugin-state-awaiting-consent = En attente d'approbation

# Plugin admin: trust tier pills (PluginTrustBadge)
plugin-trust-official = Officiel
plugin-trust-verified = Vérifié
plugin-trust-community = Communauté
plugin-trust-local = Local

# Plugin admin: row card (PluginCard)
plugin-card-installed-on = Installé le { $date }
plugin-card-permissions = { $count ->
    [one] { $count } permission
   *[other] { $count } permissions
  }
plugin-card-sr-plugin-name = Nom du plugin
plugin-card-sr-installed = Installé
plugin-card-sr-permission-count = Nombre de permissions

# Plugin admin: detail view (PluginDetailView)
plugin-detail-back = Retour aux plugins
plugin-detail-loading = Chargement du plugin...
plugin-detail-loading-settings = Chargement des paramètres...
plugin-detail-lifecycle-heading = Cycle de vie
plugin-detail-settings-heading = Paramètres
# machine, à relire par un locuteur natif
plugin-detail-integration-page-heading = Configuration
# machine, à relire par un locuteur natif
plugin-modal-title = Extension
# Host-drawn plugin dialogs (PluginDialogHost). { $plugin } is the plugin's name.
plugin-dialog-attribution = De l'extension { $plugin }
plugin-dialog-pick-user-title = { $plugin } vous demande de choisir un utilisateur
plugin-dialog-pick-asset-title = { $plugin } vous demande de choisir un actif
plugin-dialog-pick-ticket-title = { $plugin } vous demande de choisir un ticket
plugin-dialog-pick-date-title = { $plugin } vous demande de choisir une date
plugin-dialog-date-label = Date
plugin-dialog-choose = Choisir
# MACHINE TRANSLATION, pending native review
plugin-dialog-open-link-title = { $plugin } souhaite ouvrir un lien
# MACHINE TRANSLATION, pending native review
plugin-dialog-open-link-message = Une page de { $host } s'ouvrira dans un nouvel onglet.
# MACHINE TRANSLATION, pending native review
plugin-dialog-open-link-open = Ouvrir
plugin-detail-metadata-heading = Métadonnées
plugin-detail-metadata-source = Source
plugin-detail-metadata-permissions = Permissions
plugin-detail-metadata-permissions-count = { $count ->
    [one] { $count } déclarée
   *[other] { $count } déclarées
  }
plugin-detail-metadata-repository = Dépôt
plugin-detail-required-aria = requis
plugin-detail-secret-configured = Configuré
plugin-detail-secret-update = Modifier
plugin-detail-secret-cancel = Annuler
plugin-detail-secret-placeholder = Saisir une valeur
plugin-detail-secret-placeholder-new = Saisir une nouvelle valeur
plugin-detail-boolean-enabled = Activé
plugin-detail-action-enable = Activer
plugin-detail-action-disable = Désactiver
plugin-detail-action-uninstall = Désinstaller
plugin-detail-action-discard = Annuler
plugin-detail-action-save = Enregistrer
plugin-detail-action-saving = Enregistrement...
plugin-detail-status-missing-required = { $count ->
    [one] { $count } champ requis manquant
   *[other] { $count } champs requis manquants
  }
plugin-detail-status-unsaved = { $count ->
    [one] { $count } modification non enregistrée
   *[other] { $count } modifications non enregistrées
  }
plugin-detail-status-all-saved = Toutes les modifications sont enregistrées
plugin-detail-toast-saved = { $count ->
    [one] Paramètre enregistré
   *[other] Paramètres enregistrés
  }
plugin-detail-toast-enabled = Plugin activé
plugin-detail-toast-disabled = Plugin désactivé
plugin-detail-error-load = Échec du chargement du plugin
plugin-detail-error-save = Échec de l'enregistrement des paramètres. Réessayez.
plugin-detail-error-toggle = Échec du basculement du plugin
plugin-detail-error-uninstall = Échec de la désinstallation du plugin
plugin-detail-uninstall-title = Désinstaller le plugin
plugin-detail-uninstall-prompt-prefix = Désinstaller
plugin-detail-uninstall-prompt-mid = ? La politique
plugin-detail-uninstall-prompt-suffix = du plugin détermine si ses données sont conservées ou supprimées.
plugin-detail-uninstall-cancel = Annuler
plugin-detail-uninstall-confirm = Désinstaller

# Plugin admin: sideload view (PluginSideloadView)
plugin-sideload-back = Retour aux plugins
plugin-sideload-title = Charger une archive signée
plugin-sideload-intro-prefix = Pour les plugins qui ne sont pas encore dans le catalogue. L'archive doit être signée par un éditeur enregistré ou par la clé de signature locale de cette instance ; les envois non signés sont refusés. Vous cherchez un plugin officiel ? Parcourez d'abord le
plugin-sideload-intro-link = catalogue
plugin-sideload-intro-suffix = .
plugin-sideload-dropzone-aria = Choisir le fichier zip du plugin
plugin-sideload-choose-different = Choisir un autre fichier
plugin-sideload-drop-here = Déposez ici l'archive zip du plugin
plugin-sideload-or-browse = ou cliquez pour parcourir
plugin-sideload-warning-title = Ne chargez que des plugins provenant de sources de confiance.
plugin-sideload-warning-prefix = Une signature confirme que l'archive n'a pas été modifiée après signature, mais elle ne garantit pas les intentions de l'éditeur. Un plugin installé s'exécute dans l'interface d'administration avec accès à votre session. Préférez le
plugin-sideload-warning-link = catalogue
plugin-sideload-warning-suffix = pour les éditeurs vérifiés, et examinez la source de tout ce que vous chargez manuellement.
plugin-sideload-cancel = Annuler
plugin-sideload-install = Installer le plugin
plugin-sideload-installing = Installation...
plugin-sideload-error-not-zip = Veuillez sélectionner un fichier .zip
plugin-sideload-error-too-large = Le fichier doit faire moins de 2 Mo
plugin-sideload-error-install-failed = Échec de l'installation du plugin
# Vues invités et publiques (GuestTicketSubmitView,
# PublicDocsView, PublicDocView, HelpView, PublicLayout,
# FeatureDisabledNotice). Textes affichés aux visiteurs non authentifiés.

# Partagé : notice de fonctionnalité désactivée et mise en page publique
feature-disabled-sign-in = Se connecter
public-layout-home-aria = Accueil de { $appName }
public-layout-logo-aria = Logo { $appName }
public-layout-nav-aria = Navigation publique
public-layout-docs-link = Documentation
public-layout-help-link = Aide

# Envoi de ticket invité
guest-submit-disabled-title = L'envoi de tickets n'est pas disponible
guest-submit-disabled-message = L'envoi de tickets par les invités est actuellement désactivé. Connectez-vous si vous avez un compte.
guest-submit-verify-title = Vérifiez votre boîte de réception
# MACHINE TRANSLATION, pending native review
guest-submit-verify-next-prefix = Consultez vos e-mails à l'adresse
guest-submit-verify-next-suffix = pour connaître la suite.
guest-submit-verify-spam-hint = Rien reçu ? Vérifiez vos spams, puis réessayez dans quelques minutes.
guest-submit-another = Envoyer un autre ticket
# MACHINE TRANSLATION, pending native review
guest-submit-received-title = Merci pour votre demande
guest-submit-received-message = Nous vous répondrons par e-mail.
guest-submit-have-account-hint = Si vous avez déjà un compte chez nous, connectez-vous et envoyez votre demande depuis votre compte.
guest-submit-answer-verify = Consultez vos e-mails pour connaître la suite.
guest-submit-another-short = Envoyer un autre
guest-submit-heading = Envoyer un ticket
guest-submit-tagline = Nous vous répondrons par e-mail.
guest-submit-honeypot-label = Site web
guest-submit-field-name = Votre nom
guest-submit-field-name-placeholder = Jeanne Dupont
guest-submit-field-email = Adresse e-mail
guest-submit-field-email-placeholder = vous@exemple.fr
guest-submit-field-title = Sujet
guest-submit-field-title-placeholder = Un bref résumé de votre demande
guest-submit-field-description = Description
guest-submit-field-description-placeholder = Expliquez-nous ce qui se passe et comment nous pouvons vous aider.
guest-submit-description-counter = { $count } / 10000
guest-submit-privacy-note = Nous utilisons votre e-mail uniquement pour répondre à cette demande. Rien de ce que vous envoyez ici n'est rendu public.
guest-submit-title-counter = { $count } / { $max }
guest-submit-attachments-label = Pièces jointes
guest-submit-attachments-optional = (facultatif)
guest-submit-attachments-counter = { $count } / { $max }
guest-submit-attachments-uploading = Envoi en cours...
guest-submit-attachments-pick = Cliquez pour joindre un fichier
guest-submit-attachments-hint = Images, PDF ou texte. Jusqu'à { $size } Mo chacun.
guest-submit-attachments-remove-aria = Retirer { $name }
guest-submit-submitting = Envoi...
guest-submit-submit = Envoyer le ticket
guest-submit-have-account = Vous avez déjà un compte ?
guest-submit-sign-in = Se connecter
guest-submit-error-name = Veuillez saisir votre nom.
guest-submit-error-email = Veuillez saisir une adresse e-mail valide.
guest-submit-error-title = Veuillez saisir un sujet.
guest-submit-error-title-short = Ajoutez quelques mots de plus pour que nous sachions de quoi il s'agit.
guest-submit-error-description = Veuillez décrire le problème.
guest-submit-error-uploads-pending = Veuillez attendre la fin des envois de fichiers.
guest-submit-error-rate-limited = Trop d'envois depuis votre réseau. Veuillez réessayer plus tard.
guest-submit-error-disabled = L'envoi de tickets a été désactivé.
guest-submit-error-generic = Échec de l'envoi du ticket. Veuillez réessayer.
guest-submit-error-network = Erreur réseau. Veuillez réessayer.
guest-submit-attach-error-max = { $max } pièces jointes au maximum.
guest-submit-attach-error-too-large = { $name } dépasse { $size } Mo.
guest-submit-attach-error-rate-limited = Trop d'envois depuis votre réseau. Réessayez plus tard.
guest-submit-attach-error-too-large-server = { $name } est trop volumineux.
guest-submit-attach-error-disabled = Les pièces jointes ne sont pas acceptées pour le moment.
guest-submit-attach-error-generic = Échec de l'envoi. Réessayez.
guest-submit-attach-error-network = Erreur réseau lors de l'envoi du fichier.
guest-submit-size-bytes = { $bytes } o
guest-submit-size-kb = { $value } Ko
guest-submit-size-mb = { $value } Mo

# Liste de documentation publique
public-docs-loading-aria = Chargement de la documentation
public-docs-disabled-title = La documentation n'est pas disponible
public-docs-disabled-message = La documentation publique est actuellement désactivée.
public-docs-heading = Documentation
public-docs-tagline = Parcourez les articles d'aide et tutoriels.
public-docs-search-placeholder = Rechercher dans la documentation...
public-docs-search-aria = Rechercher dans la documentation
public-docs-no-results = Aucun article ne correspond à votre recherche.
public-docs-empty = Aucune documentation disponible pour l'instant.
public-docs-updated = Mis à jour le { $date }

# Détail d'un article public
public-doc-loading-aria = Chargement de l'article
public-doc-back = Tous les documents
public-doc-last-updated = Dernière mise à jour le { $date }
public-doc-rich-text-prefix = Cette page ne peut pas être affichée ici. Veuillez vous
public-doc-rich-text-link = connecter
public-doc-rich-text-suffix = { " " }pour la lire.
public-doc-empty = Cette page n'a pas encore de contenu.
public-doc-not-found-title = Document introuvable
public-doc-not-found-message = Il a peut-être été déplacé ou rendu privé.
public-doc-back-to-docs = Retour à la documentation

# Page d'aide
help-disabled-title = La page d'aide n'est pas disponible
help-disabled-message = La page d'aide en libre-service est actuellement désactivée.
help-heading = Comment pouvons-nous vous aider ?
help-tagline = Voici quelques actions possibles sans compte.
help-card-submit-title = Envoyer un ticket
help-card-submit-desc = Signalez un problème, nous vous répondrons par e-mail.
help-card-docs-title = Parcourir la documentation
help-card-docs-desc = Articles publics, guides et tutoriels.
help-card-reset-title = Réinitialiser votre mot de passe
help-card-reset-desc = Vous n'arrivez plus à accéder à votre compte ? C'est par ici.
help-card-signin-title = Se connecter
help-card-signin-desc = Vous avez déjà un compte ?
help-card-signin-desc-portal = Consultez vos demandes. Nous vous enverrons un lien de connexion par e-mail.

# Settings: appearance pane (AppearanceSettings).
settings-appearance-title = Apparence
settings-appearance-theme-heading = Thème
settings-appearance-theme-description = Choisissez votre palette de couleurs préférée
settings-appearance-device-local-label = Thème propre à l'appareil
settings-appearance-device-local-description = Ne pas synchroniser le thème entre les appareils (par exemple, utilisez le thème E-Paper sur votre tablette tout en gardant le mode sombre sur votre ordinateur portable)
settings-appearance-section-automatic = Automatique
settings-appearance-section-light = Thèmes clairs
settings-appearance-section-dark = Thèmes sombres
settings-appearance-red-horizon-easter-egg = Pourquoi leur infliger ça 😭
settings-appearance-accessibility-heading = Accessibilité
settings-appearance-accessibility-description = Améliorez la lisibilité et la distinction visuelle
settings-appearance-colorblind-label = Mode adapté au daltonisme
settings-appearance-colorblind-description-monochrome = Toujours activé pour les thèmes monochromatiques comme E-Paper et Red Horizon
settings-appearance-colorblind-description-default = Utiliser des formes distinctes pour les indicateurs de statut au lieu de se reposer uniquement sur les couleurs
settings-appearance-theme-changed = Thème changé pour { $name }
settings-appearance-theme-changed-device-only = Thème changé pour { $name } (cet appareil uniquement)
settings-appearance-theme-save-failed = Échec de l'enregistrement du thème
settings-appearance-colorblind-toggled = Mode adapté au daltonisme { $state ->
    [enabled] activé
   *[disabled] désactivé
}
settings-appearance-device-local-toggled = Thème propre à l'appareil { $state ->
    [enabled] activé
   *[disabled] désactivé
}
settings-appearance-system-theme-name = Système

# Settings: ThemeCard.
settings-appearance-card-system-name = Système

# Settings: security pane (SecuritySettings).
settings-security-title = Mot de passe
settings-security-label-current = Mot de passe actuel
settings-security-label-new = Nouveau mot de passe
settings-security-label-confirm = Confirmer le nouveau mot de passe
settings-security-placeholder-current = Saisissez votre mot de passe actuel
settings-security-placeholder-new = Saisissez votre nouveau mot de passe
settings-security-placeholder-confirm = Confirmez votre nouveau mot de passe
settings-security-placeholder-admin-new = Saisissez le nouveau mot de passe
settings-security-placeholder-admin-confirm = Confirmez le nouveau mot de passe
settings-security-hint-length = Le mot de passe doit comporter au moins 8 caractères
settings-security-error-mismatch = Les mots de passe ne correspondent pas
settings-security-submit-change = Changer le mot de passe
settings-security-submit-reset = Réinitialiser le mot de passe
settings-security-error-form-invalid = Veuillez remplir tous les champs correctement
settings-security-success-changed = Mot de passe modifié avec succès
settings-security-error-change-failed = Échec du changement de mot de passe. Vérifiez votre mot de passe actuel.
settings-security-success-reset = Mot de passe réinitialisé pour cet utilisateur
settings-security-error-reset-failed = Échec de la réinitialisation du mot de passe

# OAuth callback view + card.
auth-callback-loading-default = Finalisation de la connexion...
auth-callback-loading-subtitle = Veuillez patienter pendant que nous terminons l'authentification

# Widgets du tableau de bord
dashboard-widget-shell-action-view-all = Tout voir
dashboard-widget-shell-empty-title-default = Rien à afficher pour le moment.
# DRAFT
dashboard-widget-shell-empty-never-had-data-title = Rien à afficher pour le moment.
dashboard-widget-shell-empty-never-had-data-description = Les nouvelles activités apparaîtront automatiquement.
dashboard-widget-shell-empty-filtered-title = Aucune correspondance.
dashboard-widget-shell-empty-filtered-description = Élargissez le filtre pour voir plus de résultats.
dashboard-widget-shell-empty-unconfigured-title = Pas encore configuré.
dashboard-widget-shell-empty-unconfigured-description = Un administrateur configure ceci une fois et le widget se remplit.
dashboard-widget-shell-empty-cta-default = Configurer
dashboard-widget-shell-drag-label = Déplacer { $title }
dashboard-widget-shell-size-group-label = Taille de { $title }
dashboard-widget-shell-size-option-title = Taille { $size } sur 3
dashboard-widget-shell-hide-label = Masquer { $title }
dashboard-widget-shell-loading-label = Chargement de { $title }

dashboard-edit-bar-editing = Modification du tableau de bord
# MACHINE TRANSLATION, pending native review
dashboard-edit-bar-unsaved = Modifications non enregistrées
dashboard-edit-bar-add-widget = Ajouter un widget
dashboard-edit-bar-reset = Réinitialiser
dashboard-edit-bar-done = Terminé
# MACHINE TRANSLATION, pending native review
dashboard-edit-bar-close = Fermer
dashboard-edit-bar-discard = Abandonner
dashboard-edit-bar-undo = Annuler
dashboard-edit-bar-redo = Rétablir
dashboard-edit-bar-undo-tooltip = Annuler la dernière modification (Cmd-Z)
dashboard-edit-bar-redo-tooltip = Rétablir (Cmd-Maj-Z)
dashboard-edit-bar-reset-confirm-title = Réinitialiser la disposition du tableau de bord ?
dashboard-edit-bar-reset-confirm-message = Votre disposition personnalisée sera remplacée par celle par défaut associée à votre rôle.
dashboard-edit-bar-reset-confirm-label = Réinitialiser
# Confirmation de sortie avec modifications non enregistrées (machine, à relire par un locuteur natif).
dashboard-leave-confirm-title = Abandonner les modifications du tableau de bord ?
dashboard-leave-confirm-message = Vous avez des modifications non enregistrées sur la disposition de votre tableau de bord. Quitter quand même ?
dashboard-leave-confirm-label = Abandonner
# MACHINE TRANSLATION, pending native review
dashboard-edit-bar-save-error-title = Impossible d'enregistrer le tableau de bord
dashboard-edit-bar-save-error-message = Vos modifications sont conservées. Réessayez ou vérifiez votre connexion.

dashboard-add-widget-title = Ajouter un widget
dashboard-add-widget-all-added = Tous les widgets disponibles figurent déjà sur votre tableau de bord.
# MACHINE TRANSLATION, pending native review
dashboard-add-widget-tab-system = Widgets système
dashboard-add-widget-tab-saved-views = Vos vues enregistrées
# machine, à relire par un locuteur natif
dashboard-add-widget-tab-plugins = Extensions
# MACHINE TRANSLATION, pending native review
dashboard-add-widget-saved-views-loading = Chargement des vues enregistrées...
dashboard-add-widget-saved-views-empty = Aucune vue enregistrée avec graphique pour l'instant. Créez-en une depuis la liste des tickets pour l'épingler ici.
dashboard-widget-saved-view-title = Vue enregistrée
dashboard-widget-saved-view-description = Une vue enregistrée avec graphique, épinglée à votre tableau de bord.
dashboard-widget-plugin-title = Widget d'extension
dashboard-widget-plugin-description = Un widget fourni par une extension installée.
dashboard-widget-plugin-unavailable = Cette extension n'est plus disponible.
# MACHINE TRANSLATION, pending native review
dashboard-saved-view-loading-title = Vue enregistrée
dashboard-saved-view-error = Échec du chargement de la vue enregistrée.
dashboard-saved-view-placeholder = Le rendu des graphiques arrivera dans une prochaine version.
dashboard-saved-view-misconfigured = La configuration du graphique de cette vue est incomplète.
dashboard-kpi-error = Indicateur indisponible
dashboard-line-chart-loading = Chargement...
dashboard-line-chart-error = Graphique indisponible
dashboard-line-chart-empty = Aucune donnée sur cette période
dashboard-line-chart-aria-label = Série temporelle quotidienne
dashboard-bar-uncategorised = Sans catégorie
dashboard-bar-unassigned = Non attribué
dashboard-saved-view-viz-label-list = Liste
dashboard-saved-view-viz-label-line = Courbe
dashboard-saved-view-viz-label-heatmap = Carte de chaleur
dashboard-saved-view-viz-label-leaderboard = Classement
dashboard-saved-view-viz-label-table = Tableau

dashboard-staff-queue-title = File d'attente
dashboard-staff-queue-configure-aria = Configurer les indicateurs de la file
dashboard-staff-queue-configure-title = Configurer les indicateurs
dashboard-staff-queue-error = Impossible de charger les indicateurs de la file
dashboard-staff-queue-metric-unassigned-label = Non attribués
dashboard-staff-queue-metric-unassigned-desc = Ouverts, sans assigné
dashboard-staff-queue-metric-all-label = Tous les tickets
dashboard-staff-queue-metric-all-desc = Tous statuts confondus
dashboard-staff-queue-metric-open-label = Ouverts
dashboard-staff-queue-metric-open-desc = Statut : ouvert
dashboard-staff-queue-metric-in-progress-label = En cours
dashboard-staff-queue-metric-in-progress-desc = Actuellement traités
dashboard-staff-queue-metric-high-priority-label = Priorité haute
dashboard-staff-queue-metric-high-priority-desc = Priorité haute, encore ouverts
dashboard-staff-queue-metric-closed-today-label = Clôturés aujourd'hui
dashboard-staff-queue-metric-closed-today-desc = Clôturés dans les dernières 24 h

dashboard-staff-yours-title = Vos tickets
dashboard-staff-yours-error = Impossible de charger les compteurs
dashboard-staff-yours-assigned = Attribués
dashboard-staff-yours-open = Ouverts
dashboard-staff-yours-in-progress = En cours
dashboard-staff-yours-closed = Clôturés

dashboard-user-summary-title = Résumé
dashboard-user-summary-error = Impossible de charger le résumé
dashboard-user-summary-requests = Demandes
dashboard-user-summary-open = Ouvertes
dashboard-user-summary-in-progress = En cours
dashboard-user-summary-resolved = Résolues

dashboard-queue-metrics-picker-title = Configurer les indicateurs de la file
dashboard-queue-metrics-picker-hint = Choisissez jusqu'à { $max } indicateurs à afficher sur la carte File d'attente.
dashboard-queue-metrics-picker-count = ({ $count } / { $max } sélectionnés)
dashboard-queue-metrics-picker-toggle-aria = Activer { $label }
dashboard-queue-metrics-picker-cancel = Annuler
dashboard-queue-metrics-picker-save = Enregistrer

dashboard-knowledge-gaps-title = Lacunes de connaissances
dashboard-knowledge-gaps-title-with-count = Lacunes de connaissances ({ $count })
dashboard-knowledge-gaps-action = Voir la file
dashboard-knowledge-gaps-error = Impossible de charger les lacunes
dashboard-knowledge-gaps-empty-title = Aucune lacune ouverte
dashboard-knowledge-gaps-empty-description = Les tickets signalés pour la documentation apparaîtront ici.
dashboard-knowledge-gaps-impact-tickets = { $count } tickets
dashboard-knowledge-gaps-impact-searches = { $count } recherches
dashboard-knowledge-gaps-impact-tooltip-tickets = { $count } tickets révélant un besoin pour ce document
dashboard-knowledge-gaps-impact-tooltip-searches = { $count } recherches révélant un besoin pour ce document

dashboard-channel-health-title = État des canaux
dashboard-channel-health-action = Gérer
dashboard-channel-health-error = Impossible de charger les canaux
dashboard-channel-health-empty-title = Aucun canal configuré
dashboard-channel-health-empty-description = Ajoutez un canal e-mail pour collecter des tickets.
dashboard-channel-health-status-disabled = Désactivé
dashboard-channel-health-status-error = Erreur
dashboard-channel-health-status-healthy = Opérationnel
dashboard-channel-health-polled = interrogé { $time }
dashboard-channel-health-never-polled = jamais interrogé

dashboard-my-assets-title = Mes actifs
dashboard-my-assets-error = Échec du chargement des actifs
dashboard-my-assets-empty-title = Aucun actif attribué
dashboard-my-assets-empty-description = Les actifs liés à votre compte apparaîtront ici.
dashboard-my-assets-unknown-model = Modèle inconnu

dashboard-recently-viewed-title = Récemment consultés
dashboard-recently-viewed-error = Impossible de charger les éléments récents
dashboard-recently-viewed-empty-title = Rien pour l'instant
dashboard-recently-viewed-empty-description = Les tickets que vous ouvrirez apparaîtront ici.

dashboard-starred-docs-title = Documents favoris
dashboard-starred-docs-error = Impossible de charger les favoris
dashboard-starred-docs-empty-title = Aucune page favorite
dashboard-starred-docs-empty-description = Marquez un document d'une étoile pour le retrouver vite.

dashboard-unassigned-queue-title = File non attribuée
dashboard-unassigned-queue-error = Impossible de charger la file
dashboard-unassigned-queue-empty-title = Boîte vide
dashboard-unassigned-queue-empty-description = Rien n'attend dans la file.

# Couche UI de base
ui-site-header-untitled-ticket = Ticket sans titre
ui-site-header-untitled = Sans titre
ui-site-header-unknown-device = Appareil inconnu
ui-site-header-ticket-title-placeholder = Saisir le titre du ticket...
# En-tête titre d'actif (machine, à relire par un locuteur natif).
ui-site-header-untitled-asset = Actif sans nom
ui-site-header-asset-title-placeholder = Saisir le nom de l'actif...
ui-site-header-document-title-placeholder = Saisir le titre du document...
ui-site-header-create-aria = Créer { $action }
ui-site-header-inbox-tooltip = Boîte de réception
ui-site-header-inbox-aria = Ouvrir la boîte de réception
ui-user-selection-modal-title = Affecter un utilisateur
ui-user-selection-modal-search-placeholder = Rechercher par nom ou e-mail...
ui-user-selection-modal-unassign = Désaffecter l'utilisateur
ui-user-selection-modal-error = Échec du chargement des utilisateurs
ui-user-selection-modal-empty-no-match = Aucun utilisateur trouvé
ui-user-selection-modal-empty-no-users = Aucun utilisateur disponible
ui-user-selection-modal-role-admin = Administrateur
ui-user-selection-modal-role-technician = Agent
ui-user-selection-modal-role-user = Utilisateur
ui-user-card-role-admin = Administrateur
ui-user-card-role-technician = Agent
ui-user-card-role-user = Utilisateur
ui-quick-tooltip-unassigned = Non affecté
ui-quick-tooltip-status-label = Statut :
ui-quick-tooltip-requester-label = Demandeur :
ui-quick-tooltip-assignee-label = Affecté à :
ui-presence-stack-fallback-name = Quelqu'un
ui-presence-stack-aria =
    { $count ->
        [one] { $count } personne en consultation
       *[other] { $count } personnes en consultation
    }
ui-presence-stack-overflow-title =
    { $count ->
        [one] { $count } autre en consultation
       *[other] { $count } autres en consultation
    }
ui-status-badge-status-open = ouvert
ui-status-badge-status-in-progress = en cours
ui-status-badge-status-closed = fermé
ui-status-badge-priority-low = basse
ui-status-badge-priority-medium = moyenne
ui-status-badge-priority-high = haute
ui-status-badge-priority-low-full = priorité basse
ui-status-badge-priority-medium-full = priorité moyenne
ui-status-badge-priority-high-full = priorité haute
ui-heatmap-tooltip-more = ...et { $count ->
        [one] { $count } de plus
       *[other] { $count } de plus
    }
ui-device-groups-title = Groupes d'annuaire
ui-header-title-placeholder = Saisir un titre...

# Search + ticket remnants
search-global-filter-documentation = Documentation
search-global-filter-tickets = Tickets
search-global-filter-devices = Actifs
search-global-filter-users = Utilisateurs
search-global-filter-projects = Projets
search-global-scope-heading = Rechercher dans
search-global-scope-row = Rechercher dans { $type }
search-global-hint-scope = Filtrer
search-global-group-scope-title = Rechercher uniquement dans { $type }
search-global-group-scope-hint = tout voir
search-global-placeholder = Rechercher des tickets, des documents, des actifs, des utilisateurs
search-global-placeholder-filtered = Rechercher dans { $filter }
search-global-aria-label = Recherche
search-global-prompt-title = Recherchez dans votre helpdesk
search-global-prompt-subtitle = Trouvez des tickets, de la documentation, des actifs et plus encore
search-global-empty-prefix = Aucun résultat pour
search-global-empty-hint = Essayez d'autres mots-clés ou vérifiez l'orthographe
search-global-hint-navigate = Naviguer
search-global-hint-open = Ouvrir
search-global-hint-close = Fermer
search-global-results-count =
    { $count ->
        [one] { $count } résultat
       *[other] { $count } résultats
    }
search-global-results-took = { $ms } ms
search-global-sort-label = Trier les résultats
search-global-sort-relevance = Pertinence
search-global-sort-updated = Plus récents
search-global-from-heading = Personnes
search-global-from-hint = Saisissez un nom pour filtrer par auteur
search-global-from-chip = De { $name }
search-result-item-today = Aujourd'hui
search-result-item-yesterday = Hier
search-result-item-days-ago = il y a { $count } j
search-result-item-weeks-ago = il y a { $count } sem
search-result-item-months-ago = il y a { $count } mois
search-result-item-years-ago = il y a { $count } an
search-result-item-internal-title = Note interne, visible uniquement par le personnel
search-result-item-internal-badge = Interne
search-result-group-ticket = Tickets
search-result-group-comment = Commentaires
search-result-group-documentation = Documentation
search-result-group-attachment = Pièces jointes
search-result-group-device = Actifs
search-result-group-user = Utilisateurs
# MACHINE TRANSLATION, pending native review
search-result-group-project = Projets
tickets-cycle-burndown-load-error = Échec du chargement des statistiques
tickets-cycle-burndown-cat-triage = Tri
tickets-cycle-burndown-cat-backlog = Backlog
tickets-cycle-burndown-cat-active = En cours
tickets-cycle-burndown-cat-in-review = En relecture
tickets-cycle-burndown-cat-done = Terminé
tickets-cycle-burndown-cat-cancelled = Annulé
tickets-cycle-burndown-frozen = Figé
tickets-cycle-burndown-live = En direct
tickets-cycle-burndown-loading = Chargement...
tickets-cycle-burndown-tickets-done = Tickets terminés
tickets-cycle-burndown-complete = Terminé
tickets-cycle-burndown-days-remaining =
    { $count ->
        [one] Jour restant
       *[other] Jours restants
    }
tickets-cycle-burndown-snapshot-frozen = Instantané figé { $date }
# tickets-cycle-burndown-carried-over (machine, pending native review)
tickets-cycle-burndown-carried-over =
    { $count ->
        [one] { $count } ticket reporté
       *[other] { $count } tickets reportés
    }
# Graphique de burnup du cycle (machine, à relire par un locuteur natif).
cycle-burnup-title = Burnup
cycle-burnup-legend-scope = Périmètre
cycle-burnup-legend-completed = Terminé
cycle-burnup-legend-ideal = Idéal
# Portée de cycle (machine, à relire par un locuteur natif).
cycle-burnup-legend-start-scope = Portée initiale
cycle-burnup-needs-dates = Ajoutez des dates de début et de fin pour voir le burnup.
cycle-burnup-view = Voir le burn-up
# machine, à relire par un locuteur natif
cycle-burnup-today = Aujourd'hui
# machine, à relire par un locuteur natif
cycle-burnup-label-pace = Rythme
# machine, à relire par un locuteur natif
cycle-burnup-label-forecast = Prévision
# machine, à relire par un locuteur natif
cycle-burnup-summary = Burnup du cycle : { $completed } sur { $scope } éléments terminés.
# machine, à relire par un locuteur natif
cycle-burnup-table-caption = Données du burnup du cycle par jour
# machine, à relire par un locuteur natif
cycle-burnup-col-day = Jour
tickets-cycle-scope-added = { $count } ajoutés après le début
tickets-collaborative-article-title = Notes du ticket
tickets-collaborative-article-doc-title = Documentation : Ticket n°{ $id }
tickets-collaborative-article-revision-history = Historique des révisions
tickets-collaborative-article-convert-doc = Convertir en page de documentation
# Machine-translated, pending native review.
tickets-collaborative-article-open-doc = Ouvrir le document lié
# Machine-translated, pending native review.
tickets-collaborative-article-promote-confirm-title = Promouvoir la note en document ?
tickets-collaborative-article-promote-confirm-message = Le contenu de la note est déplacé dans un nouveau document, et la note est remplacée par une intégration de celui-ci. Le document s'ouvre en plein écran, et le ticket continue de l'afficher en ligne.
tickets-collaborative-article-promote-confirm-label = Promouvoir
# Note conservée (machine, à relire par un locuteur natif).
tickets-collaborative-article-promote-note-kept = Votre note est restée sur le ticket, car il manquait au document ses dernières modifications.
tickets-project-info-remove = Retirer du projet
tickets-project-info-description = Description
tickets-project-info-project-id = ID projet
tickets-project-info-status = Statut
tickets-project-info-tickets = Tickets
tickets-project-info-print-tickets =
    { $count ->
        [one] { $count } ticket
       *[other] { $count } tickets
    }
tickets-project-info-status-active = actif
tickets-project-info-status-completed = terminé
tickets-project-info-status-archived = archivé
tickets-email-html-iframe-title = Corps de l'e-mail
tickets-email-html-show-less = Réduire
tickets-email-html-show-full = Afficher l'e-mail complet

# Header + nav polish
nav-logo-alt = Logo Nosdesk
nav-logo-alt-collapsed = Nosdesk
nav-section-recent-tickets = Tickets récents
nav-section-documentation = Documentation
nav-more-heading = Plus de navigation
common-search-placeholder = Rechercher...
header-create-ticket = Nouveau ticket
header-create-project = Créer un projet
header-add-ticket = Ajouter un ticket
header-create-user = Créer un utilisateur
header-create-asset = Créer un actif
header-create-document = Créer un document
nav-route-announcement = Vous êtes sur { $title }
common-dropdown-select-placeholder = Sélectionner une option
common-dropdown-empty-message = Aucun résultat

# Inbox + notifications polish
inbox-group-today = Aujourd'hui
inbox-group-yesterday = Hier
inbox-group-this-week = Cette semaine
inbox-group-earlier = Plus ancien
inbox-mark-mentions-read = Marquer les mentions comme lues
inbox-mark-all-read = Tout marquer comme lu
inbox-empty-caught-up-title = Vous êtes à jour
inbox-empty-caught-up-subtitle = Rien à lire pour le moment. Les nouvelles notifications apparaîtront ici dès leur arrivée.
inbox-empty-mentions-title = Aucune mention pour l'instant
inbox-empty-mentions-subtitle = Lorsque quelqu'un vous @mentionne dans un commentaire, vous le verrez ici.
inbox-empty-default-title = Aucune notification pour l'instant
inbox-empty-default-subtitle = Les mises à jour des tickets, commentaires, mentions et documents que vous suivez s'afficheront ici.
inbox-footer-loading-more = Chargement...
inbox-footer-end-of-feed = Fin du fil
notifications-bell-header = Notifications
notifications-bell-open-inbox = Ouvrir la boîte de réception
notifications-bell-loading = Chargement...
notifications-bell-load-more = Charger plus
notifications-bell-mark-mentions-read = Marquer les mentions comme lues
notifications-bell-mark-all-read = Tout marquer comme lu
notifications-bell-settings = Paramètres
notifications-filter-tabs-all = Toutes
notifications-filter-tabs-unread = Non lues
notifications-filter-tabs-mentions = Mentions
notifications-toast-new-with-title = Nouvelle notification : { $title } ({ $seq })
notifications-toast-new = Nouvelle notification ({ $seq })
# Route meta titles
route-title-login = Connexion
route-title-reset-password = Réinitialiser le mot de passe
route-title-mfa-setup = Configuration de la MFA requise
route-title-accept-invitation = Accepter l'invitation
route-title-onboarding = Configuration
route-title-guest-submit-ticket = Soumettre un ticket
route-title-documentation = Documentation
route-title-help = Aide
route-title-dashboard = Tableau de bord
route-title-inbox = Boîte de réception
route-title-tickets = Tickets
# machine, à relire par un locuteur natif
route-title-plugin-page = Extension
plugin-page-unavailable = Cette page d'extension n'est pas disponible.
route-title-ticket-view = Voir le ticket
route-title-user-profile = Profil utilisateur
route-title-user-settings = Paramètres utilisateur
route-title-user-settings-profile = Paramètres du profil utilisateur
route-title-user-settings-appearance = Paramètres d'apparence de l'utilisateur
route-title-user-settings-language = Paramètres de langue de l'utilisateur
route-title-user-settings-notifications = Paramètres de notification de l'utilisateur
route-title-user-settings-security = Paramètres de sécurité de l'utilisateur
route-title-projects = Projets
route-title-cycles = Cycles
route-title-cycle-detail = Cycle
route-title-project-gantt = Gantt
route-title-assets = Ressources
route-title-asset-create = Créer un actif
route-title-asset-view = Détails de l'actif
route-title-project-detail = Détails du projet
route-title-error = Erreur
route-title-users = Personnes
route-title-documentation-drafts = Hors collection
route-title-collection = Collection
route-title-documentation-archived = Archivés
route-title-documentation-trash = Corbeille
route-title-knowledge-gaps = Lacunes de connaissances
route-title-profile = Profil
route-title-profile-settings = Paramètres
route-title-profile-settings-profile = Paramètres du profil
route-title-profile-settings-appearance = Paramètres d'apparence
route-title-profile-settings-language = Paramètres de langue
route-title-profile-settings-notifications = Paramètres de notification
route-title-profile-settings-security = Paramètres de sécurité
route-title-administration = Administration
route-title-admin-groups = Groupes
route-title-group-configuration = Configuration du groupe
route-title-admin-categories = Catégories
route-title-admin-workflow = Flux de travail
route-title-admin-asset-kinds = Types d'actifs
# Catalogue d'actifs (machine, à relire par un locuteur natif).
route-title-asset-catalog = Catalogue d'actifs
common-edit = Modifier
common-delete = Supprimer
common-save = Enregistrer
common-cancel = Annuler
# MACHINE TRANSLATION, pending native review
common-remove = Retirer
common-clear-search = Effacer la recherche
# MACHINE TRANSLATION, pending native review
common-remove-item-aria = Retirer { $name }
common-expand-section = Développer la section
common-collapse-section = Réduire la section
asset-catalog-title = Catalogue d'actifs
asset-catalog-description = Fabricants et modèles à partir desquels les actifs sont créés.
asset-catalog-manufacturers-heading = Fabricants
asset-catalog-add-manufacturer = Ajouter un fabricant
asset-catalog-edit-manufacturer = Modifier le fabricant
asset-catalog-manufacturers-empty = Aucun fabricant pour le moment
asset-catalog-models-heading = Modèles
asset-catalog-add-model = Ajouter un modèle
asset-catalog-edit-model = Modifier le modèle
asset-catalog-models-empty = Aucun modèle pour le moment
asset-catalog-need-manufacturer = Ajoutez d'abord un fabricant
asset-catalog-manufacturer-name = Nom
asset-catalog-manufacturer-name-placeholder = ex. Apple
asset-catalog-part-number = Référence
asset-catalog-part-number-placeholder = Facultatif
# Specs par défaut du modèle (machine, à relire par un locuteur natif).
asset-catalog-default-specs = Spécifications par défaut
asset-catalog-default-specs-hint = Pré-remplies sur chaque actif créé à partir de ce modèle. Laisser vide pour ignorer.
asset-catalog-notes = Notes
asset-catalog-delete-title = Supprimer
asset-catalog-manufacturer-delete-confirm = Supprimer le fabricant « { $name } » ?
asset-catalog-model-delete-confirm = Supprimer le modèle « { $name } » ? Les actifs créés à partir de celui-ci conservent leurs informations.
asset-catalog-manufacturer-save-failed = Impossible d'enregistrer le fabricant. Veuillez réessayer.
asset-catalog-model-save-failed = Impossible d'enregistrer le modèle. Veuillez réessayer.
asset-catalog-delete-failed = Suppression impossible. L'élément est peut-être encore utilisé.
asset-catalog-model-count = { $count ->
    [0] Aucun modèle
    [one] 1 modèle
   *[other] { $count } modèles
}
route-title-admin-asset-kinds-new = Nouveau type d'actif
route-title-admin-asset-kinds-edit = Modifier le type d'actif
route-title-admin-api-tokens = Jetons d'API
route-title-admin-workspaces = Espaces de travail
route-title-admin-workspace-members = Membres de l'espace de travail
route-title-admin-canned-responses = Réponses enregistrées
route-title-admin-canned-responses-new = Nouvelle réponse enregistrée
route-title-admin-canned-responses-edit = Modifier la réponse enregistrée
route-title-admin-webhooks = Webhooks
route-title-admin-sla = SLA
route-title-admin-plugins = Extensions
route-title-admin-plugin-registry = Registre des extensions
route-title-admin-plugin-sideload = Installer une extension
route-title-admin-plugin-detail = Détails de l'extension
route-title-admin-auth-providers = Fournisseurs d'authentification
route-title-admin-search = Gestion de l'index de recherche
route-title-admin-system-settings = Paramètres système
route-title-admin-branding = Image de marque
route-title-admin-audit-log = Journal d'audit
route-title-admin-email-queue = File d'attente des e-mails
route-title-admin-email-suppressions = Suppressions d'e-mails
route-title-admin-guest-access = Accès invité
route-title-admin-email-settings = Configuration des e-mails
route-title-admin-channels-email = Réception des e-mails
# MT: pending native review (fr-FR)
route-title-admin-channels-forwarding = Transfert d'e-mails
# MT: pending native review (fr-FR)
route-title-admin-unrouted-inbound = Courrier entrant non routé
route-title-admin-data-import = Importation de données
route-title-admin-microsoft-graph = Connexion Microsoft Graph
route-title-admin-ldap = LDAP / Active Directory

# MACHINE TRANSLATION (fr-FR) — pending native review
admin-ldap-title = LDAP / Active Directory
admin-ldap-subtitle = Connectez un annuaire pour synchroniser les utilisateurs et les groupes dans cet espace de travail.
admin-ldap-status-enabled = Activé
admin-ldap-status-disabled = Désactivé
admin-ldap-section-general = Intégration
admin-ldap-section-connection = Connexion
admin-ldap-section-auth = Authentification
admin-ldap-section-users = Mappage des utilisateurs
admin-ldap-enabled-label = Activer la synchronisation de l'annuaire
admin-ldap-enabled-desc = Une fois activé, les utilisateurs peuvent se connecter avec leurs identifiants d'annuaire et les synchronisations planifiées s'exécutent.
admin-ldap-preset-label = Préréglage du fournisseur
admin-ldap-preset-desc = Préremplir des valeurs par défaut adaptées à un type d'annuaire connu.
admin-ldap-preset-placeholder = Choisir un fournisseur…
admin-ldap-host-label = Hôte
admin-ldap-host-placeholder = dc01.corp.example.com
admin-ldap-host-desc = Le nom d'hôte du serveur d'annuaire. Les hôtes sur site doivent être autorisés via NOSDESK_OUTBOUND_ALLOWED_HOSTS.
admin-ldap-port-label = Port
admin-ldap-tls-label = Chiffrement
admin-ldap-tls-desc = LDAPS établit TLS dès le départ ; StartTLS met à niveau une connexion en clair avant la liaison.
admin-ldap-tls-ldaps = LDAPS
admin-ldap-tls-starttls = StartTLS
admin-ldap-timeout-label = Délai de connexion (secondes)
admin-ldap-timeout-desc = Durée d'attente pour la connexion et chaque opération.
admin-ldap-verify-label = Vérifier le certificat TLS
admin-ldap-verify-desc = Requis en production. À désactiver uniquement pour un annuaire de développement auto-signé.
admin-ldap-cacert-label = Certificat d'autorité (optionnel)
admin-ldap-cacert-desc = Collez un certificat PEM pour faire confiance à une autorité privée.
admin-ldap-binddn-label = DN de liaison
admin-ldap-binddn-placeholder = CN=svc-nosdesk,OU=Service Accounts,DC=corp,DC=example,DC=com
admin-ldap-binddn-desc = Le compte de service utilisé pour interroger l'annuaire. Laissez vide pour une liaison anonyme.
admin-ldap-bindpw-label = Mot de passe de liaison
admin-ldap-bindpw-placeholder = Mot de passe du compte de service
admin-ldap-bindpw-keep = Laisser vide pour conserver le mot de passe enregistré
admin-ldap-bindpw-stored = Un mot de passe est enregistré. Saisissez-en un nouveau pour le changer.
admin-ldap-bindpw-desc = Requis lorsqu'un DN de liaison est défini.
admin-ldap-bindpw-clear = Supprimer le mot de passe enregistré
admin-ldap-bindpw-clear-undo = Conserver le mot de passe enregistré
admin-ldap-userbase-label = DN de base des utilisateurs
admin-ldap-userbase-placeholder = OU=People,DC=corp,DC=example,DC=com
admin-ldap-userbase-desc = Le sous-arbre dans lequel rechercher les utilisateurs.
admin-ldap-userattr-label = Attribut de nom d'utilisateur
admin-ldap-userattr-desc = L'attribut avec lequel les utilisateurs se connectent (sAMAccountName, uid…).
admin-ldap-pagesize-label = Taille de page
admin-ldap-pagesize-desc = Résultats par page pour les grands annuaires.
admin-ldap-filter-label = Filtre utilisateur
admin-ldap-filter-desc = Un filtre LDAP contenant l'espace réservé { "{" }username{ "}" }.
admin-ldap-filter-error = Le filtre doit contenir l'espace réservé { "{" }username{ "}" }.
admin-ldap-test = Tester la connexion
admin-ldap-testing = Test en cours…
admin-ldap-test-ok = Connecté
admin-ldap-test-failed = Échec de la connexion
admin-ldap-test-save-first = Enregistrez vos modifications pour les tester
admin-ldap-sync = Synchroniser maintenant
admin-ldap-syncing = Synchronisation…
admin-ldap-sync-done = { $synced } sur { $seen } utilisateurs synchronisés ({ $errors } erreurs)
admin-ldap-sync-save-first = Enregistrez vos modifications avant de synchroniser
admin-ldap-sync-enable-first = Activez l'intégration pour synchroniser
admin-ldap-save = Enregistrer les modifications
admin-ldap-saving = Enregistrement…
admin-ldap-saved = Paramètres LDAP enregistrés
admin-ldap-error-load = Échec du chargement des paramètres LDAP
admin-ldap-error-save = Échec de l'enregistrement des paramètres LDAP
admin-ldap-save-needs-numbers = Renseignez le port, le délai d'expiration et la taille de page pour enregistrer.
admin-ldap-save-needs-host = Ajoutez un hôte pour enregistrer tant que l'intégration est activée.
admin-ldap-save-needs-base-dn = Ajoutez un DN de base des utilisateurs pour enregistrer tant que l'intégration est activée.
admin-ldap-error-sync = Échec de la synchronisation ; consultez les journaux du serveur
admin-ldap-section-status = Synchronisation et état
admin-ldap-mode-incremental = Synchronisation incrémentielle active
admin-ldap-mode-full = Synchronisation complète
admin-ldap-last-reconcile = Dernière réconciliation complète { $when }
admin-ldap-last-run = Dernière exécution
admin-ldap-run-started = Démarrée
admin-ldap-run-duration = Durée
admin-ldap-run-synced = Synchronisés
admin-ldap-run-errors = Erreurs
admin-ldap-no-runs = Aucune synchronisation pour le moment. Activez l'intégration et lancez Synchroniser maintenant.
admin-ldap-history = Historique
admin-ldap-run-sync = Synchronisation manuelle
admin-ldap-run-reconcile = Réconciliation nocturne
admin-ldap-run-counts = { $synced } synchronisés · { $errors } erreurs
admin-ldap-run-status-completed = Terminée
admin-ldap-run-status-completed_with_errors = Terminée avec des erreurs
admin-ldap-run-status-failed = Échouée
admin-ldap-run-status-running = En cours
admin-ldap-run-status-error = Échouée
admin-ldap-run-status-cancelled = Annulée
admin-ldap-section-groups = Groupes et rôles
admin-ldap-groupbase-label = DN de base des groupes
admin-ldap-groupbase-placeholder = OU=Groups,DC=corp,DC=example,DC=com
admin-ldap-groupbase-desc = Le sous-arbre dans lequel rechercher les groupes. Laissez vide pour ignorer la synchronisation des groupes.
admin-ldap-group-objectclass-label = Classe d'objet du groupe
admin-ldap-group-member-label = Attribut de membre
admin-ldap-group-name-label = Attribut de nom
admin-ldap-roles-heading = Associer des groupes à des rôles
admin-ldap-roles-help = Les membres d'un groupe associé obtiennent ce rôle. Un utilisateur dans plusieurs groupes associés obtient le rôle le plus élevé.
admin-ldap-discover = Découvrir les groupes
admin-ldap-discovering = Découverte…
admin-ldap-discover-found = { $count } groupes trouvés
admin-ldap-discover-failed = Impossible de parcourir les groupes
admin-ldap-discover-save-first = Enregistrez vos modifications pour parcourir les groupes
admin-ldap-discover-hint = Découvrez les groupes pour choisir depuis votre annuaire
admin-ldap-role-group-label = Groupe d'annuaire
admin-ldap-role-group-placeholder = Sélectionner un groupe…
admin-ldap-role-role-label = Rôle dans l'espace de travail
admin-ldap-role-member = Membre
admin-ldap-role-agent = Agent
admin-ldap-role-admin = Administrateur
admin-ldap-role-add = Ajouter une association
admin-ldap-role-remove = Supprimer l'association
admin-ldap-role-default-note = Tous les autres → Membre
admin-ldap-role-admin-warning = Les membres d'un groupe associé à Administrateur peuvent gérer les paramètres et les membres de l'espace de travail. Associez avec prudence.
admin-ldap-section-attrs = Mappage des attributs
admin-ldap-attrs-help = Associez les champs de l'espace de travail aux attributs de l'annuaire. Laissez un champ vide pour utiliser la valeur par défaut indiquée.
admin-ldap-attrs-more = Afficher plus de champs
admin-ldap-attrs-less = Afficher moins de champs
admin-ldap-attr-external_id = Identifiant stable
admin-ldap-attr-email = E-mail
admin-ldap-attr-display_name = Nom affiché
admin-ldap-attr-first_name = Prénom
admin-ldap-attr-last_name = Nom
admin-ldap-attr-title = Fonction
admin-ldap-attr-department = Service
admin-ldap-attr-organization = Organisation
admin-ldap-attr-office_location = Bureau
admin-ldap-attr-phone = Téléphone
admin-ldap-attr-mobile = Mobile
admin-ldap-attr-street = Rue
admin-ldap-attr-city = Ville
admin-ldap-attr-region = État / région
admin-ldap-attr-postal_code = Code postal
admin-ldap-attr-country = Pays
admin-ldap-preview = Prévisualiser l'impact
admin-ldap-previewing = Prévisualisation…
admin-ldap-preview-failed = Échec de la prévisualisation
admin-ldap-preview-save-first = Enregistrez vos modifications pour prévisualiser
admin-ldap-preview-users = { $count } utilisateurs seraient synchronisés
admin-ldap-preview-members = { $count } membres
admin-ldap-preview-not-found = groupe introuvable dans l'annuaire
admin-ldap-preview-default = Tous les autres → Membre
route-title-admin-csv-import = Importation CSV
# MT: pending native review (fr-FR)
route-title-admin-docs-import = Importer de la documentation
# MT: pending native review (fr-FR)
route-title-admin-import-saved-matches = Correspondances enregistrées
# MT: pending native review (fr-FR)
route-title-admin-import-detail = Import
route-title-admin-backup-restore = Sauvegarde et restauration
route-title-group-detail = Détails du groupe
route-title-authenticating = Authentification en cours...
route-title-auth-confirmed = Confirmer que c'est vous

# Loading modals + scattered polish
common-loading-projects = Chargement des projets...
common-loading-devices = Chargement des actifs...
common-loading-generic = Chargement...
common-loading-groups = Chargement des groupes...
common-delete-item-aria = Supprimer { $name }
admin-branding-aria-logo = Logo
admin-branding-aria-logo-light = Logo pour thème clair
admin-branding-aria-favicon = Favicon

# Store error messages
error-store-workflow-states-load = Impossible de charger les états du flux de travail.
error-store-public-settings-load = Impossible de charger les paramètres publics.
error-store-feature-flags-load = Impossible de charger les indicateurs de fonctionnalité.
error-store-recent-tickets-load = Impossible de récupérer les tickets récents.
error-store-saved-views-load = Impossible de charger les vues enregistrées.
error-store-saved-view-save = Impossible d'enregistrer la vue.
error-store-saved-view-update = Impossible de mettre à jour la vue.
error-store-saved-view-delete = Impossible de supprimer la vue.
error-store-cycles-load = Impossible de charger les cycles.
error-store-cycle-create = Impossible de créer le cycle.
error-store-cycle-update = Impossible de mettre à jour le cycle.
error-store-cycle-complete = Impossible de terminer le cycle.
error-store-cycle-archive = Impossible d'archiver le cycle.
error-store-auth-profile-load = Impossible de charger votre profil. Veuillez réessayer.
error-store-auth-mfa-setup-start = Impossible de démarrer la configuration MFA. Veuillez réessayer.
error-store-auth-mfa-setup-complete = Impossible de terminer la configuration MFA. Veuillez réessayer.

# Q2 polish: helpers + registries + errors
priority-urgent = Urgent
priority-high = Haute
priority-medium = Moyenne
priority-low = Basse
priority-none = Aucune priorité
sla-breached = Dépassé
sla-at-risk = À risque
sla-on-track = Dans les temps
sla-paused = En pause
sla-none = Pas de SLA
status-open = Ouvert
status-in-progress = En cours
status-closed = Fermé
status-cancelled = Annulé
status-unknown = Inconnu
color-red = Rouge
color-orange = Orange
color-yellow = Jaune
color-green = Vert
color-cyan = Cyan
color-blue = Bleu
color-purple = Violet
color-pink = Rose
# MACHINE TRANSLATION, pending native review
color-slider-hue = Teinte
color-slider-saturation = Saturation
color-slider-lightness = Luminosité
color-slider-hue-value = { $name }, { $degrees } degrés
color-slider-percent-value = { $value } %
color-hex-label = Valeur hexadécimale
color-picker-expand = Plus d'options de couleur
color-picker-collapse = Moins d'options de couleur
color-picker-reset = Rétablir les valeurs par défaut
color-presets-label = Couleurs enregistrées
priority-indicator-low-aria = Priorité basse
priority-indicator-medium-aria = Priorité moyenne
priority-indicator-high-aria = Priorité haute
priority-indicator-unknown-aria = Priorité inconnue
search-entity-type-tickets = Tickets
search-entity-type-comments = Commentaires
search-entity-type-documentation = Documentation
search-entity-type-attachments = Pièces jointes
search-entity-type-devices = Actifs
search-entity-type-users = Utilisateurs
search-entity-type-projects = Projets
plugin-permission-ticket-read-label = Lire les tickets
plugin-permission-ticket-read-description = Lire les données des tickets
plugin-permission-ticket-write-label = Écrire les tickets
plugin-permission-ticket-write-description = Créer et mettre à jour des tickets
plugin-permission-ticket-comment-label = Commenter les tickets
plugin-permission-ticket-comment-description = Ajouter des commentaires aux tickets
plugin-permission-ticket-delete-label = Supprimer les tickets
plugin-permission-ticket-delete-description = Supprimer des tickets
plugin-permission-asset-read-label = Lire les actifs
plugin-permission-asset-read-description = Lire les données des actifs
plugin-permission-asset-write-label = Écrire des actifs
plugin-permission-asset-write-description = Créer et mettre à jour des actifs
plugin-permission-user-read-label = Lire les utilisateurs
plugin-permission-user-read-description = Lire les données de profil utilisateur
plugin-permission-storage-plugin-label = Stockage du plugin
plugin-permission-storage-plugin-description = Stocker des données clé-valeur propres au plugin
plugin-permission-collection-read-label = Lire les collections
plugin-permission-collection-read-description = Lire les enregistrements de collections typées
plugin-permission-collection-write-label = Écrire les collections
plugin-permission-collection-write-description = Créer et mettre à jour les enregistrements de collections typées
# MACHINE TRANSLATION, pending native review
plugin-permission-network-label = Accès réseau
plugin-permission-network-description = Effectuer des requêtes réseau vers { $host }
# MACHINE TRANSLATION, pending native review
plugin-permission-resource-label = Charger des ressources { $kind }
# MACHINE TRANSLATION, pending native review
plugin-permission-resource-description = Charger { $kind } depuis { $host } dans la vue du plugin. Une origine approuvée peut recevoir des données via l'URL de la ressource, n'autorisez donc que les hôtes de confiance.
# MACHINE TRANSLATION, pending native review
plugin-permission-link-label = Ouvrir des liens
# MACHINE TRANSLATION, pending native review
plugin-permission-link-description = Ouvrir des pages de { $host } dans un nouvel onglet
# MACHINE TRANSLATION, pending native review
plugin-permission-reason-prefix = Raison de l'auteur :
plugin-permission-unknown-label = { $permission }
plugin-permission-unknown-description = Une autorisation non reconnue
plugin-permission-destructive-badge = Peut modifier des données
plugin-detail-consent-heading = Autorisations demandées
plugin-detail-consent-pending-title = En attente de votre approbation
plugin-detail-consent-pending-body = Ce plugin ne s'exécutera pas tant que vous n'aurez pas examiné et approuvé les autorisations qu'il demande.
plugin-detail-consent-approve = Approuver et activer
plugin-detail-consent-approving = Approbation…
error-resource-not-found = La ressource demandée est introuvable.
error-network = Impossible de joindre le serveur. Il est peut-être hors ligne ou injoignable.
error-timeout = La requête a expiré. Le serveur la traite peut-être encore.
error-session-expired = Votre session a expiré. Veuillez vous reconnecter.
error-forbidden = Vous n'avez pas l'autorisation d'effectuer cette action.
plugin-error-load-failed = Échec du chargement du plugin
plugin-error-pending-review = Ce plugin est en attente de validation
plugin-error-not-installed = Composant du plugin non installé
plugin-error-component-not-found = Composant introuvable dans le plugin
plugin-error-timeout = Le plugin a mis trop de temps à charger
plugin-error-failed = Échec du chargement du plugin
bulk-action-undo = Annuler
bulk-action-undone = Annulé
bulk-action-undo-failed = Échec de l'annulation
passkey-last-used-never = Jamais

# Dashboard widget registry
dashboard-widget-assigned-tickets-title = Tickets assignés
dashboard-widget-assigned-tickets-description = Votre file de travail actuelle avec statut et priorité.
dashboard-widget-stats-yours-title = Vos compteurs
dashboard-widget-stats-yours-description = Compteurs rapides des tickets qui vous sont assignés, par statut.
dashboard-widget-stats-queue-title = Compteurs de file
dashboard-widget-stats-queue-description = Tickets non assignés et totaux dans la file.

# DRAFT — system dashboard widgets (chart-backed defaults)
dashboard-widget-ticket-volume-title = Volume des tickets
dashboard-widget-ticket-volume-description = Tickets créés, résolus et ouverts dans une vue avec tendances et deltas de comparaison.
dashboard-ticket-volume-created = Créés
dashboard-ticket-volume-resolved = Résolus
dashboard-ticket-volume-open = Ouverts
dashboard-ticket-volume-created-hint = Tickets créés sur la période sélectionnée
dashboard-ticket-volume-resolved-hint = Tickets résolus sur la période sélectionnée
dashboard-ticket-volume-open-hint = Tickets pas encore fermés
dashboard-ticket-volume-view-all = Voir les tickets
dashboard-system-tickets-created-title = Créés
dashboard-system-tickets-created-description = Tickets créés sur la plage de temps actuelle.
dashboard-system-tickets-resolved-title = Résolus
dashboard-system-tickets-resolved-description = Tickets résolus sur la plage de temps actuelle.
dashboard-system-tickets-open-title = Ouverts
dashboard-system-tickets-open-description = Tickets actuellement dans un état ouvert.
dashboard-system-tickets-over-time-title = Flux net de tickets
dashboard-system-tickets-over-time-description = Créés moins résolus par période. Au-dessus de l'axe, l'arriéré a augmenté ; en dessous, il a diminué.
dashboard-flow-chart-aria-label = Flux net de tickets, créés moins résolus par période
dashboard-flow-net-grew = Arriéré en hausse
dashboard-flow-net-shrank = Arriéré en baisse
dashboard-flow-net-balanced = Équilibré
dashboard-system-volume-by-category-title = Volume par catégorie
dashboard-system-volume-by-category-description = Principales catégories par nombre de tickets sur la fenêtre active.
dashboard-system-volume-by-priority-title = Volume par priorité
dashboard-system-volume-by-priority-description = Nombre de tickets par niveau de priorité.

dashboard-widget-unassigned-queue-title = File non assignée
dashboard-widget-unassigned-queue-description = Tickets ouverts les plus anciens sans assigné. Prenez le suivant.
dashboard-widget-recently-viewed-title = Récemment consultés
dashboard-widget-recently-viewed-description = Tickets que vous avez consultés récemment.
dashboard-widget-starred-docs-title = Documents favoris
dashboard-widget-starred-docs-description = Pages de documentation que vous avez mises en favori.
dashboard-widget-my-devices-title = Mes actifs
dashboard-widget-my-devices-description = Actifs qui vous sont attribués en tant qu'utilisateur principal.
dashboard-widget-channel-health-title = Santé des canaux
dashboard-widget-channel-health-description = État des canaux email entrants : dernier sondage, activation, erreurs.
dashboard-widget-requested-tickets-title = Vos demandes
dashboard-widget-requested-tickets-description = Tickets que vous avez ouverts avec leur statut.
dashboard-widget-requested-tickets-prop-title = Vos demandes
dashboard-widget-stats-summary-title = Résumé des demandes
dashboard-widget-stats-summary-description = Nombre de vos demandes par statut.
dashboard-widget-knowledge-gaps-title = Lacunes documentaires
dashboard-widget-knowledge-gaps-description = Principaux articles à rédiger, classés selon les tickets.

dashboard-widget-sla-health-title = Santé SLA
dashboard-widget-sla-health-description = Vue d'ensemble des tickets couverts par une politique SLA.

# MACHINE TRANSLATION, pending native review (dashboard widget arrangement)
dashboard-widget-context-menu-width-heading = Largeur
dashboard-widget-context-menu-width-1 = 1 colonne
dashboard-widget-context-menu-width-2 = 2 colonnes
dashboard-widget-context-menu-width-3 = 3 colonnes
dashboard-widget-context-menu-height-heading = Hauteur
dashboard-widget-context-menu-height-1 = Basse
dashboard-widget-context-menu-height-2 = Moyenne
dashboard-widget-context-menu-height-3 = Haute
dashboard-widget-context-menu-hide = Masquer le widget
dashboard-widget-resize-badge = { $cols } × { $rows }
dashboard-widget-resize-width-label = Redimensionner la largeur
dashboard-widget-resize-height-label = Redimensionner la hauteur
dashboard-widget-resize-corner-label = Redimensionner le widget
dashboard-widget-a11y-moved = Déplacé en position { $position } sur { $total }
dashboard-widget-a11y-moved-cell = Déplacé en colonne { $col } sur { $cols }, ligne { $row }
dashboard-widget-a11y-resized = Redimensionné en { $cols } par { $rows }

dashboard-sla-health-title = Santé SLA
dashboard-sla-health-action = Admin SLA
dashboard-sla-health-tracked = Suivis
dashboard-sla-health-breached = Violés
dashboard-sla-health-at-risk = À risque
dashboard-sla-health-paused = En pause
dashboard-sla-health-error = Impossible de charger la santé SLA
dashboard-sla-health-empty-title = Aucun ticket suivi
dashboard-sla-health-empty-description = Aucun ticket ouvert ne correspond actuellement à une politique SLA.
# Q1 polish: template attributes + static text
tickets-row-new-activity-tooltip = Nouvelle activité depuis votre dernière consultation
tickets-row-new-activity-aria = Nouvelle activité
common-confirm-delete-title = Confirmer la suppression
common-toast-dismiss = Fermer
# Enregistrement d'un fichier (machine, à relire par un locuteur natif)
common-file-save-failed = Impossible d'enregistrer le fichier
common-error-banner-dismiss = Fermer l'erreur
common-route-progress-aria = Chargement
common-bulk-actions-aria = Actions groupées
common-loading-more-aria = Chargement de la suite
ptr-refreshing = Actualisation…
ptr-updated = Mis à jour
pagination-controls-per-page = par page
pagination-controls-of-total = sur { $total }
pagination-controls-items = { $count ->
    [one] { $count } élément
   *[other] { $count } éléments
}
pagination-controls-page = Page
pagination-controls-show = Afficher
# MACHINE TRANSLATION, pending native review
pagination-controls-previous = Page précédente
pagination-controls-next = Page suivante
asset-modal-title = Sélectionner un actif
asset-modal-search-placeholder = Rechercher des actifs par nom, hôte, numéro de série, fabricant ou utilisateur...
asset-modal-owner = Propriétaire
asset-modal-unassigned = Non attribué
asset-modal-col-device = Actif
asset-modal-col-status = Statut
asset-modal-col-serial = Série
asset-modal-col-user = Utilisateur
project-modal-title = Ajouter au projet
project-modal-search-placeholder = Rechercher des projets par nom ou description...
project-modal-col-name = Nom du projet
project-modal-col-description = Description
project-modal-col-status = Statut
project-modal-col-tickets = Tickets
project-modal-col-action = Action
# Sélecteur de projet (machine, à relire par un locuteur natif).
project-modal-already-added = Déjà ajouté
project-modal-select = Sélectionner
project-modal-added = Ajouté
project-modal-no-description = Aucune description
project-modal-cancel = Annuler
project-modal-count = { $count } disponible(s)
# Sélecteur de tickets à ajouter au projet (machine, à relire par un locuteur natif).
project-ticket-picker-title = Ajouter des tickets
project-ticket-picker-search-placeholder = Rechercher des tickets par titre ou #id...
project-ticket-picker-empty = Aucun ticket à ajouter
project-ticket-picker-empty-search = Aucun ticket ne correspond à votre recherche
project-ticket-picker-add = Ajouter
project-ticket-picker-count = { $count } affiché(s)
project-ticket-picker-done = Terminé
kanban-recurring-tooltip = Ticket récurrent
kanban-recurring-aria = Récurrent
kanban-sla-aria = Statut SLA
# Ajout rapide en colonne kanban (machine, à relire par un locuteur natif).
kanban-quick-add-placeholder = Titre du nouveau ticket...
kanban-quick-add-aria = Ajouter un ticket à { $column }
# Compositeur de colonne kanban (machine, à relire par un locuteur natif).
kanban-composer-placeholder = Créer ou ajouter un ticket...
kanban-composer-create = Créer « { $title } »
kanban-composer-existing = Ajouter un ticket existant
kanban-composer-recent = Tickets récents
kanban-add-ticket = Ajouter un ticket
kanban-drop-here = Déposer ici
calendar-today = Aujourd'hui
# MT: pending native review (fr-FR)
calendar-previous-month = Mois précédent
# MT: pending native review (fr-FR)
calendar-next-month = Mois suivant
# MT: pending native review (fr-FR)
calendar-range-label = Période
# MT: pending native review (fr-FR)
calendar-range-month = Mois
# MT: pending native review (fr-FR)
calendar-range-agenda = Agenda
# MT: pending native review (fr-FR)
calendar-month-empty = Rien de prévu ce mois-ci
# MT: pending native review (fr-FR)
calendar-agenda-load =
    { $count ->
        [one] 1 tâche à partir d'aujourd'hui
       *[other] { $count } tâches à partir d'aujourd'hui
    }
# MT: pending native review (fr-FR)
calendar-agenda-empty = Rien de prévu à partir d'aujourd'hui
# MT: pending native review (fr-FR)
calendar-agenda-start = Rien de prévu avant le { $day }.
# MT: pending native review (fr-FR)
calendar-agenda-end = Rien de prévu après le { $day }.
# MT: pending native review (fr-FR)
calendar-overdue-count = { $count } en retard
# MT: pending native review (fr-FR)
calendar-overdue-jump = { $count } en retard, aller à la plus ancienne
# MT: pending native review (fr-FR)
calendar-more = { $count } de plus
# MT: pending native review (fr-FR)
calendar-job-overdue = en retard
# MT: pending native review (fr-FR)
calendar-undated-button = Sans date, { $count }
# MT: pending native review (fr-FR)
calendar-undated-title = Sans date
# MT: pending native review (fr-FR)
calendar-overlay-count =
    { $count ->
        [one] 1 autre date
       *[other] { $count } autres dates
    }
# MT: pending native review (fr-FR)
calendar-sla-breached = SLA dépassé : { $title }
# MT: pending native review (fr-FR)
calendar-sla-target = Objectif SLA : { $title }
# MT: pending native review (fr-FR)
calendar-warranty-ends = Fin de garantie : { $device }
# MT: pending native review (fr-FR)
calendar-show-more = Afficher { $count } de plus
gantt-today = Aujourd'hui
gantt-title = Gantt
# Gantt : zoom, ajustement, tickets non planifiés (machine, à relire par un locuteur natif).
gantt-zoom-week = Semaine
gantt-zoom-month = Mois
gantt-zoom-quarter = Trimestre
gantt-fit = Ajuster
gantt-pan-previous = Décaler vers la gauche
gantt-pan-next = Décaler vers la droite
# Bouton de débordement de la barre d'outils (machine, à relire par un locuteur natif).
gantt-more-controls = Plus de commandes
gantt-unscheduled = Non planifiés ({ $count })
gantt-unscheduled-drag-hint = Faites glisser sur la chronologie pour planifier.
gantt-nothing-scheduled = Rien n'est encore planifié. Ouvrez un ticket pour lui donner une échéance.
gantt-nothing-scheduled-desktop = Rien n'est encore planifié. Faites glisser un ticket depuis « Non planifié » sur la chronologie, ou donnez-lui une échéance.
# Ligne de date sur un bloc de chronologie verticale (machine, à relire par un locuteur natif).
gantt-due-short = Échéance { $date }
# État vide de la chronologie (machine, à relire par un locuteur natif).
gantt-empty-title = Aucun ticket sur la chronologie pour l'instant
gantt-empty-description = Les tickets avec une date d'échéance apparaissent ici, répartis dans le temps. Ajoutez-en un depuis le tableau pour commencer.
# Carte de survol du Gantt (machine, à relire par un locuteur natif).
gantt-hover-dates = Dates
gantt-hover-assignee = Responsable
gantt-hover-cycle = Cycle
gantt-hover-dependencies = Dépendances
gantt-hover-blocks = Bloque { $count }
gantt-hover-blocked-by = Bloqué par { $count }
gantt-hover-reschedule-hint = Faites glisser le bord droit pour modifier l'échéance
# Regroupement du Gantt (machine, à relire par un locuteur natif).
gantt-group-by = Regrouper par
# MACHINE TRANSLATION, pending native review
gantt-sort-by = Trier les lignes par
gantt-sort-start = Date de début
gantt-sort-due = Date d'échéance
gantt-sort-priority = Priorité
gantt-group-cycle = Cycle
gantt-group-state = État
gantt-group-assignee = Responsable
gantt-group-no-cycle = Sans cycle
gantt-group-unassigned = Non attribué
gantt-group-span-label = Plier ou déplier le groupe
gantt-board-label = Chronologie. Clavier : T aujourd'hui, F ajuster, crochets pour naviguer, moins et égal pour zoomer.
gantt-nudge-announce = { $title } échéance { $date }
gantt-dependencies-failed = Le chargement des dépendances a échoué ; les flèches sont masquées.
gantt-retry = Réessayer
user-cell-missing-tooltip = Cet utilisateur n'existe plus
user-cell-unknown = Inconnu
# $name and $email are placed by the page, which styles them.
user-settings-managing = Gestion des paramètres pour { $name } ({ $email })
user-settings-managing-no-email = Gestion des paramètres pour { $name }
user-settings-groups-title = Groupes
user-settings-role-management-title = Gestion des rôles
# user-settings-cp-managed-* (machine, à relire par un locuteur natif).
user-settings-account-setup-title = Configuration du compte
user-settings-account-setup-pending = En attente
user-settings-invitation-pending = Invitation en attente
user-settings-resend-invitation-title = Renvoyer l'invitation par e-mail
user-settings-danger-zone-title = Zone dangereuse
# TODO native-review fr-FR for the account-deletion keys below.
user-settings-danger-zone-subtitle = Actions qui retirent un accès ou des données
user-settings-delete-modal-title = Confirmer la suppression du compte
user-settings-delete-item-profile = Informations et paramètres du profil
user-settings-delete-item-tickets = Tous les tickets créés ou attribués à cet utilisateur
user-settings-delete-item-comments = Commentaires et historique d'activité
user-settings-delete-item-access = Accès à tous les systèmes et ressources
user-settings-delete-user-title = Supprimer le compte utilisateur
user-settings-delete-user-description = Déconnecte { $name } et bloque son accès immédiatement. Le compte est définitivement supprimé après 30 jours, sauf si un administrateur le restaure.
user-settings-delete-button = Supprimer le compte
user-settings-delete-self-hint = Pour supprimer votre compte, contactez l'administrateur de votre espace de travail.
user-settings-delete-modal-warning = { $name } perd l'accès immédiatement. Le compte est définitivement supprimé après 30 jours, et un administrateur peut le restaurer d'ici là.
user-settings-delete-modal-removes = Après 30 jours, ceci supprime définitivement :
user-settings-delete-cancel = Annuler
user-settings-delete-confirm = Supprimer le compte
user-settings-delete-error = Impossible de supprimer le compte. Réessayez.
user-settings-delete-member-elsewhere = Cette personne appartient aussi à d'autres espaces de travail, son compte ne peut donc pas être supprimé ici. Retirez-la plutôt de cet espace de travail.
user-settings-delete-admin-hint = Les administrateurs ne peuvent pas être supprimés. Pour supprimer ce compte, changez d'abord son rôle.
user-settings-account-member-elsewhere = { $name } appartient aussi à d'autres espaces de travail, donc seule cette personne peut modifier son nom, sa photo, ses adresses e-mail et sa langue. Ses groupes ici restent gérés par vous.
user-settings-account-administrator = { $name } est administrateur, donc seuls cette personne ou un propriétaire peuvent modifier son nom, sa photo, ses adresses e-mail, sa langue et sa connexion. Ses groupes ici restent gérés par vous.
admin-plugins-list-title = Plugins
admin-plugins-list-aria-filter = Filtrer les plugins
admin-plugins-list-search-placeholder = Rechercher des plugins
admin-plugins-list-uninstall-title = Désinstaller le plugin
inbox-title = Boîte de réception
inbox-aria-filter = Filtrer les notifications
inbox-aria-bulk-actions = Actions groupées
inbox-aria-clear-selection = Effacer la sélection
inbox-aria-select-all = Tout sélectionner
# MACHINE TRANSLATION, pending native review
inbox-aria-select-item = Sélectionner : { $title }
inbox-selected-count = { $count ->
    [one] { $count } sélectionné
   *[other] { $count } sélectionnés
}
inbox-action-mark-read = Marquer comme lu
inbox-action-delete = Supprimer
inbox-aria-mark-read = Marquer comme lu : { $title }
inbox-aria-mark-unread = Marquer comme non lu : { $title }
inbox-aria-archive = Archiver : { $title }
# MACHINE TRANSLATION, pending native review (inbox snooze)
inbox-snooze-trigger = Reporter : { $title }
inbox-snooze-heading = Reporter à…
inbox-snooze-later-today = Plus tard aujourd'hui
inbox-snooze-tomorrow = Demain
inbox-snooze-next-week = La semaine prochaine
notifications-bell-aria-trigger = Notifications
notifications-bell-aria-filter = Filtrer les notifications
editor-mentions-hint-select = Sélectionner
editor-mentions-hint-close = Fermer
editor-mentions-helper-type = Tapez
editor-mentions-helper-suffix = pour mentionner quelqu'un
editor-ticket-picker-prompt = Saisissez un numéro ou un titre de ticket
editor-ticket-picker-empty = Aucun ticket trouvé

# R1 auth UX errors
auth-mfa-check-failed = Échec de la vérification du statut MFA
auth-mfa-setup-failed = Échec de la configuration de la MFA
auth-mfa-setup-failed-retry = La configuration de la MFA a échoué. Veuillez réessayer.
auth-mfa-code-invalid = Veuillez saisir un code valide à 6 chiffres
auth-mfa-secret-missing = Le secret MFA est manquant. Veuillez relancer la configuration.
auth-mfa-verify-failed = Code de vérification invalide. Veuillez réessayer.
auth-mfa-enable-failed = Échec de l'activation de la MFA
auth-mfa-disable-failed = Échec de la désactivation de la MFA
auth-mfa-backup-codes-failed = Échec de la régénération des codes de secours
auth-passkey-load-failed = Échec du chargement des clés d'accès
auth-passkey-not-supported-browser = Les clés d'accès ne sont pas prises en charge par ce navigateur
auth-passkey-not-supported-device = Les clés d'accès ne sont pas prises en charge par cet appareil
auth-passkey-max-reached = Nombre maximal de clés d'accès atteint (10)
auth-passkey-registered = Clé d'accès « { $name } » enregistrée avec succès
auth-passkey-registration-not-allowed = L'enregistrement a été annulé ou refusé
auth-passkey-already-registered = Cette clé d'accès est déjà enregistrée
auth-passkey-registration-cancelled = Enregistrement annulé
auth-passkey-register-failed = Échec de l'enregistrement de la clé d'accès
auth-passkey-login-success = Connexion réussie avec la clé d'accès
auth-passkey-auth-not-allowed = L'authentification a été annulée ou refusée
auth-passkey-none-registered = Aucune clé d'accès enregistrée pour ce compte
auth-passkey-auth-cancelled = Authentification annulée
auth-passkey-login-failed = Échec de la connexion avec la clé d'accès
auth-passkey-name-required = Le nom de la clé d'accès est requis
auth-passkey-name-too-long = Le nom de la clé d'accès doit faire 100 caractères ou moins
auth-passkey-renamed = Clé d'accès renommée
auth-passkey-rename-failed = Échec du renommage de la clé d'accès
auth-passkey-delete-password-required = Mot de passe requis pour supprimer une clé d'accès
auth-passkey-deleted = Clé d'accès supprimée
auth-passkey-incorrect-password = Mot de passe incorrect
auth-passkey-delete-failed = Échec de la suppression de la clé d'accès
ticket-data-load-failed = Impossible de charger le ticket. Veuillez réessayer plus tard.
plugins-load-failed = Échec du chargement des plugins
search-failed = La recherche a échoué. Veuillez réessayer.
auth-autologin-prompt = Veuillez vous connecter avec vos identifiants.
auth-login-rate-limited = Trop de requêtes. Veuillez patienter un instant.
# MACHINE TRANSLATION, pending native review
auth-mfa-rate-limited = Trop de tentatives MFA. Veuillez réessayer plus tard.
auth-mfa-rate-limited-retry = Trop de tentatives MFA. Veuillez réessayer dans { $seconds } secondes.
auth-mfa-failed = Échec de la vérification MFA. Veuillez réessayer.
auth-login-network-error = Erreur réseau. Veuillez vérifier votre connexion.
auth-login-backup-codes-low = Connexion réussie. Pensez à régénérer vos codes de secours, il vous en reste 2 ou moins.
ticket-audio-play-failed = Échec de la lecture audio
asset-modal-load-failed = Échec du chargement des actifs. Veuillez réessayer.
project-modal-load-failed = Échec du chargement des projets. Veuillez réessayer plus tard.
user-profile-load-failed = Échec du chargement des informations de l'utilisateur
# R2 filter facets + ticket columns
filter-facet-title = Titre
filter-facet-status = Statut
filter-facet-priority = Priorité
filter-facet-assignee = Assigné
# MACHINE TRANSLATION, pending native review
filter-facet-requester = Demandeur
filter-facet-sla = SLA
filter-facet-cycle = Cycle
filter-assignee-unassigned = Non assigné
filter-assignee-loading = Chargement…
filter-cycle-option = Cycle nº { $id }
filter-summary-n-selected = { $count } sélectionnés
tickets-column-id = N°
tickets-column-id-description = Numéro du ticket
tickets-column-title = Titre
tickets-column-title-description = Sujet du ticket
tickets-column-status = Statut
tickets-column-status-description = État du workflow
tickets-column-priority = Priorité
tickets-column-priority-description = Priorité
tickets-column-assignee = Assigné à
tickets-column-assignee-description = Propriétaire du ticket
tickets-column-requester = Demandeur
tickets-column-requester-description = Personne ayant signalé le ticket
tickets-column-category = Catégorie
tickets-column-category-description = Étiquette de catégorie du ticket
tickets-column-cycle = Cycle
tickets-column-cycle-description = Appartenance au cycle
tickets-column-due-date = Échéance
tickets-column-due-date-description = Date limite
tickets-column-last-activity = Mis à jour
tickets-column-last-activity-description = Dernière modification du ticket
tickets-column-created-at = Créé
tickets-column-created-at-description = Date d'ouverture du ticket
tickets-column-sla = SLA
tickets-column-sla-description = Pastille SLA (vert / ambre / rouge)
tickets-column-kb-gap = KB
tickets-column-kb-gap-description = Signal de lacune dans la base de connaissances
tickets-column-devices = Actifs
tickets-column-devices-description = Nombre d'actifs concernés
tickets-column-recurrence = Récurr.
tickets-column-recurrence-description = Marqueur de ticket récurrent

# Backend HTTP error responses (R3)
backend-error-auth-required = Authentification requise.
backend-error-user-not-found = Compte utilisateur introuvable.
backend-error-comment-fetch-failed = Impossible de charger les commentaires.
backend-error-comment-create-failed = Impossible de créer le commentaire.
backend-error-comment-not-found = Commentaire introuvable.
backend-error-internal-note-forbidden = Seul le personnel peut ajouter des notes internes.
backend-error-attachment-not-found = Pièce jointe introuvable.
backend-error-attachment-delete-failed = Impossible de supprimer la pièce jointe.

# S2 backend handler error sweep
backend-error-validation = Erreur de validation.
backend-error-passkey-max-reached = Nombre maximal de clés d'accès atteint.
backend-error-bad-request = Requête incorrecte.
backend-error-search-failed = Échec de la recherche.
backend-error-search-rebuild-failed = Échec de la reconstruction de l'index.

# S1 frontend registries + defaults
builtin-view-my-open-name = Mes tickets ouverts
builtin-view-my-open-description = Tickets ouverts qui vous sont attribués
builtin-view-all-active-name = Tous actifs
builtin-view-all-active-description = Tous les tickets non résolus ni annulés
builtin-view-all-tickets-name = Tous les tickets
# MACHINE TRANSLATION, pending native review
builtin-view-all-tickets-description = Tous les tickets sauf les tickets fusionnés, résolus et annulés compris
builtin-view-unassigned-name = Non attribués
builtin-view-unassigned-description = Tickets actifs sans personne attribuée
builtin-view-overdue-name = En retard
builtin-view-overdue-description = Tickets actifs dont l'échéance est dépassée
# Traduction automatique, en attente de relecture par un locuteur natif.
builtin-view-my-day-name = Ma journée
builtin-view-my-day-description = Vos tickets ouverts prévus pour la journée
views-display-menu-sort = Tri
views-display-menu-sort-due = Échéance
views-display-menu-sort-priority = Priorité
views-display-menu-sort-updated = Mis à jour
views-display-menu-sort-created = Créé
views-display-menu-sort-asc = Croissant
views-display-menu-sort-desc = Décroissant
views-display-menu-sort-direction-aria = Sens du tri
views-display-menu-group-due = Échéance
tickets-due-overdue = En retard
tickets-due-today = Aujourd'hui
tickets-due-tomorrow = Demain
tickets-due-this-week = Cette semaine
tickets-due-later = Plus tard
tickets-due-none = Sans date
ticket-list-my-day-nothing-today = Rien de prévu aujourd'hui. Donnez une échéance à un ticket pour planifier votre journée.
builtin-view-triage-name = Tri initial
# MACHINE TRANSLATION, pending native review
builtin-view-triage-description = Nouvelles demandes que personne n'a encore prises en charge
builtin-view-calendar-name = Calendrier
# MT: pending native review (fr-FR)
builtin-view-calendar-description = Tickets placés au jour où ils sont planifiés
builtin-view-dashboard-created-name = Créés
builtin-view-dashboard-created-description = Tickets créés sur la plage de temps du tableau de bord
builtin-view-dashboard-resolved-name = Résolus
builtin-view-dashboard-resolved-description = Tickets résolus sur la plage de temps du tableau de bord
builtin-view-dashboard-open-name = Ouverts
builtin-view-dashboard-open-description = Tickets pas encore fermés
workflow-category-triage = Tri
workflow-category-backlog = File d'attente
workflow-category-active = Actif
workflow-category-in-review = En relecture
workflow-category-done = Terminé
workflow-category-cancelled = Annulé
workflow-category-merged = Fusionné
tickets-category-none = Aucune catégorie
tickets-menu-flag-for-docs = Signaler pour documentation
tickets-menu-delete = Supprimer le ticket
docs-author-system = Système
docs-untitled-page = Sans titre
profile-role-user-label = Utilisateur
profile-role-user-description = Peut créer des tickets et consulter les ressources qui lui sont attribuées
profile-role-technician-label = Agent
profile-role-technician-description = Peut gérer les tickets, les actifs et aider les autres utilisateurs
profile-role-admin-label = Administrateur
profile-role-admin-description = Accès complet à toutes les fonctionnalités et à la gestion des utilisateurs
tickets-grouping-no-cycle = Aucun cycle
list-grouping-none = No grouping
list-grouping-trigger = Group by
views-column-picker-trigger = Columns
views-column-picker-reset = Reset columns
views-column-resize-handle-tooltip = Drag to resize
assets-list-grouping-status = Statut
assets-list-grouping-warranty = Warranty
assets-list-grouping-kind = Type
assets-list-grouping-manufacturer = Manufacturer
assets-list-grouping-manufacturer-none = No manufacturer
assets-list-grouping-location = Location
assets-list-grouping-location-none = No location
assets-list-grouping-primary-user = Primary user
# Lentilles de planification de parc (machine, à relire par un locuteur natif).
assets-list-grouping-os = Famille d'OS
assets-list-grouping-warranty-window = Fenêtre de garantie
assets-list-grouping-compliance = Conformité
assets-list-os-windows = Windows
assets-list-os-macos = macOS
assets-list-os-linux = Linux
assets-list-os-ios = iOS / iPadOS
assets-list-os-android = Android
assets-list-os-other = Autre
assets-list-warranty-window-expired = Expirée
assets-list-warranty-window-expiring-30d = Expire sous 30 jours
assets-list-warranty-window-expiring-90d = Expire sous 90 jours
assets-list-warranty-window-active = Sous garantie
assets-list-warranty-window-unknown = Pas de date de garantie
assets-list-compliance-unknown = Inconnu
# Création de déploiement (machine, à relire par un locuteur natif).
asset-rollout-bulk-action = {$count ->
    [one] Créer un déploiement (1)
   *[other] Créer un déploiement ({$count})
  }
asset-rollout-title = Créer un déploiement
asset-rollout-summary = {$count ->
    [one] 1 appareil recevra un ticket dans un nouveau projet.
   *[other] {$count} appareils recevront chacun un ticket dans un nouveau projet.
  }
asset-rollout-name-label = Nom du déploiement
asset-rollout-name-placeholder = ex. Renouvellement Windows 10
asset-rollout-state-label = Statut initial
asset-rollout-priority-label = Priorité
asset-rollout-create-action = {$count ->
    [one] Créer le déploiement (1 ticket)
   *[other] Créer le déploiement ({$count} tickets)
  }
asset-rollout-created = {$count ->
    [one] Déploiement créé avec 1 ticket
   *[other] Déploiement créé avec {$count} tickets
  }
asset-rollout-create-failed = Échec de la création du déploiement
# Planification mobile (machine, à relire par un locuteur natif).
asset-planning-mobile-hint = Touchez un groupe { $axis } pour voir ses appareils et les déployer.
asset-planning-mobile-back = Retour
# Feuille mobile filtres/regroupement (machine, à relire par un locuteur natif).
list-mobile-filter-group-title = Filtrer et regrouper
list-mobile-group-by = Regrouper par
list-mobile-filters = Filtres
list-mobile-filter-done = Terminé
tickets-grouping-all = Tous

# T batch: final sweep
error-api-server = Une erreur serveur s'est produite. Veuillez réessayer plus tard.
error-api-validation = Les données fournies ne sont pas valides.
error-api-generic = Une erreur s'est produite lors du traitement de votre demande.
plugin-loader-error = Impossible de charger les plugins.
seed-welcome-page-title = Bienvenue dans Nosdesk
email-notice-security = Avis de sécurité
email-notice-security-critical = Avis de sécurité critique
email-notice-getting-started = Pour commencer
email-notice-success = Succès
email-link-fallback-prompt = Ou copiez et collez ce lien dans votre navigateur :
email-footer-rights = Tous droits réservés.
email-footer-automated = Ceci est un message automatique. Veuillez ne pas y répondre directement.
# TODO: translate
email-footer-help = Help
# E-mail de test (machine, à relire par un locuteur natif).
email-test-message-subject = [{ $app }] E-mail de test
email-test-message-headline = Un e-mail de test de { $app }
email-test-message-body = Voici l'apparence des e-mails de { $app } : votre image de marque en haut et votre couleur sur les boutons.
email-test-message-delivered = Il vous est parvenu : l'envoi fonctionne.
email-test-message-server = Envoyé via { $server } en tant que { $from }.
email-test-message-cta = Ouvrir { $app }
# Anti-phishing trust line in the email footer. Carries inline markup
# (emphasis span + mailto link); preserve the tags and the literal
# Note anti-hameçonnage par défaut du pied de page (machine, à relire
# par un locuteur natif). { $brand_name } et { $domain } sont substitués.
email-security-note-default = { $brand_name } ne vous enverra jamais d'e-mail que depuis { $domain }. Nous ne vous demanderons jamais votre mot de passe ni de code de connexion par e-mail. Si un message vous semble suspect, ne cliquez sur aucun lien et signalez-le à votre service informatique.
markdown-embed-depth-limit = [Limite de profondeur d'intégration atteinte]
markdown-embed-circular = [Intégration circulaire détectée]
markdown-embed-reference = Intégré : { $title }
markdown-embed-reference-fallback = [Intégré : { $title }]

# V batch: editor plugins + SSE
editor-embed-empty-document = Document vide
editor-embed-load-failed = Impossible de charger le document
editor-embed-render-failed = Impossible d'afficher cette page
editor-embed-open-document = Ouvrir le document
editor-loading = Chargement…
sse-connection-failed = Échec de la connexion.
sse-no-auth-token = Non authentifié.
auth-microsoft-logout-failed = Impossible de se déconnecter de Microsoft.
editor-ticket-link-not-found = Ticket #{ $id } introuvable
# MACHINE TRANSLATION, pending native review
editor-ticket-link-unavailable = Ticket introuvable

# W batch: pluralization fixes
notifications-inbox-unread-count =
    { $count ->
        [one] { $count } notification non lue
       *[other] { $count } notifications non lues
    }
gantt-tickets-in-view =
    { $count ->
        [one] { $count } ticket affiché
       *[other] { $count } tickets affichés
    }
bulk-bar-select-all-matching = Tout sélectionner ({ $count })
bulk-bar-clear = Effacer
bulk-bar-selected-generic =
    { $count ->
        [one] { $count } sélectionné
       *[other] { $count } sélectionnés
    }
bulk-bar-all-selected-generic = Les { $count } sont sélectionnés
bulk-bar-tickets-selected =
    { $count ->
        [one] { $count } ticket sélectionné
       *[other] { $count } tickets sélectionnés
    }
bulk-bar-tickets-all-selected = Les { $count } tickets sont sélectionnés
bulk-bar-users-selected =
    { $count ->
        [one] { $count } utilisateur sélectionné
       *[other] { $count } utilisateurs sélectionnés
    }
bulk-bar-users-all-selected = Les { $count } utilisateurs sont sélectionnés
bulk-bar-devices-selected =
    { $count ->
        [one] { $count } appareil sélectionné
       *[other] { $count } appareils sélectionnés
    }
bulk-bar-devices-all-selected = Tous les { $count } actifs sélectionnés
inbox-no-unread = Vous n'avez aucune notification non lue.
gantt-tickets-of-total-in-view =
    { $count ->
        [one] { $visible } sur { $count } ticket affiché
       *[other] { $visible } sur { $count } tickets affichés
    }
# Total simple pour la chronologie verticale (machine, à relire par un locuteur natif).
gantt-tickets-total =
    { $count ->
        [one] { $count } ticket
       *[other] { $count } tickets
    }
saved-view-name-this = Nommer cette vue
saved-view-copy-suffix = Copie de { $name }

# Fusion de tickets.
merge-notification-customer-template = Nous regroupons votre demande avec un ticket associé afin que notre équipe puisse répondre une seule fois. Nous continuerons à vous tenir informé sur ce fil.
ticket-merge-dialog-title = Fusionner { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  }
ticket-merge-destination-label = Ticket de destination
ticket-merge-reason-label = Raison (facultatif)
ticket-merge-reason-placeholder = Qu'est-ce qui relie ces tickets ?
ticket-merge-notify-customer-label = Informer le client que son ticket a été fusionné
ticket-merge-notify-customer-help = Envoie une réponse type sur le fil existant de chaque ticket source. Désactivé par défaut.
ticket-merge-submit-button = Fusionner { $count } tickets
ticket-merge-cancel-button = Annuler
ticket-merge-conflict-toast = Certains de ces tickets ont changé depuis l'ouverture de cette fenêtre. Actualisez et réessayez.
ticket-merge-error-toast = Impossible de fusionner les tickets. Veuillez réessayer.
# Toast, note de fusion et bannière (machine, à relire par un locuteur natif).
ticket-merge-success-toast = { $count ->
    [one] 1 ticket fusionné
   *[other] { $count } tickets fusionnés
  } dans le #{ $target_id }
ticket-merge-marker-comment-header = { $count ->
    [one] 1 ticket fusionné
   *[other] { $count } tickets fusionnés
  } dans celui-ci
ticket-merge-marker-incoming-from = Provenant de :
ticket-merge-banner-merged-into-no-actor = Ce ticket a été fusionné dans le #{ $target_id } le { $when }.
ticket-merge-banner-merged-into-another-no-actor = Ce ticket a été fusionné dans un autre ticket le { $when }.
ticket-merge-banner-merged-into = Ce ticket a été fusionné dans le #{ $target_id } par { $actor } le { $when }.
# MACHINE TRANSLATION, pending native review
ticket-merge-banner-merged-into-another = Ce ticket a été fusionné dans un autre ticket par { $actor } le { $when }.
ticket-merge-banner-open-destination = Ouvrir la destination
ticket-merge-sidebar-merged-in = Fusionnés ici
ticket-merge-toast-just-merged = Ce ticket vient d'être fusionné dans le #{ $target_id }.
ticket-list-bulk-merge = Fusionner
ticket-activity-phrase-merged = a fusionné { $count ->
    [one] 1 ticket
   *[other] { $count } tickets
  } dans celui-ci
ticket-activity-phrase-merged-into = a fusionné ce ticket dans le #{ $target_id }
# Merge notice sent (machine, pending native review)
ticket-activity-phrase-merge-notice-sent = a envoyé un avis de fusion

# Moteur de règles (docs/rules-and-actions-plan.md).

route-title-admin-rules = Règles
route-title-admin-rules-activity = Activité des règles
route-title-admin-rules-new = Nouvelle règle
route-title-admin-rules-edit = Modifier la règle

# Règles et boîte de dialogue Actions des tickets, textes revus (machine, à relire par un locuteur natif).
admin-rules-title = Règles
admin-rules-help-intro = Une règle est un ensemble d'étapes, comme une réponse et un changement de priorité. Elle peut s'exécuter d'elle-même quand quelque chose se passe sur un ticket, ou un agent peut l'appliquer à la main.
admin-rules-new-cta = Nouvelle règle
admin-rules-activity-cta = Activité récente
admin-rules-search-placeholder = Rechercher une règle par nom
admin-rules-filter-trigger-all = Tous les déclencheurs
admin-rules-filter-state-all = Tous les états
admin-rules-trigger-manual = Manuelle
admin-rules-trigger-ticket-created = À la création d'un ticket
admin-rules-trigger-ticket-updated = À la mise à jour d'un ticket
admin-rules-trigger-ticket-replied = À la réponse
admin-rules-trigger-time-elapsed = Temps écoulé
admin-rules-state-draft = Brouillon
# MACHINE TRANSLATION, pending native review
admin-rules-state-dry-run = Test à vide
admin-rules-state-live = Active
admin-rules-state-archived = Archivée
admin-rules-col-name = Nom
admin-rules-col-trigger = Déclencheur
admin-rules-col-state = État
admin-rules-col-last-fired = Dernière exécution
admin-rules-col-fire-count = Exécutions
admin-rules-last-fired-never = Jamais
admin-rules-empty-title = Aucune règle pour le moment
admin-rules-empty-archived = Aucune règle archivée.
admin-rules-empty-hint = Les règles peuvent répondre aux demandes, les étiqueter et les répartir dès leur arrivée, ou s'appliquer à la main depuis le bouton Actions d'un ticket. Partez d'une règle toute faite ou créez la vôtre, puis choisissez quand elle s'exécute.
admin-rules-error-load = Impossible de charger la liste des règles.
admin-rules-error-archive = Impossible d'archiver cette règle.
admin-rules-error-restore = Impossible de restaurer cette règle.
admin-rules-error-transition = Impossible de mettre à jour la règle.
admin-rules-toast-archived = { $name } archivée.
admin-rules-toast-restored = { $name } est de retour en brouillon.
admin-rules-action-archive-tooltip = Archiver
admin-rules-archive-confirm-title = Archiver la règle ?
admin-rules-archive-confirm-body = { $name } n'apparaîtra plus dans Actions sur les tickets. Son activité reste dans le journal.
admin-rules-archive-confirm-button = Archiver

admin-rules-activity-title = Activité des règles
admin-rules-activity-help = Chaque fois qu'une règle s'exécute, une ligne s'ajoute ici. Ouvrez une ligne pour voir ce que la règle a fait.
admin-rules-activity-back = Retour aux règles
admin-rules-activity-error-load = Impossible de charger le journal d'activité.
admin-rules-activity-empty-title = Aucune activité pour le moment
admin-rules-activity-empty-hint = Les exécutions apparaissent ici dès qu'une règle s'est exécutée.
admin-rules-activity-filter-all = Tous les statuts
admin-rules-activity-limit = Dernier { $n }
admin-rules-activity-inspector-empty = Rien n'a été enregistré pour cette exécution.
admin-rules-activity-status-succeeded = Réussi
admin-rules-activity-status-dry-run = Test à vide
admin-rules-activity-status-skipped-preflight = Ignorée avant l'exécution
admin-rules-activity-status-skipped-condition-unmet = Ignorée : conditions non remplies
admin-rules-activity-status-suppressed-recursion-budget = Arrêtée : trop de règles à la suite
admin-rules-activity-status-suppressed-loop-guard = Arrêtée : elle aurait tourné en boucle
admin-rules-activity-status-failed = Échec
admin-rules-toast-created = { $name } créée.
admin-rules-toast-saved = { $name } enregistrée.
admin-rules-toast-live = { $name } est active.
admin-rules-toast-paused = { $name } est en pause.
admin-rules-go-live = Activer
admin-rules-pause = Mettre en pause
admin-rules-restore = Restaurer
admin-rules-activity-row-by-agent = Appliquée au ticket #{ $ticket_id } par un agent
admin-rules-activity-row-automatic = Exécutée automatiquement sur le ticket #{ $ticket_id }
admin-rules-starters-cta = Parcourir les règles prêtes à l'emploi
admin-rules-starters-title = Règles prêtes à l'emploi
admin-rules-starters-description = Des règles toutes faites à ajouter en brouillon et à ajuster avant de les activer.
admin-rules-starters-add = Ajouter
admin-rules-starters-added = Ajoutée
admin-rules-starters-toast = { $name } ajoutée en brouillon.
admin-rules-starters-error = Impossible d'ajouter cette règle.
admin-rules-starters-error-load = Impossible de charger les règles prêtes à l'emploi.
# Machine, pending native review
backend-error-starter-status-missing = Cette règle prête à l'emploi passe les tickets à un statut de la catégorie { $category }, et votre espace de travail n'en a aucun. Ajoutez-en un dans Workflow, puis réessayez.
admin-rules-activity-rule-unknown = Règle supprimée
admin-rules-activity-row-by-person = Appliquée au ticket #{ $ticket_id } par { $name }
admin-rules-activity-what-it-did = Ce qu'elle a fait
admin-rules-activity-open-ticket = Ouvrir le ticket
admin-rules-activity-open-rule = Ouvrir la règle
admin-rules-activity-skipped = Ignorée par l'agent : { $step }
admin-rules-activity-did-status = Statut passé à { $status }
admin-rules-activity-did-status-unknown = Statut modifié
admin-rules-activity-did-assign = Assigné à { $name }
admin-rules-activity-did-assign-unknown = Ticket assigné
admin-rules-activity-did-unassign = Personne assignée retirée
admin-rules-activity-did-add-tags =
    { $count ->
        [one] Étiquette { $tags } ajoutée
       *[other] Étiquettes { $tags } ajoutées
    }
admin-rules-activity-did-add-tags-unknown =
    { $count ->
        [one] Une étiquette ajoutée
       *[other] { $count } étiquettes ajoutées
    }
admin-rules-activity-did-remove-tags =
    { $count ->
        [one] Étiquette { $tags } retirée
       *[other] Étiquettes { $tags } retirées
    }
admin-rules-activity-did-remove-tags-unknown =
    { $count ->
        [one] Une étiquette retirée
       *[other] { $count } étiquettes retirées
    }
admin-rules-activity-did-priority = Priorité passée à { $priority }
admin-rules-activity-did-reply = Réponse envoyée au demandeur
admin-rules-activity-did-note = Note interne ajoutée
admin-rules-activity-did-message = Réponse ou note publiée

ticket-activity-phrase-rule-applied = a appliqué la règle « { $rule } »
ticket-activity-phrase-rule-applied-dry-run = a prévisualisé la règle « { $rule } » en test à vide

# Règles et boîte de dialogue Actions des tickets, textes revus (machine, à relire par un locuteur natif).
ticket-actions-button = Actions
ticket-actions-dialog-title = Appliquer une action
ticket-actions-dialog-empty = Aucune action n'est encore disponible.
ticket-actions-dialog-cancel = Annuler
ticket-actions-dialog-apply = Appliquer
ticket-actions-success-toast = « { $rule } » appliquée.
ticket-actions-dialog-description = Voyez ce qu'une action fera sur ce ticket avant de l'appliquer.
ticket-actions-dialog-list-label = Actions disponibles
ticket-actions-dialog-search-placeholder = Rechercher une action
ticket-actions-dialog-no-match = Aucune action ne correspond à votre recherche.
ticket-actions-dialog-steps-label = Cette action va :
ticket-actions-error = Impossible d'appliquer cette action.
ticket-actions-step-reply = Répondre au demandeur
ticket-actions-step-note = Ajouter une note interne
ticket-actions-step-status = Passer le statut à { $status }
ticket-actions-step-status-unknown = Changer le statut
ticket-actions-step-assign = Assigner à { $name }
ticket-actions-step-assign-unknown = Assigner à une personne précise
ticket-actions-step-unassign = Retirer la personne assignée
# A name inside a sentence, such as a tag a rule step adds (machine, pending native review)
rule-step-quoted-name = « { $name } »
ticket-actions-step-add-tags =
    { $count ->
        [one] Ajouter l'étiquette { $tags }
       *[other] Ajouter les étiquettes { $tags }
    }
ticket-actions-step-add-tags-unknown =
    { $count ->
        [one] Ajouter une étiquette
       *[other] Ajouter { $count } étiquettes
    }
ticket-actions-step-remove-tags =
    { $count ->
        [one] Retirer l'étiquette { $tags }
       *[other] Retirer les étiquettes { $tags }
    }
ticket-actions-step-remove-tags-unknown =
    { $count ->
        [one] Retirer une étiquette
       *[other] Retirer { $count } étiquettes
    }
ticket-actions-step-priority = Passer la priorité à { $priority }
ticket-actions-reply-edit = Modifier la réponse
ticket-actions-reply-edit-label = Réponse
ticket-actions-reply-edit-hint = Les variables comme {"{{"}customer_name{"}}"} sont remplies à l'envoi.
ticket-actions-reply-empty = Écrivez une réponse ou décochez cette étape.
ticket-actions-step-assign-team = Assigner au membre de { $team } qui a le moins de tickets ouverts
ticket-actions-step-assign-team-unknown = Assigner à un membre d'une équipe
ticket-actions-note-edit = Modifier la note
ticket-actions-note-edit-label = Note
ticket-actions-note-empty = Écrivez une note ou décochez cette étape.


# Règles et boîte de dialogue Actions des tickets, textes revus (machine, à relire par un locuteur natif).
admin-rule-editor-title-new = Nouvelle règle
admin-rule-editor-title-edit = Modifier « { $name } »
admin-rule-editor-back = Retour aux règles
admin-rule-editor-save = Enregistrer
admin-rule-editor-section-name = Quoi
admin-rule-editor-section-trigger = Quand
admin-rule-editor-section-actions = Alors
admin-rule-editor-section-state = État
admin-rule-editor-name-label = Nom
admin-rule-editor-name-placeholder = Accuser réception et escalader à l'équipe réseau
admin-rule-editor-description-label = Description (optionnelle)
admin-rule-editor-description-placeholder = Une courte note sur le moment où utiliser cette règle.
admin-rule-editor-trigger-label = Déclencheur
admin-rule-editor-actions-add = Ajouter une étape
admin-rule-editor-actions-empty = Cette règle a besoin d'au moins une étape.
admin-rule-editor-action-remove = Retirer l'étape
admin-rule-editor-error-save = Impossible d'enregistrer la règle.
admin-rule-editor-override-self-ref = Enregistrer même si cette règle modifie un champ qu'elle vérifie aussi
admin-rule-editor-priority-label = Ordre d'exécution (le plus bas d'abord)
admin-rule-editor-trigger-manual-summary = Quand un agent l'applique depuis le bouton Actions d'un ticket.
admin-rule-editor-state-new = Les nouvelles règles commencent en brouillon. Enregistrez celle-ci, puis cliquez sur Activer.
admin-rule-editor-state-draft = Brouillon. Les agents ne la voient pas encore.
admin-rule-editor-state-paused = En pause. Les agents ne la voient pas.
admin-rule-editor-state-live = Active. Les agents peuvent l'appliquer depuis le bouton Actions de n'importe quel ticket.
admin-rule-editor-state-archived = Archivée. Les agents ne la voient pas, et elle ne peut pas être modifiée tant que vous ne la restaurez pas.
admin-rule-editor-action-reply = Répondre
admin-rule-editor-action-set-status = Définir le statut
admin-rule-editor-action-assign = Assigner
admin-rule-editor-action-unassign = Retirer la personne assignée
admin-rule-editor-action-add-tags = Ajouter des étiquettes
admin-rule-editor-action-remove-tags = Retirer des étiquettes
admin-rule-editor-action-set-priority = Définir la priorité
admin-rule-editor-action-stop-processing = S'arrêter ici
admin-rule-editor-reply-public = Réponse publique au demandeur
admin-rule-editor-reply-internal = Note interne
admin-rule-editor-reply-placeholder = Bonjour {"{{"}customer_name{"}}"}, ...
admin-rule-editor-status-placeholder = Choisir un statut
admin-rule-editor-assign-to = Assigner à
admin-rule-editor-assign-person = Une personne
admin-rule-editor-assign-team = Une équipe : le membre qui a le moins de tickets ouverts
admin-rule-editor-person-placeholder = Choisir une personne
admin-rule-editor-team-placeholder = Choisir une équipe
admin-rule-editor-team-hint = Le ticket va au membre de l'équipe qui a le moins de tickets ouverts.
admin-rule-editor-tags-placeholder = Choisir des étiquettes
admin-rule-editor-steps-incomplete = Terminez les étapes signalées ci-dessous, puis enregistrez à nouveau.
admin-rule-editor-step-needs-reply = Écrivez la réponse.
admin-rule-editor-step-needs-status = Choisissez un statut.
admin-rule-editor-step-needs-person = Choisissez la personne à assigner.
admin-rule-editor-step-needs-team = Choisissez une équipe.
admin-rule-editor-step-needs-tags = Choisissez au moins une étiquette.
asset-catalog-col-model = Modèle
asset-catalog-col-type = Type
asset-catalog-col-part-number = Référence
asset-catalog-filter-all = Tous
asset-catalog-manage-manufacturers = Fabricants

# MACHINE TRANSLATION, pending native review (user contact fields)
admin-nav-user-fields-title = Champs utilisateur
admin-nav-user-fields-description = Définir des champs de contact personnalisés affichés sur le profil de chaque utilisateur
route-title-admin-user-fields = Champs utilisateur
admin-user-fields-title = Champs utilisateur
admin-user-fields-description = Définissez les champs de contact personnalisés du profil de chaque utilisateur. Les champs standards (nom, e-mail, téléphone, adresse, fonction, service) sont toujours disponibles ; ajoutez les vôtres ici. Les champs alimentés par la synchronisation d'annuaire sont en lecture seule.
admin-user-fields-back-label = Retour à l'administration
admin-user-fields-saved = Champs utilisateur enregistrés
admin-user-fields-error-load = Échec du chargement des champs utilisateur
admin-user-fields-error-save = Échec de l'enregistrement des champs utilisateur
admin-user-fields-conflict-title = Valeurs existantes affectées
admin-user-fields-conflict-message = { $count } profil(s) utilisateur ont des valeurs qui ne correspondent plus à ce schéma. Enregistrer quand même ? Vous pourrez corriger ou effacer les valeurs concernées ensuite.
admin-user-fields-conflict-confirm = Enregistrer quand même
user-contact-title = Coordonnées
user-contact-synced-badge = Synchronisé depuis l'annuaire
user-contact-field-job-title = Fonction
user-contact-field-organization = Organisation
user-contact-field-department = Service
user-contact-no-custom-fields = Aucun champ personnalisé défini. Les administrateurs peuvent en ajouter dans Champs utilisateur.
user-contact-saved = Coordonnées enregistrées
user-contact-error-load = Échec du chargement des coordonnées
user-contact-error-save = Échec de l'enregistrement des coordonnées

# MACHINE TRANSLATION, pending native review (user phones + addresses)
user-phones-title = Numéros de téléphone
user-phones-add = Ajouter un téléphone
user-phones-add-placeholder = Numéro de téléphone
user-phones-primary = Principal
user-phones-set-primary = Définir comme principal
user-phones-empty = Aucun numéro de téléphone.
user-phones-type-work = Professionnel
user-phones-type-mobile = Mobile
user-phones-type-other = Autre
user-phones-confirm-title = Supprimer le numéro
user-phones-confirm-message = Supprimer { $phone } ?
user-phones-error-load = Échec du chargement des numéros
user-phones-error-save = Échec de l'enregistrement du numéro
user-phones-error-delete = Échec de la suppression du numéro
user-addresses-title = Adresses
user-addresses-add = Ajouter une adresse
user-addresses-primary = Principale
user-addresses-set-primary = Définir comme principale
user-addresses-empty = Aucune adresse.
user-addresses-type-work = Professionnelle
user-addresses-type-home = Domicile
user-addresses-type-other = Autre
user-addresses-field-street = Rue
user-addresses-field-city = Ville
user-addresses-field-region = État / région
user-addresses-field-postal = Code postal
user-addresses-field-country = Pays
user-addresses-confirm-title = Supprimer l'adresse
user-addresses-confirm-message = Supprimer cette adresse ?
user-addresses-error-load = Échec du chargement des adresses
user-addresses-error-save = Échec de l'enregistrement de l'adresse
user-addresses-error-delete = Échec de la suppression de l'adresse
# MACHINE TRANSLATION, pending native review (native asset groups)
assets-list-filter-groups-label = Groupe
# MT: pending native review (fr-FR)
assets-list-filter-import-label = Import
# MT: pending native review (fr-FR)
assets-list-filter-import-fallback = Un import
assets-list-filter-groups-count =
    { $count ->
        [one] 1 actif
       *[other] { $count } actifs
    }
asset-detail-groups-title = Groupes d'actifs
asset-detail-groups-empty = Dans aucun groupe.
asset-detail-groups-add-placeholder = Ajouter à un groupe
asset-detail-groups-remove = Retirer de { $name }
asset-detail-groups-save-error = Échec de la mise à jour des groupes d'actifs
error-store-asset-groups-load = Échec du chargement des groupes d'actifs.

# MACHINE TRANSLATION, pending native review (asset groups admin)
route-title-asset-groups = Groupes d'actifs
admin-asset-groups-new = Nouveau groupe
admin-asset-groups-error-load = Échec du chargement des groupes d'actifs
admin-asset-groups-error-save = Échec de l'enregistrement du groupe d'actifs
admin-asset-groups-error-archive = Échec de l'archivage du groupe d'actifs
admin-asset-groups-error-restore = Échec de la restauration du groupe d'actifs
admin-asset-groups-empty-title = Aucun groupe d'actifs pour l'instant
admin-asset-groups-empty-description = Créez un groupe pour organiser les actifs, puis attribuez-y des actifs depuis leurs pages de détail.
admin-asset-groups-member-count =
    { $count ->
        [one] 1 actif
       *[other] { $count } actifs
    }
admin-asset-groups-action-edit = Modifier le groupe
admin-asset-groups-action-archive = Archiver le groupe
admin-asset-groups-action-restore = Restaurer
admin-asset-groups-modal-create-title = Nouveau groupe d'actifs
admin-asset-groups-modal-edit-title = Modifier le groupe d'actifs
admin-asset-groups-field-name = Nom
admin-asset-groups-field-name-placeholder = ex. Pool de prêt
admin-asset-groups-field-description = Description
admin-asset-groups-field-description-placeholder = Facultatif
admin-asset-groups-field-color = Couleur

# MACHINE TRANSLATION, pending native review (asset groups agent surface)
asset-tabs-groups = Groupes
# MACHINE TRANSLATION, pending native review
asset-tabs-aria = Vues de la section actifs
asset-detail-groups-create-new = Nouveau groupe
asset-detail-groups-create-placeholder = Nom du groupe
asset-detail-groups-create-confirm = Créer
asset-detail-groups-create-error = Échec de la création du groupe

# MACHINE TRANSLATION, pending native review (asset groups layout)
admin-asset-groups-filter-all = Tous
admin-asset-groups-filter-active = Actifs
admin-asset-groups-filter-archived = Archivés
admin-asset-groups-filter-empty = Aucun groupe ne correspond à ce filtre.
admin-asset-groups-col-members = Actifs

# Editor: image upload (imageUploadPlugin / CollaborativeEditor)
editor-image-uploading = Téléversement de { $name }
# MACHINE TRANSLATION, pending native review
editor-image-align-left = Aligner à gauche
editor-image-align-center = Centrer
editor-image-align-right = Aligner à droite
editor-image-size-half = Demi-largeur
editor-image-size-full = Pleine largeur
editor-image-size-reset = Réinitialiser la taille
editor-image-upload-failed = Échec du téléversement de l'image
editor-image-upload-failed-detail = { $name } n'a pas pu être téléversé. Veuillez réessayer.
editor-image-upload-no-target = Enregistrez cette page avant d'ajouter des images
editor-image-upload-no-target-detail = Les images sont rattachées à une page enregistrée. Enregistrez cette page, puis collez de nouveau l'image.
editor-image-upload-invalid = Impossible d'ajouter l'image
editor-image-upload-invalid-detail = { $name } n'est pas une image prise en charge, ou dépasse 10 Mo.
editor-image-upload-anchor-lost = Impossible de placer l'image
editor-image-upload-anchor-lost-detail = { $name } a bien été téléversé, mais l'endroit où vous l'avez collé a été modifié. Collez-la de nouveau.
editor-revision-view-aria = Révision { $revision } affichée, lecture seule
editor-revision-viewing-label = Révision { $revision } affichée
editor-revision-back-to-current = Revenir à la version actuelle

# Settings: workspace data export (WorkspaceDataExportCard). Machine-translated, pending native review.
settings-export-title = Exporter les données de l'espace de travail
settings-export-description = Téléchargez une archive complète des données de cet espace de travail : tickets, commentaires, pièces jointes, contacts, et plus encore. Utile avant de fermer le compte ou pour vos propres archives.
settings-export-action = Demander un export
settings-export-action-new = Demander un nouvel export
settings-export-preparing = Préparation…
settings-export-password-label = Mot de passe (facultatif)
settings-export-password-hint = Chiffrez l'archive avec un mot de passe. Vous en aurez besoin pour ouvrir le fichier.
settings-export-status-processing = Préparation de votre export. Cela peut prendre quelques minutes pour un espace de travail volumineux.
settings-export-status-ready = Votre export est prêt.
settings-export-status-ready-until = Disponible jusqu'au { $date }.
settings-export-download = Télécharger
settings-export-status-expired = Votre dernier export a expiré. Demandez-en un nouveau.
settings-export-status-failed = L'export n'a pas pu être terminé. Veuillez réessayer.
settings-export-rate-limited = Vous pouvez demander un export par jour. Veuillez réessayer plus tard.
settings-export-in-progress = Un export est déjà en cours.
settings-export-success = Votre export est prêt à être téléchargé.
settings-export-error = Impossible de démarrer l'export. Veuillez réessayer.

# MACHINE TRANSLATION, pending native review
filter-toggle-clear-hint = { $label }. Cliquer pour effacer.
# MACHINE TRANSLATION, pending native review
inline-edit-hint = Cliquer pour modifier
# MACHINE TRANSLATION, pending native review
form-number-increment = Augmenter
form-number-decrement = Diminuer
# MACHINE TRANSLATION, pending native review
otp-digit-aria = Chiffre { $index } sur { $count }
# MACHINE TRANSLATION, pending native review
pagination-controls-nav-aria = Pages
pagination-controls-page-n = Page { $page }
# MACHINE TRANSLATION, pending native review
toast-region-label = Notifications ({ $hotkey })
toast-label = Notification
toast-action-alt = { $label }. Appuyez sur { $hotkey } pour atteindre la zone des notifications.
toast-notification-view = Cliquer pour afficher
# MACHINE TRANSLATION, pending native review
common-confirm = Confirmer
common-n-selected = { $count } sélectionné(s)
common-actions-menu-aria = Actions
common-sheet-aria = Panneau
common-panel-close = Fermer { $title }
pagination-controls-page-size-all = Tout
pagination-controls-page-input-aria = Numéro de page
inline-edit-placeholder = Saisir du texte
assignment-picker-search-placeholder = Rechercher des utilisateurs et des groupes
docs-collection-tree-aria = Pages
date-picker-calendar-aria = Calendrier

# Admin : Licence (LicenseCloudView).
# MACHINE TRANSLATION, pending native review
admin-nav-license-title = Licence
admin-nav-license-description = État de la licence, relais push Nosdesk Cloud et offres.
# MACHINE TRANSLATION, pending native review
admin-nav-plan-billing-title = Offre et facturation
admin-nav-plan-billing-description = Essai, moyen de paiement et factures. Ouvre votre compte Nosdesk.
admin-nav-staff-seats-title = Places du personnel
admin-nav-staff-seats-description = Ajoutez des membres du personnel et gérez leurs places. Ouvre votre compte Nosdesk.
route-title-admin-license = Licence
admin-license-title = Licence
admin-license-description = Ce que couvre la licence de ce serveur, et comment les notifications push atteignent l'application mobile.
admin-license-error-load = Impossible de charger l'état de la licence
admin-license-community-title = Édition Community
admin-license-community-body = Tout fonctionne sur ce serveur sans licence : e-mails entrants et sortants, push avec vos propres identifiants, et un espace de travail.
admin-license-licensed-subtitle = Licence auto-hébergée
admin-license-pill-none = Aucune licence
admin-license-pill-active = Active
admin-license-pill-expired = Expirée
admin-license-pill-invalid = Non valide
admin-license-pill-expiring = { $days ->
    [0] Expire aujourd'hui
    [one] Expire dans 1 jour
   *[other] Expire dans { $days } jours
}
admin-license-fact-workspaces = Espaces de travail
admin-license-fact-workspaces-value = { $used } sur { $max }
admin-license-fact-expires = Expire le
admin-license-fact-expired = Expirée le
admin-license-fact-source = Installée
admin-license-source-env = Depuis NOSDESK_LICENSE_KEY
admin-license-source-pasted = Collée par un administrateur
admin-license-source-linked = Connectée à Nosdesk Cloud
admin-license-expired-body = Cette licence a expiré. Les espaces de travail existants continuent de fonctionner, les nouveaux sont limités à un, et le push via Nosdesk Cloud s'arrête. Le renouvellement émet une nouvelle clé à coller ici.
admin-license-expiring-body = Les renouvellements s'installent d'eux-mêmes tant que ce serveur peut joindre Nosdesk Cloud. Sinon, collez la nouvelle clé depuis votre compte avant l'expiration de celle-ci.
admin-license-open-account = Ouvrir votre compte Nosdesk
admin-license-env-managed = Définie par NOSDESK_LICENSE_KEY. Modifiez-la dans l'environnement puis redémarrez.
admin-license-replace = Remplacer la clé
admin-license-remove = Retirer la licence
admin-license-remove-confirm-title = Retirer la licence ?
admin-license-remove-confirm-body = Ce serveur repasse en édition Community. Les espaces de travail existants continuent de fonctionner, mais aucun nouveau ne peut être créé au-delà du premier, et le push via Nosdesk Cloud s'arrête. Vous pouvez recoller la clé à tout moment.
admin-license-installed = Licence installée.
admin-license-removed = Licence retirée.
admin-license-error-install = La licence n'a pas pu être installée. Réessayez.
admin-license-error-remove = La licence n'a pas pu être retirée. Réessayez.
admin-license-reason-malformed = Ce n'est pas une clé de licence. Les clés commencent par nsk_lic_ et tiennent sur une seule longue ligne.
admin-license-reason-unknown-key = Cette clé a été signée par une clé que cette version de Nosdesk ne connaît pas. Mettez Nosdesk à jour, puis réessayez.
admin-license-reason-bad-signature = La signature de cette clé ne correspond pas. Copiez-la à nouveau depuis votre compte Nosdesk ; un seul caractère modifié la rend invalide.
admin-license-reason-wrong-issuer = Cette clé n'a pas été émise par Nosdesk.
admin-license-reason-invalid-claims = Il manque à cette clé des informations nécessaires à une licence. Émettez-en une nouvelle depuis votre compte Nosdesk.
admin-license-reason-expired = Cette clé a expiré. Votre compte Nosdesk contient la clé actuelle.
admin-license-reason-unreadable = Une clé de licence est enregistrée, mais ce serveur ne peut plus la déchiffrer, généralement parce que la clé de chiffrement a changé. Collez la clé à nouveau.
admin-license-compare-title = Ce qu'apporte une licence
admin-license-compare-feature = Fonction
admin-license-compare-now = Ce serveur aujourd'hui
admin-license-compare-licensed = Avec une licence
admin-license-compare-email = E-mails entrants et sortants
admin-license-compare-email-both = Votre SMTP et votre IMAP
admin-license-compare-workspaces = Espaces de travail
admin-license-compare-workspaces-licensed = Autant que votre offre en inclut
admin-license-compare-push = Push vers l'application mobile
admin-license-compare-push-now = Votre propre build de l'application et vos identifiants
admin-license-compare-push-licensed = L'application Nosdesk, via Nosdesk Cloud
admin-license-compare-support = Support
admin-license-compare-support-now = Communauté
admin-license-compare-support-licensed = Support par e-mail
admin-license-pricing = Offres et tarifs
admin-license-paste-title = Installer une clé de licence
admin-license-paste-title-replace = Remplacer la clé de licence
admin-license-paste-label = Clé de licence
admin-license-paste-help = Les clés commencent par nsk_lic_. Ce serveur vérifie lui-même la signature avant de l'enregistrer.
admin-license-paste-submit = Installer
admin-license-paste-where = Où trouver ma clé ?
admin-license-cancel = Annuler
admin-license-push-title = Push mobile
admin-license-push-body = Comment les notifications atteignent l'application mobile Nosdesk. Vos propres identifiants n'atteignent que votre propre build de l'application ; l'application de l'App Store et de Google Play est atteinte via Nosdesk Cloud.
admin-license-push-mode-default = Automatique
admin-license-push-mode-native = Vos identifiants
admin-license-push-mode-relay = Nosdesk Cloud
admin-license-push-mode-off = Désactivé
admin-license-push-env-managed = Défini par NOSDESK_PUSH_MODE ({ $mode }). Modifiez-le dans l'environnement puis redémarrez.
admin-license-push-error-unavailable = Le push n'a pas pu passer à ce mode. Le journal du serveur indique pourquoi.
admin-license-push-error-save = Le mode push n'a pas pu être enregistré. Réessayez.
admin-license-push-native-ok = Envoi avec les identifiants de ce serveur
admin-license-push-native-missing = Aucun identifiant APNs ou FCM n'est défini sur ce serveur ; rien n'est envoyé dans ce mode.
admin-license-push-off = Le push est désactivé
admin-license-push-none = Aucun identifiant push sur ce serveur
admin-license-push-none-hint = Choisissez Nosdesk Cloud (nécessite une licence), ou définissez des identifiants APNs et FCM pour votre propre build de l'application.
admin-license-push-relay-disclosure = Dans ce mode, le serveur envoie à Nosdesk Cloud sa licence, son identifiant d'instance, les jetons des appareils et chaque notification telle qu'elle s'affiche sur le téléphone ; Nosdesk Cloud les transmet à Apple et Google sans conserver les jetons des appareils.
admin-license-relay-ok = Connecté à Nosdesk Cloud
admin-license-relay-idle = Pas encore utilisé
admin-license-relay-no-license = Licence requise
admin-license-relay-no-license-hint = Installez une licence ci-dessus pour envoyer le push via Nosdesk Cloud.
admin-license-relay-dpa = Accord de traitement des données non accepté
admin-license-relay-dpa-hint = Acceptez-le sur votre compte Nosdesk, puis vérifiez à nouveau.
admin-license-relay-rejected = Nosdesk Cloud n'a pas accepté cette licence
admin-license-relay-rejected-hint = Elle a peut-être été remplacée ou annulée. Collez la clé actuelle depuis votre compte.
admin-license-relay-cap = Utilisation de la période dépassée
admin-license-relay-cap-hint = Le push reprend au début de la période suivante.
admin-license-relay-throttled = Brièvement limité
admin-license-relay-unreachable = Impossible de joindre Nosdesk Cloud
admin-license-relay-unreachable-hint = Vérifiez que ce serveur peut effectuer des requêtes HTTPS sortantes vers api.nosdesk.com.
admin-license-relay-unexpected = Réponse inattendue de Nosdesk Cloud
admin-license-relay-last-success = Dernier succès { $when }
admin-license-relay-retry = Vérifier à nouveau
admin-license-docs = Lire le guide d'installation
admin-license-offline-title = Serveur sans accès à Internet
admin-license-offline-body = Une licence est vérifiée sur ce serveur et n'a jamais besoin de joindre Nosdesk : achetez-la depuis votre compte Nosdesk sur n'importe quelle machine et collez la clé ci-dessus. Indiquez cet identifiant d'instance si vous contactez le support.
admin-license-connect = Se connecter à Nosdesk Cloud
admin-license-paste-instead = Vous avez une clé ? Collez-la plutôt
admin-license-connect-code-label = Votre code
admin-license-connect-open = Ouvrir Nosdesk pour approuver
admin-license-connect-help = Ou rendez-vous sur { $url } depuis n'importe quel appareil et saisissez le code. Connectez-vous, choisissez une offre si vous n'en avez pas, puis approuvez ce serveur.
admin-license-connect-waiting = En attente d'approbation. Le code expire dans { $time }.
admin-license-connect-denied = Le code a été refusé sur votre compte Nosdesk. Rien n'a été installé.
admin-license-connect-expired = Le code a expiré avant d'être approuvé.
admin-license-connect-failed = Nosdesk Cloud a envoyé une licence que ce serveur n'a pas pu installer. Réessayez, ou collez la clé.
admin-license-connect-again = Réessayer
admin-license-connect-done = Connecté. La licence est installée.
admin-license-connect-error-unreachable = Ce serveur n'a pas pu joindre Nosdesk Cloud. Vérifiez le HTTPS sortant vers api.nosdesk.com, ou collez plutôt une clé.
admin-license-connect-error-unavailable = Nosdesk Cloud est occupé. Réessayez dans une minute.
admin-license-connect-error-unexpected = La connexion a échoué. Réessayez, ou collez plutôt une clé.
# Connexion pas encore proposée (machine, à relire par un locuteur natif).
admin-license-connect-not-available = La connexion à Nosdesk Cloud n'est pas encore disponible. Collez plutôt une clé de licence.
admin-license-sync-now = Synchroniser
admin-license-sync-last = Renouvellements vérifiés { $when }
admin-license-sync-rejected = Nosdesk Cloud n'a pas renouvelé cette licence. Elle reste valable jusqu'à son expiration.
admin-license-sync-unreachable = Impossible de vérifier les renouvellements. Cette licence reste valable jusqu'à son expiration.
admin-license-sync-updated = Une licence renouvelée est installée.
admin-license-sync-current = Cette licence est à jour.
admin-workspaces-community-cap-link = Gérer la licence

# Customer portal (machine, pending native review)
portal-sign-in-title = Connexion à { $app }
portal-sign-in-intro = Saisissez votre e-mail et nous vous enverrons un lien de connexion.
# Traduction automatique, en attente de relecture par un locuteur natif.
portal-sign-in-intro-sso = Utilisez votre compte { $provider } ou recevez un lien de connexion par e-mail.
portal-sign-in-email-label = E-mail
portal-sign-in-submit = Envoyer le lien de connexion
portal-sign-in-sent = Si votre e-mail est enregistré, un lien de connexion est en route. Consultez votre boîte de réception.
portal-sign-in-use-another = Utiliser une autre adresse e-mail
# MACHINE TRANSLATION, pending native review
portal-sign-in-password = Se connecter avec un mot de passe
portal-sign-in-error = Ce lien de connexion n'a pas fonctionné. Il a peut-être expiré ou déjà été utilisé. Saisissez votre e-mail pour en recevoir un nouveau.
# MACHINE TRANSLATION, pending native review
portal-sign-in-link-title = Connexion à { $app }
portal-sign-in-link-intro = Appuyez sur Continuer pour terminer la connexion. Le lien ne fonctionne qu'une fois.
portal-sign-in-link-continue = Continuer
# Traduction automatique, en attente de relecture par un locuteur natif.
portal-sso-button = Se connecter avec { $provider }
portal-sso-or = ou
portal-sso-error = La connexion n'a pas abouti. Réessayez ou saisissez votre e-mail ci-dessous.
portal-sso-error-domain = Ce compte ne peut pas se connecter ici. Saisissez plutôt votre e-mail ci-dessous.
portal-nav-requests = Mes demandes
portal-nav-help = Aide
portal-nav-new = Nouvelle demande
# (machine, à relire par un locuteur natif)
portal-link-session-notice = Vous avez ouvert cette demande depuis un lien reçu par e-mail.
portal-link-session-sign-in = Connectez-vous pour voir toutes vos demandes
portal-sign-out = Se déconnecter
portal-filter-open = En cours
portal-filter-closed = Clôturées
portal-requests-empty-title = Aucune demande pour le moment
portal-requests-empty-closed = Aucune demande clôturée
portal-requests-empty-description = Lorsque vous demandez de l'aide à l'équipe, vos demandes apparaissent ici.
portal-requests-load-failed = Impossible de charger vos demandes. Réessayez dans un instant.
portal-updated = Mise à jour { $when }
portal-request-number = Demande n° { $id }
portal-opened = Ouverte { $when }
portal-thread-staff = Équipe d'assistance
portal-thread-you = Vous
portal-reply-label = Répondre
portal-reply-placeholder = Ajoutez une réponse pour l'équipe
portal-reply-send = Envoyer la réponse
portal-reply-failed = Votre réponse n'a pas été envoyée. Réessayez.
portal-reply-reopens = Répondre rouvre cette demande.
portal-merged-into = Cette demande a été fusionnée avec la demande n° { $number }, où la conversation se poursuit.
portal-merged-open = Ouvrir la demande n° { $number }
portal-merged-hidden = Cette demande a été fusionnée avec une autre et ne peut plus recevoir de réponses ici. Si vous avez encore besoin d'aide, créez une nouvelle demande.
portal-new-reply = Nouvelle réponse
portal-resolve-hint-open = Si c'est réglé, prévenez l'équipe et elle clôturera la demande.
portal-resolve-question = C'est réglé ?
portal-resolve-yes = Oui, c'est réglé
portal-resolve-no = Non, j'ai encore besoin d'aide
portal-resolve-thanks = Merci de nous avoir prévenus. Cette demande est clôturée.
portal-resolve-note-label = Autre chose à ajouter ? (facultatif)
portal-resolve-note-send = Envoyer
portal-resolve-noted = Merci, l'équipe verra votre note.
portal-resolve-rated-good = Vous avez indiqué que c'est réglé.
portal-resolve-failed = L'envoi a échoué. Réessayez.
portal-still-label = Qu'est-ce qui ne va toujours pas ?
portal-still-placeholder = Décrivez à l'équipe ce qui se passe encore
requester-type-label = Pour quoi avez-vous besoin d'aide ?
requester-type-other = Autre chose
requester-articles-heading = Ces articles pourraient vous aider
portal-people-title = Personnes sur cette demande
portal-people-requester = demandeur
portal-people-remove = Retirer
portal-people-leave = Quitter
portal-people-add-label = Ajouter quelqu'un
portal-people-add-placeholder = collegue@exemple.com
portal-people-add = Ajouter
portal-people-hint = Ces personnes verront cette demande et recevront les réponses de l'équipe par e-mail.
portal-people-add-failed = Impossible de l'ajouter. Vérifiez l'adresse et réessayez.
portal-people-remove-failed = L'envoi a échoué. Réessayez.
portal-requested-by = Demandée par { $name }
portal-shared-read-only = Partagée avec votre organisation. Seuls { $name } et les personnes ajoutées peuvent répondre.
portal-request-load-failed = Impossible de charger cette demande.
portal-back-to-requests = Toutes les demandes
portal-new-subject-label = Objet
portal-new-subject-placeholder = Un bref résumé de votre besoin
portal-new-description-label = Description
portal-new-description-placeholder = Dites-nous ce qui se passe et comment nous pouvons vous aider.
portal-new-submit = Envoyer la demande
portal-new-failed = Votre demande n'a pas été envoyée. Réessayez.
# MT: pending native review (fr-FR)
portal-new-place-gone = Ce lieu ne peut plus être choisi. Choisissez-en un autre, ou Aucun de ceux-ci.
# MT: pending native review (fr-FR)
portal-where-label = Où
# MT: pending native review (fr-FR)
portal-where-at = À { $place }
# MT: pending native review (fr-FR)
portal-where-change = Modifier
# MT: pending native review (fr-FR)
portal-where-none = Aucun de ceux-ci
# MT: pending native review (fr-FR)
portal-where-find = Trouver un lieu
# MT: pending native review (fr-FR)
portal-where-no-match = Aucun lieu ne correspond
portal-attachments = Pièces jointes
portal-attach-files = Joindre des fichiers
portal-attach-hint = Images, PDF ou texte, jusqu'à 10 Mo chacun, 5 fichiers maximum.
portal-attach-remove = Retirer { $name }
portal-attach-failed = { $name } n'a pas pu être joint.
# MT: pending native review (fr-FR)
portal-attach-too-large = { $name } dépasse la limite de { $limit } Mo.

# Identity owned by the Nosdesk account (hosted staff) (machine, pending native review)
nosdesk-account-title = Compte Nosdesk
nosdesk-account-profile-self = Votre nom, votre photo et votre adresse e-mail sont gérés dans votre compte Nosdesk.
nosdesk-account-profile-other = Son nom, sa photo et son adresse e-mail sont gérés dans son compte Nosdesk.
nosdesk-account-security-self = Votre mot de passe, la validation en deux étapes et vos clés d'accès sont gérés dans votre compte Nosdesk.
nosdesk-account-security-other = Sa connexion est gérée dans son compte Nosdesk.
nosdesk-account-name = Nom
nosdesk-account-email = E-mail
nosdesk-account-open-self = Modifier dans votre compte Nosdesk
nosdesk-account-open-other = Gérer dans le compte Nosdesk
nosdesk-account-chip = Compte Nosdesk
nosdesk-account-chip-tooltip = Le nom, la photo, l'e-mail et la connexion sont gérés dans le compte Nosdesk.
workspace-name-title = Nom dans cet espace de travail
workspace-name-description = Affiché aux membres de cet espace de travail à la place du nom de votre compte. Laissez vide pour utiliser le nom de votre compte.
workspace-name-label = Nom
workspace-name-save = Enregistrer
workspace-name-saved = Nom dans cet espace de travail enregistré.
workspace-name-error = Votre nom dans cet espace de travail n'a pas pu être enregistré.
portal-code-label = Ou saisissez le code à 6 chiffres de l'e-mail
portal-code-submit = Se connecter
portal-code-invalid = Ce code n'a pas fonctionné. Vérifiez-le ou demandez-en un nouveau.

# Known-issue notices (machine, pending native review)
tickets-menu-known-issue = Avis de problème connu…
notice-dialog-title = Publier un avis de problème connu
notice-dialog-edit-title = Avis de problème connu
notice-dialog-description = Affiché en haut du portail et du formulaire de demande, pour que chacun sache que vous vous en occupez.
notice-title-label = Titre
notice-body-label = Détails (facultatif)
notice-body-placeholder = Ce qui est touché et ce que les gens peuvent faire en attendant
notice-severity-label = Gravité
notice-severity-info = Info
notice-severity-degraded = Dégradé
notice-severity-outage = Panne
notice-duration-label = Afficher pendant
notice-duration = { $hours ->
    [1] 1 heure
   *[other] { $hours } heures
}
notice-follow-hint = Les demandeurs peuvent suivre ce ticket depuis l'avis au lieu d'en ouvrir un.
# Traduction automatique, en attente de relecture par un locuteur natif.
notice-link-existing = Un avis est déjà en ligne : { $title }. Liez ce ticket pour que les demandeurs puissent le suivre.
notice-link-existing-action = Lier ce ticket
notice-incident-label = Ticket d'incident
notice-incident-hint = Facultatif. Les demandeurs peuvent suivre ce ticket depuis l'avis.
# MACHINE TRANSLATION, pending native review
notice-incident-not-found = Aucun ticket ne porte ce numéro.
notice-end-now = Terminer maintenant
notice-cancel = Annuler
notice-post = Publier l'avis
notice-update = Mettre à jour l'avis
notice-save-failed = L'enregistrement a échoué. Réessayez.
notice-saved-live = L'avis est affiché
notice-saved-ended = Avis terminé
notice-follow = Suivre ce problème
notice-following = Vous suivez ce problème. Les mises à jour apparaîtront dans vos demandes.
notice-dismiss = Masquer
notices-title = Problèmes connus
notices-description = Avis affichés sur le portail et le formulaire pendant une panne ou une maintenance. Publiez-les depuis le ticket d'incident pour que les demandeurs puissent le suivre.
notices-new = Nouvel avis
notices-load-failed = Les avis n'ont pas pu être chargés.
notices-empty = Aucun avis pour l'instant.
notices-status-live = Affiché
notices-status-scheduled = Planifié
notices-status-ended = Terminé
notices-ends = se termine { $when }
notices-ended = terminé { $when }
notices-edit = Modifier
admin-nav-notices-title = Problèmes connus
admin-nav-notices-description = Informer les demandeurs des pannes et maintenances
route-title-admin-notices = Problèmes connus

# Requester sign-in (SSO) (machine, pending native review)
admin-nav-requester-sso-title = Connexion des demandeurs
admin-nav-requester-sso-description = Permettre aux demandeurs de se connecter au portail avec leur compte professionnel
route-title-admin-requester-sign-in = Connexion des demandeurs
requester-sso-title = Connexion des demandeurs
requester-sso-description = Permettez aux gens de se connecter au portail avec leur compte professionnel. Les liens de connexion par e-mail restent disponibles pour tous les autres.
requester-sso-kind-label = Fournisseur
requester-sso-kind-entra = Microsoft Entra ID
requester-sso-kind-google = Google Workspace
requester-sso-kind-oidc = Autre (OpenID Connect)
requester-sso-tenant-label = ID du locataire
requester-sso-tenant-hint = L'ID de votre annuaire (locataire) ou un domaine vérifié. Enregistrez une application monolocataire dans votre propre locataire.
requester-sso-issuer-label = URL de l'émetteur
requester-sso-client-id-label = ID client
requester-sso-client-secret-label = Secret client
requester-sso-client-secret-kept = Enregistré. Saisissez-en un nouveau pour le remplacer.
requester-sso-domains-label = Domaines de messagerie
requester-sso-domains-hint = Seules les personnes ayant une adresse sur ces domaines peuvent se connecter ainsi. Les messageries personnelles comme gmail.com ne sont pas acceptées.
requester-sso-button-label = Libellé du bouton
requester-sso-redirect-label = URI de redirection
requester-sso-redirect-hint = Ajoutez-la comme URI de redirection chez le fournisseur.
requester-sso-copy = Copier
requester-sso-copied = Copié
requester-sso-enabled-label = Afficher sur la connexion du portail
requester-sso-enabled-hint = Ajoute un bouton de connexion au-dessus de l'option par e-mail.
requester-sso-save = Enregistrer
requester-sso-remove = Supprimer
requester-sso-saved = Fournisseur de connexion enregistré
requester-sso-removed = Fournisseur de connexion supprimé
requester-sso-save-failed = L'enregistrement a échoué. Réessayez.

## Approbations
# Traduction automatique, en attente de relecture par un locuteur natif.

admin-categories-approval-label = Nécessite une approbation
admin-categories-approval-hint = Les demandes de ce type attendent une approbation avant d'être traitées par l'équipe. La conversation continue en attendant.
admin-categories-approval-manager-label = Le responsable du demandeur approuve
admin-categories-approval-manager-hint = Définissez les responsables sur les profils des personnes.
admin-categories-approval-approvers-label = Approbateurs
admin-categories-approval-remove = Retirer { $name }
admin-categories-approval-add-placeholder = Ajouter un approbateur
admin-categories-approval-rule-label = Approbations requises
admin-categories-approval-rule-any = Un seul approbateur
admin-categories-approval-rule-all = Tous les approbateurs
admin-categories-approval-no-fallback = Ajoutez aussi un approbateur nommé, pour que les personnes sans responsable ne restent pas en attente.
admin-categories-approval-none = Ajoutez un approbateur, ou demandez au responsable du demandeur.
admin-nav-approvals-title = Approbations
admin-nav-approvals-description = Comportement des demandes qui nécessitent une approbation
route-title-admin-approvals = Approbations
approval-settings-title = Approbations
approval-settings-description = Comportement des demandes qui nécessitent une approbation dans cet espace de travail.
approval-settings-types-link = Choisir les types de demande qui nécessitent une approbation.
approval-settings-display-label = En attendant
approval-settings-display-badge = Afficher avec un badge
approval-settings-display-held = Mettre en attente
approval-settings-display-badge-hint = Les demandes en attente restent dans les files, marquées « En attente d'approbation ». L'équipe peut échanger avec le demandeur mais ne peut pas résoudre la demande avant son approbation.
approval-settings-display-held-hint = Les demandes en attente restent hors des files de travail et ne sont pas attribuées avant leur approbation. Une vue « En attente d'approbation » les liste.
approval-settings-skip-label = Qui peut passer outre une approbation
approval-settings-skip-nobody = Personne
approval-settings-skip-admins = Les administrateurs
approval-settings-skip-agents = Tout agent
approval-settings-skip-hint = Chaque passage outre est consigné dans le journal d'audit. Les administrateurs peuvent toujours passer outre quand aucun approbateur n'a été trouvé.
approval-settings-auto-label = Approuver automatiquement sans réponse
approval-settings-auto-hint = Désactivé par défaut. L'approbation est enregistrée comme automatique.
approval-settings-auto-days-label = Après (jours)
approval-settings-save = Enregistrer
approval-settings-saved = Paramètres d'approbation enregistrés
approval-settings-save-failed = Impossible d'enregistrer les paramètres d'approbation
user-contact-field-manager = Responsable
user-contact-manager-placeholder = Choisir un responsable
user-contact-manager-saved = Responsable enregistré

# Traduction automatique, en attente de relecture par un locuteur natif.
approval-banner-title = En attente d'approbation
approval-banner-no-approver = Aucun approbateur n'a été trouvé pour cette demande. Passez outre l'approbation pour la laisser avancer.
approval-banner-status-waiting = en attente
approval-banner-status-approved = approuvée
approval-banner-status-declined = refusée
approval-banner-status-skipped = passée outre
approval-banner-approve = Approuver
approval-banner-decline = Refuser
approval-banner-skip = Passer outre l'approbation
approval-banner-decline-reason = Pourquoi refusez-vous ? Le demandeur verra ce message.
approval-banner-skip-reason = Pourquoi passer outre ? (facultatif, consigné dans le journal d'audit)
approval-banner-confirm-decline = Refuser la demande
approval-banner-confirm-skip = Passer outre l'approbation
approval-banner-cancel = Annuler
approval-banner-failed = Impossible d'enregistrer cette action
approval-banner-done-approved = Approuvée
approval-banner-done-declined = Refusée
approval-banner-done-skipped = Approbation passée outre
approval-banner-approved = Approuvée
approval-banner-approved-by = Approuvée par { $names }
approval-banner-declined-by = Refusée par { $names } : { $reason }
approval-banner-skipped = Approbation passée outre
approval-banner-skipped-reason = Approbation passée outre : { $reason }
ticket-activity-phrase-approval-requested = a demandé une approbation
ticket-activity-phrase-approval-requested-none = a demandé une approbation, mais aucun approbateur n'a été trouvé
ticket-activity-phrase-approval-self = a approuvé sa propre demande
ticket-activity-phrase-approval-approved = a approuvé la demande
ticket-activity-phrase-approval-declined = a refusé la demande
ticket-activity-phrase-approval-skipped = a passé outre l'approbation
notif-approval-requested = [{ $app }] Approbation requise : { $title }
notif-approval-decided = [{ $app }] { $title }
# MACHINE TRANSLATION, pending native review
notif-ticket-awaiting-triage = [{ $app }] Nouvelle demande : { $title }
notif-approval-review = Examiner la demande
portal-approval-waiting = Cette demande attend une approbation. L'équipe commencera dès qu'elle sera approuvée.
portal-approvals-title = En attente de votre approbation
portal-approvals-load-failed = Impossible de charger vos approbations.
portal-approvals-empty = Rien n'attend votre approbation.
portal-approvals-from = De { $name }
portal-approval-back = Toutes les approbations
portal-approval-not-found = Cette approbation n'est pas disponible.
portal-approval-status-waiting = en attente
portal-approval-status-approved = approuvée
portal-approval-status-declined = refusée
portal-approval-status-skipped = plus nécessaire
portal-approval-approve = Approuver
portal-approval-decline = Refuser
portal-approval-decline-reason = Pourquoi refusez-vous ?
portal-approval-decline-hint = La personne qui a fait la demande verra ce message.
portal-approval-confirm-decline = Refuser la demande
portal-approval-cancel = Annuler
portal-approval-failed = Impossible d'enregistrer votre décision.
portal-approval-you-approved = Vous avez approuvé cette demande.
portal-approval-you-declined = Vous avez refusé cette demande.
portal-approval-already-approved = Cette demande a déjà été approuvée.
portal-approval-already-declined = Cette demande a déjà été refusée.
portal-approval-no-longer-needed = Cette demande n'a plus besoin de votre approbation.
# Traduction automatique, en attente de relecture par un locuteur natif.
builtin-view-awaiting-approval-name = En attente d'approbation
builtin-view-awaiting-approval-description = Demandes en attente d'un approbateur
views-ticket-row-approval-badge = En attente d'approbation
views-ticket-row-approval-tooltip = En attente d'approbation avant de pouvoir être résolue

## Widget
# Traduction automatique, en attente de relecture par un locuteur natif.

widget-back = Retour
widget-close = Fermer
widget-title = Comment pouvons-nous vous aider ?
widget-sign-in-needed = Connectez-vous au portail d'assistance pour demander de l'aide.
widget-help-articles = Articles d'aide
widget-help-articles-hint = Réponses aux questions fréquentes
widget-new-request = Demander de l'aide
widget-new-request-hint = Envoyer une demande à l'équipe
widget-your-requests = Vos demandes
widget-your-requests-hint = Réponses et mises à jour sur vos demandes
widget-open-portal = Ouvrir le portail d'assistance complet
admin-nav-widget-title = Widget d'aide
admin-nav-widget-description = Un bouton d'aide pour votre site web ou intranet
route-title-admin-widget = Widget d'aide
widget-admin-title = Widget d'aide
widget-admin-description = Ajoutez un bouton d'aide à votre site web ou intranet. Les visiteurs consultent les articles d'aide et envoient des demandes sans quitter la page.
widget-admin-enabled-label = Afficher le widget
widget-admin-origins-label = Sites qui l'affichent
widget-admin-origins-hint = Une adresse par ligne, comme https://www.acme.com ou https://*.acme.com. Les autres sites ne peuvent pas l'intégrer.
widget-admin-anonymous-hint = Les visiteurs non connectés ont accès aux articles d'aide et au formulaire de demande proposés dans Accès invité.
widget-admin-save = Enregistrer
widget-admin-saved = Paramètres du widget enregistrés
widget-admin-save-failed = Impossible d'enregistrer les paramètres du widget
widget-admin-install-title = L'ajouter à votre site
widget-admin-install-hint = Collez ceci avant la balise body de fermeture sur chaque page qui doit afficher le bouton d'aide.
widget-admin-copy = Copier
widget-admin-copied = Copié
widget-admin-signing-title = Connecter les visiteurs
widget-admin-signing-page = Sur les pages où les personnes sont connectées, donnez au widget un moyen de demander un jeton à votre serveur :
widget-admin-signing-rules = sub est votre propre identifiant pour la personne et il est obligatoire. Une adresse qui a déjà un compte ici n'est rattachée que si vous indiquez email_verified à true, et les comptes du personnel ne peuvent pas être connectés ainsi.
widget-admin-signing-server = Votre serveur signe un jeton de courte durée (HS256, 10 minutes au plus) avec le secret, en nommant le secret dans l'en-tête kid et ce portail d'assistance comme audience. Chaque jeton ne sert qu'une fois : donnez-lui un jti aléatoire.
widget-admin-secret-title = Secret de signature
widget-admin-secret-hint = Le serveur de votre site l'utilise pour connecter les visiteurs, afin qu'ils voient leurs propres demandes. Quiconque le détient peut se connecter en tant que n'importe quel demandeur de ce portail : gardez-le sur votre serveur et renouvelez-le s'il fuite. Après un renouvellement, l'ancien secret fonctionne encore un jour.
widget-admin-secret-once = Copiez-le maintenant. Il ne sera plus affiché.
widget-admin-secret-set = Un secret est défini.
widget-admin-secret-none = Aucun secret pour l'instant.
widget-admin-secret-generate = Générer un secret
widget-admin-secret-rotate = Renouveler le secret

## Application Microsoft Teams (machine, à relire par un locuteur natif)
admin-nav-teams-title = Microsoft Teams
admin-nav-teams-description = Le portail d'assistance comme application dans Teams
route-title-admin-teams = Microsoft Teams
teams-admin-title = Microsoft Teams
teams-admin-description = Placez le portail d'assistance dans Microsoft Teams, où chacun crée et suit ses demandes sans se reconnecter. Il apparaît aussi dans Outlook et l'application Microsoft 365.
teams-admin-needs-entra = L'application Teams connecte les personnes avec votre Microsoft Entra ID. Configurez d'abord la connexion des demandeurs avec Microsoft Entra ID.
teams-admin-needs-entra-other = L'application Teams connecte les personnes avec Microsoft Entra ID, et votre connexion des demandeurs utilise un autre fournisseur. Passez à Microsoft Entra ID pour utiliser Teams.
teams-admin-needs-entra-link = Aller à la connexion des demandeurs
teams-admin-entra-title = 1. Préparez votre application Entra
teams-admin-entra-hint = Dans le centre d'administration Microsoft Entra, ouvrez l'inscription d'application utilisée pour la connexion des demandeurs ({ $clientId }).
teams-admin-entra-redirect = Sous Authentification, ajoutez une plateforme Application monopage avec cet URI de redirection :
teams-admin-entra-expose = Sous Exposer une API, définissez l'URI d'ID d'application sur la première valeur, puis ajoutez une étendue nommée avec la seconde (consentement : administrateurs et utilisateurs) :
teams-admin-entra-consent = Sous Autorisations d'API, ajoutez cette étendue (Mes API), puis accordez le consentement administrateur, pour que personne n'ait à accepter en ouvrant l'application.
teams-admin-enable-title = 2. Activez-la
teams-admin-enable-label = Connecter les personnes à l'application Teams
teams-admin-domains = Les personnes rejoignent avec un compte Microsoft chez { $domains }, comme pour la connexion des demandeurs.
teams-admin-no-domains = La connexion des demandeurs ne liste aucun domaine e-mail : seules les personnes déjà connectées au portail avec Microsoft peuvent utiliser l'application Teams.
teams-admin-turned-on = L'application Teams est activée
teams-admin-turned-off = L'application Teams est désactivée
teams-admin-save-failed = Impossible d'enregistrer les paramètres Teams
teams-admin-package-title = 3. Ajoutez-la à Teams
teams-admin-package-hint = Téléchargez le package de l'application et donnez-le à votre administrateur Teams.
teams-admin-package-upload = Dans le centre d'administration Teams, ouvrez Applications Teams, puis Gérer les applications, et choisissez Charger une nouvelle application. Elle atteint tout le monde en quelques heures.
teams-admin-package-pin = Pour l'épingler pour tout le monde, ajoutez-la à une stratégie de configuration d'application.
teams-admin-package-updates = Ceci est la version { $version }. Quand une version plus récente apparaît ici, téléchargez-la à nouveau et chargez-la par-dessus l'ancienne.
teams-admin-package-download = Télécharger le package de l'application
teams-admin-download-failed = Impossible de créer le package de l'application
teams-tab-not-in-teams-title = Ouvrez ceci dans Microsoft Teams
teams-tab-not-in-teams-body = Cette page est l'application Teams du portail d'assistance. Dans un navigateur, utilisez le portail d'assistance lui-même.
teams-tab-off-title = L'application Teams est désactivée
teams-tab-off-body = Demandez à votre équipe informatique de l'activer.
teams-tab-unsupported-title = Teams ne peut pas vous connecter ici
teams-tab-unsupported-body = Mettez Teams à jour, ou utilisez le portail d'assistance dans votre navigateur.
teams-tab-consent-title = Connectez-vous pour continuer
teams-tab-consent-body = Microsoft vous demande d'accepter une fois avant que le portail d'assistance puisse vous connecter.
teams-tab-consent-action = Se connecter
teams-tab-not-set-up-title = Votre compte n'est pas configuré ici
teams-tab-not-set-up-body = Votre compte Microsoft ne peut pas se connecter à ce portail d'assistance. Contactez votre équipe informatique.
# MT: pending native review (fr-FR)
portal-sso-error-staff-elsewhere = Ce compte fait partie d'une équipe d'assistance ailleurs dans Nosdesk, il ne peut donc pas se connecter ici de cette façon. Saisissez plutôt votre e-mail ci-dessous.
# MT: pending native review (fr-FR)
teams-tab-staff-elsewhere-title = Connectez-vous autrement
# MT: pending native review (fr-FR)
teams-tab-staff-elsewhere-body = Votre compte fait partie d'une équipe d'assistance ailleurs dans Nosdesk, il ne peut donc pas se connecter à ce portail d'assistance depuis Teams. Ouvrez plutôt le portail dans votre navigateur.
# MT: pending native review (fr-FR)
portal-sso-error-platform-role = Ce compte ne peut pas se connecter au portail d'assistance de cette façon. Utilisez plutôt votre connexion habituelle.
# MT: pending native review (fr-FR)
teams-tab-platform-role-title = Connectez-vous autrement
# MT: pending native review (fr-FR)
teams-tab-platform-role-body = Ce compte ne peut pas se connecter au portail d'assistance depuis Teams. Utilisez plutôt votre connexion habituelle.
teams-tab-failed-title = Nous n'avons pas pu vous connecter
teams-tab-failed-body = Réessayez dans un instant.
teams-tab-retry = Réessayer
teams-tab-open-in-browser = Ouvrir le portail d'assistance dans votre navigateur
requester-sso-client-secret-hint = Nécessaire pour afficher le bouton de connexion sur le portail. L'application Microsoft Teams ne l'utilise pas.

## Mise en page du portail (machine, à relire par un locuteur natif)
portal-nav-label = Portail d'assistance
portal-nav-approvals-short = Approbations
portal-account-menu = Compte
# Page du compte dans le portail (machine, à relire par un locuteur natif)
portal-account-settings = Votre compte
portal-account-title = Votre compte
portal-account-intro = Votre profil, votre façon de vous connecter et les appareils sur lesquels vous êtes connecté.
portal-account-profile-title = Profil
portal-account-name-label = Nom
portal-account-email = Vous vous connectez avec { $email }.
portal-account-saved = Votre compte est enregistré.
portal-account-save-failed = Vos modifications n'ont pas pu être enregistrées. Veuillez réessayer.
portal-account-load-failed = Votre compte n'a pas pu être chargé. Veuillez réessayer.
portal-account-elsewhere = Vous vous êtes connecté par cet espace de travail, votre compte ne peut donc pas être modifié ici. Connectez-vous avec votre propre mot de passe ou clé d'accès pour le gérer.
portal-account-authenticator-set-up = Configurer
portal-account-authenticator-on = L'authentification à deux facteurs est activée.
portal-account-authenticator-off = L'authentification à deux facteurs est désactivée.
portal-account-authenticator-failed = Cela n'a pas fonctionné. Vérifiez votre mot de passe et réessayez.
portal-account-authenticator-new-codes = Nouveaux codes de récupération
portal-account-authenticator-turn-off = Désactiver
portal-track-sent = Envoyée
portal-track-approval = En attente d'approbation
portal-track-approved = Approuvée
portal-track-declined = Refusée
portal-track-working = En cours de traitement
portal-track-resolved = Résolue
portal-track-closed = Fermée
portal-track-merged = Fusionnée
portal-track-label = Avancement : { $step }
portal-requests-search = Rechercher dans vos demandes
portal-requests-filter = Afficher
portal-filter-open-count = Ouvertes ({ $count })
portal-requests-new-reply = Nouvelle réponse
portal-requests-awaiting-approval = En attente d'approbation
portal-requests-no-match = Aucune demande ne correspond à cette recherche
portal-thread-title = Conversation
portal-details-title = Détails
portal-details-number = Demande
portal-details-opened = Ouverte
portal-details-updated = Mise à jour
portal-details-requester = Demandée par
# MT: pending native review (fr-FR)
portal-details-where = Où
portal-resolve-open-title = Déjà réglé ?
portal-people-cancel = Annuler
portal-new-intro = Dites à l'équipe ce dont vous avez besoin. Vous recevrez la réponse ici et par e-mail.
portal-new-cancel = Annuler
portal-new-next-title = Et ensuite
portal-new-next-1 = L'équipe reçoit votre demande immédiatement.
portal-new-next-2 = Elle répond ici, et chaque réponse vous parvient aussi par e-mail.
portal-new-next-3 = Une fois réglé, vous confirmez que c'est résolu.
portal-approvals-intro = Demandes qui attendent votre accord avant que l'équipe ne commence.
portal-approval-ask = Approuvez-vous cette demande ?

# Import de documentation (Importation de données > Documentation), machine, à relire par un locuteur natif
# MT: pending native review (fr-FR)
docs-import-title = Importer de la documentation
# MT: pending native review (fr-FR)
docs-import-subtitle = Importez des pages depuis des fichiers Markdown ou l'export d'un autre outil.
# MT: pending native review (fr-FR)
docs-import-step-pages = Pages
# MT: pending native review (fr-FR)
docs-import-nothing-changes = Rien ne change dans votre espace de travail tant que vous n'avez pas cliqué sur Importer à l'étape Vérification.
# MT: pending native review (fr-FR)
docs-import-error-generic = L'import a échoué. Réessayez ou commencez-en un nouveau.
# MT: pending native review (fr-FR)
docs-import-check-failed = La vérification s'est arrêtée avant la fin. Rien n'a été importé. Vérifiez à nouveau les pages.
# MT: pending native review (fr-FR)
docs-import-commit-failed = Rien n'a été importé. Cliquez à nouveau sur Importer.
# MT: pending native review (fr-FR)
docs-import-report-failed = Le rapport de conversion n'a pas pu être téléchargé. Réessayez.
# MT: pending native review (fr-FR)
docs-import-untitled = Sans titre
# MT: pending native review (fr-FR)
docs-import-start-heading = Importer de la documentation
# MT: pending native review (fr-FR)
docs-import-drop-idle = Déposez un .zip ou des fichiers .md ici, ou cliquez pour choisir
# MT: pending native review (fr-FR)
docs-import-drop-release = Relâchez pour envoyer
# MT: pending native review (fr-FR)
docs-import-drop-hint = .zip ou .md, jusqu'à 200 Mo et 2 000 pages
# MT: pending native review (fr-FR)
docs-import-files-count = { $count ->
    [one] 1 fichier
   *[other] { $count } fichiers
}
# MT: pending native review (fr-FR)
docs-import-uploading = Envoi de { $name }
# MT: pending native review (fr-FR)
docs-import-uploading-progress = { $loaded } sur { $total } · vous pouvez laisser cet onglet en arrière-plan
# MT: pending native review (fr-FR)
docs-import-reading = Lecture des pages
# MT: pending native review (fr-FR)
docs-import-start-sources = Des fichiers Markdown, un Portable ZIP BookStack, un export HTML d'espace Confluence, ou un export de Notion, Obsidian, GitBook, MkDocs, Docusaurus, Outline ou Nosdesk. La source est détectée ; vous pourrez la changer à l'étape suivante.
# MT: pending native review (fr-FR)
docs-import-start-images = Les images de l'archive sont importées. Les images liées depuis le web sont téléchargées, sauf indication contraire.
# MT: pending native review (fr-FR)
docs-import-start-attachments = Les pièces jointes PDF et Office ne sont pas encore importées ; chaque page qui en contient une est signalée, avec le nom du fichier.
# MT: pending native review (fr-FR)
docs-import-comes-across-heading = Ce qui est importé
# MT: pending native review (fr-FR)
docs-import-comes-across-1 = Titres, mise en forme du texte, liens, listes, citations, code, tableaux et images, tels que l'éditeur les prend en charge. Les pages gardent leur arborescence et leur ordre. Les liens entre pages pointent vers les nouvelles pages.
# MT: pending native review (fr-FR)
docs-import-comes-across-2 = Les encadrés deviennent des citations avec un libellé en gras, les listes de tâches deviennent des listes à puces avec ☐ et ☑, et tout ce qui change est indiqué à l'étape Vérification, page par page, avant l'import.
# MT: pending native review (fr-FR)
docs-import-refused-not-a-zip = Ce fichier n'est pas un zip que nous pouvons lire.
# MT: pending native review (fr-FR)
docs-import-refused-inner-zip = Le zip qu'il contient, { $part }, n'est pas un zip que nous pouvons lire.
# MT: pending native review (fr-FR)
docs-import-refused-encrypted = Ce zip est protégé par un mot de passe. Exportez-le à nouveau sans mot de passe.
# MT: pending native review (fr-FR)
docs-import-refused-too-many-pages = L'import contient { $count } pages. La limite est de { $max }. Exportez une partie à la fois.
# MT: pending native review (fr-FR)
docs-import-refused-too-many-files = Le zip contient plus de { $max } fichiers. Exportez une partie à la fois.
# MT: pending native review (fr-FR)
docs-import-refused-no-markdown = Ce zip ne contient aucun fichier Markdown.
# MT: pending native review (fr-FR)
docs-import-refused-mixed-files = Choisissez un seul .zip, ou uniquement des fichiers .md.
# MT: pending native review (fr-FR)
docs-import-html-bookstack = Ceci est une page BookStack enregistrée en HTML. Exportez plutôt le livre ou la page en Portable ZIP.
# MT: pending native review (fr-FR)
docs-import-html-other = Un fichier HTML seul ne peut pas être importé. Pour importer depuis BookStack, exportez le livre en Portable ZIP. Pour importer depuis Confluence, exportez l'espace en HTML.
# MT: pending native review (fr-FR)
docs-import-refused-too-large = { $name } fait { $size }. La limite est de { $max }. Exportez une partie à la fois.
# MT: pending native review (fr-FR)
docs-import-refused-unsafe-path = Le zip contient un nom de fichier que nous ne pouvons pas accepter : { $name }
# MT: pending native review (fr-FR)
docs-import-refused-duplicate-entry = Le zip contient { $name } plusieurs fois.
# MT: pending native review (fr-FR)
docs-import-refused-compression-ratio = { $name } se décompresse en un fichier bien plus grand que sa taille compressée, le zip n'est donc pas lu.
# MT: pending native review (fr-FR)
docs-import-refused-entry-too-large = { $name } dépasse { $max }.
# MT: pending native review (fr-FR)
docs-import-refused-unpacked-too-large = Le zip décompressé dépasse { $max }. Exportez une partie à la fois.
# MT: pending native review (fr-FR)
docs-import-refused-entry-damaged = { $name } est endommagé dans le zip. Exportez-le à nouveau.
# MT: pending native review (fr-FR)
docs-import-refused-unreadable-upload = L'envoi n'a pas pu être lu. Réessayez.
# MT: pending native review (fr-FR)
docs-import-refused-no-file = Choisissez un fichier à importer.
# MT: pending native review (fr-FR)
docs-import-refused-unreadable = Ce fichier n'a pas pu être lu comme de la documentation.
# MT: pending native review (fr-FR)
docs-import-refused-timed-out = La lecture des pages a pris trop de temps. Importez une partie plus petite à la fois.
# MT: pending native review (fr-FR)
docs-import-refused-collection-missing = La collection de destination n'existe plus. Choisissez-en une autre.
# MT: pending native review (fr-FR)
docs-import-refused-bookstack-unreadable = Le fichier data.json de cet export BookStack est illisible.
# MT: pending native review (fr-FR)
docs-import-refused-bookstack-too-large = Cet export BookStack est trop volumineux pour être lu en une fois. Exportez un chapitre à la fois.
# MT: pending native review (fr-FR)
docs-import-refused-bookstack-unsupported = Cet export BookStack contient plus que ce que cette version peut lire. Exportez un livre à la fois.
# MT: pending native review (fr-FR)
docs-import-refused-confluence-xml = Ceci est un export XML Confluence. Exportez plutôt l'espace en HTML.
# MT: pending native review (fr-FR)
docs-import-refused-confluence-no-index = Cela ressemble à un export Confluence, mais son fichier index.html est absent. Exportez à nouveau l'espace avec l'option HTML.
# MT: pending native review (fr-FR)
docs-import-refused-busy = Cet import est en cours de vérification ou d'enregistrement. Réessayez dans un instant.
# MT: pending native review (fr-FR)
docs-import-refused-check-running = Cet import est en cours de vérification.
# MT: pending native review (fr-FR)
docs-import-refused-commit-running = Cet import est en cours d'enregistrement.
# MT: pending native review (fr-FR)
docs-import-refused-type-busy = Un autre import de documentation est en cours d'enregistrement. Réessayez une fois qu'il est terminé.
# MT: pending native review (fr-FR)
docs-import-refused-committed = Cet import a été enregistré ; ses options ne peuvent plus changer.
# MT: pending native review (fr-FR)
docs-import-refused-not-checked = Cet import n'a pas encore été vérifié. Vérifiez d'abord les pages.
# MT: pending native review (fr-FR)
docs-import-refused-expired = Cet import ne peut pas être repris. Commencez-en un nouveau.
# MT: pending native review (fr-FR)
docs-import-source-looks-like = Ressemble à { $profile } · { $pages ->
    [one] 1 page
   *[other] { $pages } pages
}, { $images ->
    [one] 1 image
   *[other] { $images } images
}
# MT: pending native review (fr-FR)
docs-import-source-read-as = Lu comme { $profile } · { $pages ->
    [one] 1 page
   *[other] { $pages } pages
}, { $images ->
    [one] 1 image
   *[other] { $images } images
}
# MT: pending native review (fr-FR)
docs-import-source-rereading = Nouvelle lecture des pages
# MT: pending native review (fr-FR)
docs-import-source-change = Changer
# MT: pending native review (fr-FR)
docs-import-source-change-label = Lire cette archive comme
# MT: pending native review (fr-FR)
docs-import-profile-detected = { $profile } (détecté)
# MT: pending native review (fr-FR)
docs-import-profile-notion = un export Notion
# MT: pending native review (fr-FR)
docs-import-profile-nosdesk-v2 = un export Nosdesk
# MT: pending native review (fr-FR)
docs-import-profile-nosdesk-v1 = un ancien export Nosdesk
# MT: pending native review (fr-FR)
docs-import-profile-obsidian = un coffre Obsidian
# MT: pending native review (fr-FR)
docs-import-profile-gitbook = un export GitBook
# MT: pending native review (fr-FR)
docs-import-profile-mkdocs = un site MkDocs
# MT: pending native review (fr-FR)
docs-import-profile-docusaurus = un site Docusaurus
# MT: pending native review (fr-FR)
docs-import-profile-outline = un export Outline
# MT: pending native review (fr-FR)
docs-import-profile-plain = un simple dossier
# MT: pending native review (fr-FR)
docs-import-profile-bookstack = un export BookStack
# MT: pending native review (fr-FR)
docs-import-profile-confluence = un export Confluence
# MT: pending native review (fr-FR)
docs-import-profile-option-notion = Export Notion
# MT: pending native review (fr-FR)
docs-import-profile-option-nosdesk-v2 = Export Nosdesk
# MT: pending native review (fr-FR)
docs-import-profile-option-nosdesk-v1 = Ancien export Nosdesk
# MT: pending native review (fr-FR)
docs-import-profile-option-obsidian = Coffre Obsidian
# MT: pending native review (fr-FR)
docs-import-profile-option-gitbook = GitBook
# MT: pending native review (fr-FR)
docs-import-profile-option-mkdocs = MkDocs
# MT: pending native review (fr-FR)
docs-import-profile-option-docusaurus = Docusaurus
# MT: pending native review (fr-FR)
docs-import-profile-option-outline = Export Outline
# MT: pending native review (fr-FR)
docs-import-profile-option-plain = Simple dossier
# MT: pending native review (fr-FR)
docs-import-profile-option-bookstack = Portable ZIP BookStack
# MT: pending native review (fr-FR)
docs-import-profile-option-confluence = Export HTML Confluence
# MT: pending native review (fr-FR)
docs-import-tree-title = Les pages telles qu'elles apparaîtront dans Nosdesk
# MT: pending native review (fr-FR)
docs-import-tree-expand-all = Tout déplier
# MT: pending native review (fr-FR)
docs-import-tree-collapse-all = Tout replier
# MT: pending native review (fr-FR)
docs-import-tree-expand = Déplier { $title }
# MT: pending native review (fr-FR)
docs-import-tree-collapse = Replier { $title }
# MT: pending native review (fr-FR)
docs-import-tree-tick = Importer { $title }
# MT: pending native review (fr-FR)
docs-import-tree-tick-with-children = { $count ->
    [one] Importer { $title } et sa page
   *[other] Importer { $title } et ses { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-tree-left-out = Exclue
# MT: pending native review (fr-FR)
docs-import-tree-no-content = Sans contenu
# MT: pending native review (fr-FR)
docs-import-tree-database = Base de données
# MT: pending native review (fr-FR)
docs-import-tree-chapter = Chapitre
# MT: pending native review (fr-FR)
docs-import-tree-image-count = { $count ->
    [one] 1 image
   *[other] { $count } images
}
# MT: pending native review (fr-FR)
docs-import-tree-page-count = { $count ->
    [one] 1 page
   *[other] { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-tree-note-count = { $count ->
    [one] 1 note
   *[other] { $count } notes
}
# MT: pending native review (fr-FR)
docs-import-tree-head-new = nouvelle collection
# MT: pending native review (fr-FR)
docs-import-tree-head-existing = collection existante
# MT: pending native review (fr-FR)
docs-import-tree-head-none = sans collection
# MT: pending native review (fr-FR)
docs-import-tree-no-collection = Brouillons
# MT: pending native review (fr-FR)
docs-import-tree-count = { $ticked } pages sur { $total } seront importées
# MT: pending native review (fr-FR)
docs-import-tree-count-unticked = { $count } décochées
# MT: pending native review (fr-FR)
docs-import-tree-count-left-out = { $count } exclues par un motif
# MT: pending native review (fr-FR)
docs-import-tree-follow = Décochez une section et ses pages suivent
# MT: pending native review (fr-FR)
docs-import-where-title = Destination
# MT: pending native review (fr-FR)
docs-import-where-collection = Collection
# MT: pending native review (fr-FR)
docs-import-where-suggested = { $name } existe déjà dans la documentation avec { $count ->
    [one] 1 page
   *[other] { $count } pages
}, elle est donc sélectionnée. Choisissez Nouvelle collection pour garder cet import à part.
# MT: pending native review (fr-FR)
docs-import-where-existing = Collection existante
# MT: pending native review (fr-FR)
docs-import-where-existing-desc = Les nouvelles pages se placent après ses pages existantes.
# MT: pending native review (fr-FR)
docs-import-where-existing-none = Il n'y a pas encore de collection.
# MT: pending native review (fr-FR)
docs-import-where-collection-option = { $name } ({ $count ->
    [one] 1 page
   *[other] { $count } pages
})
# MT: pending native review (fr-FR)
docs-import-where-under = Sous la page
# MT: pending native review (fr-FR)
docs-import-where-top-level = Niveau supérieur de la collection
# MT: pending native review (fr-FR)
docs-import-where-under-option = Sous { $title }
# MT: pending native review (fr-FR)
docs-import-where-new = Nouvelle collection
# MT: pending native review (fr-FR)
docs-import-where-name = Nom de la collection
# MT: pending native review (fr-FR)
docs-import-where-new-clash = Une collection nommée { $name } existe déjà. Les deux apparaîtront dans la documentation.
# MT: pending native review (fr-FR)
docs-import-where-per-folder = Une collection par dossier de premier niveau
# MT: pending native review (fr-FR)
docs-import-where-per-folder-desc = { $count ->
    [one] 1 collection : { $names }.
   *[other] { $count } collections : { $names }.
} La page propre d'un dossier devient la première page de sa collection.
# MT: pending native review (fr-FR)
docs-import-where-as-source = Comme dans l'export
# MT: pending native review (fr-FR)
docs-import-where-as-source-desc = { $count ->
    [one] 1 collection, telle qu'elle était dans Nosdesk.
   *[other] { $count } collections, telles qu'elles étaient dans Nosdesk.
}
# MT: pending native review (fr-FR)
docs-import-where-as-source-bookstack-desc = { $count ->
    [one] 1 collection, nommée d'après le livre, le chapitre ou la page.
   *[other] { $count } collections, une par export.
}
# MT: pending native review (fr-FR)
docs-import-where-as-source-confluence-desc = { $count ->
    [one] 1 collection, nommée d'après l'espace.
   *[other] { $count } collections, une par espace.
}
# MT: pending native review (fr-FR)
docs-import-status-label = Statut
# MT: pending native review (fr-FR)
docs-import-status-drafts = Brouillons
# MT: pending native review (fr-FR)
docs-import-status-published = Publiées
# MT: pending native review (fr-FR)
docs-import-status-as-files = Selon les fichiers
# MT: pending native review (fr-FR)
docs-import-status-drafts-help = Seul le personnel peut les voir tant que vous ne les publiez pas.
# MT: pending native review (fr-FR)
docs-import-status-published-help = Toute personne qui voit la collection les voit immédiatement, notes de conversion comprises.
# MT: pending native review (fr-FR)
docs-import-status-as-files-help = Les pages marquées comme brouillons dans les fichiers restent des brouillons ; les autres sont publiées.
# MT: pending native review (fr-FR)
docs-import-status-as-files-notion = Les exports Notion n'indiquent aucun statut, toutes les pages seraient donc des brouillons.
# MT: pending native review (fr-FR)
docs-import-web-label = Images liées depuis le web
# MT: pending native review (fr-FR)
docs-import-web-download = Les télécharger
# MT: pending native review (fr-FR)
docs-import-web-links = Les garder comme liens
# MT: pending native review (fr-FR)
docs-import-web-download-help = { $count ->
    [0] Aucune page ne contient d'image liée depuis le web.
    [one] 1 image est liée depuis le web. Elle est téléchargée dans Nosdesk lors de la vérification, l'étape Vérification indique donc si elle a été récupérée.
   *[other] { $count } images sont liées depuis le web. Elles sont téléchargées dans Nosdesk lors de la vérification, l'étape Vérification indique donc lesquelles ont été récupérées.
}
# MT: pending native review (fr-FR)
docs-import-web-links-help = { $count ->
    [0] Aucune page ne contient d'image liée depuis le web.
   *[other] Les liens conservés ne s'afficheront pas dans Nosdesk : les pages ne peuvent afficher que les images stockées ici. Les images liées apparaîtraient sous forme de texte alternatif.
}
# MT: pending native review (fr-FR)
docs-import-leave-out-label = Exclure les fichiers correspondant à
# MT: pending native review (fr-FR)
docs-import-leave-out-placeholder = p. ex. **/archive/**
# MT: pending native review (fr-FR)
docs-import-leave-out-add = Ajouter
# MT: pending native review (fr-FR)
docs-import-leave-out-remove = Retirer { $pattern }
# MT: pending native review (fr-FR)
docs-import-leave-out-help = Chemins dans l'archive, comparés aux noms de fichiers. Appuyez sur Entrée pour ajouter.
# MT: pending native review (fr-FR)
docs-import-leave-out-matches = { $count ->
    [one] 1 page correspond.
   *[other] { $count } pages correspondent.
}
# MT: pending native review (fr-FR)
docs-import-too-many-typed-patterns = Exclure accepte au plus 100 motifs. Supprimez-en quelques-uns.
# MT: pending native review (fr-FR)
docs-import-pattern-too-long = Un motif dépasse 500 caractères. Raccourcissez-le.
# MT: pending native review (fr-FR)
docs-import-choose-collection = Choisissez la collection de destination.
# MT: pending native review (fr-FR)
docs-import-change-file = Changer de fichier
# MT: pending native review (fr-FR)
docs-import-change-file-title = Abandonner ce fichier ?
# MT: pending native review (fr-FR)
docs-import-change-file-message = Rien n'a été importé. Vos choix sous Destination sont conservés pour le fichier suivant.
# MT: pending native review (fr-FR)
docs-import-change-file-confirm = Abandonner le fichier
# MT: pending native review (fr-FR)
docs-import-tick-one = Cochez au moins une page
# MT: pending native review (fr-FR)
docs-import-check = { $count ->
    [one] Vérifier 1 page
   *[other] Vérifier { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-checking = Vérification des pages
# MT: pending native review (fr-FR)
docs-import-checking-line = Vérification de { $count ->
    [one] 1 page
   *[other] { $count } pages
} : conversion, lecture de { $images ->
    [one] 1 image
   *[other] { $images } images
}, recherche des pages déjà présentes dans Nosdesk. Rien n'est écrit.
# MT: pending native review (fr-FR)
docs-import-checking-line-web = Vérification de { $count ->
    [one] 1 page
   *[other] { $count } pages
} : conversion, lecture de { $images ->
    [one] 1 image
   *[other] { $images } images
}, téléchargement de { $web } depuis le web, recherche des pages déjà présentes dans Nosdesk. Rien n'est écrit.
# MT: pending native review (fr-FR)
docs-import-dest-new = dans une nouvelle collection, { $name }
# MT: pending native review (fr-FR)
docs-import-dest-existing = dans { $name }
# MT: pending native review (fr-FR)
docs-import-dest-existing-under = dans { $name } sous { $under }
# MT: pending native review (fr-FR)
docs-import-dest-many = { $count ->
    [one] dans 1 nouvelle collection
   *[other] dans { $count } nouvelles collections
}
# MT: pending native review (fr-FR)
docs-import-headline-checked = { $count ->
    [one] 1 page vérifiée.
   *[other] { $count } pages vérifiées.
}
# MT: pending native review (fr-FR)
docs-import-headline-imported = { $count ->
    [one] 1 sera importée
   *[other] { $count } seront importées
} { $dest }, { $status ->
    [published] publiées
    [as_files] selon les fichiers
   *[drafts] en brouillon
}{ $copies ->
    [0] {""}
   *[other] {" "}({ $copies } en copie)
}.
# MT: pending native review (fr-FR)
docs-import-headline-nothing = Rien ne serait importé.
# MT: pending native review (fr-FR)
docs-import-headline-skipped = { $count } ignorées : déjà dans Nosdesk.
# MT: pending native review (fr-FR)
docs-import-headline-errors = { $count ->
    [one] 1 n'a pas pu être convertie et est importée vide.
   *[other] { $count } n'ont pas pu être converties et sont importées vides.
}
# MT: pending native review (fr-FR)
docs-import-tile-new = Nouvelles pages
# MT: pending native review (fr-FR)
docs-import-tile-new-copies = { $count } en copie
# MT: pending native review (fr-FR)
docs-import-tile-new-errors = { $count } importées vides
# MT: pending native review (fr-FR)
docs-import-tile-new-sections = { $count ->
    [one] 1 page de section sans contenu
   *[other] { $count } pages de section sans contenu
}
# MT: pending native review (fr-FR)
docs-import-tile-images = Images
# MT: pending native review (fr-FR)
docs-import-tile-images-problems = { $count } avec des problèmes
# MT: pending native review (fr-FR)
docs-import-tile-images-web = { $count } depuis le web
# MT: pending native review (fr-FR)
docs-import-tile-images-left-out = { $count } exclues
# MT: pending native review (fr-FR)
docs-import-tile-links = Liens réécrits
# MT: pending native review (fr-FR)
docs-import-tile-links-kept = { $count } conservés en texte
# MT: pending native review (fr-FR)
docs-import-tile-links-all = Tous les liens sont résolus
# MT: pending native review (fr-FR)
docs-import-tile-skipped = Ignorées
# MT: pending native review (fr-FR)
docs-import-tile-skipped-already = { $count } déjà dans Nosdesk
# MT: pending native review (fr-FR)
docs-import-already-title = { $count ->
    [one] 1 page a déjà été importée
   *[other] { $count } pages ont déjà été importées
}
# MT: pending native review (fr-FR)
docs-import-already-names-more = { $names } et { $count } autres
# MT: pending native review (fr-FR)
docs-import-already-by-source = retrouvées par leur chemin lors d'un import précédent dans la même collection.
# MT: pending native review (fr-FR)
docs-import-already-by-uuid = elles proviennent de l'export de cet espace de travail.
# MT: pending native review (fr-FR)
docs-import-already-by-both = retrouvées lors d'un import précédent, ou elles proviennent de l'export de cet espace de travail.
# MT: pending native review (fr-FR)
docs-import-already-label = Pages déjà dans Nosdesk
# MT: pending native review (fr-FR)
docs-import-already-skip = Les ignorer
# MT: pending native review (fr-FR)
docs-import-already-copy = Les importer en copie
# MT: pending native review (fr-FR)
docs-import-already-skip-help = Les pages dans Nosdesk gardent leur contenu. Rien n'est modifié sur place.
# MT: pending native review (fr-FR)
docs-import-already-copy-help = Une deuxième page portant le même titre est créée à côté de l'existante. Rien n'est modifié sur place.
# MT: pending native review (fr-FR)
docs-import-conversion-title = Ce qui change à la conversion
# MT: pending native review (fr-FR)
docs-import-conversion-clean = Chaque page est convertie telle quelle.
# MT: pending native review (fr-FR)
docs-import-conversion-footer = Rien ne change en silence. Chaque ligne figure dans le rapport de conversion, page par page.
# MT: pending native review (fr-FR)
docs-import-show-pages = Afficher les pages
# MT: pending native review (fr-FR)
docs-import-line-pages = { $count ->
    [one] 1 page
   *[other] { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-line-errors = { $count ->
    [one] 1 page n'a pas pu être convertie. Elle est importée avec un contenu vide.
   *[other] { $count } pages n'ont pas pu être converties. Elles sont importées avec un contenu vide.
}
# MT: pending native review (fr-FR)
docs-import-line-sections = { $count ->
    [one] 1 page de section n'a pas de contenu : { $names }. Elle reçoit un contenu vide que vous pourrez compléter.
   *[other] { $count } pages de section n'ont pas de contenu : { $names }. Elles reçoivent un contenu vide que vous pourrez compléter.
}
# MT: pending native review (fr-FR)
docs-import-line-front-matter = Champs d'en-tête non importés : { $fields }.
# MT: pending native review (fr-FR)
docs-import-line-tags = { $count ->
    [one] 1 page a des étiquettes, qui ne sont pas importées.
   *[other] { $count } pages ont des étiquettes, qui ne sont pas importées.
}
# MT: pending native review (fr-FR)
docs-import-note-tables-hoisted = { $count ->
    [one] 1 tableau dans une liste ou une citation a été déplacé après celle-ci
   *[other] { $count } tableaux dans une liste ou une citation ont été déplacés après celle-ci
}
# MT: pending native review (fr-FR)
docs-import-note-table-rows-padded = { $count ->
    [one] 1 tableau a vu ses lignes égalisées
   *[other] { $count } tableaux ont vu leurs lignes égalisées
}
# MT: pending native review (fr-FR)
docs-import-note-table-cells-flattened = { $count ->
    [one] 1 cellule de tableau contenait ce qu'une cellule ne peut pas contenir, désormais conservé en texte
   *[other] { $count } cellules de tableau contenaient ce qu'une cellule ne peut pas contenir, désormais conservé en texte
}
# MT: pending native review (fr-FR)
docs-import-note-checklists-as-bullets = { $count ->
    [one] 1 liste de tâches est devenue une liste à puces
   *[other] { $count } listes de tâches sont devenues des listes à puces
}
# MT: pending native review (fr-FR)
docs-import-note-strikethrough-removed = { $count ->
    [one] Barré ou surlignage retiré à 1 endroit ; le texte est conservé
   *[other] Barré ou surlignage retiré à { $count } endroits ; le texte est conservé
}
# MT: pending native review (fr-FR)
docs-import-note-callouts-as-quotes = { $count ->
    [one] 1 encadré est devenu une citation
   *[other] { $count } encadrés sont devenus des citations
}
# MT: pending native review (fr-FR)
docs-import-note-formulas-as-code = { $count ->
    [one] 1 formule est devenue du code
   *[other] { $count } formules sont devenues du code
}
# MT: pending native review (fr-FR)
docs-import-note-links-dropped = { $count ->
    [one] 1 lien pointe vers une destination qu'une page ne peut pas lier. Le texte est conservé.
   *[other] { $count } liens pointent vers des destinations qu'une page ne peut pas lier. Le texte est conservé.
}
# MT: pending native review (fr-FR)
docs-import-note-images-dropped = { $count ->
    [one] 1 image a une source qu'une page ne peut pas afficher. Le texte alternatif est conservé.
   *[other] { $count } images ont une source qu'une page ne peut pas afficher. Le texte alternatif est conservé.
}
# MT: pending native review (fr-FR)
docs-import-note-html-removed = { $count ->
    [one] HTML intégré retiré à 1 endroit (scripts, styles, cadres)
   *[other] HTML intégré retiré à { $count } endroits (scripts, styles, cadres)
}
# MT: pending native review (fr-FR)
docs-import-note-html-as-text = { $count ->
    [one] HTML conservé sous forme de texte à 1 endroit
   *[other] HTML conservé sous forme de texte à { $count } endroits
}
# MT: pending native review (fr-FR)
docs-import-note-nesting-flattened = { $count ->
    [one] Imbrication plus profonde que ce que permet l'éditeur aplatie à 1 endroit
   *[other] Imbrication plus profonde que ce que permet l'éditeur aplatie à { $count } endroits
}
# MT: pending native review (fr-FR)
docs-import-note-table-cells-dropped = { $count ->
    [one] 1 ligne de tableau avait plus de cellules que son en-tête ; les cellules en trop ont été supprimées
   *[other] { $count } lignes de tableau avaient plus de cellules que leur en-tête ; les cellules en trop ont été supprimées
}
# MT: pending native review (fr-FR)
docs-import-note-mentions-as-text = { $count ->
    [one] 1 mention est devenue du texte : la personne n'est pas dans cet espace de travail
   *[other] { $count } mentions sont devenues du texte : les personnes ne sont pas dans cet espace de travail
}
# MT: pending native review (fr-FR)
docs-import-note-ticket-links-as-text = { $count ->
    [one] 1 lien de ticket est devenu du texte : le ticket n'est pas dans cet espace de travail
   *[other] { $count } liens de ticket sont devenus du texte : les tickets ne sont pas dans cet espace de travail
}
# MT: pending native review (fr-FR)
docs-import-note-embeds-as-text = { $count ->
    [one] 1 page intégrée est devenue son titre : la page n'est pas dans l'import
   *[other] { $count } pages intégrées sont devenues leurs titres : les pages ne sont pas dans l'import
}
# MT: pending native review (fr-FR)
docs-import-note-links-unresolved = { $count ->
    [one] 1 lien pointe vers une page absente de l'import. Le texte est conservé.
   *[other] { $count } liens pointent vers des pages absentes de l'import. Le texte est conservé.
}
# MT: pending native review (fr-FR)
docs-import-note-links-ambiguous = { $count ->
    [one] 1 lien par nom correspondait à plusieurs pages ; il mène à la plus proche
   *[other] { $count } liens par nom correspondaient à plusieurs pages ; chacun mène à la plus proche
}
# MT: pending native review (fr-FR)
docs-import-note-attachments-left-out = { $count ->
    [one] 1 pièce jointe exclue : les fichiers PDF et Office ne sont pas encore importés. Le lien garde son texte.
   *[other] { $count } pièces jointes exclues : les fichiers PDF et Office ne sont pas encore importés. Les liens gardent leur texte.
}
# MT: pending native review (fr-FR)
docs-import-note-front-matter-ignored = { $count ->
    [one] 1 bloc d'en-tête n'a pas pu être lu et a été exclu
   *[other] { $count } blocs d'en-tête n'ont pas pu être lus et ont été exclus
}
# MT: pending native review (fr-FR)
docs-import-note-title-shortened = { $count ->
    [one] 1 titre dépassait 255 caractères et a été raccourci
   *[other] { $count } titres dépassaient 255 caractères et ont été raccourcis
}
# MT: pending native review (fr-FR)
docs-import-note-not-utf8 = { $count ->
    [one] 1 fichier n'était pas en UTF-8 ; certains caractères peuvent être incorrects
   *[other] { $count } fichiers n'étaient pas en UTF-8 ; certains caractères peuvent être incorrects
}
# MT: pending native review (fr-FR)
docs-import-note-source-syntax-removed = { $count ->
    [one] Syntaxe propre à l'outil source retirée à 1 endroit
   *[other] Syntaxe propre à l'outil source retirée à { $count } endroits
}
# MT: pending native review (fr-FR)
docs-import-note-database-rows-cut = { $count ->
    [one] 1 base de données Notion avait plus de lignes qu'une page n'en affiche ; les 200 premières sont conservées
   *[other] { $count } bases de données Notion avaient plus de lignes qu'une page n'en affiche ; les 200 premières sont conservées
}
# MT: pending native review (fr-FR)
docs-import-note-images-unreadable = { $count ->
    [one] 1 image n'a pas pu être lue. Le texte alternatif est conservé.
   *[other] { $count } images n'ont pas pu être lues. Le texte alternatif est conservé.
}
# MT: pending native review (fr-FR)
docs-import-note-svg-images-refused = { $count ->
    [one] 1 image SVG exclue : un SVG peut contenir des scripts. Le texte alternatif est conservé.
   *[other] { $count } images SVG exclues : un SVG peut contenir des scripts. Le texte alternatif est conservé.
}
# MT: pending native review (fr-FR)
docs-import-note-web-images-not-fetched = { $count ->
    [one] 1 image du web n'a pas pu être téléchargée. Le texte alternatif est conservé.
   *[other] { $count } images du web n'ont pas pu être téléchargées. Le texte alternatif est conservé.
}
# MT: pending native review (fr-FR)
docs-import-note-expands-shown-open = { $count ->
    [one] 1 section repliable est affichée ouverte
   *[other] { $count } sections repliables sont affichées ouvertes
}
# MT: pending native review (fr-FR)
docs-import-note-status-as-text = { $count ->
    [one] 1 étiquette de statut est devenue du texte en gras
   *[other] { $count } étiquettes de statut sont devenues du texte en gras
}
# MT: pending native review (fr-FR)
docs-import-note-jira-as-links = { $count ->
    [one] 1 ticket Jira est devenu un lien
   *[other] { $count } tickets Jira sont devenus des liens
}
# MT: pending native review (fr-FR)
docs-import-note-macros-removed = { $count ->
    [one] 1 macro sans équivalent a été supprimée
   *[other] { $count } macros sans équivalent ont été supprimées
}
# MT: pending native review (fr-FR)
docs-import-note-layout-flattened = { $count ->
    [one] 1 mise en page est devenue son contenu dans l'ordre de lecture
   *[other] { $count } mises en page sont devenues leur contenu dans l'ordre de lecture
}
# MT: pending native review (fr-FR)
docs-import-note-includes-as-links = { $count ->
    [one] 1 page incluse est devenue un lien vers cette page
   *[other] { $count } pages incluses sont devenues des liens vers ces pages
}
# MT: pending native review (fr-FR)
docs-import-note-diagrams-as-images = { $count ->
    [one] 1 diagramme est devenu son image d'aperçu
   *[other] { $count } diagrammes sont devenus leurs images d'aperçu
}
# MT: pending native review (fr-FR)
docs-import-note-diagrams-left-out = { $count ->
    [one] 1 diagramme sans image d'aperçu est devenu son nom
   *[other] { $count } diagrammes sans image d'aperçu sont devenus leurs noms
}
# MT: pending native review (fr-FR)
docs-import-note-emoji-as-text = { $count ->
    [one] 1 émoticône est devenue un emoji ou son nom
   *[other] { $count } émoticônes sont devenues des emoji ou leurs noms
}
# MT: pending native review (fr-FR)
docs-import-image-unreadable = n'a pas pu être lue
# MT: pending native review (fr-FR)
docs-import-image-too-large = dépasse 10 Mo
# MT: pending native review (fr-FR)
docs-import-image-not-an-image = n'est pas une image
# MT: pending native review (fr-FR)
docs-import-image-svg = est un SVG, qui ne peut pas être importé
# MT: pending native review (fr-FR)
docs-import-image-refused-address = a une adresse depuis laquelle on ne peut pas télécharger
# MT: pending native review (fr-FR)
docs-import-image-timed-out = a mis trop de temps à se télécharger
# MT: pending native review (fr-FR)
docs-import-image-fetch-failed = n'a pas pu être téléchargée
# MT: pending native review (fr-FR)
docs-import-image-over-limit = dépasse les 500 images web qu'un import télécharge
# MT: pending native review (fr-FR)
docs-import-list-title = Pages
# MT: pending native review (fr-FR)
docs-import-filter-label = Afficher
# MT: pending native review (fr-FR)
docs-import-filter-all = Toutes { $count }
# MT: pending native review (fr-FR)
docs-import-filter-notes = Avec notes { $count }
# MT: pending native review (fr-FR)
docs-import-filter-skipped = Ignorées { $count }
# MT: pending native review (fr-FR)
docs-import-filter-errors = Erreurs { $count }
# MT: pending native review (fr-FR)
docs-import-chip-sections = Pages de section sans contenu
# MT: pending native review (fr-FR)
docs-import-chip-images = Problèmes d'images
# MT: pending native review (fr-FR)
docs-import-chip-links = Liens conservés en texte
# MT: pending native review (fr-FR)
docs-import-chip-changed = Modifiées depuis la vérification
# MT: pending native review (fr-FR)
docs-import-chip-errors = Pages qui n'ont pas pu être converties
# MT: pending native review (fr-FR)
docs-import-chip-clear = Afficher toutes les pages
# MT: pending native review (fr-FR)
docs-import-list-keys = ↑ ↓ pour se déplacer · Entrée pour prévisualiser
# MT: pending native review (fr-FR)
docs-import-list-loading = Lecture des pages
# MT: pending native review (fr-FR)
docs-import-list-failed = Les pages n'ont pas pu être chargées. Rechargez pour réessayer.
# MT: pending native review (fr-FR)
docs-import-list-empty = Aucune page ne correspond.
# MT: pending native review (fr-FR)
docs-import-list-empty-notes = Aucune note. Chaque page est convertie proprement.
# MT: pending native review (fr-FR)
docs-import-list-empty-skipped = Rien n'est ignoré.
# MT: pending native review (fr-FR)
docs-import-list-empty-errors = Aucune erreur. Chaque page est convertie.
# MT: pending native review (fr-FR)
docs-import-col-page = Page
# MT: pending native review (fr-FR)
docs-import-col-outcome = Résultat
# MT: pending native review (fr-FR)
docs-import-col-notes = Notes
# MT: pending native review (fr-FR)
docs-import-top-level = Niveau supérieur
# MT: pending native review (fr-FR)
docs-import-no-notes = Aucune note
# MT: pending native review (fr-FR)
docs-import-pager = { $from } à { $to } sur { $total }
# MT: pending native review (fr-FR)
docs-import-pager-prev = Précédent
# MT: pending native review (fr-FR)
docs-import-pager-next = Suivant
# MT: pending native review (fr-FR)
docs-import-outcome-new = Nouvelle
# MT: pending native review (fr-FR)
docs-import-outcome-copy = Copie
# MT: pending native review (fr-FR)
docs-import-outcome-skipped = Ignorée
# MT: pending native review (fr-FR)
docs-import-outcome-error = Erreur
# MT: pending native review (fr-FR)
docs-import-outcome-left = Non importée
# MT: pending native review (fr-FR)
docs-import-outcome-trash = Dans la corbeille
# MT: pending native review (fr-FR)
docs-import-outcome-kept = Conservée
# MT: pending native review (fr-FR)
docs-import-row-already-skip = Déjà dans Nosdesk, elle est donc ignorée
# MT: pending native review (fr-FR)
docs-import-row-already-copy = Déjà dans Nosdesk, une copie est donc créée
# MT: pending native review (fr-FR)
docs-import-row-changed = Modifiée depuis la vérification : cette page est désormais dans Nosdesk
# MT: pending native review (fr-FR)
docs-import-row-image-problem = { $name } { $problem }
# MT: pending native review (fr-FR)
docs-import-row-attachment = Pièce jointe exclue : { $name }
# MT: pending native review (fr-FR)
docs-import-row-unresolved = Lien conservé en texte : { $name } n'est pas dans l'import
# MT: pending native review (fr-FR)
docs-import-row-section = Page de section sans contenu
# MT: pending native review (fr-FR)
docs-import-preview-title = Aperçu
# MT: pending native review (fr-FR)
docs-import-preview-select = Sélectionnez une page pour voir son rendu
# MT: pending native review (fr-FR)
docs-import-preview-empty = La page convertie, en lecture seule, dans la vue de l'éditeur.
# MT: pending native review (fr-FR)
docs-import-preview-read-only = Lecture seule · la page telle qu'elle sera écrite · les images s'affichent sous forme de fichier
# MT: pending native review (fr-FR)
docs-import-preview-loading = Conversion de la page
# MT: pending native review (fr-FR)
docs-import-preview-failed = L'aperçu n'a pas pu être chargé. Sélectionnez à nouveau la page.
# MT: pending native review (fr-FR)
docs-import-preview-schema-failed = L'aperçu n'a pas passé la vérification du schéma de l'éditeur. Il s'agit d'un bogue du convertisseur, pas de votre page : { $reason }
# MT: pending native review (fr-FR)
docs-import-preview-error-line = { $count ->
    [one] Cette page est importée avec un contenu vide. L'autre page est importée comme prévu.
   *[other] Cette page est importée avec un contenu vide. Les { $count } autres pages sont importées comme prévu.
}
# MT: pending native review (fr-FR)
docs-import-preview-aria = Aperçu de { $title }
# MT: pending native review (fr-FR)
docs-import-preview-prev = Précédente
# MT: pending native review (fr-FR)
docs-import-preview-next = Suivante
# MT: pending native review (fr-FR)
docs-import-preview-was-callout = Était un encadré
# MT: pending native review (fr-FR)
docs-import-preview-was-checklist = Était une liste de tâches
# MT: pending native review (fr-FR)
docs-import-preview-table-moved = Sorti de la liste
# MT: pending native review (fr-FR)
docs-import-preview-image-web = depuis le web
# MT: pending native review (fr-FR)
docs-import-preview-image-problem = { $problem } · texte alternatif conservé : { $alt }
# MT: pending native review (fr-FR)
docs-import-preview-image-aria = Image : { $name }
# MT: pending native review (fr-FR)
docs-import-preview-image-aria-problem = Image non importée : { $name }
# MT: pending native review (fr-FR)
docs-import-review-back = Retour aux pages
# MT: pending native review (fr-FR)
docs-import-report = Télécharger le rapport de conversion (.csv)
# MT: pending native review (fr-FR)
docs-import-review-skip-reason = { $count ->
    [one] 1 page ne sera pas importée
   *[other] { $count } pages ne seront pas importées
}
# MT: pending native review (fr-FR)
docs-import-review-import = { $count ->
    [one] Importer 1 page
   *[other] Importer { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-review-importing = Import en cours
# MT: pending native review (fr-FR)
docs-import-review-nothing = Rien à importer
# MT: pending native review (fr-FR)
docs-import-confirm-title = { $count ->
    [one] Importer 1 page ?
   *[other] Importer { $count } pages ?
}
# MT: pending native review (fr-FR)
docs-import-confirm-message = { $count ->
    [one] 1 page
   *[other] { $count } pages
} et { $images ->
    [one] 1 image
   *[other] { $images } images
} seront ajoutées { $dest }, { $status ->
    [published] publiées
    [as_files] selon les fichiers
   *[drafts] en brouillon
}.
# MT: pending native review (fr-FR)
docs-import-confirm-skipped = { $count ->
    [one] 1 page déjà dans Nosdesk sera ignorée.
   *[other] { $count } pages déjà dans Nosdesk seront ignorées.
}
# MT: pending native review (fr-FR)
docs-import-confirm-copies = { $count ->
    [one] 1 page déjà dans Nosdesk sera importée en copie.
   *[other] { $count } pages déjà dans Nosdesk seront importées en copie.
}
# MT: pending native review (fr-FR)
docs-import-confirm-errors = { $count ->
    [one] 1 page qui n'a pas pu être convertie sera importée vide.
   *[other] { $count } pages qui n'ont pas pu être converties seront importées vides.
}
# MT: pending native review (fr-FR)
docs-import-confirm-published = Toute personne qui voit la collection les verra immédiatement.
# MT: pending native review (fr-FR)
docs-import-plan-changed = Quelque chose a changé depuis votre vérification. Relisez le nouveau plan ci-dessous ; les chiffres et le bouton Importer sont à jour.
# MT: pending native review (fr-FR)
docs-import-plan-changed-more = { $count ->
    [one] Quelque chose a changé depuis votre vérification : 1 page de plus est déjà dans Nosdesk. Relisez le nouveau plan ci-dessous ; les chiffres et le bouton Importer sont à jour.
   *[other] Quelque chose a changé depuis votre vérification : { $count } pages de plus sont déjà dans Nosdesk. Relisez le nouveau plan ci-dessous ; les chiffres et le bouton Importer sont à jour.
}
# MT: pending native review (fr-FR)
docs-import-importing-title = { $count ->
    [one] Import de 1 page
   *[other] Import de { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-importing-progress = { $written } pages écrites sur { $total }
# MT: pending native review (fr-FR)
docs-import-importing-finishing = Finalisation : liens, intégrations et index de recherche
# MT: pending native review (fr-FR)
docs-import-importing-leave = Vous pouvez quitter cette page. L'import continue et s'affiche ici, ainsi que dans Imports récents, une fois terminé.
# MT: pending native review (fr-FR)
docs-import-done-heading = Import terminé
# MT: pending native review (fr-FR)
docs-import-done-summary = { $count ->
    [one] 1 page importée dans { $where }
   *[other] { $count } pages importées dans { $where }
}, { $status ->
    [published] publiées
    [as_files] selon les fichiers
   *[drafts] en brouillon
}.
# MT: pending native review (fr-FR)
docs-import-done-many = { $count ->
    [one] 1 nouvelle collection
   *[other] { $count } nouvelles collections
}
# MT: pending native review (fr-FR)
docs-import-done-images = { $count ->
    [one] 1 image stockée.
   *[other] { $count } images stockées.
}
# MT: pending native review (fr-FR)
docs-import-done-skipped = { $count ->
    [one] 1 page déjà dans Nosdesk a été ignorée.
   *[other] { $count } pages déjà dans Nosdesk ont été ignorées.
}
# MT: pending native review (fr-FR)
docs-import-done-errors = { $count ->
    [one] 1 page n'a pas pu être convertie et a été importée vide.
   *[other] { $count } pages n'ont pas pu être converties et ont été importées vides.
}
# MT: pending native review (fr-FR)
docs-import-done-drafts = Les pages sont des brouillons : seul le personnel peut les voir. Relisez-en quelques-unes, puis publiez-les toutes ici ou une par une.
# MT: pending native review (fr-FR)
docs-import-done-revision = La première révision de chaque page indique « Importé depuis { $file } ».
# MT: pending native review (fr-FR)
docs-import-done-open = Ouvrir { $name }
# MT: pending native review (fr-FR)
docs-import-done-open-docs = Ouvrir la documentation
# MT: pending native review (fr-FR)
docs-import-done-another = Importer un autre fichier
# MT: pending native review (fr-FR)
docs-import-conversion-done-title = Ce qui a changé à la conversion
# MT: pending native review (fr-FR)
docs-import-conversion-done-footer = Le rapport de conversion liste chaque page avec ses notes.
# MT: pending native review (fr-FR)
docs-import-detail-state = { $count ->
    [one] Importé : 1 page
   *[other] Importé : { $count } pages
} { $status ->
    [published] publiées
    [as_files] selon les fichiers
   *[drafts] en brouillon
}
# MT: pending native review (fr-FR)
docs-import-detail-source = Source
# MT: pending native review (fr-FR)
docs-import-detail-files = { $count ->
    [one] 1 fichier
   *[other] { $count } fichiers
}
# MT: pending native review (fr-FR)
docs-import-detail-into-existing = Dans { $name } (existante)
# MT: pending native review (fr-FR)
docs-import-detail-into-new = Dans { $name } (nouvelle)
# MT: pending native review (fr-FR)
docs-import-detail-into-many = { $count ->
    [one] Dans 1 nouvelle collection
   *[other] Dans { $count } nouvelles collections
}
# MT: pending native review (fr-FR)
docs-import-detail-web-download = Images web téléchargées
# MT: pending native review (fr-FR)
docs-import-detail-web-links = Images web gardées comme liens
# MT: pending native review (fr-FR)
docs-import-detail-dup-skip = Pages déjà dans Nosdesk ignorées
# MT: pending native review (fr-FR)
docs-import-detail-dup-copy = Pages déjà dans Nosdesk importées en copie
# MT: pending native review (fr-FR)
docs-import-detail-left-out = Exclus : { $patterns }
# MT: pending native review (fr-FR)
docs-import-detail-tree-title = Pages écrites par cet import
# MT: pending native review (fr-FR)
docs-import-detail-tree-footer = Les titres ouvrent la page. Les lignes ignorées et non importées correspondent à ce que la vérification a trouvé ; elles n'ont rien écrit.
# MT: pending native review (fr-FR)
docs-import-detail-kept = Les détails sont conservés pendant 30 jours. Les chiffres et les options restent ensuite.
# MT: pending native review (fr-FR)
docs-import-detail-state-removed = { $count ->
    [one] Retiré : 1 page déplacée dans la corbeille le { $date }
   *[other] Retiré : { $count } pages déplacées dans la corbeille le { $date }
}, { $kept } conservées

# Publish all
# MT: pending native review (fr-FR)
docs-import-publish-button = { $count ->
    [one] Publier 1 page
   *[other] Publier les { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-publish-title = { $count ->
    [one] Publier 1 page ?
   *[other] Publier { $count } pages ?
}
# MT: pending native review (fr-FR)
docs-import-publish-message = Toutes les personnes de l'espace de travail qui peuvent voir { $collection } les verront. Les pages que quelqu'un a déjà modifiées ou publiées depuis l'import restent telles quelles.
# MT: pending native review (fr-FR)
docs-import-publish-these-collections = ces collections
# MT: pending native review (fr-FR)
docs-import-publish-confirm = { $count ->
    [one] Publier 1 page
   *[other] Publier { $count } pages
}
# MT: pending native review (fr-FR)
docs-import-published = { $count ->
    [one] 1 page publiée
   *[other] { $count } pages publiées
}
# MT: pending native review (fr-FR)
docs-import-published-left = { $count ->
    [one] 1 laissée telle quelle (modifiée depuis l'import)
   *[other] { $count } laissées telles quelles (modifiées depuis l'import)
}
# MT: pending native review (fr-FR)
docs-import-publish-failed = La publication des pages a échoué et rien n'a été publié.

# Remove imported pages
# MT: pending native review (fr-FR)
docs-import-remove-button = Retirer les pages importées
# MT: pending native review (fr-FR)
docs-import-remove-window = Les déplace dans la corbeille. Uniquement les pages que personne n'a modifiées depuis. Jusqu'au { $date }.
# MT: pending native review (fr-FR)
docs-import-remove-running = Retrait en cours. Cette page se met à jour une fois terminé.
# MT: pending native review (fr-FR)
docs-import-remove-still-running-later = Le retrait prend plus de temps que d'habitude. Revenez sur cette page plus tard pour voir ce qu'il a fait.
# MT: pending native review (fr-FR)
docs-import-remove-load-failed = Impossible de vérifier les pages importées. Réessayez.
# MT: pending native review (fr-FR)
docs-import-remove-failed = Le retrait des pages importées a échoué et rien n'a été déplacé dans la corbeille.
# MT: pending native review (fr-FR)
docs-import-remove-not-committed = Cet import n'a pas été validé, il n'a donc créé aucune page.
# MT: pending native review (fr-FR)
docs-import-remove-already-removed = Les pages créées par cet import ont déjà été déplacées dans la corbeille.
# MT: pending native review (fr-FR)
docs-import-action-busy = Cet import est en cours de modification. Réessayez dans un instant.
# MT: pending native review (fr-FR)
docs-import-remove-nothing-none-created = Cet import n'a créé aucune page, il n'y a donc rien à retirer.
# MT: pending native review (fr-FR)
docs-import-remove-nothing-all-gone = Les pages créées par cet import ont déjà été supprimées ou déplacées dans la corbeille.
# MT: pending native review (fr-FR)
docs-import-remove-nothing-all-changed = Chaque page créée par cet import a été modifiée depuis, aucune ne peut donc être déplacée dans la corbeille.
# MT: pending native review (fr-FR)
docs-import-remove-title = { $count ->
    [one] Déplacer 1 page dans la corbeille ?
   *[other] Déplacer { $count } pages dans la corbeille ?
}
# MT: pending native review (fr-FR)
docs-import-remove-title-none = Rien à déplacer dans la corbeille
# MT: pending native review (fr-FR)
docs-import-remove-confirm = { $count ->
    [one] Déplacer 1 page dans la corbeille
   *[other] Déplacer { $count } pages dans la corbeille
}
# MT: pending native review (fr-FR)
docs-import-remove-untouched = { $created ->
    [one] Sur la page créée par cet import,
   *[other] Sur les { $created } pages créées par cet import,
} { $count ->
    [one] 1 est intacte et va dans la corbeille, où elle peut être restaurée.
   *[other] { $count } sont intactes et vont dans la corbeille, où elles peuvent être restaurées.
}
# MT: pending native review (fr-FR)
docs-import-remove-changed = { $count ->
    [one] 1 a été modifiée depuis et est conservée.
   *[other] { $count } ont été modifiées depuis et sont conservées.
}
# MT: pending native review (fr-FR)
docs-import-remove-gone = { $count ->
    [one] 1 était déjà supprimée ou dans la corbeille.
   *[other] { $count } étaient déjà supprimées ou dans la corbeille.
}
# MT: pending native review (fr-FR)
docs-import-remove-existing-keeps = { $name } conserve ses autres pages.
# MT: pending native review (fr-FR)
docs-import-remove-collection-if-empty = La collection est supprimée si elle se retrouve vide.
# MT: pending native review (fr-FR)
docs-import-remove-collections-if-empty = Les collections qui se retrouvent vides sont supprimées.
# MT: pending native review (fr-FR)
docs-import-remove-once = Cette action n'est possible qu'une fois, jusqu'au { $date }.
# MT: pending native review (fr-FR)
docs-import-remove-which-kept = { $count ->
    [one] Quelle page est conservée ?
   *[other] Quelles sont les { $count } pages conservées ?
}
# MT: pending native review (fr-FR)
docs-import-remove-reason-edited = Modifiée le { $date }
# MT: pending native review (fr-FR)
docs-import-remove-reason-edited-by = Modifiée le { $date } par { $name }
# MT: pending native review (fr-FR)
docs-import-remove-reason-pages-added = { $count ->
    [one] 1 page ajoutée depuis
   *[other] { $count } pages ajoutées depuis
}
# MT: pending native review (fr-FR)
docs-import-remove-reason-moved = Déplacée dans une autre collection
# MT: pending native review (fr-FR)
docs-import-remove-reason-kept-under = { $count ->
    [one] Conservée car 1 page en dessous a été modifiée
   *[other] Conservée car { $count } pages en dessous ont été modifiées
}
# MT: pending native review (fr-FR)
docs-import-remove-result = { $count ->
    [one] 1 page déplacée dans la corbeille.
   *[other] { $count } pages déplacées dans la corbeille.
} { $kept } conservées.
# MT: pending native review (fr-FR)
docs-import-remove-result-restore = Restaurez-les depuis la corbeille comme d'habitude.
# MT: pending native review (fr-FR)
docs-import-remove-result-existing = { $name } a été conservée : elle contient encore ses autres pages.
# MT: pending native review (fr-FR)
docs-import-remove-result-collection-deleted = { $name } a été supprimée car elle s'est retrouvée vide.
# MT: pending native review (fr-FR)
docs-import-remove-result-collection-kept = { $count ->
    [one] { $name } a été conservée : 1 page y reste.
   *[other] { $name } a été conservée : { $count } pages y restent.
}
# MT: pending native review (fr-FR)
docs-import-remove-result-collections-deleted = { $count ->
    [one] 1 collection qui s'est retrouvée vide a été supprimée.
   *[other] { $count } collections qui se sont retrouvées vides ont été supprimées.
}
# MT: pending native review (fr-FR)
docs-import-remove-result-collections-kept = Les collections ont été conservées : elles contiennent encore des pages.

## Import d'espace de travail : un export Nosdesk importé dans cet espace (machine, à relire par un locuteur natif)

route-title-admin-workspace-import = Importer un export Nosdesk
route-title-admin-workspace-import-detail = Import d'espace de travail
admin-data-import-nosdesk-title = Export Nosdesk
admin-data-import-nosdesk-description = Déplacez tout un espace de travail depuis Nosdesk Cloud ou un autre Nosdesk auto-hébergé. Remplit cet espace tant qu'il est vide.
admin-data-import-nosdesk-description-cloud = Déplacez tout un espace de travail depuis un Nosdesk auto-hébergé. Le support Nosdesk se charge des déplacements vers Cloud ; contactez-le pour en organiser un.
admin-data-import-status-support = Support Nosdesk
admin-data-import-nosdesk-owner-only = Déplacez tout un espace de travail depuis un autre Nosdesk. Le propriétaire de l'espace le lance.
admin-data-import-status-owner-only = Propriétaire uniquement
workspace-import-title = Importer un export Nosdesk
workspace-import-subtitle = Remplissez { $workspace } avec un espace de travail exporté depuis Nosdesk Cloud ou un autre Nosdesk.
workspace-import-cloud-elsewhere = Le déplacement d'un espace de travail vers Nosdesk Cloud est effectué par le support Nosdesk. Contactez-le pour l'organiser, et conservez votre fichier d'export.
workspace-import-owner-only = Seul le propriétaire de l'espace de travail peut importer un export Nosdesk.
workspace-import-step-archive = Archive
workspace-import-step-preview = Aperçu
workspace-import-step-import = Import
workspace-import-nothing-changes = Rien ne change dans cet espace tant que vous n'avez pas cliqué sur Importer à l'étape Aperçu.
workspace-import-resume-failed = Impossible d'ouvrir cet import. Recommencez à partir du fichier d'export.
workspace-import-upload-failed = L'envoi n'a pas abouti. Vérifiez la connexion et choisissez de nouveau le fichier.
workspace-import-check-request-failed = La vérification n'a pas pu démarrer. Réessayez.
workspace-import-confirm-failed = L'import n'a pas pu démarrer. Réessayez.
workspace-import-retry-failed = Impossible de relancer les fichiers. Réessayez.

workspace-import-archive-heading = Archive
workspace-import-archive-unnamed = Export sans nom
workspace-import-archive-sealed = mot de passe
workspace-import-uploading = { $size } · envoi, { $pct } %
workspace-import-choose-another = Choisir un autre fichier
workspace-import-drop-idle = Choisir le fichier d'export
workspace-import-drop-hint = Une archive .nosdesk issue d'Exporter les données de l'espace. Jusqu'à { $max }.
workspace-import-password-label = Mot de passe de l'archive
workspace-import-password-placeholder = Seulement s'il a été défini à l'export
workspace-import-password-hint = Laissez vide pour une archive exportée sans mot de passe.
workspace-import-checks-heading = Vérifications
workspace-import-checks-before = avant toute écriture
workspace-import-checks-again = Les mêmes vérifications sont refaites pendant l'import, donc un changement entre-temps est détecté.
workspace-import-found-files =
    { $count ->
        [one] 1 fichier
       *[other] { $count } fichiers
    }
workspace-import-found-rows = { $what } : { $count }
workspace-import-check-not-empty-settings = Les réglages modifiés, comme les états du flux de travail, ne comptent pas ; l'import les remplace.
workspace-import-fix-check = Vérifier
workspace-import-fix-check-again = Vérifier à nouveau
workspace-import-fix-new-ids = Vérifier à nouveau avec de nouveaux identifiants
workspace-import-fix-follow = Le suivre
workspace-import-fix-not-empty = Supprimez ces éléments puis revenez, ou lancez l'import sur une installation neuve.
workspace-import-archive-next-note = L'aperçu montre tout ce que l'archive ajouterait avant toute écriture.
workspace-import-archive-wait-note = L'aperçu est prêt une fois l'archive vérifiée.
workspace-import-continue-to-preview = Continuer vers l'aperçu

workspace-import-check-untouched = { $workspace } est encore vide
workspace-import-check-untouched-detail = Seule sa configuration de départ, que l'import remplace.
workspace-import-check-untouched-pending = { $workspace } est encore vide
workspace-import-check-untouched-pending-detail = Vérifié une fois le fichier reçu.
workspace-import-check-size-ok = { $size }, sous la limite de { $max }
workspace-import-check-size-pending = Moins de { $max }
workspace-import-check-version-ok = Créé par Nosdesk { $export } ; ce serveur exécute { $server }
workspace-import-check-version-ok-detail = { $slug }, exporté le { $date } depuis { $origin }.
workspace-import-check-reading = Lecture de l'archive
workspace-import-check-reading-detail = Vérification de sa version et de son contenu.
workspace-import-check-version-pending = Même version que ce serveur ({ $server })
workspace-import-check-version-pending-detail = Vérifié une fois le fichier reçu.
workspace-import-check-not-empty = { $workspace } contient déjà des données
workspace-import-check-not-empty-detail = Un import remplit un espace de travail encore vide. Celui-ci contient :
workspace-import-check-in-progress = Un import est déjà en cours
workspace-import-check-in-progress-detail = Un seul import à la fois. Suivez-le pour le terminer ou le réinitialiser.
workspace-import-check-no-workspace = Cet espace de travail n'est pas disponible
workspace-import-check-no-workspace-detail = Il a peut-être été archivé. Rechargez la page.
workspace-import-check-too-large = Ce fichier fait { $size } ; ce serveur accepte jusqu'à { $max }
workspace-import-check-too-large-detail = Exportez de nouveau avec moins de pièces jointes, ou demandez à l'administrateur de ce serveur d'augmenter NOSDESK_MAX_IMPORT_BYTES ou d'importer le fichier sur le serveur avec nosdesk-cli workspace import FILE --into WORKSPACE, sans limite de taille.
workspace-import-check-format-too-old = Créé par Nosdesk { $export } dans un ancien format
workspace-import-check-format-too-old-detail = Cette archive ne contient aucune adresse e-mail, donc personne ne pourrait se connecter. Mettez ce Nosdesk à jour vers { $server } et exportez de nouveau.
workspace-import-check-version = Créé par Nosdesk { $export } ; ce serveur exécute { $server }
workspace-import-check-earlier-detail = Une archive ne s'importe que dans la même version. Mettez le Nosdesk d'origine à jour vers { $server } et exportez de nouveau, ou importez-la sur un serveur qui exécute { $export }.
workspace-import-check-newer-detail = Mettez ce serveur à jour vers Nosdesk { $export }, puis importez. L'archive reste valable.
workspace-import-check-unknown-version = Créé par un Nosdesk que ce serveur ne reconnaît pas
workspace-import-check-unknown-version-detail = L'archive (Nosdesk { $export }) a une structure de base de données que ce serveur ne connaît pas, comme celle d'une version de développement. Exportez de nouveau depuis un serveur qui exécute Nosdesk { $server }.
workspace-import-check-sealed = Cette archive a un mot de passe
workspace-import-check-sealed-detail = Saisissez le mot de passe utilisé à l'export pour la vérifier.
workspace-import-check-password-wrong = Le mot de passe n'ouvre pas cette archive
workspace-import-check-password-wrong-detail = C'est le mot de passe saisi lors de l'export. Réessayez.
workspace-import-check-unreadable = Ce fichier n'est pas un export d'espace de travail Nosdesk
workspace-import-check-unreadable-detail = Ou il est endommagé. Choisissez le fichier .nosdesk issu d'Exporter les données de l'espace.
workspace-import-check-archive-missing = L'archive envoyée n'est plus disponible
workspace-import-check-archive-missing-detail = Choisissez de nouveau le fichier d'export.
workspace-import-check-stopped = La vérification s'est arrêtée avant la fin
workspace-import-check-stopped-detail = Rien n'a été écrit. Vérifiez de nouveau l'archive.
workspace-import-check-import-stopped = L'import s'est arrêté avant la fin
workspace-import-check-import-stopped-detail = Rien n'a été importé.
workspace-import-check-failed = Impossible de vérifier l'archive par rapport à cet espace
workspace-import-check-failed-detail = Rien n'a été écrit. Vérifiez de nouveau ; en cas de nouvel échec, le journal du serveur en donne la raison.
workspace-import-check-collision = Cette archive recoupe des données déjà présentes sur ce serveur
workspace-import-check-collision-ids-detail = { $rows } lignes de { $table } ont des identifiants que ce serveur possède déjà, comme une copie d'un espace encore présent sur ce serveur. Vérifiez de nouveau avec de nouveaux identifiants pour l'importer comme copie.
workspace-import-check-collision-detail = { $rows } lignes de { $table } ont des valeurs que ce serveur possède déjà. Importez-la sur une installation neuve.
workspace-import-check-plan = Cette archive ne peut pas être importée telle quelle
workspace-import-check-plan-detail = L'export n'est pas cohérent. Exportez de nouveau l'espace ; si le problème revient, envoyez le message ci-dessous au support.
workspace-import-check-refused = Cette archive ne peut pas être importée
workspace-import-check-refused-detail = Le serveur a donné cette raison :

workspace-import-preview-source = { $name }, exporté le { $date } depuis { $origin }
workspace-import-preview-source-no-origin = { $name }, exporté le { $date }
workspace-import-preview-lead =
    L'importer remplit { $workspace } avec tout ce qui suit, remplace la configuration de départ de cet espace et apporte { $people ->
        [one] 1 personne
       *[other] { $people } personnes
    } par adresse e-mail. Les identifiants ne sont jamais transférés ; vous les saisissez de nouveau ensuite à partir d'une liste.
workspace-import-preview-made-by = Créé par Nosdesk { $version } · { $size }
workspace-import-tile-tickets = Tickets
workspace-import-tile-pages = Pages
workspace-import-tile-assets = Équipements
workspace-import-tile-people = Personnes
workspace-import-tile-files = Fichiers
workspace-import-tile-people-sub = { $staff } membres de l'équipe · { $requesters } demandeurs
workspace-import-tile-files-all = tous restaurés
workspace-import-tile-files-missing = { $count } à relancer
workspace-import-tile-people-merged = vous inclus
workspace-import-tile-files-skipped = { $count } laissés de côté
workspace-import-files-skipped =
    { $count ->
        [one] 1 fichier a été laissé de côté : l'archive ne le contenait pas, ou ce serveur n'accepte pas son type. Le rapport l'indique.
       *[other] { $count } fichiers ont été laissés de côté : l'archive ne les contenait pas, ou ce serveur n'accepte pas leur type. Le rapport les indique.
    }
workspace-import-done-unsent-mail =
    { $count ->
        [one] 1 e-mail qui n'avait pas encore été envoyé est resté sur place, pour que rien ne parte deux fois.
       *[other] { $count } e-mails qui n'avaient pas encore été envoyés sont restés sur place, pour que rien ne parte deux fois.
    }
workspace-import-jump-label = Sections
workspace-import-jump-across = Ce qui est transféré
workspace-import-jump-people = Personnes
workspace-import-jump-signin = Connexion
workspace-import-jump-replaces = Remplacé ici
workspace-import-jump-off = Arrive désactivé
workspace-import-jump-not = Non transféré
workspace-import-jump-attention = À vérifier

workspace-import-across-heading = Ce qui est transféré
workspace-import-area-tickets = Tickets
workspace-import-area-tickets-note = Les numéros de ticket restent les mêmes : le n° 1042 reste le n° 1042.
workspace-import-area-docs = Documentation
workspace-import-area-docs-note = Les liens et mentions dans les pages pointent vers les pages importées. La collection de bienvenue d'ici est remplacée.
workspace-import-area-assets = Équipements
workspace-import-area-projects = Projets
workspace-import-area-people = Personnes
workspace-import-area-people-note = La façon dont chaque personne est transférée figure sous Personnes, plus bas.
workspace-import-area-config = Configuration
workspace-import-area-integrations = Intégrations
workspace-import-area-integrations-note = Leurs réglages sont transférés, pas leurs identifiants. Voir Arrive désactivé.
workspace-import-integration-smtp = les réglages d'envoi d'e-mails
workspace-import-integration-sso = un fournisseur de connexion
workspace-import-integration-ldap = les réglages de synchronisation d'annuaire
workspace-import-integration-widget = le widget d'aide
workspace-import-n-areas =
    { $count ->
        [one] 1 domaine
       *[other] { $count } domaines
    }
workspace-import-n-items =
    { $count ->
        [one] 1 élément
       *[other] { $count } éléments
    }
workspace-import-n-integrations =
    { $count ->
        [one] 1 intégration
       *[other] { $count } intégrations
    }
workspace-import-n-tickets =
    { $count ->
        [one] 1 ticket
       *[other] { $count } tickets
    }
workspace-import-n-comments =
    { $count ->
        [one] 1 commentaire
       *[other] { $count } commentaires
    }
workspace-import-n-attachments =
    { $count ->
        [one] 1 pièce jointe
       *[other] { $count } pièces jointes
    }
workspace-import-n-merges =
    { $count ->
        [one] 1 fusion
       *[other] { $count } fusions
    }
workspace-import-n-pages =
    { $count ->
        [one] 1 page
       *[other] { $count } pages
    }
workspace-import-n-collections =
    { $count ->
        [one] 1 collection
       *[other] { $count } collections
    }
workspace-import-n-revisions =
    { $count ->
        [one] 1 révision
       *[other] { $count } révisions
    }
workspace-import-n-assets =
    { $count ->
        [one] 1 équipement
       *[other] { $count } équipements
    }
workspace-import-n-loans =
    { $count ->
        [one] 1 prêt
       *[other] { $count } prêts
    }
workspace-import-n-disposals =
    { $count ->
        [one] 1 mise au rebut
       *[other] { $count } mises au rebut
    }
workspace-import-n-asset-kinds =
    { $count ->
        [one] 1 type d'équipement
       *[other] { $count } types d'équipement
    }
workspace-import-n-asset-photos =
    { $count ->
        [one] 1 photo ou fichier d'équipement
       *[other] { $count } photos et fichiers d'équipement
    }
workspace-import-n-projects =
    { $count ->
        [one] 1 projet
       *[other] { $count } projets
    }
workspace-import-n-cycles =
    { $count ->
        [one] 1 cycle
       *[other] { $count } cycles
    }
workspace-import-n-groups =
    { $count ->
        [one] 1 groupe
       *[other] { $count } groupes
    }
workspace-import-n-staff =
    { $count ->
        [one] 1 membre de l'équipe
       *[other] { $count } membres de l'équipe
    }
workspace-import-n-requesters =
    { $count ->
        [one] 1 demandeur
       *[other] { $count } demandeurs
    }
workspace-import-n-workflow-states =
    { $count ->
        [one] 1 état de flux de travail
       *[other] { $count } états de flux de travail
    }
workspace-import-n-categories =
    { $count ->
        [one] 1 catégorie
       *[other] { $count } catégories
    }
workspace-import-n-sla =
    { $count ->
        [one] 1 politique SLA
       *[other] { $count } politiques SLA
    }
workspace-import-n-calendars =
    { $count ->
        [one] 1 calendrier de travail
       *[other] { $count } calendriers de travail
    }
workspace-import-n-views =
    { $count ->
        [one] 1 vue enregistrée
       *[other] { $count } vues enregistrées
    }
workspace-import-n-rules =
    { $count ->
        [one] 1 règle
       *[other] { $count } règles
    }
workspace-import-n-replies =
    { $count ->
        [one] 1 réponse enregistrée
       *[other] { $count } réponses enregistrées
    }
workspace-import-n-webhooks =
    { $count ->
        [one] 1 webhook
       *[other] { $count } webhooks
    }
workspace-import-n-channels =
    { $count ->
        [one] 1 canal e-mail
       *[other] { $count } canaux e-mail
    }
workspace-import-n-plugins =
    { $count ->
        [one] 1 plugin
       *[other] { $count } plugins
    }

workspace-import-people-heading = Personnes
workspace-import-people-by-email = { $count } par e-mail
workspace-import-group-merged =
    { $count ->
        [one] fusionne avec vous
       *[other] fusionnent avec vous
    }
workspace-import-group-staff-created =
    { $count ->
        [one] membre de l'équipe reçoit un nouveau compte
       *[other] membres de l'équipe reçoivent un nouveau compte
    }
workspace-import-group-staff-mapped =
    { $count ->
        [one] membre de l'équipe correspond à un compte existant
       *[other] membres de l'équipe correspondent à des comptes existants
    }
workspace-import-group-staff-no-email =
    { $count ->
        [one] membre de l'équipe sans e-mail
       *[other] membres de l'équipe sans e-mail
    }
workspace-import-group-requesters-created =
    { $count ->
        [one] demandeur reçoit un nouveau compte
       *[other] demandeurs reçoivent un nouveau compte
    }
workspace-import-group-requesters-mapped =
    { $count ->
        [one] demandeur correspond à un compte existant
       *[other] demandeurs correspondent à des comptes existants
    }
workspace-import-group-placeholders = par nom uniquement
workspace-import-people-note = Chacun est rapproché par adresse e-mail. Aucun compte existant ici n'est modifié ; l'historique de l'archive pointe simplement vers lui. Les propriétaires de l'archive autres que vous arrivent comme administrateurs ; nommez ensuite un propriétaire si vous le souhaitez.
workspace-import-filter-staff = Équipe { $count }
workspace-import-filter-attention = À vérifier { $count }
workspace-import-filter-requesters = Demandeurs { $count }
workspace-import-person-you = vous
workspace-import-person-no-email = pas d'e-mail
workspace-import-person-removed = retiré
workspace-import-person-unnamed = Sans nom
workspace-import-people-none = Personne ici.
workspace-import-outcome-merged = Fusionne avec votre compte
workspace-import-outcome-mapped = Correspond au compte qui détient cet e-mail
workspace-import-outcome-created = Nouveau compte en tant que { $role }
workspace-import-outcome-created-was-owner = Nouveau compte en tant que { $role } (était propriétaire)
workspace-import-outcome-created-no-email = Nouveau compte en tant que { $role }, sans e-mail
workspace-import-outcome-created-removed = Nouveau compte, non membre (avait été retiré)
workspace-import-outcome-created-no-member = Nouveau compte, non membre
workspace-import-outcome-placeholder = Par nom uniquement
workspace-import-requesters-line = Demandeurs : { $created } nouveaux comptes, { $mapped } correspondent à des comptes déjà présents.

workspace-import-signin-heading = Comment les personnes se connectent ensuite
workspace-import-signin-you = Vous
workspace-import-signin-you-detail = Continuez à vous connecter comme maintenant. Si l'archive contient votre adresse e-mail, l'historique lié à cette adresse devient le vôtre immédiatement.
workspace-import-signin-staff = Équipe
workspace-import-signin-staff-detail = Reçoit des comptes ici sans mot de passe. Envoyez-leur des invitations depuis la dernière étape ; chacun définit un mot de passe depuis l'invitation. Les invitations passent par l'envoi d'e-mails de ce serveur, pas par les réglages e-mail de l'archive, qui arrivent désactivés. « Mot de passe oublié » fonctionne aussi, et nosdesk-cli admin reset-password sert de solution de repli si l'e-mail n'est pas configuré.
workspace-import-signin-requesters = Demandeurs
workspace-import-signin-requesters-detail = Se connectent au portail par lien e-mail ou réinitialisation du mot de passe, selon ce que ce serveur permet. Leurs adresses arrivent non vérifiées.
workspace-import-signin-secrets = Mots de passe, clés d'accès et double authentification
workspace-import-signin-secrets-detail = Ne sont pas transférés. Chacun configure de nouveau la double authentification.
workspace-import-signin-sso-off = Le fournisseur de connexion arrive désactivé jusqu'à ce que vous saisissiez de nouveau son secret et le dirigiez vers ce serveur.

workspace-import-replaces-heading = Ce que cet espace de travail abandonne
workspace-import-replaces-config = Configuration
workspace-import-replaces-config-detail = Les états du flux de travail, catégories, politiques SLA, calendrier de travail, image de marque, notifications par défaut, champs des personnes et la documentation de l'archive remplacent ceux de départ de cet espace.
workspace-import-replaces-config-note = Tout ce que vous avez modifié pendant la configuration est aussi remplacé.
workspace-import-replaces-name = Nom
workspace-import-replaces-name-detail = Cet espace garde le nom { $workspace }. L'archive provient de { $archive } ; vous pourrez le renommer ensuite.
workspace-import-replaces-members = Membres
workspace-import-replaces-members-detail = Votre adhésion et votre rôle restent inchangés.

workspace-import-off-heading = Arrive désactivé
workspace-import-off-smtp = Envoi d'e-mails
workspace-import-off-smtp-detail = Les réglages e-mail arrivent sans leurs identifiants.
workspace-import-off-smtp-hint = Saisissez-les de nouveau, puis activez l'envoi.
workspace-import-off-sso = Fournisseur de connexion
workspace-import-off-sso-detail = Arrive sans son secret client.
workspace-import-off-sso-hint = Saisissez-le de nouveau, dirigez l'adresse de redirection du fournisseur vers ce serveur, puis activez-le.
workspace-import-off-ldap = Synchronisation d'annuaire
workspace-import-off-ldap-detail = Arrive sans son mot de passe de liaison.
workspace-import-off-ldap-hint = Saisissez-le de nouveau, puis activez la synchronisation.
workspace-import-off-webhooks =
    { $count ->
        [one] 1 webhook
       *[other] { $count } webhooks
    }
workspace-import-off-webhooks-detail = Chacun reçoit un nouveau secret de signature.
workspace-import-off-webhooks-hint = Communiquez le nouveau secret aux destinataires, puis activez-les.
workspace-import-off-channels =
    { $count ->
        [one] 1 canal e-mail
       *[other] { $count } canaux e-mail
    }
workspace-import-off-channels-detail = Arrivent sans leurs mots de passe.
workspace-import-off-channels-hint = Saisissez-les de nouveau, puis activez les canaux.
workspace-import-off-plugins =
    { $count ->
        [one] 1 plugin
       *[other] { $count } plugins
    }
workspace-import-off-plugins-detail = Leurs réglages sont transférés, pas leurs valeurs secrètes.
workspace-import-off-plugins-hint = Saisissez de nouveau les secrets, puis activez chaque plugin.
workspace-import-off-widget = Widget d'aide
workspace-import-off-widget-detail = Arrive désactivé.
workspace-import-off-widget-hint = Réactivez-le depuis ses réglages.
workspace-import-off-none = Rien n'arrive désactivé.
workspace-import-off-rule = La règle : tout ce qui communique avec l'extérieur arrive désactivé, donc un import n'envoie jamais d'e-mail, ne déclenche aucun webhook et n'accepte aucune requête avant que vous l'ayez examiné.

workspace-import-not-heading = Non transféré
workspace-import-not-tokens = Jetons d'API
workspace-import-not-tokens-detail = Créez-en de nouveaux ici. Tout ce qui appelait l'API avec les anciens a besoin d'un nouveau jeton.
workspace-import-not-devices = Applications mobiles
workspace-import-not-devices-detail = Les téléphones enregistrés pour les notifications se reconnectent à l'adresse de ce serveur.
workspace-import-not-activity = Fils d'activité
workspace-import-not-activity-detail = Le fil d'activité reste sur place. Les commentaires, attributions et statuts sont dans chaque ticket.
workspace-import-not-passwords = Mots de passe et double authentification
workspace-import-not-passwords-detail = Jamais exportés. Voir Comment les personnes se connectent.
workspace-import-not-history = Historique des imports
workspace-import-not-history-detail = Les imports de tableurs et de documentation antérieurs restent sur l'autre Nosdesk.
workspace-import-not-mail = E-mails non envoyés
workspace-import-not-mail-detail =
    { $count ->
        [one] 1 e-mail qui n'avait pas encore été envoyé reste sur place, pour que rien ne parte deux fois.
       *[other] { $count } e-mails qui n'avaient pas encore été envoyés restent sur place, pour que rien ne parte deux fois.
    }

workspace-import-attention-heading = À vérifier
workspace-import-attention-none = Rien à vérifier.
workspace-import-attention-rules =
    { $count ->
        [one] 1 règle fait référence à un élément absent de l'archive. Elle arrive comme brouillon et ne s'exécute pas tant que vous ne l'avez pas corrigée.
       *[other] { $count } règles font référence à un élément absent de l'archive. Elles arrivent comme brouillons et ne s'exécutent pas tant que vous ne les avez pas corrigées.
    }
workspace-import-attention-views =
    { $count ->
        [one] 1 vue enregistrée filtre sur un élément absent de l'archive. Ce filtre est supprimé ; le reste de la vue est conservé.
       *[other] { $count } vues enregistrées filtrent sur un élément absent de l'archive. Ces filtres sont supprimés ; le reste de chaque vue est conservé.
    }
workspace-import-attention-cleared =
    { $count ->
        [one] 1 valeur de { $table } désignait un élément absent de l'archive et est effacée.
       *[other] { $count } valeurs de { $table } désignaient un élément absent de l'archive et sont effacées.
    }
workspace-import-attention-rows =
    { $count ->
        [one] 1 ligne de { $table } dépend d'un élément absent de l'archive et est laissée de côté.
       *[other] { $count } lignes de { $table } dépendent d'un élément absent de l'archive et sont laissées de côté.
    }
workspace-import-attention-mentions =
    { $count ->
        [one] 1 mention d'une personne absente de l'archive devient du texte simple.
       *[other] { $count } mentions de personnes absentes de l'archive deviennent du texte simple.
    }
workspace-import-attention-ticket-links =
    { $count ->
        [one] 1 lien vers un ticket absent de l'archive devient du texte simple.
       *[other] { $count } liens vers des tickets absents de l'archive deviennent du texte simple.
    }
workspace-import-attention-images =
    { $count ->
        [one] 1 image absente de l'archive devient sa description.
       *[other] { $count } images absentes de l'archive deviennent leur description.
    }
workspace-import-attention-embeds =
    { $count ->
        [one] 1 page intégrée absente de l'archive devient son titre.
       *[other] { $count } pages intégrées absentes de l'archive deviennent leur titre.
    }
workspace-import-attention-documents =
    { $count ->
        [one] 1 document n'a pas pu être lu et est chargé tel quel.
       *[other] { $count } documents n'ont pas pu être lus et sont chargés tels quels.
    }
workspace-import-attention-usernames =
    { $count ->
        [one] Le nom d'utilisateur d'1 personne est déjà pris ici. Elle arrive sans nom d'utilisateur.
       *[other] Les noms d'utilisateur de { $count } personnes sont déjà pris ici. Elles arrivent sans nom d'utilisateur.
    }

workspace-import-back-to-archive = Retour à l'archive
workspace-import-preview-reload-note = Chaque fenêtre et application ouverte recharge ses données à la fin de l'import.
workspace-import-import-button = Importer { $name }
workspace-import-confirm-title = Importer { $name } dans { $workspace } ?
workspace-import-confirm-subtitle = L'import s'exécute en arrière-plan ; vous pouvez quitter la page pendant ce temps.
workspace-import-confirm-fills = Remplit cet espace avec { $tickets } tickets, { $pages } pages, { $assets } équipements et { $people } personnes, rapprochés par e-mail.
workspace-import-confirm-replaces = Remplace son flux de travail, ses catégories, ses SLA, son calendrier et son image de marque par ceux de l'archive.
workspace-import-confirm-off = Les intégrations arrivent désactivées. Vous saisissez de nouveau leurs identifiants ensuite à partir d'une liste.
workspace-import-confirm-reload = Chaque fenêtre et application ouverte recharge ses données à la fin.
workspace-import-confirm-reset = La réinitialisation ramène ensuite l'espace à son état vide, mais supprime tout, y compris ce qui a été ajouté depuis. Il n'y a pas d'annulation partielle.
workspace-import-confirm-password-hint = L'import relit l'archive, il a donc de nouveau besoin du mot de passe.
workspace-import-type-to-confirm = Saisissez { $workspace } pour confirmer

workspace-import-progress-heading = Import de { $name }
workspace-import-progress-started = commencé à { $time }
workspace-import-stage-check = Vérification de l'archive et de cet espace
workspace-import-stage-check-detail = Les mêmes vérifications qu'avant, sous verrou.
workspace-import-stage-rows = Chargement de l'archive dans la base de données
workspace-import-stage-rows-detail = Les tickets, pages, équipements, personnes et réglages entrent en une seule transaction, donc un échec à ce stade laisse l'espace tel qu'il était.
workspace-import-stage-files = Restauration des fichiers
workspace-import-stage-files-detail =
    { $count ->
        [one] 1 fichier, après la base de données. S'il n'est pas restauré, Relancer les fichiers reprend à partir de là.
       *[other] { $count } fichiers, après la base de données. Si certains ne sont pas restaurés, Relancer les fichiers reprend là où elle s'est arrêtée.
    }
workspace-import-stage-finish = Finalisation
workspace-import-stage-finish-detail = La recherche se reconstruit en arrière-plan, et chaque fenêtre et application ouverte recharge ses données.
workspace-import-progress-leave = Vous pouvez quitter cette page ; l'import continue et Imports récents l'affiche.
workspace-import-importing = Import en cours

workspace-import-seconds = { $s } s
workspace-import-minutes = { $m } min { $s } s
workspace-import-done-title = Import terminé
workspace-import-done-detail = { $name } est dans { $workspace } : { $tickets } tickets, { $pages } pages, { $assets } équipements et { $people } personnes.
workspace-import-done-took = Terminé { $time }, en { $duration }.
workspace-import-done-reloaded = Chaque fenêtre et application ouverte a rechargé ses données. La recherche se reconstruit en arrière-plan.
workspace-import-partial-title =
    { $count ->
        [one] Importé, avec 1 fichier encore à restaurer
       *[other] Importé, avec { $count } fichiers encore à restaurer
    }
workspace-import-partial-detail = { $name } est dans { $workspace }. { $restored } fichiers sur { $total } ont été restaurés. Tant qu'une relance n'a pas restauré les autres, leurs tickets et pages les affichent comme manquants.
workspace-import-retry-files = Relancer les fichiers
workspace-import-retry-unavailable = L'archive n'est plus conservée, les fichiers ne peuvent donc pas être relancés.
workspace-import-failed-title = L'import a échoué
workspace-import-failed-detail = Rien n'a été importé ; l'espace est tel qu'il était. Abandonnez cet import et recommencez à partir du fichier d'export.
workspace-import-open-workspace = Ouvrir { $workspace }
workspace-import-report = Rapport
workspace-import-report-title = Rapport d'import
workspace-import-report-subtitle = Tout ce que l'import a fait et n'a pas pu faire, en JSON.
workspace-import-report-download = Télécharger le JSON
workspace-import-report-close = Fermer
workspace-import-invites-cli = Sans e-mail, nosdesk-cli admin reset-password définit un mot de passe pour chaque personne.
workspace-import-todo-heading = Étapes suivantes
workspace-import-todo-count = { $done } sur { $total } faites
workspace-import-todo-foot = Les identifiants ne voyagent jamais dans une archive. Chaque étape est un réglage transféré sans son secret, ou un élément qui n'existe que de l'autre côté. Les coches sont conservées dans ce navigateur.
workspace-import-todo-smtp = Saisissez de nouveau les identifiants e-mail, puis activez l'envoi
workspace-import-todo-smtp-detail = L'envoi d'e-mails est arrivé désactivé.
workspace-import-todo-go-email = Réglages e-mail
workspace-import-todo-channels =
    { $count ->
        [one] Saisissez de nouveau le mot de passe du canal e-mail et activez-le
       *[other] Saisissez de nouveau les mots de passe de { $count } canaux e-mail et activez-les
    }
workspace-import-todo-channels-detail = Ils sont arrivés sans leurs mots de passe.
workspace-import-todo-go-channels = Canaux
workspace-import-todo-sso = Saisissez de nouveau le secret client du fournisseur de connexion et mettez à jour son adresse de redirection
workspace-import-todo-sso-detail = Dirigez le fournisseur vers l'adresse de ce serveur, puis activez-le.
workspace-import-todo-go-sso = Fournisseurs de connexion
workspace-import-todo-ldap = Saisissez de nouveau le mot de passe de liaison de l'annuaire
workspace-import-todo-ldap-detail = La synchronisation d'annuaire est arrivée désactivée.
workspace-import-todo-go-ldap = Synchronisation d'annuaire
workspace-import-todo-webhooks =
    { $count ->
        [one] Activez le webhook et communiquez le nouveau secret de signature à son destinataire
       *[other] Activez les { $count } webhooks et communiquez les nouveaux secrets de signature à leurs destinataires
    }
workspace-import-todo-webhooks-detail = Chaque webhook a un nouveau secret. Rien n'a été envoyé pour les tickets importés.
workspace-import-todo-go-webhooks = Webhooks
workspace-import-todo-plugins =
    { $count ->
        [one] Saisissez de nouveau les secrets du plugin et activez-le
       *[other] Saisissez de nouveau les secrets de { $count } plugins et activez-les
    }
workspace-import-todo-plugins-detail = Leurs réglages ont été transférés, pas leurs valeurs secrètes.
workspace-import-todo-go-plugins = Plugins
workspace-import-todo-widget = Activez le widget d'aide
workspace-import-todo-widget-detail = Il est arrivé désactivé.
workspace-import-todo-go-widget = Widget d'aide
workspace-import-todo-rules =
    { $count ->
        [one] Vérifiez la règle arrivée comme brouillon
       *[other] Vérifiez { $count } règles arrivées comme brouillons
    }
workspace-import-todo-rules-detail = Chacune fait référence à un élément absent de l'archive. Les brouillons ne s'exécutent pas.
workspace-import-todo-go-rules = Règles
workspace-import-todo-tokens = Créez de nouveaux jetons d'API
workspace-import-todo-tokens-detail = Les jetons ne sont jamais transférés. Tout ce qui appelait l'API a besoin d'un nouveau jeton.
workspace-import-todo-go-tokens = Jetons d'API

workspace-import-reset-button = Réinitialiser à vide
workspace-import-reset-rule = Supprime tout ce que cet import a apporté et tout ce qui a été ajouté depuis, y compris les comptes qu'il a créés. Disponible jusqu'au { $date } environ.
workspace-import-reset-closed = Un import peut être réinitialisé pendant 30 jours. Ce délai est passé.
workspace-import-reset-failed = La réinitialisation n'a pas eu lieu. Réessayez.
workspace-import-reset-title = Réinitialiser { $workspace } à vide ?
workspace-import-reset-subtitle = Le ramène à son état d'avant l'import du { $date }.
workspace-import-reset-confirm = Réinitialiser l'espace
workspace-import-reset-removes = Supprime tout ce que l'import a apporté : { $tickets } tickets, { $pages } pages, { $assets } équipements, tous les fichiers et les { $people } comptes qu'il a créés.
workspace-import-reset-since = Supprime aussi tout ce qui a été ajouté depuis et efface les réglages saisis ensuite.
workspace-import-reset-keeps = Votre compte et votre adhésion restent, ainsi que les comptes qui existaient avant l'import.
workspace-import-reset-archive = Conservez votre fichier d'export ; un nouvel import part de lui.
workspace-import-reset-final = Cette action est irréversible.
workspace-import-reset-done-title = Réinitialisé à vide
workspace-import-reset-done-detail = { $workspace } est de nouveau vide, comme avant l'import du { $date }. Réinitialisé { $reset }.
workspace-import-reset-discarded = Cet import a été abandonné { $date }, avant que quoi que ce soit ne soit importé.
workspace-import-reset-done-again = L'archive a été supprimée, donc un nouvel import part de votre fichier d'export.
workspace-import-again = Importer de nouveau
workspace-import-discard-button = Abandonner cet import
workspace-import-discard-rule = Rien n'a été importé. L'abandon supprime l'archive conservée.
workspace-import-discard-title = Abandonner cet import ?
workspace-import-discard-detail = Rien n'a été importé. L'archive conservée est supprimée ; gardez votre fichier d'export pour réessayer.
workspace-import-discard-confirm = Abandonner

workspace-import-detail-title = Import d'espace de travail
workspace-import-detail-source = { $name } depuis Nosdesk { $version } sur { $origin }
workspace-import-detail-source-no-origin = { $name } depuis Nosdesk { $version }
workspace-import-detail-pruned = Trente jours sont passés : le rapport garde ses totaux ; les personnes qu'il contenait et la réinitialisation ne sont plus disponibles.
workspace-import-detail-load-failed = Impossible de charger cet import.
workspace-import-type = Espace de travail
workspace-import-state-checking = Vérification
workspace-import-state-importing = Import en cours
workspace-import-state-files = Fichiers à relancer
workspace-import-state-failed = Échec
workspace-import-state-reset = Réinitialisé
workspace-import-recent-reset = Réinitialisé à vide
workspace-import-recent-on-archive = Brouillon à l'étape Archive
workspace-import-recent-on-preview = Brouillon à l'étape Aperçu
workspace-import-recent-importing = Import en cours
workspace-import-recent-failed = Rien n'a été importé
workspace-import-recent-counts = { $tickets } tickets · { $pages } pages · { $people } personnes

settings-export-moves-toggle = Ce qui est transféré et ce qui ne l'est pas
settings-export-moves-heading = Transféré
settings-export-stays-heading = Non transféré
settings-export-moves-tickets = Tickets, commentaires, pièces jointes, fusions, numéros de ticket
settings-export-moves-docs = Pages de documentation et leur historique
settings-export-moves-assets = Équipements, prêts, mises au rebut, projets, cycles
settings-export-moves-people = Les personnes avec leur adresse e-mail principale et leur rôle
settings-export-moves-config = Flux de travail, catégories, SLA, calendrier, image de marque, règles, vues et réponses enregistrées
settings-export-moves-integrations = Réglages des intégrations, sans identifiants
settings-export-stays-passwords = Mots de passe, clés d'accès, double authentification, sessions
settings-export-stays-secrets = Secrets de l'e-mail, du fournisseur de connexion, des webhooks et des plugins
settings-export-stays-tokens = Jetons d'API et enregistrements de notifications mobiles
settings-export-stays-activity = Le fil d'activité et le journal d'audit
settings-export-stays-history = Les exports précédents et les fichiers d'import envoyés
settings-export-version = Créé par Nosdesk { $version }. L'autre Nosdesk doit aussi exécuter { $version } ; l'import le signale sinon.
settings-export-password-self = Un Nosdesk auto-hébergé l'accepte.
onboarding-complete-open = Aller à votre espace de travail
onboarding-complete-import = Importer un espace de travail depuis un autre Nosdesk
# MACHINE TRANSLATION, pending native review
onboarding-complete-import-note = Transfère les tickets, les personnes et les paramètres d'un export vers cet espace de travail. Cela ne fonctionne que tant que l'espace de travail est encore vide.

# Règles : en pause est un état à part (machine, à relire par un locuteur natif).
admin-rules-state-paused = En pause

# Règles : l'inspecteur de conflits (machine, à relire par un locuteur natif).
route-title-admin-rules-conflicts = Conflits entre règles
admin-rules-conflicts-cta = Conflits
admin-rules-conflicts-title = Conflits entre règles
admin-rules-conflicts-help = Les règles qui s'exécutent d'elles-mêmes peuvent se déclencher entre elles quand l'une modifie un champ qu'une autre vérifie. Seules les règles actives et en test à vide sont vérifiées ici. Les règles manuelles, en brouillon et en pause sont exclues.
admin-rules-conflicts-back = Retour aux règles
admin-rules-conflicts-error-load = Impossible de charger les conflits entre règles.
admin-rules-conflicts-none-checked-title = Aucune règle automatique n'est en cours d'exécution
admin-rules-conflicts-none-checked-hint = Les règles qui s'exécutent d'elles-mêmes apparaissent ici une fois actives ou en test à vide.
admin-rules-conflicts-overlaps-title = Règles pouvant en déclencher d'autres
admin-rules-conflicts-overlaps-empty = Aucune règle en cours ne modifie un champ qu'une autre vérifie.
admin-rules-conflicts-overlap-detail = { $writer } modifie : { $fields }, que { $reader } vérifie.
admin-rules-conflicts-co-fires-title = Règles exécutées sur les mêmes tickets
admin-rules-conflicts-co-fires-empty = Aucune paire de règles en cours ne s'est exécutée sur le même ticket pendant cette période.
admin-rules-conflicts-co-fire-detail =
    { $count ->
        [one] Les deux se sont exécutées sur un ticket, la dernière fois { $when }.
       *[other] Les deux se sont exécutées sur { $count } tickets, la dernière fois { $when }.
    }
admin-rules-conflicts-and = et
admin-rules-conflicts-window = { $days } derniers jours
admin-rules-conflicts-field-status = statut
admin-rules-conflicts-field-priority = priorité
admin-rules-conflicts-field-assignee = responsable
admin-rules-conflicts-field-tags = étiquettes
admin-rules-conflicts-field-updated = date de dernière mise à jour
admin-rules-conflicts-field-resolved = date de résolution
admin-rules-conflicts-field-first-response = date de première réponse
admin-rules-conflicts-field-replies = réponses

# Règles : déclencheurs d'événement, conditions, aperçu en direct et tests à vide (machine, à relire par un locuteur natif).
admin-rule-editor-trigger-ticket-created-summary = Quand un ticket est créé.
admin-rule-editor-trigger-ticket-updated-summary = Quand un ticket change, par exemple son statut, sa priorité ou son responsable.
admin-rule-editor-trigger-ticket-replied-summary = Quand quelqu'un publie une réponse publique sur un ticket.
admin-rule-editor-trigger-time-elapsed-summary = Quand un délai donné s'est écoulé sur un ticket, compté sur l'horloge choisie.
admin-rule-editor-trigger-locked = Mettez la règle en pause pour changer son déclencheur.
admin-rule-editor-changed-fields-label = S'exécuter quand ces champs changent
admin-rule-editor-changed-fields-any = Aucun choisi : la règle s'exécute quand un champ vérifié par ses conditions change, ou à chaque modification si elle n'a pas de conditions.
admin-rule-editor-changed-fields-some = La règle ne s'exécute que lorsqu'une mise à jour modifie l'un de ces champs.
admin-rule-editor-reply-kind-label = S'exécuter sur les réponses de
admin-rule-editor-reply-kind-customer = Un demandeur
admin-rule-editor-reply-kind-agent = Un agent
admin-rule-editor-reply-kind-any = N'importe qui
admin-rule-editor-section-conditions = Seulement si
admin-rule-editor-conditions-incomplete = Complétez les conditions signalées ci-dessous, puis enregistrez à nouveau.
admin-rule-editor-state-new-event = Les nouvelles règles commencent en brouillon.
admin-rule-editor-state-draft-event = Brouillon. Elle ne s'exécute pas encore.
admin-rule-editor-state-paused-event = En pause. Elle ne s'exécute pas.
admin-rule-editor-state-live-event = Active. Elle s'exécute sur chaque ticket correspondant.
admin-rule-editor-state-dry-run = Test à vide. Elle vérifie chaque ticket correspondant et consigne ce qu'elle ferait, sans rien modifier.
admin-rule-editor-dry-run-results = Voir ce qu'elle aurait fait
admin-rule-editor-verified-manually = J'ai vérifié cette règle à la main, elle peut donc être activée sans test à vide
admin-rules-dry-run = Lancer un test à vide
admin-rules-toast-dry-run = { $name } est en test à vide.
admin-rule-preview-incomplete = Complétez les conditions pour voir quels tickets récents correspondent.
admin-rule-preview-loading = Vérification des tickets récents
admin-rule-preview-error = Impossible de vérifier les conditions.
admin-rule-preview-no-tickets = Il n'y a pas encore de tickets sur lesquels vérifier les conditions.
admin-rule-preview-none = Aucun des { $scanned } derniers tickets ne correspond. Vérifiez les conditions, sinon la règle risque de ne jamais s'exécuter.
admin-rule-preview-count = Correspond à { $matched } des { $scanned } derniers tickets.
admin-rule-preview-broad = Correspond à { $matched } des { $scanned } derniers tickets. C'est plus de la moitié : vérifiez que les conditions sont aussi précises que voulu.
admin-rule-preview-samples = Par exemple
admin-rule-preview-event-note = Les conditions sur la mise à jour ou la réponse comptent comme remplies ici, car les tickets passés n'ont pas d'événement à vérifier.
admin-rule-conditions-empty = Aucune condition : la règle s'exécute sur chaque ticket pour lequel son déclencheur se produit.
admin-rule-conditions-match = Correspondre à
admin-rule-conditions-mode-all = Toutes ces conditions
admin-rule-conditions-mode-any = L'une de ces conditions
admin-rule-conditions-mode-none = Aucune de ces conditions
admin-rule-conditions-mode-not-all = Pas toutes ces conditions
admin-rule-conditions-add = Ajouter une condition
admin-rule-conditions-add-group = Ajouter un groupe
admin-rule-conditions-remove = Retirer la condition
admin-rule-conditions-remove-group = Retirer le groupe
admin-rule-conditions-field-label = Champ
admin-rule-conditions-op-label = Comparaison
admin-rule-conditions-value-label = Valeur
admin-rule-conditions-minutes-label = Minutes
admin-rule-conditions-value-placeholder = Choisir une valeur
admin-rule-conditions-text-placeholder = Texte
admin-rule-conditions-list-placeholder = Valeurs séparées par des virgules
admin-rule-conditions-pattern-placeholder = Une expression régulière
admin-rule-conditions-person-placeholder = Choisir une personne
admin-rule-conditions-people-placeholder = Ajouter une personne
admin-rule-conditions-person-unknown = Personne inconnue
admin-rule-conditions-person-remove = Retirer la personne
admin-rule-conditions-category-merged = Fusionné
admin-rule-conditions-problem-field = Ce champ ne peut pas être vérifié. Choisissez-en un autre.
admin-rule-conditions-problem-trigger = Ce champ ne s'applique qu'à un autre déclencheur. Choisissez un autre champ ou retirez la condition.
admin-rule-conditions-problem-op = Choisissez comment comparer.
admin-rule-conditions-problem-value = Choisissez ou saisissez une valeur.
admin-rule-conditions-problem-group-empty = Ajoutez une condition à ce groupe, ou retirez-le.
admin-rule-conditions-field-ticket-title = Titre
admin-rule-conditions-field-ticket-workflow-state-id = Statut
admin-rule-conditions-field-ticket-workflow-state-category = Groupe de statuts
admin-rule-conditions-field-ticket-priority = Priorité
admin-rule-conditions-field-ticket-category-id = Catégorie
admin-rule-conditions-field-ticket-tag-ids = Étiquettes
admin-rule-conditions-field-ticket-assignee-uuid = Responsable
admin-rule-conditions-field-ticket-requester-uuid = Demandeur
admin-rule-conditions-field-ticket-requester-email = E-mail du demandeur
admin-rule-conditions-field-ticket-requester-organization = Organisation du demandeur
admin-rule-conditions-field-ticket-created-at = Création
admin-rule-conditions-field-ticket-updated-at = Dernière mise à jour
admin-rule-conditions-field-ticket-first-response-at = Première réponse
admin-rule-conditions-field-ticket-resolved-at = Résolution
admin-rule-conditions-field-ticket-due-date = Échéance
admin-rule-conditions-field-event-changed-fields = Champs modifiés par la mise à jour
admin-rule-conditions-field-reply-kind = Auteur de la réponse
admin-rule-conditions-field-reply-author-role = Rôle de l'auteur de la réponse
admin-rule-conditions-field-clock-minutes-since = Minutes écoulées
admin-rule-conditions-op-eq = est
admin-rule-conditions-op-neq = n'est pas
admin-rule-conditions-op-in = est l'un de
admin-rule-conditions-op-not-in = n'est aucun de
admin-rule-conditions-op-contains = contient
admin-rule-conditions-op-not-contains = ne contient pas
admin-rule-conditions-op-starts-with = commence par
admin-rule-conditions-op-ends-with = se termine par
admin-rule-conditions-op-matches-regex = correspond au motif
admin-rule-conditions-op-is-null = est vide
admin-rule-conditions-op-is-not-null = n'est pas vide
admin-rule-conditions-op-has-any = contient l'un de
admin-rule-conditions-op-has-all = contient tous
admin-rule-conditions-op-timestamp-gt = est après
admin-rule-conditions-op-timestamp-lt = est avant
admin-rule-conditions-op-timestamp-gte = est le ou après
admin-rule-conditions-op-timestamp-lte = est le ou avant
admin-rule-conditions-op-number-gt = est supérieur à
admin-rule-conditions-op-number-lt = est inférieur à
admin-rule-conditions-op-number-gte = est au moins
admin-rule-conditions-op-number-lte = est au plus
admin-rules-activity-row-dry-run = Test à vide sur le ticket #{ $ticket_id }
admin-rules-activity-what-it-would-do = Ce qu'elle aurait fait
admin-rules-activity-filter-all-rules = Toutes les règles
admin-rules-activity-filter-rule = Règle

# Règles : étapes sur les ressources liées au ticket et celles du demandeur (machine, à relire par un locuteur natif).
admin-rule-editor-action-assign-assets-to-requester = Attribuer les ressources liées au demandeur
admin-rule-editor-action-lend-assets = Prêter les ressources liées au demandeur
admin-rule-editor-action-return-requester-assets = Récupérer les ressources du demandeur
admin-rule-editor-assets-assign-hint = Chaque ressource liée au ticket prend le demandeur comme utilisateur, et une ressource pas encore en service est mise en service. Les ressources synchronisées depuis un autre système restent telles quelles.
admin-rule-editor-assets-lend-hint = Chaque ressource liée au ticket est prêtée au demandeur, et le prêt est lié au ticket. Une ressource déjà prêtée à cette personne reste telle quelle.
admin-rule-editor-assets-return-hint = Pour un départ. Chaque prêt en cours du demandeur est rendu, et chaque ressource qu'il utilise retourne en stock sans lui comme utilisateur. Les ressources synchronisées depuis un autre système gardent l'utilisateur que ce système leur donne.
admin-rule-editor-assets-due-label = À rendre après (jours)
admin-rule-editor-assets-due-hint = Laissez vide pour un prêt sans date de retour.
ticket-actions-step-assign-assets = Attribuer les ressources liées au demandeur
ticket-actions-step-lend-assets = Prêter les ressources liées au demandeur
ticket-actions-step-lend-assets-days =
    { $days ->
        [one] Prêter les ressources liées au demandeur pour { $days } jour
       *[other] Prêter les ressources liées au demandeur pour { $days } jours
    }
ticket-actions-step-return-assets = Récupérer les prêts et les ressources du demandeur
admin-rules-activity-did-assets-none = Aucune ressource liée trouvée
admin-rules-activity-did-assign-assets =
    { $count ->
        [0] Ressources liées laissées telles quelles
        [one] Une ressource attribuée au demandeur
       *[other] { $count } ressources attribuées au demandeur
    }
admin-rules-activity-did-lend-assets =
    { $count ->
        [0] Aucun nouveau prêt, car les ressources liées étaient déjà prêtées au demandeur
        [one] Une ressource prêtée au demandeur
       *[other] { $count } ressources prêtées au demandeur
    }
admin-rules-activity-did-return-assets-none = Le demandeur n'avait aucun prêt ni aucune ressource à rendre
admin-rules-activity-did-return-assets =
    Récupéré auprès du demandeur : { $loans ->
        [one] { $loans } prêt
       *[other] { $loans } prêts
    } et { $cleared ->
        [one] { $cleared } ressource
       *[other] { $cleared } ressources
    }
admin-rules-conflicts-field-asset-custody = utilisateurs des ressources
admin-rules-conflicts-field-asset-loan = prêts de ressources

# Règles : les réponses automatiques partent au nom d'un agent choisi, et l'étape de notification envoie un e-mail (machine, à relire par un locuteur natif).
admin-rule-editor-action-notify = Envoyer un e-mail
admin-rule-editor-reply-send-as-label = Envoyer en tant que
admin-rule-editor-reply-send-as-placeholder = Choisissez un agent
admin-rule-editor-reply-send-as-hint = La règle publie sa réponse au nom de cet agent, qui doit pouvoir traiter des tickets ici. Sauf si vous choisissez quelqu'un, c'est l'auteur de la règle.
admin-rule-editor-notify-to = Destinataire
admin-rule-editor-notify-to-requester = Le demandeur
admin-rule-editor-notify-to-person = Une personne
admin-rule-editor-notify-person-placeholder = Choisissez une personne
admin-rule-editor-notify-subject-label = Objet
admin-rule-editor-notify-body-label = Message
admin-rule-editor-notify-hint = Envoyé uniquement par e-mail, avec le numéro du ticket dans l'objet ; rien n'est publié sur le ticket. L'objet et le message acceptent les mêmes variables qu'une réponse.
admin-rule-editor-step-needs-notify-person = Choisissez une personne à qui écrire.
admin-rule-editor-step-needs-notify-subject = Rédigez l'objet de l'e-mail.
admin-rule-editor-step-needs-notify-body = Rédigez l'e-mail.
ticket-actions-step-notify-requester = Envoyer un e-mail au demandeur
ticket-actions-step-notify-person = Envoyer un e-mail à { $name }
ticket-actions-step-notify-person-unknown = Envoyer un e-mail à une personne précise
admin-rules-activity-did-notify-requester = E-mail envoyé au demandeur
admin-rules-activity-did-notify-person = E-mail envoyé à { $name }
admin-rules-activity-did-notify-person-unknown = E-mail envoyé à une personne précise
admin-rules-activity-did-notify-no-requester = Aucun e-mail envoyé, car le ticket n'a pas de demandeur
admin-rules-activity-did-notify-no-email = Aucun e-mail envoyé, car le demandeur n'a pas d'adresse e-mail
admin-rules-activity-held-spam = Retenu, car le ticket est peut-être du spam : { $step }

# Règles : déclencheurs sur un événement de plugin (machine, à relire par un locuteur natif).
admin-rules-trigger-plugin-event = Sur un événement de plugin
admin-rule-editor-trigger-plugin-event-summary = Quand un plugin installé signale un événement concernant un ticket.
admin-rule-editor-plugin-label = Plugin
admin-rule-editor-plugin-placeholder = Choisir un plugin
admin-rule-editor-plugin-event-label = Événement
admin-rule-editor-plugin-event-placeholder = Choisir un événement
admin-rule-editor-plugin-none = Aucun plugin installé ne signale encore d'événements.
admin-rule-editor-plugin-not-running = { $name } (inactif)
admin-rule-editor-plugin-missing = Un plugin qui n'est plus installé
admin-rule-editor-plugin-incomplete = Choisissez un plugin et l'un de ses événements.
admin-rule-editor-plugin-hint = La règle s'exécute sur le ticket nommé par l'événement, quand un agent ou un administrateur utilisait le plugin et que le plugin a accès en lecture aux tickets. Les événements issus de l'utilisation du plugin par des demandeurs n'exécutent aucune règle.

# Canal e-mail : les anciens messages n'arrivent que sur demande, et discrètement (machine, à relire par un locuteur natif).
admin-channels-email-field-backlog-since-label = Importer aussi les e-mails depuis le
admin-channels-email-field-backlog-since-hint = Laissez ce champ vide pour ne recevoir que les e-mails qui arrivent à partir de maintenant. Les e-mails antérieurs à la connexion du canal arrivent discrètement, sans accusé de réception ni règles.

# Import de l'historique des interventions : le travail passé sur les actifs, depuis un tableur (machine, à relire par un locuteur natif).
# MT: pending native review (fr-FR)
csv-import-type-asset-records = Historique des interventions
# MT: pending native review (fr-FR)
import-field-asset_records-asset-tag = Numéro d'inventaire
# MT: pending native review (fr-FR)
import-field-asset_records-serial-number = Numéro de série
# MT: pending native review (fr-FR)
import-field-asset_records-record-type = Type d'intervention
# MT: pending native review (fr-FR)
import-field-asset_records-occurred-on = Date de l'intervention
# MT: pending native review (fr-FR)
import-field-asset_records-completed-on = Terminée le
# MT: pending native review (fr-FR)
import-field-asset_records-outcome = Résultat
# MT: pending native review (fr-FR)
import-field-asset_records-summary = Résumé
# MT: pending native review (fr-FR)
import-field-asset_records-notes = Notes
# MT: pending native review (fr-FR)
import-field-asset_records-vendor = Prestataire
# MT: pending native review (fr-FR)
import-field-asset_records-reference = Référence
# MT: pending native review (fr-FR)
import-field-asset_records-cost = Coût
# MT: pending native review (fr-FR)
import-field-asset_records-currency = Devise
# MT: pending native review (fr-FR)
import-field-asset_records-location = Emplacement à ce moment
# MT: pending native review (fr-FR)
import-field-asset_records-source-ref = Référence source
# MT: pending native review (fr-FR)
import-field-asset_records-performed-by = Réalisée par
# MT: pending native review (fr-FR)
import-field-asset_records-holder = Détenu alors par
# MT: pending native review (fr-FR)
import-field-asset_records-ticket = Ticket
# MT: pending native review (fr-FR)
import-field-asset_records-replacement-asset-tag = Numéro d'inventaire du remplaçant
# MT: pending native review (fr-FR)
import-options-match-tag-then-serial = Numéro d'inventaire, puis numéro de série
# MT: pending native review (fr-FR)
import-options-match-records-asset-tag-help = Chaque ligne retrouve son actif par son numéro d'inventaire. Une ligne dont le numéro est introuvable est ignorée et listée.
# MT: pending native review (fr-FR)
import-options-match-records-serial-number-help = Chaque ligne retrouve son actif par son numéro de série. Une ligne dont le numéro de série est introuvable est ignorée et listée.
# MT: pending native review (fr-FR)
import-options-match-records-tag-then-serial-help = Chaque ligne retrouve son actif par son numéro d'inventaire, ou par son numéro de série quand le numéro d'inventaire est vide ou introuvable.
# MT: pending native review (fr-FR)
import-options-mode-create-update-help-records = Les lignes dont une intervention porte la référence source mettent cette intervention à jour. Les autres en créent une.
# MT: pending native review (fr-FR)
import-options-mode-create-only-help-records = Les lignes dont une intervention porte déjà la référence source sont ignorées. Les autres en créent une.
# MT: pending native review (fr-FR)
import-options-mode-update-only-help-records = Les lignes dont une intervention porte la référence source la mettent à jour. Les autres sont ignorées comme introuvables.
# MT: pending native review (fr-FR)
import-options-blank-completion = Une date de fin vide signifie que l'intervention s'est terminée le jour même
# MT: pending native review (fr-FR)
import-options-blank-completion-same-day-help = L'historique ancien correspond à des interventions terminées. Décochez pour importer les lignes sans date de fin comme encore ouvertes.
# MT: pending native review (fr-FR)
import-options-blank-completion-open-help = Les lignes sans date de fin sont importées comme des interventions ouvertes.
# MT: pending native review (fr-FR)
import-history-options-blank-open = Date de fin vide : ouverte
# MT: pending native review (fr-FR)
import-map-summary-match-asset_records = { $key ->
    [serial_number] Actifs retrouvés par numéro de série
    [tag_then_serial] Actifs retrouvés par numéro d'inventaire, puis numéro de série
   *[other] Actifs retrouvés par numéro d'inventaire
   }
# MT: pending native review (fr-FR)
import-map-create-heading-asset_records = Les nouvelles interventions ont besoin de { $fields }
# MT: pending native review (fr-FR)
import-map-create-asset_records = Rien ne { $count ->
    [one] le fournit
   *[other] les fournit
   }, donc les lignes qui mettent à jour une intervention par sa référence source sont importées, et les lignes pour de nouvelles interventions seront signalées à la vérification.
# MT: pending native review (fr-FR)
import-map-detect-asset_records = Ce fichier contient les colonnes { $headers }. Vous importez un historique des interventions ?
# MT: pending native review (fr-FR)
import-map-switch-asset_records = Passer à l'historique des interventions
# MT: pending native review (fr-FR)
import-map-switch-asset_records-help = Les colonnes sont associées de nouveau pour l'historique des interventions.
# MT: pending native review (fr-FR)
import-template-record-type-label = Type d'intervention
# MT: pending native review (fr-FR)
import-template-record-type-none = Colonnes communes uniquement
# MT: pending native review (fr-FR)
import-template-record-type-help = Choisissez un type d'intervention pour ajouter ses propres champs, avec ses résultats dans la liste Résultat.
# MT: pending native review (fr-FR)
import-review-notice-likely-duplicate = { $count ->
    [one] 1 ligne semble déjà enregistrée : une intervention sur le même actif, du même type et le même jour a la même référence, le même coût ou le même résumé. Elle est ignorée.
   *[other] { $count } lignes semblent déjà enregistrées : une intervention sur le même actif, du même type et le même jour a la même référence, le même coût ou le même résumé. Elles sont ignorées.
   }
# MT: pending native review (fr-FR)
import-review-notice-unmatched-assets = { $count ->
    [one] 1 ligne concerne un actif qui n'est pas encore dans Nosdesk.
   *[other] { $count } lignes concernent des actifs qui ne sont pas encore dans Nosdesk.
   } L'historique ne crée jamais d'actifs : importez-les d'abord, puis ce fichier de nouveau.
# MT: pending native review (fr-FR)
import-review-import-assets-first = Importer d'abord les actifs
# MT: pending native review (fr-FR)
import-review-notice-before-purchase = { $count ->
    [one] 1 intervention est datée d'avant la date d'achat de son actif.
   *[other] { $count } interventions sont datées d'avant la date d'achat de leur actif.
   }
# MT: pending native review (fr-FR)
import-review-notice-completed-long-after = { $count ->
    [one] 1 intervention s'est terminée plus de cinq ans après son début.
   *[other] { $count } interventions se sont terminées plus de cinq ans après leur début.
   }
# MT: pending native review (fr-FR)
import-review-duplicates-include = Les importer quand même
# MT: pending native review (fr-FR)
import-review-duplicates-skip = Les ignorer de nouveau
# MT: pending native review (fr-FR)
import-review-duplicates-included = Les lignes qui semblent déjà enregistrées seront aussi importées.
# MT: pending native review (fr-FR)
import-review-history-title = Ce fichier en un coup d'œil
# MT: pending native review (fr-FR)
import-review-history-assets = { $count ->
    [one] 1 actif
   *[other] { $count } actifs
   }
# MT: pending native review (fr-FR)
import-review-history-span = Du { $from } au { $to }
# MT: pending native review (fr-FR)
import-review-history-costs = Coût
# MT: pending native review (fr-FR)
import-review-new-record-types = Types d'intervention ajoutés depuis les types intégrés ({ $count })
# MT: pending native review (fr-FR)
import-review-count-record-types = { $count ->
    [one] 1 type d'intervention
   *[other] { $count } types d'intervention
   }
# MT: pending native review (fr-FR)
import-review-ni-ticket-reason = aucun ticket avec ce numéro, importée sans
# MT: pending native review (fr-FR)
import-review-ni-currency-reason = une devise sans coût, ignorée
# MT: pending native review (fr-FR)
import-review-ni-person-reason-blank = { $values ->
    [one] pas membre, laissé vide
   *[other] pas membres, laissés vides
   }
# MT: pending native review (fr-FR)
import-review-ni-attribute-reason-records = Les interventions de type { $kind } n'ont pas de champ { $header }, ignoré
# MT: pending native review (fr-FR)
import-remove-button-records = Supprimer les interventions importées
# MT: pending native review (fr-FR)
import-remove-window-records = Uniquement les interventions que personne n'a modifiées depuis. Jusqu'au { $date }.
# MT: pending native review (fr-FR)
import-remove-load-failed-records = Impossible de vérifier les interventions importées. Réessayez.
# MT: pending native review (fr-FR)
import-remove-failed-records = La suppression des interventions importées a échoué et rien n'a été supprimé.
# MT: pending native review (fr-FR)
import-remove-already-removed-records = Les interventions créées par cet import ont déjà été supprimées.
# MT: pending native review (fr-FR)
import-remove-nothing-none-created-records = Cet import n'a créé aucune intervention, il n'y a donc rien à supprimer.
# MT: pending native review (fr-FR)
import-remove-nothing-all-gone-records = Les interventions créées par cet import ont déjà été supprimées.
# MT: pending native review (fr-FR)
import-remove-nothing-all-changed-records = Chaque intervention créée par cet import a été modifiée depuis, donc rien n'a été supprimé.
# MT: pending native review (fr-FR)
import-remove-title-records = { $count ->
    [one] Supprimer 1 intervention ?
   *[other] Supprimer { $count } interventions ?
   }
# MT: pending native review (fr-FR)
import-remove-confirm-records = { $count ->
    [one] Supprimer 1 intervention
   *[other] Supprimer { $count } interventions
   }
# MT: pending native review (fr-FR)
import-remove-created-records = { $count ->
    [one] Cet import a créé 1 intervention.
   *[other] Cet import a créé { $count } interventions.
   }
# MT: pending native review (fr-FR)
import-remove-result-records = { $count ->
    [one] 1 intervention supprimée le { $date } par { $name }.
   *[other] { $count } interventions supprimées le { $date } par { $name }.
   }
# MT: pending native review (fr-FR)
import-remove-result-anonymous-records = { $count ->
    [one] 1 intervention supprimée le { $date }.
   *[other] { $count } interventions supprimées le { $date }.
   }
# MT: pending native review (fr-FR)
import-remove-group-schedule = { $count } clôturant un plan d'entretien
# MT: pending native review (fr-FR)
import-remove-reason-schedule = Clôture un plan d'entretien
# MT: pending native review (fr-FR)
import-review-ni-performer-reason = { $values ->
    [one] ne peut pas traiter de tickets ici, laissé vide
   *[other] ne peuvent pas traiter de tickets ici, laissés vides
   }
# MT: pending native review (fr-FR)
import-review-ni-person-reason-blank-kept = { $values ->
    [one] pas membre, valeur enregistrée conservée
   *[other] pas membres, valeurs enregistrées conservées
   }
# MT: pending native review (fr-FR)
import-review-ni-performer-reason-kept = { $values ->
    [one] ne peut pas traiter de tickets ici, valeur enregistrée conservée
   *[other] ne peuvent pas traiter de tickets ici, valeurs enregistrées conservées
   }

# Changement de statut : l'intervention ouverte en entrant dans un statut
# et sa clôture en le quittant.
# MT: pending native review (fr-FR)
asset-lifecycle-record-open = Ouvrir une intervention de réparation
# MT: pending native review (fr-FR)
asset-lifecycle-record-open-type = Ouvrir une intervention : { $type }
# MT: pending native review (fr-FR)
asset-lifecycle-record-complete = Clôturer l'intervention de réparation
# MT: pending native review (fr-FR)
asset-lifecycle-record-complete-type = Clôturer l'intervention : { $type }
# MT: pending native review (fr-FR)
asset-lifecycle-record-summary = Résumé
# MT: pending native review (fr-FR)
asset-lifecycle-record-vendor = Prestataire ou technicien
# MT: pending native review (fr-FR)
asset-lifecycle-record-reference = Référence
# MT: pending native review (fr-FR)
asset-lifecycle-record-reference-placeholder = RMA, ordre de travail ou numéro de facture
# MT: pending native review (fr-FR)
asset-lifecycle-record-which = Intervention à clôturer
# MT: pending native review (fr-FR)
asset-lifecycle-record-which-placeholder = Choisir une intervention
# MT: pending native review (fr-FR)
asset-lifecycle-record-choice = Ouverte le { $date } ({ $detail })
# MT: pending native review (fr-FR)
asset-lifecycle-record-choice-plain = Ouverte le { $date }
# MT: pending native review (fr-FR)
asset-lifecycle-record-outcome = Résultat
# MT: pending native review (fr-FR)
asset-lifecycle-record-outcome-none = Non renseigné
# MT: pending native review (fr-FR)
asset-lifecycle-record-cost = Coût ({ $currency })
# MT: pending native review (fr-FR)
asset-lifecycle-record-completed-on = Terminée le
# MT: pending native review (fr-FR)
asset-lifecycle-record-cost-invalid = Saisissez le coût sous forme de nombre
# MT: pending native review (fr-FR)
asset-lifecycle-record-cost-ambiguous = Ce montant peut se lire de deux façons ; écrivez-le sans séparateur de milliers
# MT: pending native review (fr-FR)
asset-lifecycle-record-cost-negative = Un coût ne peut pas être négatif

# Chronologie de l'actif, formulaire et fiche d'intervention.
# MT: pending native review (fr-FR)
asset-record-ago-days = Il y a { $count } jours
# MT: pending native review (fr-FR)
asset-record-ago-months = { $count ->
    [one] Il y a { $count } mois
   *[other] Il y a { $count } mois
}
# MT: pending native review (fr-FR)
asset-record-ago-today = Aujourd'hui
# MT: pending native review (fr-FR)
asset-record-ago-years = { $count ->
    [one] Il y a { $count } an
   *[other] Il y a { $count } ans
}
# MT: pending native review (fr-FR)
asset-record-ago-yesterday = Hier
# MT: pending native review (fr-FR)
asset-record-delete = Supprimer
# MT: pending native review (fr-FR)
asset-record-delete-failed = L'intervention n'a pas pu être supprimée
# MT: pending native review (fr-FR)
asset-record-delete-message = L'intervention est retirée de la chronologie. Cette action est irréversible.
# MT: pending native review (fr-FR)
asset-record-delete-message-files = { $count ->
    [one] L'intervention est retirée de la chronologie. Son fichier reste sur l'actif.
   *[other] L'intervention est retirée de la chronologie. Ses { $count } fichiers restent sur l'actif.
}
# MT: pending native review (fr-FR)
asset-record-delete-title = Supprimer cette intervention ?
# MT: pending native review (fr-FR)
asset-record-deleted = Intervention supprimée
# MT: pending native review (fr-FR)
asset-record-detail-completed = Terminée
# MT: pending native review (fr-FR)
asset-record-detail-edited-label = Modifiée
# MT: pending native review (fr-FR)
asset-record-detail-files-all = Afficher les { $count } fichiers
# MT: pending native review (fr-FR)
asset-record-detail-files-fewer = Afficher moins
# MT: pending native review (fr-FR)
asset-record-detail-holder = Qui l'avait alors
# MT: pending native review (fr-FR)
asset-record-detail-location = Où il se trouvait alors
# MT: pending native review (fr-FR)
asset-record-detail-recorded-label = Enregistrée
# MT: pending native review (fr-FR)
asset-record-detail-recorded-value-by = { $date } par { $name }
# MT: pending native review (fr-FR)
asset-record-detail-snapshot-current = tel qu'au moment de l'enregistrement
# MT: pending native review (fr-FR)
asset-record-detail-snapshot-loan = d'après le prêt de l'époque
# MT: pending native review (fr-FR)
asset-record-detail-source-api = Ajoutée via l'API
# MT: pending native review (fr-FR)
asset-record-detail-source-backfill = Reprise d'un changement de statut antérieur
# MT: pending native review (fr-FR)
asset-record-detail-source-import = Importée depuis un tableur
# MT: pending native review (fr-FR)
asset-record-detail-source-rule = Ajoutée par une règle
# MT: pending native review (fr-FR)
asset-record-detail-source-transition = Ouverte lors d'un changement de statut
# MT: pending native review (fr-FR)
asset-record-detail-span-days = { $count ->
    [one] { $count } jour plus tard
   *[other] { $count } jours plus tard
}
# MT: pending native review (fr-FR)
asset-record-detail-started = Commencée
# MT: pending native review (fr-FR)
asset-record-detail-title = { $type }, { $date }
# MT: pending native review (fr-FR)
asset-record-detail-type = Type
# MT: pending native review (fr-FR)
asset-record-detail-work-done = Travaux effectués
# MT: pending native review (fr-FR)
asset-record-edit = Modifier
# MT: pending native review (fr-FR)
asset-record-files-failed = L'intervention est enregistrée, mais ses fichiers n'ont pas pu être envoyés
# MT: pending native review (fr-FR)
asset-record-form-add = Ajouter :
# MT: pending native review (fr-FR)
asset-record-form-add-another = En ajouter une autre ensuite
# MT: pending native review (fr-FR)
asset-record-form-add-files = des fichiers
# MT: pending native review (fr-FR)
asset-record-form-add-holder = qui l'avait alors
# MT: pending native review (fr-FR)
asset-record-form-add-notes = des notes
# MT: pending native review (fr-FR)
asset-record-form-add-technician = notre technicien
# MT: pending native review (fr-FR)
asset-record-form-add-ticket = un ticket
# MT: pending native review (fr-FR)
asset-record-form-add-time = l'heure
# MT: pending native review (fr-FR)
asset-record-form-backdated = { $ago }. Elle figurera dans la chronologie au { $date } et apparaîtra comme enregistrée aujourd'hui par vous.
# MT: pending native review (fr-FR)
asset-record-form-before-purchase = Cette date précède la date d'achat ({ $date }). Vous pouvez tout de même enregistrer.
# MT: pending native review (fr-FR)
asset-record-form-cancel = Annuler
# MT: pending native review (fr-FR)
asset-record-form-completed = Terminée le
# MT: pending native review (fr-FR)
asset-record-form-conflict = Quelqu'un d'autre a modifié cette intervention pendant que vous l'aviez ouverte. Fermez-la et rouvrez-la pour voir sa modification.
# MT: pending native review (fr-FR)
asset-record-form-currency-unset = Aucune devise n'est définie pour l'espace de travail ; { $code } est utilisée.
# MT: pending native review (fr-FR)
asset-record-form-error = L'intervention n'a pas pu être enregistrée.
# MT: pending native review (fr-FR)
asset-record-form-files = Fichiers
# MT: pending native review (fr-FR)
asset-record-form-files-remove = Retirer { $name }
# MT: pending native review (fr-FR)
asset-record-form-finished = Terminée
# MT: pending native review (fr-FR)
asset-record-form-in-progress = Toujours en cours
# MT: pending native review (fr-FR)
asset-record-form-list-hint = Séparez les éléments par des virgules.
# MT: pending native review (fr-FR)
asset-record-form-none = Aucun
# MT: pending native review (fr-FR)
asset-record-form-notes = Notes
# MT: pending native review (fr-FR)
asset-record-form-outcome-none = Sans résultat
# MT: pending native review (fr-FR)
asset-record-form-remove = Retirer
# MT: pending native review (fr-FR)
asset-record-form-replacement = Remplacé par
# MT: pending native review (fr-FR)
asset-record-form-replacement-hint = Choisissez l'actif qui a pris le relais. Laissez vide si le prestataire a échangé l'unité sous le même numéro d'inventaire.
# MT: pending native review (fr-FR)
asset-record-form-replacement-none = Même numéro d'inventaire, ou absent de Nosdesk
# MT: pending native review (fr-FR)
asset-record-form-required = Obligatoire pour ce type d'intervention.
# MT: pending native review (fr-FR)
asset-record-form-required-day = Saisissez la date des travaux.
# MT: pending native review (fr-FR)
asset-record-form-required-type = Choisissez le type de travaux.
# MT: pending native review (fr-FR)
asset-record-form-save = Enregistrer
# MT: pending native review (fr-FR)
asset-record-form-save-new = Enregistrer l'intervention
# MT: pending native review (fr-FR)
asset-record-form-snapshot-current-both = Chez { $name }, à { $location }, comme aujourd'hui.
# MT: pending native review (fr-FR)
asset-record-form-snapshot-current-holder = Chez { $name }, comme aujourd'hui.
# MT: pending native review (fr-FR)
asset-record-form-snapshot-current-location = À { $location }, comme aujourd'hui.
# MT: pending native review (fr-FR)
asset-record-form-snapshot-loan = Prêté à { $name } le { $date }.
# MT: pending native review (fr-FR)
asset-record-form-snapshot-none = Qui l'avait le { $date } ? Inconnu.
# MT: pending native review (fr-FR)
asset-record-form-status-unchanged = S'ajoute à l'historique de { $asset }. Son statut reste { $status }.
# MT: pending native review (fr-FR)
asset-record-form-summary-placeholder = Par exemple, monture d'objectif remplacée
# MT: pending native review (fr-FR)
asset-record-form-technician = Notre technicien
# MT: pending native review (fr-FR)
asset-record-form-time = Heure
# MT: pending native review (fr-FR)
asset-record-form-title-complete = Terminer : { $type }
# MT: pending native review (fr-FR)
asset-record-form-title-edit = Modifier l'intervention
# MT: pending native review (fr-FR)
asset-record-form-title-new = Nouvelle intervention pour { $asset }
# MT: pending native review (fr-FR)
asset-record-form-type = Quel type de travaux ?
# MT: pending native review (fr-FR)
asset-record-form-type-first-run = Cet espace de travail n'a encore aucun type d'intervention. Choisissez-en un pour l'ajouter et continuer.
# MT: pending native review (fr-FR)
asset-record-form-type-first-run-hint = Un administrateur peut les renommer, modifier leurs champs et ajouter vos propres types dans les Paramètres.
# MT: pending native review (fr-FR)
asset-record-form-type-more-hint = Ajouter depuis le catalogue :
# MT: pending native review (fr-FR)
asset-record-form-type-short = Type
# MT: pending native review (fr-FR)
asset-record-form-type-use = Utiliser
# MT: pending native review (fr-FR)
asset-record-form-when-short = Travaux effectués le
# MT: pending native review (fr-FR)
asset-record-saved-edit = Intervention { $type } enregistrée
# MT: pending native review (fr-FR)
asset-record-saved-new = { $type } enregistrée au { $date }
# MT: pending native review (fr-FR)
asset-record-saved-status = { $asset } reste { $status }.
# MT: pending native review (fr-FR)
asset-record-value-no = Non
# MT: pending native review (fr-FR)
asset-record-value-yes = Oui
# MT: pending native review (fr-FR)
asset-record-warning-before-purchase = Elle est datée d'avant la date d'achat ({ $date }).
# MT: pending native review (fr-FR)
asset-record-warning-completed-long-after = Elle a été terminée plus de cinq ans après son début.
# MT: pending native review (fr-FR)
asset-timeline-add = Ajouter une intervention
# MT: pending native review (fr-FR)
asset-timeline-complete = Terminer
# MT: pending native review (fr-FR)
asset-timeline-empty-description = Ajoutez réparations, inspections et entretiens au fil de l'eau, aussi anciens soient-ils. Chacun prend la date à laquelle les travaux ont été faits.
# MT: pending native review (fr-FR)
asset-timeline-empty-title = Aucuns travaux enregistrés
# MT: pending native review (fr-FR)
asset-timeline-expected-back = Retour prévu le { $date }
# MT: pending native review (fr-FR)
asset-timeline-fact = { $label } : { $value }
# MT: pending native review (fr-FR)
asset-timeline-field-asset_tag = Étiquette d'inventaire
# MT: pending native review (fr-FR)
asset-timeline-field-change = { $label } : { $before } → { $after }
# MT: pending native review (fr-FR)
asset-timeline-field-changed = { $fields } modifié
# MT: pending native review (fr-FR)
asset-timeline-field-changed-more = { $fields } et { $count } autres modifiés
# MT: pending native review (fr-FR)
asset-timeline-field-external_sync_source = Synchronisé depuis
# MT: pending native review (fr-FR)
asset-timeline-field-horizon = Les modifications de champs antérieures au { $date } ne sont pas conservées.
# MT: pending native review (fr-FR)
asset-timeline-field-kind = Type
# MT: pending native review (fr-FR)
asset-timeline-field-location = Emplacement
# MT: pending native review (fr-FR)
asset-timeline-field-low_stock_threshold = Seuil de stock bas
# MT: pending native review (fr-FR)
asset-timeline-field-managed_by_user_uuid = Géré par
# MT: pending native review (fr-FR)
asset-timeline-field-manufacturer = Fabricant
# MT: pending native review (fr-FR)
asset-timeline-field-model = Modèle
# MT: pending native review (fr-FR)
asset-timeline-field-name = Nom
# MT: pending native review (fr-FR)
asset-timeline-field-none = aucun
# MT: pending native review (fr-FR)
asset-timeline-field-notes = Notes
# MT: pending native review (fr-FR)
asset-timeline-field-primary_user_uuid = Utilisateur principal
# MT: pending native review (fr-FR)
asset-timeline-field-purchase_cost = Coût d'achat
# MT: pending native review (fr-FR)
asset-timeline-field-purchase_date = Date d'achat
# MT: pending native review (fr-FR)
asset-timeline-field-removed = Supprimé
# MT: pending native review (fr-FR)
asset-timeline-field-serial_number = Numéro de série
# MT: pending native review (fr-FR)
asset-timeline-field-unit = Unité
# MT: pending native review (fr-FR)
asset-timeline-files = { $count ->
    [one] { $count } fichier
   *[other] { $count } fichiers
}
# MT: pending native review (fr-FR)
asset-timeline-filter-all = Tout
# MT: pending native review (fr-FR)
asset-timeline-filter-aria = Afficher : { $value }
# MT: pending native review (fr-FR)
asset-timeline-filter-changes = Modifications de champs
# MT: pending native review (fr-FR)
asset-timeline-filter-label = Afficher
# MT: pending native review (fr-FR)
asset-timeline-filter-loans = Prêts
# MT: pending native review (fr-FR)
asset-timeline-filter-records = Interventions
# MT: pending native review (fr-FR)
asset-timeline-filter-status = Statut
# MT: pending native review (fr-FR)
asset-timeline-filter-tickets = Tickets
# MT: pending native review (fr-FR)
asset-timeline-heading = Chronologie
# MT: pending native review (fr-FR)
asset-timeline-imported-fact = importée le { $date }
# MT: pending native review (fr-FR)
asset-timeline-in-progress = En cours
# MT: pending native review (fr-FR)
asset-timeline-include-predecessor = Inclure l'historique de { $name }
# MT: pending native review (fr-FR)
asset-timeline-loan-lent = Prêté à { $name }
# MT: pending native review (fr-FR)
asset-timeline-loan-lent-due = Prêté à { $name }, retour prévu le { $date }
# MT: pending native review (fr-FR)
asset-timeline-loan-returned = Rendu par { $name }
# MT: pending native review (fr-FR)
asset-timeline-marker-added = Ajouté à Nosdesk
# MT: pending native review (fr-FR)
asset-timeline-marker-purchased = Acheté
# MT: pending native review (fr-FR)
asset-timeline-more = Plus
# MT: pending native review (fr-FR)
asset-timeline-move-from-fact = depuis { $place }
# MT: pending native review (fr-FR)
asset-timeline-move-nowhere = Emplacement retiré
# MT: pending native review (fr-FR)
asset-timeline-move-to = Déplacé vers { $place }
# MT: pending native review (fr-FR)
asset-timeline-move-usual-fact = désormais son emplacement habituel
# MT: pending native review (fr-FR)
asset-timeline-moved-to = passé à { $status }
# MT: pending native review (fr-FR)
asset-timeline-nothing-matches = Rien pour ce filtre.
# MT: pending native review (fr-FR)
asset-timeline-record-fallback = Intervention
# MT: pending native review (fr-FR)
asset-timeline-recorded-fact = enregistrée le { $date }
# MT: pending native review (fr-FR)
asset-timeline-records-count = { $count ->
    [one] { $count } intervention
   *[other] { $count } interventions
}
# MT: pending native review (fr-FR)
asset-timeline-replaced-by = Remplacé par { $name }
# MT: pending native review (fr-FR)
asset-timeline-replaced-by-fact = remplacé par { $name }
# MT: pending native review (fr-FR)
asset-timeline-replacement-gone = un actif supprimé
# MT: pending native review (fr-FR)
asset-timeline-replaces = Remplace { $name }
# MT: pending native review (fr-FR)
asset-timeline-sentence = { $records }.
# MT: pending native review (fr-FR)
asset-timeline-sentence-cost = { $records }, { $costs } au total.
# MT: pending native review (fr-FR)
asset-timeline-sentence-cost-last = { $records }, { $costs } au total. Derniers travaux le { $date }.
# MT: pending native review (fr-FR)
asset-timeline-sentence-last = { $records }. Derniers travaux le { $date }.
# MT: pending native review (fr-FR)
asset-timeline-show-older-than = Afficher les entrées avant { $date }
# MT: pending native review (fr-FR)
asset-timeline-someone = quelqu'un
# MT: pending native review (fr-FR)
asset-timeline-standin-days = { $count ->
    [one] { $count } jour
   *[other] { $count } jours
}
# MT: pending native review (fr-FR)
asset-timeline-standin-ended = Remplacement temporaire terminé
# MT: pending native review (fr-FR)
asset-timeline-standin-for = Remplace temporairement { $original }
# MT: pending native review (fr-FR)
asset-timeline-standin-started = { $standin } en remplacement temporaire
# MT: pending native review (fr-FR)
asset-timeline-status-moved = Passé à { $status }
# MT: pending native review (fr-FR)
asset-timeline-ticket-closed = Fermé le { $date }
# MT: pending native review (fr-FR)
asset-timeline-ticket-untitled = Ticket
# MT: pending native review (fr-FR)
asset-timeline-year-totals = { $records }, { $costs }
# MT: pending native review (fr-FR)
asset-record-carry-title = Reporter sur { $asset }
# MT: pending native review (fr-FR)
asset-record-carry-description = L'intervention est enregistrée. Choisissez ce qui passe de { $old } à { $asset } ; rien ne change sans case cochée.
# MT: pending native review (fr-FR)
asset-record-carry-tickets = Lier les tickets ouverts
# MT: pending native review (fr-FR)
asset-record-carry-tickets-detail = { $count ->
    [0] { $old } n'a aucun ticket ouvert
    [one] Un ticket ouvert est aussi lié à { $asset } et reste sur { $old }
   *[other] { $count } tickets ouverts sont aussi liés à { $asset } et restent sur { $old }
}
# MT: pending native review (fr-FR)
asset-record-carry-assignment = Copier l'utilisateur, le responsable, l'emplacement et les groupes
# MT: pending native review (fr-FR)
asset-record-carry-assignment-none = { $old } n'a ni utilisateur, ni responsable, ni emplacement, ni groupe
# MT: pending native review (fr-FR)
asset-record-carry-assignment-replaces = Remplace ce que { $asset } a maintenant ; ses propres groupes restent
# MT: pending native review (fr-FR)
asset-record-carry-assignment-synced = { $asset } est synchronisé : son utilisateur et son emplacement restent ceux de la synchronisation
# MT: pending native review (fr-FR)
asset-record-carry-managed-by = géré par { $name }
# MT: pending native review (fr-FR)
asset-record-carry-groups = { $count } groupes
# MT: pending native review (fr-FR)
asset-record-carry-move = Changer le statut de { $old }
# MT: pending native review (fr-FR)
asset-record-carry-move-detail = Statut actuel : { $status }
# MT: pending native review (fr-FR)
asset-record-carry-move-to = Nouveau statut
# MT: pending native review (fr-FR)
asset-record-carry-move-disposed = { $old } est mis au rebut, ce qui est définitif
# MT: pending native review (fr-FR)
asset-record-carry-move-on-loan = { $old } est en prêt ; c'est le retour du prêt qui le déplace
# MT: pending native review (fr-FR)
asset-record-carry-skip = Ignorer
# MT: pending native review (fr-FR)
asset-record-carry-apply = Reporter
# MT: pending native review (fr-FR)
asset-record-carry-done = Reporté sur { $asset }
# MT: pending native review (fr-FR)
asset-record-carry-error = Le report a échoué. L'intervention est enregistrée.
# MT: pending native review (fr-FR)
asset-record-serial-offer = Remplacer le numéro de série de cet actif par { $serial }
# MT: pending native review (fr-FR)
asset-record-serial-updated = Numéro de série remplacé par { $serial }
# MT: pending native review (fr-FR)
asset-record-serial-failed = Impossible de modifier le numéro de série

# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-label = Horloge
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-placeholder = Choisir une horloge
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-created = Depuis la création du ticket
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-created-hint = Compte à partir de l'ouverture du ticket.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-status-change = Depuis son dernier changement de statut
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-status-change-hint = Compte à partir de son dernier passage à un autre statut, ou de son ouverture s'il n'en a jamais changé.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-assigned = Depuis son attribution
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-assigned-hint = Compte à partir de l'attribution à son responsable actuel. Ne tourne pas tant que personne n'est responsable.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-last-agent-reply = Depuis la dernière réponse de l'équipe
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-last-agent-reply-hint = Compte à partir de la dernière réponse publique de l'équipe. Ne tourne pas tant qu'il n'y en a pas.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-last-customer-reply = Depuis le dernier message du demandeur
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-since-last-customer-reply-hint = Compte à partir du dernier message public d'une personne extérieure à l'équipe, y compris celui qui a ouvert le ticket.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-awaiting-requester = En attente du demandeur
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-awaiting-requester-hint = Compte à partir d'une réponse publique de l'équipe à laquelle personne d'extérieur n'a répondu depuis. Une réponse du demandeur l'arrête.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-until-due-at = Avant l'échéance
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-until-due-at-hint = Compte à rebours jusqu'à la fin du jour d'échéance du ticket. Ne tourne pas tant qu'il n'a pas d'échéance.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-after-label = Délai après le départ de l'horloge
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-before-label = Délai avant la fin du jour d'échéance
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-unit-label = Unité
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-unit-minutes = Minutes
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-unit-hours = Heures
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-unit-days = Jours
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-repeat-label = Répéter tant que l'horloge tourne
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-every-label = Intervalle
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-hint = La règle ne surveille que les tickets ouverts. Quand elle passe en production, les tickets qui ont déjà dépassé le délai sont traités peu après.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-clock-missing = Choisissez l'horloge que la règle surveille.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-after-missing = Indiquez combien de temps la règle attend.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-after-range = Indiquez un délai de 1 minute à 365 jours.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-before-range = Indiquez un délai de 0 minute à 365 jours avant l'échéance.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-repeat-missing = Indiquez à quelle fréquence la règle se répète.
# MT: pending native review (fr-FR)
admin-rule-editor-elapsed-repeat-range = Indiquez une répétition de 1 heure à 365 jours.
# MT: pending native review (fr-FR)
admin-rule-elapsed-duration-minutes =
    { $count ->
        [one] { $count } minute
       *[other] { $count } minutes
    }
# MT: pending native review (fr-FR)
admin-rule-elapsed-duration-hours =
    { $count ->
        [one] { $count } heure
       *[other] { $count } heures
    }
# MT: pending native review (fr-FR)
admin-rule-elapsed-duration-days =
    { $count ->
        [one] { $count } jour
       *[other] { $count } jours
    }
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-since-created = Quand un ticket a { $duration }.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-since-status-change = Quand un ticket a gardé son statut pendant { $duration }.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-since-assigned = Quand un ticket a gardé son responsable pendant { $duration }.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-since-last-agent-reply = Quand l'équipe a répondu publiquement sur un ticket pour la dernière fois il y a { $duration }.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-since-last-customer-reply = Quand le demandeur a écrit sur un ticket pour la dernière fois il y a { $duration }.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-awaiting-requester = Quand un ticket attend le demandeur depuis { $duration }.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-until-due-at = Quand un ticket arrive à échéance dans { $duration }.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-until-due-at-zero = Quand un ticket atteint la fin de son jour d'échéance.
# MT: pending native review (fr-FR)
admin-rule-elapsed-summary-repeat = Elle se répète { $duration } après chaque exécution tant que l'horloge tourne.
# MT: pending native review (fr-FR)
admin-rule-preview-elapsed-note = Ce décompte porte sur les tickets récents qui remplissent les conditions, ouverts ou fermés. L'horloge n'est pas vérifiée ici, et une condition sur les minutes d'attente compte comme remplie.
# MT: pending native review (fr-FR)
admin-rule-conditions-problem-countdown = L'horloge d'échéance fait un compte à rebours, donc les minutes d'attente n'atteignent jamais cette valeur. Supprimez la condition et réglez le délai sur le déclencheur.
# MT: pending native review (fr-FR)
admin-rule-conditions-problem-zero-always = « Au moins 0 » est toujours vrai. Choisissez un nombre supérieur à 0, ou supprimez la condition.
# MT: pending native review (fr-FR)
admin-rule-conditions-problem-zero-never = « Moins de 0 » n'est jamais vrai. Choisissez un nombre supérieur à 0.
# MT: pending native review (fr-FR)
admin-rules-starters-when-automatic = S'exécute d'elle-même une fois activée.
# MT: pending native review (fr-FR)
admin-webhooks-event-asset-record-created = Intervention créée
# MT: pending native review (fr-FR)
admin-webhooks-event-asset-record-updated = Intervention mise à jour
# MT: pending native review (fr-FR)
admin-webhooks-event-asset-record-deleted = Intervention supprimée
# MT: pending native review (fr-FR)
admin-webhooks-event-asset-moved = Appareil déplacé
# MT: pending native review (fr-FR)
admin-webhooks-event-asset-standin-started = Remplacement temporaire commencé
# MT: pending native review (fr-FR)
admin-webhooks-event-asset-standin-ended = Remplacement temporaire terminé
# MT: pending native review (fr-FR)
admin-webhooks-event-site-created = Site créé
# MT: pending native review (fr-FR)
admin-webhooks-event-site-updated = Site mis à jour
# MT: pending native review (fr-FR)
admin-webhooks-event-site-archived = Site archivé
# MT: pending native review (fr-FR)
admin-webhooks-event-site-restored = Site restauré
# MT: pending native review (fr-FR)
admin-webhooks-event-ticket-place-changed = Lieu du ticket modifié
# MT: pending native review (fr-FR)
admin-rule-editor-action-open-asset-record = Ouvrir une intervention sur les ressources liées
# MT: pending native review (fr-FR)
admin-rule-editor-action-complete-asset-records = Terminer les interventions du ticket
# MT: pending native review (fr-FR)
admin-rule-editor-records-type-label = Type d'intervention
# MT: pending native review (fr-FR)
admin-rule-editor-records-type-placeholder = Choisissez un type d'intervention
# MT: pending native review (fr-FR)
admin-rule-editor-records-type-any = Tout type
# MT: pending native review (fr-FR)
admin-rule-editor-records-summary-label = Résumé
# MT: pending native review (fr-FR)
admin-rule-editor-records-summary-hint = Facultatif. Chaque intervention reçoit cette ligne.
# MT: pending native review (fr-FR)
admin-rule-editor-records-outcome-label = Résultat
# MT: pending native review (fr-FR)
admin-rule-editor-records-outcome-placeholder = Choisissez un résultat
# MT: pending native review (fr-FR)
admin-rule-editor-records-create-label = Créer une intervention terminée sur une ressource liée qui n'en a aucune
# MT: pending native review (fr-FR)
admin-rule-editor-records-open-hint = Chaque ressource liée au ticket reçoit une intervention ouverte de ce type, datée d'aujourd'hui et liée au ticket. Une ressource qui en a déjà une ouverte depuis ce ticket n'en reçoit pas une deuxième. Le statut de la ressource ne change pas.
# MT: pending native review (fr-FR)
admin-rule-editor-records-complete-hint = Les interventions ouvertes du ticket de ce type, ou de tout type ayant ce résultat, sont terminées aujourd'hui avec ce résultat. Une intervention créée là où il n'y en avait aucune commence à la création du ticket et nécessite un type.
# MT: pending native review (fr-FR)
admin-rule-editor-step-needs-record-type = Choisissez un type d'intervention.
# MT: pending native review (fr-FR)
admin-rule-editor-step-needs-outcome = Choisissez un résultat.
# MT: pending native review (fr-FR)
admin-rule-editor-step-needs-record-type-to-create = Choisissez un type d'intervention pour en créer là où il n'y en a aucune.
# MT: pending native review (fr-FR)
ticket-actions-step-open-record = Ouvrir une intervention de type { $type } sur chaque ressource liée
# MT: pending native review (fr-FR)
ticket-actions-step-open-record-unknown = Ouvrir une intervention sur chaque ressource liée
# MT: pending native review (fr-FR)
ticket-actions-step-complete-records = Terminer les interventions ouvertes du ticket de type { $type } avec le résultat { $outcome }
# MT: pending native review (fr-FR)
ticket-actions-step-complete-records-create = Terminer les interventions du ticket de type { $type } avec le résultat { $outcome }, en en créant une sur chaque ressource liée qui n'en a aucune
# MT: pending native review (fr-FR)
ticket-actions-step-complete-records-any = Terminer les interventions ouvertes du ticket avec le résultat { $outcome }
# MT: pending native review (fr-FR)
ticket-actions-step-complete-records-unknown = Terminer les interventions ouvertes du ticket
# MT: pending native review (fr-FR)
admin-rules-activity-did-open-records =
    { $count ->
        [0] Aucune nouvelle intervention ouverte
        [one] Une intervention ouverte
       *[other] { $count } interventions ouvertes
    }
# MT: pending native review (fr-FR)
admin-rules-activity-did-complete-records =
    { $count ->
        [0] Aucune intervention ouverte à terminer
        [one] Une intervention terminée
       *[other] { $count } interventions terminées
    }
# MT: pending native review (fr-FR)
admin-rules-activity-did-complete-records-wrote =
    { $created ->
        [one] Une intervention terminée créée là où il n'y en avait aucune
       *[other] { $created } interventions terminées créées là où il n'y en avait aucune
    }
# MT: pending native review (fr-FR)
admin-rules-activity-did-complete-records-created =
    { $count ->
        [one] Une intervention terminée
       *[other] { $count } interventions terminées
    } et { $created ->
        [one] une créée là où il n'y en avait aucune
       *[other] { $created } créées là où il n'y en avait aucune
    }
# MT: pending native review (fr-FR)
admin-rule-editor-records-no-types = Cet espace de travail n'a encore aucun type d'intervention.
# MT: pending native review (fr-FR)
admin-rule-editor-records-no-types-link = Ajouter des types d'intervention
# MT: pending native review (fr-FR)
admin-rules-conflicts-field-asset-record = interventions sur les ressources
# MT: pending native review (fr-FR)
plan-day-previous = Jour précédent
# MT: pending native review (fr-FR)
plan-day-next = Jour suivant
# MT: pending native review (fr-FR)
plan-day-today = Aujourd'hui
# MT: pending native review (fr-FR)
plan-day-load =
    { $count ->
        [one] 1 tâche
       *[other] { $count } tâches
    }
# MT: pending native review (fr-FR)
plan-day-load-sized =
    { $count ->
        [one] 1 tâche, environ { $hours } h
       *[other] { $count } tâches, environ { $hours } h
    }
# MT: pending native review (fr-FR)
plan-section-booked = Planifiées
# MT: pending native review (fr-FR)
plan-section-any-time = À tout moment
# MT: pending native review (fr-FR)
plan-day-empty = Rien de prévu pour ce jour.
# MT: pending native review (fr-FR)
plan-row-due = échéance { $day }
# MT: pending native review (fr-FR)
plan-row-time-aria = Heure de #{ $number } : { $time }
# MT: pending native review (fr-FR)
plan-row-move-aria = Déplacer #{ $number }
# MT: pending native review (fr-FR)
plan-row-overlap = Commence avant la fin prévue de #{ $number } à { $time }
# MT: pending native review (fr-FR)
plan-size-label = Taille
# MT: pending native review (fr-FR)
plan-size-s = Petite
# MT: pending native review (fr-FR)
plan-size-m = Moyenne
# MT: pending native review (fr-FR)
plan-size-l = Grande
# MT: pending native review (fr-FR)
plan-size-none = Aucune taille
# MT: pending native review (fr-FR)
plan-size-letter-s = P
# MT: pending native review (fr-FR)
plan-size-letter-m = M
# MT: pending native review (fr-FR)
plan-size-letter-l = G
# MT: pending native review (fr-FR)
plan-size-length-s = 30 min
# MT: pending native review (fr-FR)
plan-size-length-m = 2 h
# MT: pending native review (fr-FR)
plan-size-length-l = 6 h
# MT: pending native review (fr-FR)
plan-size-aria = Taille de #{ $number } : { $size }
# MT: pending native review (fr-FR)
plan-size-set-aria = Définir une taille pour #{ $number }
# MT: pending native review (fr-FR)
plan-time-title = Heure
# MT: pending native review (fr-FR)
plan-time-start-title = Heure de début
# MT: pending native review (fr-FR)
plan-time-due-title = Heure d'échéance
# MT: pending native review (fr-FR)
plan-time-clear = Effacer
# MT: pending native review (fr-FR)
plan-time-add = Ajouter une heure
# MT: pending native review (fr-FR)
plan-menu-set-time = Définir l'heure
# MT: pending native review (fr-FR)
plan-menu-change-time = Modifier l'heure
# MT: pending native review (fr-FR)
plan-menu-clear-time = Effacer l'heure
# MT: pending native review (fr-FR)
plan-menu-move-top = Placer en haut
# MT: pending native review (fr-FR)
plan-menu-aria = Planifier #{ $number }
# MT: pending native review (fr-FR)
views-display-menu-sort-manual = Manuel
# MT: pending native review (fr-FR)
tickets-column-size = Taille
# MT: pending native review (fr-FR)
tickets-column-size-description = La taille de la tâche : petite, moyenne ou grande
# MT: pending native review (fr-FR)
plan-drop-too-many = Ce dépôt placerait plus de { $count } tâches à la main. Déposez-la plus près des tâches déjà placées.


## Asset Records tab: work done across every asset.
# MT: pending native review (fr-FR)
route-title-asset-records = Interventions sur les actifs
# MT: pending native review (fr-FR)
asset-tabs-records = Interventions
# MT: pending native review (fr-FR)
asset-records-search-placeholder = Résumé, prestataire ou référence
# MT: pending native review (fr-FR)
asset-records-column-date = Date
# MT: pending native review (fr-FR)
asset-records-column-asset = Actif
# MT: pending native review (fr-FR)
asset-records-column-type = Type
# MT: pending native review (fr-FR)
asset-records-column-summary = Résumé
# MT: pending native review (fr-FR)
asset-records-column-vendor = Prestataire
# MT: pending native review (fr-FR)
asset-records-column-reference = Référence
# MT: pending native review (fr-FR)
asset-records-column-cost = Coût
# MT: pending native review (fr-FR)
asset-records-count =
    { $count ->
        [one] { $count } intervention
       *[other] { $count } interventions
    }
# MT: pending native review (fr-FR)
asset-records-open-count = { $count } en cours
# MT: pending native review (fr-FR)
asset-records-total-label = Total
# MT: pending native review (fr-FR)
asset-records-show-more = Afficher { $count } de plus
# MT: pending native review (fr-FR)
asset-records-load-failed = Impossible de charger les interventions. Veuillez réessayer.
# MT: pending native review (fr-FR)
asset-records-filter-type = Type
# MT: pending native review (fr-FR)
asset-records-filter-status = Statut
# MT: pending native review (fr-FR)
asset-records-filter-status-completed = Terminée
# MT: pending native review (fr-FR)
asset-records-filter-vendor = Prestataire
# MT: pending native review (fr-FR)
asset-records-filter-asset = Actif
# MT: pending native review (fr-FR)
asset-records-filter-count =
    { $count ->
        [one] { $count } intervention
       *[other] { $count } interventions
    }
# MT: pending native review (fr-FR)
asset-records-period-label = Date
# MT: pending native review (fr-FR)
asset-records-period-any = Toutes les dates
# MT: pending native review (fr-FR)
asset-records-period-last-30 = 30 derniers jours
# MT: pending native review (fr-FR)
asset-records-period-this-month = Ce mois-ci
# MT: pending native review (fr-FR)
asset-records-period-this-year = Cette année
# MT: pending native review (fr-FR)
asset-records-period-last-year = L'année dernière
# MT: pending native review (fr-FR)
asset-records-period-custom = Période personnalisée
# MT: pending native review (fr-FR)
asset-records-period-range = Du { $from } au { $to }
# MT: pending native review (fr-FR)
asset-records-period-from = À partir du { $from }
# MT: pending native review (fr-FR)
asset-records-period-until = Jusqu'au { $to }
# MT: pending native review (fr-FR)
asset-records-period-clear = Effacer le filtre de date
# MT: pending native review (fr-FR)
asset-records-group-none = Aucun regroupement
# MT: pending native review (fr-FR)
asset-records-group-vendor = Prestataire
# MT: pending native review (fr-FR)
asset-records-group-type = Type
# MT: pending native review (fr-FR)
asset-records-group-asset = Actif
# MT: pending native review (fr-FR)
asset-records-group-month = Mois
# MT: pending native review (fr-FR)
asset-records-group-no-vendor = Réalisée en interne
# MT: pending native review (fr-FR)
asset-records-group-clear = Arrêter le regroupement
# MT: pending native review (fr-FR)
asset-records-more = Plus
# MT: pending native review (fr-FR)
asset-records-export-csv = Exporter en CSV
# MT: pending native review (fr-FR)
asset-records-export-started =
    Export de { $count ->
        [one] { $count } intervention
       *[other] { $count } interventions
    }
# MT: pending native review (fr-FR)
asset-records-export-capped = Export des { $rows } premières interventions sur { $total }. Affinez les filtres pour exporter le reste.
# MT: pending native review (fr-FR)
asset-records-export-failed = Impossible d'exporter les interventions. Veuillez réessayer.
# MT: pending native review (fr-FR)
asset-records-import = Importer l'historique des interventions
# MT: pending native review (fr-FR)
asset-records-empty-title = Aucune intervention pour l'instant
# MT: pending native review (fr-FR)
asset-records-empty-description = Les interventions sont le travail effectué sur vos actifs : réparations, inspections, mises à niveau. Ajoutez-en une depuis la chronologie d'un actif, ou importez des années d'historique depuis un tableur.
# MT: pending native review (fr-FR)
asset-records-no-match-title = Aucune intervention ne correspond
# MT: pending native review (fr-FR)
asset-records-no-match-description = Rien ne correspond à cette recherche et à ces filtres.
# MT: pending native review (fr-FR)
asset-records-clear-filters = Effacer les filtres
# MT: pending native review (fr-FR)
admin-rules-activity-did-notify-no-channel = Aucun e-mail envoyé, car la boîte de réception du ticket est désactivée et aucune autre ne peut recevoir la réponse
# MT: pending native review (fr-FR)
admin-rules-activity-did-notify-suppressed = Aucun e-mail envoyé, car l'adresse figure sur la liste de suppression
# MT: pending native review (fr-FR)
admin-rules-activity-held-warning-unsent = Non effectué, car l'e-mail n'a pas été envoyé : { $step }
# MT: pending native review (fr-FR)
ticket-comments-placeholder-short-public = Répondre
# MT: pending native review (fr-FR)
ticket-comments-placeholder-short-internal = Note interne
# MT: pending native review (fr-FR)
ticket-comments-via-email = par e-mail
# MT: pending native review (fr-FR)
settings-text-size-heading = Taille du texte
# MT: pending native review (fr-FR)
settings-text-size-value = { $percent } %
# MT: pending native review (fr-FR)
settings-text-size-device-label = Utiliser la taille de texte de l'appareil
# MT: pending native review (fr-FR)
settings-text-size-device-default = { $platform ->
    [ios] Nosdesk suit la taille de texte réglée sur cet iPhone.
    [ipad] Nosdesk suit la taille de texte réglée sur cet iPad.
    [android] Nosdesk suit la taille de police réglée sur ce téléphone.
   *[web] Nosdesk suit la taille de texte réglée dans ce navigateur.
}
# MT: pending native review (fr-FR)
settings-text-size-device-larger = { $platform ->
    [ios] Cet iPhone utilise un texte plus grand, et Nosdesk le suit.
    [ipad] Cet iPad utilise un texte plus grand, et Nosdesk le suit.
    [android] Ce téléphone utilise une police plus grande, et Nosdesk le suit.
   *[web] Ce navigateur utilise un texte plus grand, et Nosdesk le suit.
}
# MT: pending native review (fr-FR)
settings-text-size-device-capped = { $platform ->
    [ios] Cet iPhone utilise son plus grand texte. Nosdesk le suit jusqu'à 200 %. Pincez pour zoomer davantage.
    [ipad] Cet iPad utilise son plus grand texte. Nosdesk le suit jusqu'à 200 %. Pincez pour zoomer davantage.
    [android] Ce téléphone utilise sa plus grande police. Nosdesk le suit jusqu'à 200 %. Pincez pour zoomer davantage.
   *[web] Ce navigateur utilise un texte très grand. Nosdesk le suit jusqu'à 200 %. Zoomez la page pour aller plus loin.
}
# MT: pending native review (fr-FR)
settings-text-size-own = Votre propre taille, conservée sur cet appareil.
# MT: pending native review (fr-FR)
settings-text-size-device-default-bold = { $platform ->
    [ios] Nosdesk suit la taille de texte et le texte en gras réglés sur cet iPhone.
    [ipad] Nosdesk suit la taille de texte et le texte en gras réglés sur cet iPad.
   *[android] Nosdesk suit la taille de police et le texte en gras réglés sur ce téléphone.
}
# MT: pending native review (fr-FR)
settings-text-size-device-larger-bold = { $platform ->
    [ios] Cet iPhone utilise un texte plus grand et en gras, et Nosdesk le suit.
    [ipad] Cet iPad utilise un texte plus grand et en gras, et Nosdesk le suit.
   *[android] Ce téléphone utilise une police plus grande et en gras, et Nosdesk le suit.
}
# MT: pending native review (fr-FR)
settings-text-size-device-capped-bold = { $platform ->
    [ios] Cet iPhone utilise son plus grand texte, en gras. Nosdesk le suit jusqu'à 200 %. Pincez pour zoomer davantage.
    [ipad] Cet iPad utilise son plus grand texte, en gras. Nosdesk le suit jusqu'à 200 %. Pincez pour zoomer davantage.
   *[android] Ce téléphone utilise sa plus grande police, en gras. Nosdesk le suit jusqu'à 200 %. Pincez pour zoomer davantage.
}
# MT: pending native review (fr-FR)
settings-text-size-own-bold = { $platform ->
    [ios] Votre propre taille, conservée sur cet appareil. Le texte en gras suit toujours cet iPhone.
    [ipad] Votre propre taille, conservée sur cet appareil. Le texte en gras suit toujours cet iPad.
   *[android] Votre propre taille, conservée sur cet appareil. Le texte en gras suit toujours ce téléphone.
}
# MT: pending native review (fr-FR)
settings-text-size-sample-title = Imprimante du niveau 2 hors ligne après la coupure de courant
# MT: pending native review (fr-FR)
settings-text-size-sample-state = En cours
# MT: pending native review (fr-FR)
settings-text-size-sample-reply = Merci Priya. SC 542 est un défaut de l'unité de fusion, il faut donc le fournisseur. J'ai ouvert un appel et orienté la comptabilité vers l'imprimante du niveau 3 pour aujourd'hui.
# MT: pending native review (fr-FR)
tickets-email-html-full-size = Afficher à ma taille de texte
# MT: pending native review (fr-FR)
tickets-email-html-fit-width = Ajuster à la largeur
# MT: pending native review (fr-FR)
ticket-comments-internal-toggle = Note interne
# MT: pending native review (fr-FR)
asset-attribute-money-invalid = Saisissez le montant sous forme de nombre
# MT: pending native review (fr-FR)
asset-attribute-money-ambiguous = Ce montant peut se lire de deux façons ; écrivez-le sans séparateur de milliers
# MT: pending native review (fr-FR)
asset-attribute-money-negative = Ce montant ne peut pas être négatif
# MT: pending native review (fr-FR)
asset-attribute-money-too-many-decimals = { $digits ->
    [0] Les montants en { $code } n'ont pas de décimales
   *[other] Les montants en { $code } ont au plus { $digits } décimales
}
# MT: pending native review (fr-FR)
asset-attribute-money-below-minimum = Saisissez au moins { $min }
# MT: pending native review (fr-FR)
asset-attribute-money-above-maximum = Saisissez au plus { $max }

# Carte de localisation : la carte sous une adresse, sur un ticket ou sur un actif (machine, à relire par un locuteur natif).
location-map-label = Carte
location-map-zoom-in = Zoom avant
location-map-zoom-out = Zoom arrière
location-map-keyboard-hint = Utilisez les flèches pour déplacer la carte, et plus ou moins pour zoomer.
location-map-center-pin-hint = L'épingle reste au centre. Déplacez la carte sous elle pour choisir l'endroit.
location-map-wheel-hint = Maintenez { $key } et faites défiler pour zoomer sur la carte
location-map-touch-hint = Utilisez deux doigts pour déplacer la carte
location-map-approximate-street = Position approximative : la rue a été trouvée, pas le numéro
location-map-approximate-locality = Position approximative : quelque part à { $place }
location-map-approximate-town = Position approximative : la ville a été trouvée, pas l'adresse
location-map-approximate-place = Position approximative : vérifiez le quartier
location-map-approximate-unknown = Position approximative : l'adresse n'a pas été trouvée exactement
location-map-pin-approximate = { $label }, position approximative
location-map-pin-numbered = { $order }. { $name }
location-map-pin-move-hint = Faites glisser l'épingle, ou utilisez les flèches, pour la déplacer.
location-map-cluster = { $count } lieux proches les uns des autres. Zoomez pour les voir un par un.
location-map-unavailable = Le fond de carte ne peut pas se charger pour le moment.
location-map-open-in-maps = Ouvrir dans Maps
location-map-credits = Crédits de la carte

## Location search: address packs on this server
# MACHINE TRANSLATION, pending native review
location-search-text-required = Saisissez une adresse à rechercher.
location-search-text-too-long = Une adresse peut compter au plus { $max } caractères.
location-search-postal-address = Une boîte postale est un lieu où le courrier est retiré, pas un lieu sur une carte. Recherchez plutôt l'adresse de la rue.
location-search-not-found = Aucune adresse ne correspond. Vérifiez la rue, la ville et le code postal.
location-search-unreadable = Ce texte ne se lit pas comme une adresse. Essayez une rue, une ville et un code postal.
location-search-country-not-covered = Ce serveur ne peut pas rechercher d'adresses dans ce pays.
location-search-country-needed = Choisissez le pays dans lequel rechercher.
location-search-unknown-country = Ce pays n'est pas reconnu par ce serveur. Utilisez un code à deux lettres, par exemple AU.
location-search-off = La recherche d'adresses n'est pas activée ici.

# Importer des sites : les sites et les emplacements qu'ils contiennent,
# depuis un tableur (location 1.2).
# MT: pending native review (fr-FR)
csv-import-type-sites = Sites et emplacements
# MT: pending native review (fr-FR)
import-field-sites-name = Nom
# MT: pending native review (fr-FR)
import-field-sites-code = Code
# MACHINE TRANSLATION, pending native review
import-field-sites-client = Client
# MT: pending native review (fr-FR)
import-field-sites-external-ref = Référence externe
# MT: pending native review (fr-FR)
import-field-sites-kind = Type
# MT: pending native review (fr-FR)
import-field-sites-status = Statut
# MT: pending native review (fr-FR)
import-field-sites-street = Rue
# MT: pending native review (fr-FR)
import-field-sites-city = Ville
# MT: pending native review (fr-FR)
import-field-sites-region = Région
# MT: pending native review (fr-FR)
import-field-sites-postal-code = Code postal
# MT: pending native review (fr-FR)
import-field-sites-country = Pays
# MT: pending native review (fr-FR)
import-field-sites-latitude = Latitude
# MT: pending native review (fr-FR)
import-field-sites-longitude = Longitude
# MT: pending native review (fr-FR)
import-field-sites-time-zone = Fuseau horaire
# MT: pending native review (fr-FR)
import-field-sites-residential = Résidentiel
# MT: pending native review (fr-FR)
import-field-sites-resident = Occupant
# MT: pending native review (fr-FR)
import-field-sites-notes = Notes
# MT: pending native review (fr-FR)
import-field-sites-parent = Emplacement parent
# MT: pending native review (fr-FR)
import-field-sites-location = Emplacement
# MT: pending native review (fr-FR)
import-field-sites-location-kind = Type d'emplacement
# MT: pending native review (fr-FR)
import-sites-status-planned = Prévu
# MT: pending native review (fr-FR)
import-sites-status-active = Actif
# MT: pending native review (fr-FR)
import-sites-status-closed = Fermé
# MT: pending native review (fr-FR)
import-options-match-sites = Chaque ligne retrouve son site par sa référence externe, puis son code, puis son nom. Une ligne qui n'en trouve aucun crée un nouveau site.
# MT: pending native review (fr-FR)
import-map-summary-match-sites = Sites retrouvés par référence externe, code ou nom
# MT: pending native review (fr-FR)
import-map-create-heading-sites = Les nouveaux sites ont besoin de { $fields }
# MT: pending native review (fr-FR)
import-map-create-sites = Rien ne { $count ->
    [one] le fournit
   *[other] les fournit
   }, donc les lignes qui retrouvent un site le mettent à jour, et celles des nouveaux sites seront signalées à l'étape Vérifier.
# MT: pending native review (fr-FR)
import-map-detect-sites = Ce fichier contient les colonnes { $headers }. Vous importez des sites ?
# MT: pending native review (fr-FR)
import-map-switch-sites = Passer aux sites
# MT: pending native review (fr-FR)
import-map-switch-sites-help = Les colonnes sont associées à nouveau pour les sites.
# MT: pending native review (fr-FR)
import-template-sites-help = Placez chaque emplacement d'un site sur sa propre ligne avec le nom du site, sous forme de chemin depuis le haut du site, par exemple Niveau 2 > Local technique. Les lignes peuvent répéter les informations du site ou les laisser vides.

# Lieux : arborescence des sites, page d'un site et emplacements (location 1.2, P11) (machine, à relire par un locuteur natif).
nav-places = Lieux
nav-group-more = Plus
route-title-places = Lieux
route-title-place-view = Lieu
search-entity-type-sites = Sites
search-entity-type-site-locations = Emplacements
search-global-filter-places = Lieux
places-title = Lieux
places-add = Ajouter
places-add-place = Ajouter un lieu
places-find = Trouver un lieu
places-find-none = Aucun lieu nommé « { $query } ».
places-segment-label = Afficher
places-segment-sites = Sites
places-segment-jobs = Interventions
places-empty = Rien ici pour le moment. Les lieux apparaissent quand les interventions et les équipements reçoivent une adresse.
places-choose = Choisissez un lieu pour voir où il se trouve et ce qui s’y trouve.
places-archived = Archivé
places-archived-note = Archivé. Il reste dans l’historique et n’est plus proposé dans les sélecteurs.
places-show-archived = { $count ->
        [one] Afficher 1 site archivé
       *[other] Afficher { $count } sites archivés
    }
places-hide-archived = Masquer les sites archivés
places-only-on-map = Afficher seulement ce qui est sur la carte
places-no-fixed-address = Pas d’adresse fixe
places-site-home = Un domicile
places-job-address = Une adresse
places-count-assets = { $count ->
        [one] 1 équipement
       *[other] { $count } équipements
    }
places-count-open-tickets = { $count ->
        [one] 1 ticket ouvert
       *[other] { $count } tickets ouverts
    }
places-count-other-jobs = { $count ->
        [one] 1 autre intervention ici
       *[other] { $count } autres interventions ici
    }
places-count-standins = { $count ->
        [one] 1 remplaçant
       *[other] { $count } remplaçants
    }
places-count-sites = { $count ->
        [one] 1 site
       *[other] { $count } sites
    }
places-count-jobs = { $count ->
        [one] 1 intervention
       *[other] { $count } interventions
    }
places-count-jobs-today = { $count ->
        [one] 1 intervention aujourd’hui
       *[other] { $count } interventions aujourd’hui
    }
places-jobs-earlier = Plus tôt
places-jobs-today = Aujourd’hui
places-jobs-tomorrow = Demain
places-jobs-later = Plus tard
places-jobs-none = Sans date
places-jobs-here = Autres interventions ici
places-map-sites = Carte des sites
places-map-jobs = Carte des interventions ouvertes
places-map-of = Carte de { $name }
places-tree-expand = Afficher ce que contient { $name }
places-tree-collapse = Masquer ce que contient { $name }
places-sheet-resize = Redimensionner la liste
places-back-to-list = Retour à la liste
places-open-page = Ouvrir la page
places-open-ticket = Ouvrir le ticket
places-move-pin = Déplacer le repère
places-set-pin = Placer le repère
places-pin-title = Repère de { $name }
places-pin-use = Utiliser cet endroit
places-pin-remove = Retirer le repère
places-here-now = Ici en ce moment
places-inside = À l’intérieur
places-inside-empty = Aucun emplacement à l’intérieur pour le moment.
places-inside-add-short = Ajouter
places-save-failed = L’enregistrement a échoué. Réessayez.
places-off-title = Les lieux sont désactivés
places-off-body = Les lieux sont désactivés dans cet espace de travail. Ses sites et emplacements sont conservés et réapparaissent quand un administrateur réactive les lieux.
places-off-back = Retour au tableau de bord
places-missing-title = Ce lieu est introuvable
places-missing-body = Il a peut-être été supprimé, ou le lien est incorrect.
places-section-where = Où il se trouve
places-section-getting-in = Comment y accéder
places-notes-label = Accès
places-notes-hint = Stationnement, accueil, clés, personne à contacter. Réservé à l’équipe.
places-notes-add = Ajouter des notes sur l’accès
places-standins = Remplaçants ici
places-standin-since = depuis le { $date }
# MT: pending native review (fr-FR)
places-standin-for = pour { $original }
places-open-tickets = Tickets ouverts
places-assets = Équipements
places-assets-all = Tous
places-assets-by-location = Équipements par emplacement
places-assets-empty = Rien n’est enregistré ici.
places-assets-no-location = Sans emplacement
places-assets-show-all = Afficher les { $count }
places-fact-client = Client
places-fact-time-zone = Fuseau horaire
places-fact-contact = Contact
places-menu = Actions du lieu
places-menu-edit-site = Modifier le site
places-menu-arrange = Organiser l’intérieur
places-menu-archive = Archiver le site
places-menu-restore = Restaurer le site
places-menu-delete-location = Supprimer l’emplacement
places-archive-title = Archiver { $name } ?
places-archive-body = Il quitte l’arborescence et les sélecteurs. Son historique est conservé et il peut être restauré.
places-site-add-title = Ajouter un lieu
places-site-edit-title = Modifier le site
places-site-name = Nom
places-site-name-placeholder = Siège
places-site-name-required = Donnez un nom au lieu.
places-site-address = Adresse
places-site-street = Adresse
places-site-address-hint = Laissez l’adresse vide pour un lieu mobile, comme une camionnette.
places-site-city = Ville
places-site-region = Région
places-site-postal-code = Code postal
places-site-country = Pays
places-site-residential = C’est le domicile de quelqu’un
places-site-residential-hint = L’adresse d’un domicile reste réservée à l’équipe et est réduite à la ville si les données de cette personne sont effacées.
places-site-resident = Qui habite ici
places-site-resident-placeholder = Rechercher une personne
places-site-resident-hint = L’effacement des données de cette personne retrouve alors ce domicile, quelle que soit l’adresse indiquée.
places-homes-foot = { $count ->
        [one] { $count } domicile n’indique pas qui y habite
       *[other] { $count } domiciles n’indiquent pas qui y habite
    }
places-homes-all = Afficher tous les sites
places-inside-title = À l’intérieur de { $name }
places-inside-tabs = Que faire
places-inside-tab-arrange = Organiser
places-inside-tab-type = Saisir
places-inside-tab-catalogue = Catalogue
places-inside-tab-assets = Depuis les équipements
places-inside-none = Rien à l’intérieur pour le moment. Ajoutez des emplacements en les saisissant, depuis le catalogue, ou à partir de ce qu’indiquent déjà les équipements.
places-inside-type-label = Emplacements dans { $name }
places-inside-type-hint = Un par ligne. Indentez une ligne pour la placer dans celle du dessus. Une liste collée fonctionne aussi.
places-inside-type-placeholder = Niveau 1
      Accueil
      Studio A
    Niveau 2
places-inside-add = Ajouter les emplacements
places-inside-add-count = { $count ->
        [one] Ajouter 1 emplacement
       *[other] Ajouter { $count } emplacements
    }
places-inside-added = { $count ->
        [one] 1 emplacement ajouté.
       *[other] { $count } emplacements ajoutés.
    }
places-inside-added-reused = { $count } ajoutés. { $reused } existaient déjà.
places-inside-moved-assets = { $count ->
        [one] 1 équipement déplacé.
       *[other] { $count } équipements déplacés.
    }
places-inside-catalogue-hint = Choisissez un modèle, cochez ce que ce lieu possède et renommez ce que vous voulez. Seuls les éléments cochés sont ajoutés.
places-inside-catalogue-name = Nom pour { $name }
places-inside-assets-hint = Emplacements saisis sur les équipements qui ne sont pas encore sur un site. Cochez ceux qui se trouvent dans { $name }.
places-inside-assets-none = Chaque équipement avec un emplacement saisi est déjà sur un site.
places-inside-assets-move = Déplacer aussi ces équipements ici
places-inside-assets-move-hint = Seulement les équipements qui ne sont pas encore sur un site. Le texte reste sur chaque équipement comme note.
places-inside-move-up = Monter { $name }
places-inside-move-down = Descendre { $name }
places-inside-move-in = Placer { $name } dans celui du dessus
places-inside-move-out = Sortir { $name } d’un niveau
places-inside-rename = Renommer { $name }
places-inside-done = Terminé
places-inside-delete-title = Supprimer { $name } ?
places-inside-delete-body = Les équipements et tickets placés ici restent sur le site. Cette action est irréversible.
places-inside-delete-body-inside = { $count ->
        [one] L’emplacement qu’il contient est aussi supprimé. Les équipements et tickets qui s’y trouvent restent sur le site. Cette action est irréversible.
       *[other] Les { $count } emplacements qu’il contient sont aussi supprimés. Les équipements et tickets qui s’y trouvent restent sur le site. Cette action est irréversible.
    }
places-timeline = Chronologie
places-timeline-filter = Afficher dans la chronologie
places-timeline-filter-all = Tout
places-timeline-filter-moves = Déplacements
# MT: pending native review (fr-FR)
places-timeline-filter-standins = Remplaçants
places-timeline-filter-tickets = Tickets
places-timeline-filter-work = Travaux
places-timeline-filter-changes = Modifications
places-timeline-empty = Rien ne s’est encore passé ici.
places-timeline-older = Afficher les plus anciens
places-timeline-an-asset = Un équipement
places-timeline-a-ticket = Un ticket
places-timeline-arrived = { $asset } est arrivé
places-timeline-arrived-from = { $asset } est arrivé de { $from }
places-timeline-left = { $asset } est parti
places-timeline-left-for = { $asset } est parti pour { $to }
places-timeline-moved = { $asset } a été déplacé
places-timeline-moved-to = { $asset } a été déplacé vers { $to }
places-timeline-from = depuis { $from }
places-timeline-work = Travaux sur { $asset }
places-timeline-added = Ajouté à Nosdesk
places-timeline-location-added = { $name } ajouté
places-timeline-archived = Archivé
places-timeline-restored = Restauré
# MT: pending native review (fr-FR)
places-timeline-standin-started = { $standin } remplace { $original }
# MT: pending native review (fr-FR)
places-timeline-standin-ended = { $standin } ne remplace plus { $original }
# MT: pending native review (fr-FR)
places-timeline-standin-days = { $count ->
    [one] { $count } jour
   *[other] { $count } jours
}
places-timeline-edited = Détails modifiés
places-timeline-changed = Modifié : { $what }
places-change-name = nom
places-change-address = adresse
places-change-pin = repère
places-change-notes = notes
places-change-code = code
places-change-kind = type
places-change-status = statut
places-change-time-zone = fuseau horaire
places-change-residential = marqueur de domicile
places-change-external-ref = référence
places-change-parent = position
places-catalogue-office = Bureau
places-catalogue-office-reception = Accueil
places-catalogue-office-meeting-room = Salle de réunion
places-catalogue-office-comms-room = Local technique
places-catalogue-office-store-room = Réserve
places-catalogue-office-kitchen = Cuisine
places-catalogue-levels = Étages
places-catalogue-levels-ground-floor = Rez-de-chaussée
places-catalogue-levels-level-1 = Niveau 1
places-catalogue-levels-level-2 = Niveau 2
places-catalogue-levels-basement = Sous-sol
places-catalogue-school = École
places-catalogue-school-front-office = Secrétariat
places-catalogue-school-block-a = Bâtiment A
places-catalogue-school-room-1 = Salle 1
places-catalogue-school-room-2 = Salle 2
places-catalogue-school-library = Bibliothèque
places-catalogue-school-hall = Grande salle
places-catalogue-broadcast = Audiovisuel
places-catalogue-broadcast-studio-a = Studio A
places-catalogue-broadcast-studio-b = Studio B
places-catalogue-broadcast-control-room = Régie
places-catalogue-broadcast-rack-room = Salle des baies
places-catalogue-broadcast-edit-suite = Salle de montage
places-catalogue-workshop = Atelier
places-catalogue-workshop-bench = Établi
places-catalogue-workshop-loan-shelf = Étagère de prêt
places-catalogue-workshop-quarantine = Quarantaine
places-catalogue-workshop-parts-store = Magasin de pièces

# Lieux : le sélecteur de lieu, le lieu d'un ticket et d'un équipement, les déplacements, les remplaçants et la ville dans Ma journée (location 1.2, P10) (machine, à relire par un locuteur natif).
place-picker-aria = Choisir un lieu
place-picker-title = Lieu
place-picker-back = Retour
place-picker-find = Trouver un lieu ou une adresse
place-picker-find-names = Trouver un lieu
place-picker-for = Pour { $name }
place-picker-address-home = Domicile
place-picker-address-work = Travail
place-picker-address-other = Autre adresse
place-picker-works-at = Travaille à
place-picker-sites = Sites
place-picker-more-sites = { $count ->
    [one] 1 autre site. Saisissez son nom pour le trouver.
   *[other] { $count } autres sites. Saisissez un nom pour en trouver un.
}
place-picker-more-matches = { $count ->
    [one] 1 autre résultat. Continuez à saisir pour préciser.
   *[other] { $count } autres résultats. Continuez à saisir pour préciser.
}
place-picker-recent = Récents
place-picker-drop-pin = Placer un repère sur la carte
place-picker-name-this = Nommer ce lieu
place-picker-search-addresses = Rechercher l’adresse « { $query } »
place-picker-no-match-search = Aucun lieu nommé « { $query } ». Rechercher parmi les adresses
place-picker-no-match = Aucun lieu nommé « { $query } ».
place-picker-use-typed = Utiliser « { $query } » tel que saisi
place-picker-addresses = Adresses
place-picker-searching = Recherche d’adresses en cours
place-picker-search-failed = La recherche d’adresses n’a pas répondu. Réessayez.
place-picker-search-in = Rechercher en { $country }
place-picker-precision-house = Numéro
place-picker-precision-house-unconfirmed = Numéro, approximatif : vérifiez la commune
place-picker-precision-street = Rue seulement, approximatif
place-picker-precision-town = Ville seulement, approximatif
place-picker-declined-po-box = Une boîte postale ne peut pas être placée sur une carte.
place-picker-declined-not-found-pin = Aucune adresse ne correspond. Vérifiez la rue, la ville et le code postal, ou placez un repère.
place-picker-declined-not-found-plain = Aucune adresse ne correspond. Vérifiez la rue, la ville et le code postal.
place-picker-declined-unreadable = Cela ne ressemble pas à une adresse. Essayez une rue, une ville et un code postal.
place-picker-declined-country-pin = La recherche d’adresses n’est pas encore disponible pour ce pays ({ $country }). Placez plutôt un repère.
place-picker-declined-country-plain = La recherche d’adresses n’est pas encore disponible pour ce pays ({ $country }).
place-picker-declined-country-unnamed-pin = La recherche d’adresses n’est pas encore disponible pour ce pays. Placez plutôt un repère.
place-picker-declined-country-unnamed-plain = La recherche d’adresses n’est pas encore disponible pour ce pays.
place-picker-declined-country-needed = Dans quel pays se trouve-t-elle ?
place-picker-declined-off = La recherche d’adresses n’est pas activée ici.
place-picker-empty = Aucun lieu pour l’instant. Trouvez un site par son nom, ou ajoutez-en un dans Lieux.
place-picker-empty-sites = Aucun site pour l’instant. Ajoutez-en un dans Lieux, puis choisissez-le ici.
place-picker-where-at = Où, à { $site } ?
place-picker-anywhere = N’importe où à { $site }
place-picker-use-place = Utiliser ce lieu
place-picker-pin-title = Placer un repère
place-picker-pin-hint = Déplacez la carte pour choisir l’endroit
place-picker-pin-exact = Un repère placé à la main est exact.
place-picker-use-where-i-am = Utiliser ma position
place-picker-locate-failed = Impossible de trouver votre position. Déplacez plutôt la carte.
place-picker-dropped-pin = Repère placé
place-picker-name-title = Nommer ce lieu
place-picker-name-label = Nom
place-picker-name-placeholder = Siège
place-picker-name-why = Un nom permet de le choisir à nouveau.
place-picker-name-why-site = Le lieu d’un équipement a besoin d’un nom, pour être retrouvé et choisi à nouveau.
place-picker-name-save = Enregistrer
place-picker-name-failed = Ce lieu n’a pas pu être enregistré. Réessayez.
ticket-place-heading = Lieu
ticket-place-add = Ajouter un lieu
ticket-place-change = Modifier
ticket-place-remove = Retirer le lieu
ticket-place-use = Utiliser pour cette intervention
ticket-place-update = Mettre à jour
ticket-place-keep = Conserver
ticket-place-site-moved = { $site } a déménagé le { $date }. Mettre à jour cette intervention ?
ticket-place-the-site = Le site
ticket-place-the-requester = le demandeur
ticket-place-suggested = Suggestion : adresse de { $name } ({ $kind })
ticket-place-suggested-plain = Suggestion : adresse du demandeur ({ $kind })
ticket-place-pin-only = Un repère sur la carte
ticket-place-open-place = Ouvrir ce lieu
ticket-place-call = Appeler { $name }
ticket-place-call-plain = Appeler
ticket-place-earlier-jobs = { $count ->
    [one] 1 autre intervention ici
   *[other] { $count } autres interventions ici
}
ticket-place-save-failed = Le lieu n’a pas pu être enregistré. Réessayez.
ticket-place-remove-failed = Le lieu n’a pas pu être retiré. Réessayez.
asset-place-heading = Lieu
asset-place-move = Déplacer
asset-place-set = Définir le lieu
asset-place-none = Pas encore de lieu
asset-place-away = Hors de son lieu habituel
asset-place-away-since = Hors de son lieu habituel depuis le { $date }
asset-place-now-at = Actuellement
asset-place-usually = D’habitude
asset-place-note = Emplacement saisi
asset-place-standing-in-for = Remplace temporairement
asset-place-is-standing-in = le remplace temporairement
asset-move-title = Déplacer { $name }
asset-move-title-many = { $count ->
    [one] Déplacer { $count } actif
   *[other] Déplacer { $count } actifs
}
asset-move-bulk-action = { $count ->
    [one] Déplacer { $count } actif
   *[other] Déplacer { $count } actifs
}
asset-move-back-many = Déplacer
asset-move-to = Vers
asset-move-to-placeholder = Choisir un lieu
asset-move-when = Quand
asset-move-note = Note
asset-move-note-placeholder = Facultatif
asset-move-usual = C’est désormais son lieu habituel
asset-move-usual-many = C’est désormais leur lieu habituel
asset-move-usual-on = Ce lieu devient celui où il se trouve d’habitude.
asset-move-usual-off = Un déplacement temporaire : son lieu habituel ne change pas.
# MACHINE TRANSLATION, pending native review
asset-move-usual-on-many = Ce lieu devient celui où ils se trouvent d’habitude.
asset-move-usual-off-many = Un déplacement temporaire : leurs lieux habituels ne changent pas.
asset-move-submit = Déplacer
asset-move-failed = Ce déplacement n’a pas pu être enregistré. Réessayez.
asset-move-already-there = { $name } se trouve déjà à { $place }.
asset-move-done-many = { $count ->
    [one] { $count } actif déplacé
   *[other] { $count } actifs déplacés
}
asset-move-done-many-some = { $moved } déplacés, { $there } déjà sur place
asset-standin-something = Un élément
asset-standin-this-asset = cet actif
asset-standin-end = Terminer le remplacement
asset-standin-end-title = Terminer le remplacement temporaire
asset-standin-end-return-original = Remettre { $asset } à son lieu habituel
asset-standin-end-return-standin = Renvoyer { $standin } à son lieu habituel
asset-standin-end-hint = Décochez une ligne pour laisser cet élément où il est.
# MACHINE TRANSLATION, pending native review
asset-standin-end-nothing-to-return = Les deux restent où ils sont, car aucun n’a de lieu habituel où retourner.
asset-standin-end-failed = Le remplacement n’a pas pu être terminé. Réessayez.
asset-standin-where-going = Où va-t-il ?
asset-standin-where-going-placeholder = Choisir un lieu, ou le laisser où il est
asset-standin-where-going-clear = Effacer le lieu
asset-standin-while-away = Remplaçant pendant son absence
asset-standin-find = Trouver un actif
asset-standin-none-found = Aucun actif disponible ne correspond.
asset-standin-change = Modifier
asset-standin-describe-instead = Pas dans Nosdesk ? Décrivez-le plutôt
asset-standin-choose-instead = Choisir plutôt un actif
asset-standin-describe-label = Décrire le remplaçant
asset-standin-describe-placeholder = Location chez Videocraft, numéro de série 88214
asset-standin-described-hint = Une seule ligne. Elle apparaît sur { $asset } et sur le lieu, sans page propre.
asset-standin-goes-to = Va à { $place }, où se trouve { $asset } actuellement.
asset-standin-goes-nowhere = { $asset } n’a pas encore de lieu : le remplaçant reste où il est.
asset-standin-set-status = Passer { $standin } à En service
asset-standin-copy-assignment = Lui attribuer aussi l’utilisateur principal et les groupes de { $asset }
asset-standin-return-usual = Remettre { $asset } à { $place }
asset-standin-return-end = Terminer le remplacement : renvoyer { $standin } à { $place }
asset-standin-return-end-came-from = Terminer le remplacement : renvoyer { $standin } d’où il vient
asset-standin-return-end-described = Terminer le remplacement : { $standin }
asset-standin-return-hint = Laissez le remplacement décoché pour garder { $standin } sur place jusqu’à ce que quelqu’un le récupère.
asset-standin-timeline-left-for-repair = Parti en réparation. { $standin } le remplace
asset-standin-timeline-returned-ended = De retour à { $place }. Remplacement terminé
asset-standin-timeline-ended-returned = Remplacement terminé. De retour à { $place }
asset-standin-timeline-became-replacement = Devenu le remplaçant définitif de { $original }
asset-standin-timeline-replaced-by-standin = Remplacement terminé. { $standin } est devenu le remplaçant définitif
asset-standin-timeline-cancelled = Remplacement annulé
asset-standin-timeline-route = { $from } → { $to }
places-timeline-standin-left-for-repair = { $original } est parti en réparation. { $standin } le remplace
places-timeline-standin-became-replacement = { $standin } est devenu le remplaçant définitif de { $original }
# P10, My day town line: no new keys. The Maps control and the row menu reuse location-map-open-in-maps.
# End of location 1.2, P10.

# Lieux 1.2 : les suggestions de la carte d'un ticket et le marqueur de domicile sur une adresse ou une épingle (machine, à relire par un locuteur natif).
ticket-place-suggested-work = Suggestion : le lieu de travail de { $name }
ticket-place-suggested-work-plain = Suggestion : le lieu de travail du demandeur
ticket-place-suggested-client-site = Suggestion : le seul site de { $client }
ticket-place-suggested-client-site-plain = Suggestion : le seul site de son client
ticket-place-home = C’est le domicile de quelqu’un
ticket-place-home-hint = Seule l’équipe voit cette adresse. Si les données du demandeur sont effacées, un domicile est réduit à sa ville. Une entreprise est conservée, sauf si c’est aussi l’adresse de son domicile.
ticket-place-marker-failed = Le lieu n’a pas pu être marqué. Réessayez.
# End of location 1.2, card suggestions and home marker.

# Lieux 1.2 : le lieu de travail d'une personne, sur sa page, dans la liste des personnes et dans l'import des personnes (machine, à relire par un locuteur natif).
user-work-title = Travail
user-work-site-title = Travaille à
user-work-site-placeholder = Choisir un site
user-work-site-clear = Effacer le lieu de travail
user-work-site-none = Non défini
user-work-site-hint = Ses tickets proposent d’abord ce lieu.
user-work-site-archived = Ce site est archivé. Il reste ici, et ses tickets ne le proposent plus.
user-work-site-save-failed = Le lieu de travail n’a pas pu être enregistré. Réessayez.
user-mgmt-column-works-at = Travaille à
import-field-users-works-at = Travaille à
# End of location 1.2, where someone works.

# Clients : les organisations qu'un espace de travail sert, leur page et leurs domaines, et le client d'une personne, d'un site, d'un équipement et d'un ticket (location 1.2, P15) (machine, à relire par un locuteur natif).
nav-clients = Clients
route-title-clients = Clients
route-title-client-view = Client
search-entity-type-clients = Clients
clients-title = Clients
clients-add = Ajouter un client
clients-find = Trouver un client
clients-find-none = Aucun client nommé « { $query } ».
clients-empty-title = Pas encore de client
clients-empty-body = Un client est une organisation pour laquelle vous travaillez. Son nom figure sur ses sites, ses personnes, ses équipements et ses tickets : vous voyez tout ce qui le concerne au même endroit, et vous distinguez le « Siège » de deux clients.
clients-first-note = Dès que vous ajoutez un client, les demandeurs ne voient que les sites de leur propre client. Les sites qui n'appartiennent à aucun client ne sont alors visibles que par l'équipe.
clients-col-name = Nom
clients-col-sites = Sites
clients-col-people = Personnes
clients-col-assets = Équipements
clients-col-open-tickets = Tickets ouverts
clients-count-sites = { $count ->
        [one] 1 site
       *[other] { $count } sites
    }
clients-count-people = { $count ->
        [one] 1 personne
       *[other] { $count } personnes
    }
clients-holds-nothing = Rien pour l'instant
clients-holds-nothing-long = Rien ne porte encore le nom de ce client. Donnez-lui un site, des personnes, des équipements ou des tickets.
clients-show-archived = { $count ->
        [one] Afficher 1 client archivé
       *[other] Afficher { $count } clients archivés
    }
clients-hide-archived = Masquer les clients archivés
clients-show-all = Tout afficher ({ $count })
clients-save-failed = Cette modification n'a pas pu être enregistrée. Réessayez.
clients-form-add-title = Ajouter un client
clients-form-edit-title = Modifier le client
clients-form-name = Nom
clients-form-name-placeholder = Acme Fret
clients-form-name-required = Donnez un nom au client.
clients-form-name-taken = Un autre client porte déjà ce nom.
clients-form-code = Code
clients-form-code-hint = Un nom court pour les listes, comme ACME. Facultatif.
clients-form-code-taken = Un autre client a déjà ce code.
clients-form-notes = Notes
clients-form-notes-hint = Pour l'équipe uniquement : contrats, qui appeler, tout ce qui est utile à savoir.
clients-notes-add = Ajouter des notes sur ce client
clients-archived-note = Archivé. Ses sites, personnes, équipements et tickets gardent son nom, mais il n'apparaît plus dans les sélecteurs et ses domaines ne font plus entrer personne.
clients-menu = Actions sur le client
clients-menu-edit = Modifier les informations
clients-menu-domains = Modifier les domaines
clients-menu-archive = Archiver
clients-menu-restore = Restaurer
clients-archive-title = Archiver { $name } ?
clients-archive-body = Il disparaît des sélecteurs et de la recherche. Tout ce qui porte son nom le garde, et ses domaines ne font plus entrer personne. Vous pourrez le restaurer plus tard.
clients-missing-title = Ce client n'est pas ici
clients-missing-body = Il a peut-être été supprimé, ou vous n'y avez pas accès.
clients-sites = Sites
clients-sites-empty = Pas encore de site.
clients-add-site = Ajouter un site
clients-people = Personnes
clients-people-source-domain = { $count ->
        [one] 1 entrée par son domaine de messagerie
       *[other] { $count } entrées par leur domaine de messagerie
    }
clients-people-source-manual = { $count ->
        [one] 1 ajoutée par l'équipe
       *[other] { $count } ajoutées par l'équipe
    }
clients-people-source-import = { $count ->
        [one] 1 issue d'une importation
       *[other] { $count } issues d'une importation
    }
clients-people-source-directory = { $count ->
        [one] 1 issue de l'annuaire
       *[other] { $count } issues de l'annuaire
    }
clients-fact-code = Code
clients-fact-external-ref = Référence externe
clients-fact-source = Provenance
clients-fact-source-import = Une importation
clients-fact-added = Ajouté le
clients-picker-none = Aucun client
clients-picker-archived = { $name } (archivé)
clients-picker-find = Trouver un client
clients-picker-no-match = Aucun client ne correspond.
clients-domains-heading = Domaines
clients-domains-add-short = Ajouter
clients-domains-rule = Les personnes ayant une adresse vérifiée sur ces domaines rejoignent ce client automatiquement.
clients-domains-empty = Ajoutez les domaines de messagerie du client : les personnes ayant une adresse vérifiée sur ces domaines le rejoignent automatiquement.
clients-domains-title = Domaines de { $client }
clients-domains-explain = Les personnes dont l'adresse e-mail est sur l'un de ces domaines rejoignent { $client } dès que cette adresse est vérifiée ici : elles se sont connectées avec, ont répondu à un e-mail envoyé à cette adresse, ou votre fournisseur de connexion ou votre annuaire s'en porte garant. En attendant, elles patientent et rejoignent le client dès que c'est le cas. Personne n'est retiré d'un autre client.
clients-domains-archived = { $client } est archivé : ses domaines ne font entrer personne tant qu'il n'est pas restauré.
clients-domains-add-label = Ajouter un domaine
clients-domains-add-placeholder = example.com
clients-domains-add = Ajouter
clients-domains-remove = Retirer { $domain }
clients-domains-none = Aucun domaine. Seule l'équipe peut ajouter des personnes à ce client.
clients-domains-not-a-domain = « { $domain } » n'est pas un domaine.
clients-domains-check-failed = Impossible de vérifier cette modification. Réessayez.
clients-domains-joining = { $count ->
        [one] 1 personne rejoint { $client } maintenant
       *[other] { $count } personnes rejoignent { $client } maintenant
    }
clients-domains-waiting = { $count ->
        [one] 1 rejoindra une fois son adresse vérifiée
       *[other] { $count } rejoindront une fois leur adresse vérifiée
    }
clients-domains-elsewhere = { $count ->
        [one] 1 reste dans un autre client
       *[other] { $count } restent dans un autre client
    }
clients-domains-nobody-yet = Personne ici n'a encore d'adresse sur ce domaine.
clients-domains-leaving = { $count ->
        [one] 1 personne entrée par { $domains } quitte { $client }.
       *[other] { $count } personnes entrées par { $domains } quittent { $client }.
    }
clients-domains-removed-nobody = Personne n'est entré par { $domains }, donc personne ne part.
clients-domains-joined = { $count ->
        [one] 1 personne a rejoint { $client }.
       *[other] { $count } personnes ont rejoint { $client }.
    }
clients-domains-left = { $count ->
        [one] 1 personne a quitté { $client }.
       *[other] { $count } personnes ont quitté { $client }.
    }
places-our-places = Nos lieux
places-client-label = Client
places-client-no-sites = Pas encore de site
places-add-client = Ajouter un client
places-site-client = Client
places-site-client-hint = À qui appartient le site. Un demandeur voit les sites de son propre client.
user-client-title = Client
user-client-hint = Le client auquel cette personne appartient ici. Elle peut aussi le rejoindre par son domaine de messagerie vérifié.
user-client-set-by-hand = Défini à la main : elle reste dans { $client }, quel que soit son domaine de messagerie.
asset-client-heading = Client
asset-client-none = À nous
asset-client-hint = À qui appartient l'équipement, où qu'il se trouve.
asset-client-save-failed = Le client n'a pas pu être enregistré. Réessayez.
asset-move-client-hint = Repris du site la première fois que l'équipement reçoit un lieu. Les déplacements suivants n'y touchent pas.
ticket-detail-prop-client = Client
admin-rule-conditions-field-ticket-client = Client
admin-rule-conditions-field-ticket-requester-client = Client du demandeur
admin-rule-conditions-field-ticket-client-id = Client
# End of location 1.2, P15.

# Lieux : les cartes. La carte sous l'adresse d'une personne, et Ma journée à côté de sa carte (location 1.2, P12) (machine, à relire par un locuteur natif).
user-addresses-show-map = Afficher la carte
user-addresses-hide-map = Masquer la carte
user-addresses-not-placed = Impossible de situer cette adresse sur la carte.
user-addresses-drop-pin = Placer un repère
user-addresses-pin-failed = Ce repère n’a pas pu être enregistré. Réessayez.
plan-day-show-map = Afficher la journée sur une carte
plan-day-show-list = Afficher la journée en liste seule
plan-day-map-label = Les tâches du jour, numérotées dans l’ordre de la journée
plan-row-pin = Repère { $order } sur la carte
job-place-suggested = Suggestion : { $place }
location-map-pin-suggested = { $name }, suggestion
places-job-suggested = Suggestion. Ouvrez le ticket pour l’utiliser.
plan-day-map-unplaced =
    { $count ->
        [one] 1 tâche n’a pas de repère sur la carte.
       *[other] { $count } tâches n’ont pas de repère sur la carte.
    }
# End of location 1.2, P12.
# Lieux 1.2, P21 : la page des crédits de la carte et Administration > Lieux (machine, à relire par un locuteur natif).
location-map-credits-link = Crédits
route-title-place-credits = Crédits de la carte
route-title-admin-places = Lieux
admin-nav-places-title = Lieux
admin-nav-places-description = La carte, la recherche d'adresses et leurs crédits
place-credits-map-heading = La carte
place-credits-map-data = Données cartographiques
place-credits-basemap = Fond de carte
place-credits-landcover = Occupation du sol
place-credits-renderer = Dessinée par
place-credits-tiles-from = Tuiles depuis
place-credits-map-tiles = Tuiles de carte
place-credits-maps-off = Les cartes sont désactivées sur ce serveur.
place-credits-tiles-off = Non configurées sur ce serveur.
place-credits-archive = Archive { $version }
place-credits-packs-heading = Recherche d'adresses
place-credits-no-packs = Ce serveur n'a aucun paquet d'adresses.
place-credits-pack-no-notice = Aucune mention n'accompagne ce paquet.
place-credits-pack-sources = Toutes les sources
place-credits-privacy-heading = Confidentialité
place-credits-privacy-tiles = Chaque carte charge ses tuiles depuis { $host }, qui voit votre adresse IP et la zone affichée. Aucune adresse, aucun nom ni aucun ticket n'est envoyé.
place-credits-privacy-tile-logs = Ses journaux ne conservent pas les chemins des tuiles.
place-credits-privacy-policy = Politique de confidentialité de Nosdesk
place-credits-privacy-search = S'exécute sur ce serveur. Les adresses ne sont envoyées nulle part.
place-credits-privacy-open-in-maps = Envoie l'adresse à Apple Plans ou Google Maps uniquement quand vous le choisissez.
admin-places-title = Lieux
admin-places-description = La carte, la recherche d'adresses et leurs crédits.
admin-places-workspace-heading = Cet espace de travail
admin-places-map = Carte
admin-places-map-on-desc = Activée. Les cartes chargent leurs tuiles depuis { $host }, et ce serveur situe les adresses, les sites et les tâches ouvertes.
admin-places-map-on-no-tiles-desc = Activée. Ce serveur situe les adresses, les sites et les tâches ouvertes.
admin-places-map-off-desc = Désactivée. Ni cartes, ni recherche d'adresses, ni requêtes de tuiles.
admin-places-map-not-offered = Indisponible : les cartes sont désactivées sur ce serveur.
admin-places-area = Lieux dans la barre latérale
admin-places-area-desc = Masqué le range sous Plus. Les lieux fonctionnent dans les deux cas.
admin-places-area-shown = Affiché
admin-places-area-tucked = Masqué
admin-places-country = Pays par défaut
admin-places-country-from-regional = D'après les paramètres régionaux de l'espace de travail
admin-places-country-change = Modifier dans les paramètres régionaux
admin-places-country-from-locale = D'après la langue de l'espace de travail
admin-places-country-from-only = Le seul pays doté d'un paquet d'adresses
admin-places-country-not-covered = Ce serveur n'a aucun paquet d'adresses pour ce pays
admin-places-country-none = Aucun
admin-places-country-none-desc = Une adresse sans pays demande dans quel pays chercher.
admin-places-feature-error = Cette modification n'a pas pu être enregistrée. Réessayez.
admin-places-server-heading = Ce serveur
admin-places-server-maps = Cartes
admin-places-on = Activé
admin-places-off = Désactivé
admin-places-not-read = Non lu tant que les cartes sont désactivées
admin-places-server-tiles = Tuiles de carte
admin-places-tiles-off = Non configurées : aucune carte n'est dessinée
admin-places-server-archive = Archive des tuiles
admin-places-server-packs = Paquets d'adresses
admin-places-packs-folder-unset = Aucun dossier de paquets défini
admin-places-packs-folder-unreadable = Le dossier des paquets est illisible
admin-places-packs-none = Aucun paquet dans le dossier
admin-places-packs-count =
    { $packs ->
        [one] 1 paquet
       *[other] { $packs } paquets
    } pour { $countries ->
        [one] 1 pays
       *[other] { $countries } pays
    }
admin-places-hint-enabled = Mettez-le à true pour dessiner des cartes et chercher des adresses.
admin-places-hint-tile-base = Non défini, il vaut https://maps.nosdesk.com. Vide, il désactive les tuiles.
admin-places-hint-archive = Ne le définissez que pour passer à une archive plus récente sur l'hôte des tuiles.
admin-places-hint-packs = Un dossier de fichiers .pack, chacun accompagné de son .NOTICE.txt.
admin-places-server-privacy = Confidentialité
admin-places-privacy-tiles = Les requêtes de tuiles vont à { $host }, qui voit l'adresse IP de chaque personne et la zone affichée.
admin-places-restart = Ces réglages sont définis dans l'environnement du serveur et lus à son démarrage. Redémarrez-le après une modification.
admin-places-packs-heading = Paquets d'adresses
admin-places-credits-link = Crédits et mentions
admin-places-pack-licence-in-notice = Licence dans sa mention
admin-places-pack-no-notice = Aucune mention. Ajoutez { $file } à côté du paquet.
admin-places-packs-empty = Aucun paquet : les adresses ne sont pas recherchées.
admin-places-skipped-unreviewed = Non utilisé : ses sources n'ont pas été validées.
admin-places-skipped-unreadable = Non utilisé : cette version de Nosdesk ne peut pas le lire.
admin-places-backfill-heading = Situés sur la carte
admin-places-backfill-addresses = Adresses des personnes
admin-places-backfill-sites = Sites
admin-places-backfill-jobs = Tâches ouvertes
admin-places-backfill-status = Recherche en arrière-plan
admin-places-backfill-none = Rien à situer
admin-places-backfill-placed = { $count } situés
admin-places-backfill-waiting = { $count } en attente
admin-places-backfill-not-found = { $count } introuvables
admin-places-backfill-walking = Recherche en cours
admin-places-backfill-walked = Dernière recherche { $at }
admin-places-backfill-not-walked = Pas encore recherché
admin-places-retry = Chercher de nouveau
admin-places-retry-desc =
    { $count ->
        [one] Cherche de nouveau dans les paquets le lieu introuvable, comme après l'ajout d'un paquet.
       *[other] Cherche de nouveau dans les paquets les { $count } lieux introuvables, comme après l'ajout d'un paquet.
    }
admin-places-retried =
    { $count ->
        [one] 1 lieu sera recherché de nouveau dans la minute.
       *[other] { $count } lieux seront recherchés de nouveau dans la minute.
    }
admin-places-retry-error = La recherche n'a pas pu être lancée. Réessayez.
admin-places-map-on-title = Activer la carte ?
admin-places-map-on-message = Ce serveur situe sur la carte les adresses, les sites et les tâches ouvertes de l'espace de travail. Les cartes chargent leurs tuiles depuis { $host }, qui voit l'adresse IP de chaque personne et la zone affichée.
admin-places-map-on-message-no-tiles = Ce serveur situe sur la carte les adresses, les sites et les tâches ouvertes de l'espace de travail.
admin-places-map-on-confirm = Activer
admin-places-map-off-title = Désactiver la carte ?
admin-places-map-off-message = Les cartes et la recherche d'adresses s'arrêtent pour cet espace de travail. Les repères déjà placés sont conservés, et masqués.
admin-places-map-off-confirm = Désactiver
# End of location 1.2, P21.

# Lieux 1.2 : les emplacements saisis sur les équipements avant les lieux, classés en sites et en emplacements depuis Lieux, et l'export des sites à côté de l'import (machine, à relire par un locuteur natif).
places-empty-typed = Vos équipements indiquent déjà où ils se trouvent, en texte : { $names ->
        [one] { $names } emplacement
       *[other] { $names } emplacements
    } pour { $assets ->
        [one] { $assets } équipement
       *[other] { $assets } équipements
    }. Classez-les en sites et en emplacements pour les voir ici.
places-typed-sort = Classer les emplacements saisis
places-typed-foot = { $count ->
        [one] { $count } emplacement saisi à classer
       *[other] { $count } emplacements saisis à classer
    }
places-typed-title = Emplacements saisis
places-typed-hint = Les équipements qui ne sont pas encore sur un site, selon l’emplacement saisi sur chacun. Placez des noms dans un site, ou faites de l’un d’eux un site à part entière. Les équipements y sont déplacés, et le texte saisi reste sur chacun comme note.
places-typed-none = Tout est classé. Chaque équipement avec un emplacement saisi est sur un site.
places-typed-put-inside = Placer dans un site
places-typed-put-inside-count = { $count ->
        [one] En placer { $count } dans un site
       *[other] En placer { $count } dans un site
    }
places-typed-make-site = En faire un site
places-typed-leave-hint = Cochez un seul nom pour en faire un site. Ce que vous laissez garde son texte saisi et reste dans cette liste.
places-typed-site-title = Faire de « { $text } » un site
places-typed-site-hint = { $count ->
        [one] { $count } équipement indique « { $text } ». Il est déplacé vers le nouveau site, qui devient son lieu habituel.
       *[other] { $count } équipements indiquent « { $text } ». Ils sont déplacés vers le nouveau site, qui devient leur lieu habituel.
    }
places-typed-address-add = Ajouter une adresse (facultatif)
places-typed-address-clear = Retirer l’adresse
places-typed-address-hint = Laissez vide pour un lieu sans adresse fixe. Vous pourrez en ajouter une plus tard.
places-typed-name-taken = Un autre site porte déjà ce nom. Donnez-en un autre à celui-ci, ou revenez en arrière pour déplacer ses équipements vers ce site.
places-typed-back = Retour
places-typed-make-site-save = Créer le site
places-typed-done-inside = { $count ->
        [0] Ajouté à { $place }. Aucun équipement à déplacer.
        [one] Ajouté à { $place }, et 1 équipement y a été déplacé.
       *[other] Ajouté à { $place }, et { $count } équipements y ont été déplacés.
    }
places-typed-done-site = { $count ->
        [0] { $site } est maintenant un site. Aucun équipement à déplacer.
        [one] { $site } est maintenant un site, et 1 équipement y a été déplacé.
       *[other] { $site } est maintenant un site, et { $count } équipements y ont été déplacés.
    }
places-typed-move-to = Déplacer vers { $site }
places-typed-done-move = { $count ->
        [0] Aucun équipement à déplacer vers { $site }.
        [one] 1 équipement déplacé vers { $site }.
       *[other] { $count } équipements déplacés vers { $site }.
    }
place-picker-find-address = Rechercher une adresse
place-picker-type-address = Saisir l’adresse
place-picker-empty-address = Saisissez l’adresse pour la garder telle quelle.
import-export-sites = Exporter les sites
import-export-sites-help = Ou partez des sites existants : Exporter les sites les enregistre dans ces colonnes, à modifier puis à réimporter.
import-export-sites-failed = Les sites n’ont pas pu être exportés. Réessayez.
# End of location 1.2, typed locations and the sites export.

# MACHINE TRANSLATION, pending native review
## Effacer une personne : un contact de l'espace de travail, effacé par ses administrateurs.
person-erased = Personne effacée
# Une personne qu'un demandeur ne connaît pas, citée dans une réponse qu'il peut lire.
person-unseen = Quelqu'un
person-erasure-action-title = Effacer { $name }
person-erasure-action-description = Son nom, ses adresses, sa photo, ses connexions et ses paramètres disparaissent immédiatement, sans délai de grâce ni annulation possible. Ses commentaires et pièces jointes restent, dissociés de cette personne.
person-erasure-button = Effacer
person-erasure-refused-held = Cette personne est en suspens. Levez la suspension pour l'effacer.
person-erasure-refused-account = Cette personne possède un compte Nosdesk au-delà de cet espace de travail ; elle ne peut pas encore être effacée ici.
person-erasure-refused-named-elsewhere = Les données d'un autre espace de travail mentionnent cette personne ; elle ne peut pas encore être effacée ici.
person-erasure-refused-absorbed = Ce contact a été fusionné avec un compte.
person-erasure-refused-already-erased = Cette personne a déjà été effacée.
person-erasure-hold-off = Aucune suspension. Une suspension empêche quiconque d'effacer cette personne, en cas de litige ou de procédure juridique.
person-erasure-hold-on = En suspens : { $reason }
person-erasure-hold-place = Suspendre
person-erasure-hold-release = Lever la suspension
person-erasure-hold-reason = Motif de la suspension
person-erasure-hold-failed = La suspension n'a pas pu être modifiée
person-erasure-done = Personne effacée
person-erasure-failed = La personne n'a pas pu être effacée
person-erasure-modal-title = Effacer cette personne ?
person-erasure-modal-warning = { $name } sera effacé(e) dès votre confirmation. Cette action est irréversible.
person-erasure-modal-removes = Cette action supprime :
person-erasure-modal-keeps = Cette action conserve, dissocié de cette personne et affiché comme « Personne effacée » :
person-erasure-item-identity = Son nom, sa photo, ses paramètres et { $addresses ->
    [one] { $addresses } adresse
   *[other] { $addresses } adresses
}
person-erasure-item-sessions = Ses connexions ({ $sessions ->
    [one] { $sessions } session
   *[other] { $sessions } sessions
})
person-erasure-item-tickets-deleted = { $count ->
    [one] { $count } ticket qu'elle a demandé
   *[other] { $count } tickets qu'elle a demandés
} (cet espace de travail les supprime)
person-erasure-item-comments = { $comments ->
    [one] { $comments } commentaire
   *[other] { $comments } commentaires
} et { $attachments ->
    [one] { $attachments } pièce jointe
   *[other] { $attachments } pièces jointes
}
person-erasure-item-tickets-kept = { $count ->
    [one] { $count } ticket qu'elle a demandé
   *[other] { $count } tickets qu'elle a demandés
}
person-erasure-open-tickets-kept = { $count ->
    [one] { $count } ticket qu'elle a demandé est encore ouvert. Il reste ouvert avec « Personne effacée » comme demandeur, et ne peut plus recevoir de réponse par e-mail.
   *[other] { $count } tickets qu'elle a demandés sont encore ouverts. Ils restent ouverts avec « Personne effacée » comme demandeur, et ne peuvent plus recevoir de réponse par e-mail.
}
person-erasure-open-tickets-deleted = { $count ->
    [one] { $count } ticket qu'elle a demandé est encore ouvert. Il est supprimé avec les autres.
   *[other] { $count } tickets qu'elle a demandés sont encore ouverts. Ils sont supprimés avec les autres.
}
person-erasure-cancel = Annuler
person-erasure-confirm = Effacer maintenant

admin-nav-erasures-title = Effacements
admin-nav-erasures-description = Les personnes effacées de cet espace de travail, chacune avec un certificat, et ce qu'un effacement fait de leurs tickets
route-title-admin-erasures = Effacements
erasures-title = Effacements
erasures-description = Chaque effacement conserve un certificat de ce qui a été supprimé et de ce qui reste dissocié. Les certificats contiennent des nombres, pas des noms.
erasures-settings-tickets-label = Tickets demandés par la personne
erasures-settings-tickets-keep = Conserver, dissociés
erasures-settings-tickets-delete = Supprimer
erasures-settings-tickets-keep-hint = Les tickets restent, avec « Personne effacée » comme demandeur.
erasures-settings-tickets-delete-hint = Les tickets sont supprimés avec leurs commentaires et fichiers, y compris ceux encore ouverts.
erasures-settings-save = Enregistrer
erasures-settings-saved = Paramètres d'effacement enregistrés
erasures-settings-save-failed = Les paramètres d'effacement n'ont pas pu être enregistrés
erasures-list-title = Personnes effacées
erasures-list-empty = Personne n'a été effacé de cet espace de travail.
erasures-actor-retention = Purge de conservation
erasures-certificate = Certificat
erasures-certificate-erased = Effacé
erasures-certificate-kept = Conservé
erasures-certificate-not-yet = Pas encore effacé
erasures-certificate-not-yet-hint = Une prochaine mise à jour de l'effacement les supprimera.
erasures-certificate-not-reached = Hors de portée
erasures-item-person-record = Fiche de la personne
erasures-item-addresses = Adresses ({ $count })
erasures-item-identity-records = Données d'identité ({ $count })
erasures-item-activity-records = Données d'activité ({ $count })
erasures-item-sessions = Sessions ({ $count })
erasures-item-photos = Photos ({ $count })
erasures-item-requested-tickets = Tickets demandés ({ $count })
erasures-item-comments = Commentaires ({ $count })
erasures-item-attachments = Pièces jointes ({ $count })
erasures-item-change-history = Historique des modifications
erasures-item-mail-copies = Copies des e-mails
erasures-item-mail-records = Enregistrements d'e-mails ({ $count })
erasures-item-original-messages = Messages d'origine ({ $count })
erasures-item-notifications = Notifications ({ $count })
erasures-item-searches = Recherches ({ $count })
erasures-item-homes = Domiciles, réduits à leur localité ({ $count })
erasures-item-home-addresses-on-tickets = Adresses personnelles sur des tickets, réduites à leur localité ({ $count })
erasures-item-mail-suppressions = Blocages d'e-mails ({ $count })
erasures-reason-content-unlinked = ce qu'elle a écrit reste, dissocié
erasures-reason-workspace-setting = conservé, selon le paramètre de l'espace de travail
erasures-reason-suppression-hashed = l'adresse reste bloquée, conservée uniquement sous forme de hachage à clé
erasures-not-reached-mail-already-delivered = E-mails déjà remis à d'autres personnes
erasures-not-reached-webhook-receivers = Copies déjà envoyées ailleurs par un webhook
erasures-not-reached-downloaded-exports = Exports déjà téléchargés
erasures-not-reached-backups = Sauvegardes, jusqu'à leur expiration

# MACHINE TRANSLATION, pending native review
## Paramètres : les groupes du registre, et les paramètres régionaux.
settings-group-workspace = Espace de travail
settings-group-people = Personnes
settings-group-tickets = Tickets
settings-group-email = E-mail et notifications
settings-group-portal = Portail
settings-group-assets = Ressources matérielles
settings-group-data = Données et intégrations
settings-group-server = Serveur
settings-group-account = Compte Nosdesk
admin-nav-regional-title = Paramètres régionaux
admin-nav-regional-description = Fuseau horaire, pays, langue et devise
admin-nav-team-title = Équipe
admin-nav-team-description = Le personnel de cet espace de travail et ses rôles
route-title-admin-regional = Paramètres régionaux
admin-regional-title = Paramètres régionaux
admin-regional-description = Le fuseau horaire, le pays, la langue et la devise de cet espace de travail.
admin-regional-heading = Région
admin-regional-never-set = Jamais défini. Ce sont les valeurs de départ de Nosdesk.
admin-regional-time-zone = Fuseau horaire
admin-regional-country = Pays
admin-regional-language = Langue
admin-regional-currency = Devise
admin-regional-not-set = Non défini
admin-regional-change = Modifier
admin-regional-done = Terminé
admin-regional-currency-follow = La devise du pays
admin-regional-country-follow = D’après la langue
admin-regional-effect-time-zone = Une échéance sans heure se termine à minuit dans ce fuseau horaire. { $count ->
    [0] Aucun ticket ouvert n'en a une.
    [one] 1 ticket ouvert en a une.
   *[other] { $count } tickets ouverts en ont une.
}
admin-regional-effect-sla = Les heures SLA suivent leur propre calendrier : { $name }, { $zone }.
admin-regional-effect-sla-link = Paramètres SLA
admin-regional-effect-language = Utilisée pour les e-mails aux personnes qui n'ont pas choisi de langue, et pour le nouveau personnel jusqu'à ce qu'il en choisisse une.
admin-regional-effect-currency = Utilisée pour un coût saisi sans devise.
admin-regional-save = Enregistrer
admin-regional-saved = Paramètres régionaux enregistrés
admin-regional-save-error = Les paramètres régionaux n'ont pas été enregistrés
admin-regional-load-error = Impossible de charger les paramètres régionaux
money-currency-pick = Devise
money-currency-pick-hint = Cet espace de travail n’a pas encore de devise. Un administrateur peut en définir une dans les paramètres régionaux.
money-currency-needed = Choisissez la devise de ce montant

# MACHINE TRANSLATION, pending native review
exchange-rates-about = environ { $amount }
exchange-rates-about-dated = environ { $amount } aux taux du { $date }
exchange-rates-about-stale = environ { $amount } aux taux du { $date }, non mis à jour depuis
exchange-rates-about-not-counting = { $about }, sans compter { $missing } (aucun taux)
admin-exchange-rates-heading = Taux de change
admin-exchange-rates-source = Convertir les totaux avec
admin-exchange-rates-source-off = Aucun taux
admin-exchange-rates-source-ecb = Taux quotidiens de la Banque centrale européenne
admin-exchange-rates-source-ecb-owner-only = Seul le propriétaire du serveur peut les choisir, car tout le serveur les récupère
admin-exchange-rates-source-manual = Uniquement les taux saisis ici
admin-exchange-rates-effect-off = Les totaux indiquent chaque devise séparément. Rien n'est récupéré.
admin-exchange-rates-effect-manual = Les totaux en d'autres devises affichent aussi un total approximatif, avec uniquement les taux saisis ici. Rien n'est récupéré.
admin-exchange-rates-effect-ecb = Les totaux en d'autres devises affichent aussi un total approximatif. Nosdesk récupère les taux de référence publics une fois par jour et n'envoie rien sur cet espace de travail. Derniers taux : { $date }.
admin-exchange-rates-effect-ecb-pending = Les totaux en d'autres devises affichent aussi un total approximatif. Nosdesk récupère les taux de référence publics une fois par jour et n'envoie rien sur cet espace de travail. La première récupération a lieu dans l'heure.
admin-exchange-rates-manual-heading = Taux saisis ici
admin-exchange-rates-manual-wins = Un taux saisi ici remplace le taux de référence pour les deux mêmes devises.
admin-exchange-rates-manual-only = Les totaux ne se convertissent qu'entre des devises qui ont un taux ici.
admin-exchange-rates-pair = 1 { $base } = { $rate } { $quote }
admin-exchange-rates-remove = Supprimer
admin-exchange-rates-currency = Devise
admin-exchange-rates-rate = Taux en { $quote }
admin-exchange-rates-rate-placeholder = 1.52
admin-exchange-rates-add = Ajouter un taux
admin-exchange-rates-needs-currency = Définissez la devise de l'espace de travail ci-dessus pour saisir des taux.
admin-exchange-rates-saved = Taux de change enregistrés
admin-exchange-rates-rate-saved = Taux enregistré
admin-exchange-rates-rate-removed = Taux supprimé
admin-exchange-rates-save-error = Les taux de change n'ont pas été enregistrés
admin-exchange-rates-source-default = Valeur par défaut de ce serveur ({ $source })
admin-exchange-rates-effect-ecb-stale = Les totaux en d'autres devises affichent aussi un total approximatif. Nosdesk récupère les taux de référence publics une fois par jour et n'envoie rien sur cet espace de travail. Derniers taux : { $date }, non mis à jour depuis.
# Aide : la page Aide, son formulaire, Vos demandes, l'e-mail de réponse et la liste de l'opérateur.
nav-help = Aide
help-page-title = Aide
help-page-description = Trouvez une réponse, signalez un problème, demandez une fonctionnalité ou demandez de l'aide. Ce que vous envoyez apparaît ci-dessous avec sa réponse.
help-row-docs-title = Rechercher dans la documentation
help-row-docs-description = Les pages de cet espace de travail
help-row-guide-title = Le guide Nosdesk
help-row-problem-title = Signaler un problème
help-row-problem-description = Quelque chose ne fonctionne pas ou semble incorrect
help-row-feature-title = Demander une fonctionnalité
help-row-feature-description = Quelque chose que Nosdesk ne fait pas encore
help-row-help-title = Obtenir de l'aide
help-row-help-description-hosted = Écrivez au support Nosdesk. La réponse arrive par e-mail et sur cette page.
help-row-help-description-self-hosted = Demandez aux personnes qui gèrent ce serveur. La réponse arrive par e-mail et sur cette page.
help-row-github-title = Nosdesk sur GitHub
help-row-github-description = Les tickets publics, où vivent les demandes du projet
help-terms = Nosdesk répond quand il le peut. Aucun délai de réponse n'est promis. Le support garanti est vendu séparément.
help-terms-link = Offres de support
help-account-questions = Pour votre compte, votre offre ou la facturation, écrivez à
help-requests-title = Vos demandes
help-requests-empty = Rien d'envoyé pour l'instant. Ce que vous envoyez depuis cette page apparaît ici, avec sa réponse.
help-requests-error = Impossible de charger vos demandes.
help-requests-sent = Envoyée le { $date }
help-requests-answer-label = Réponse du { $date }
help-requests-searched = Recherche : « { $query } »
help-requests-link = En savoir plus
help-requests-shipped-in = Livrée dans la version { $release }
help-requests-planned-for = Prévue pour la version { $release }
help-state-received = Reçue
help-state-seen = Lue
help-state-answered = Répondue
help-state-planned = Prévue
help-state-shipped = Livrée
help-state-declined = Refusée
help-kind-problem = Problème
help-kind-feature = Demande de fonctionnalité
help-kind-help = Aide
feedback-form-title-problem = Signaler un problème
feedback-form-title-feature = Demander une fonctionnalité
feedback-form-title-help = Obtenir de l'aide
feedback-form-label-problem = Que s'est-il passé ?
feedback-form-label-feature = Qu'aimeriez-vous que Nosdesk fasse ?
feedback-form-label-help = Pour quoi avez-vous besoin d'aide ?
feedback-form-placeholder-problem = ex. j'ai essayé d'enregistrer un commentaire et j'ai vu une bannière rouge ; j'étais sur le menu de l'assigné juste avant.
feedback-form-placeholder-feature = ex. envoyer un court questionnaire à la clôture d'un ticket
feedback-form-placeholder-help = ex. les réponses d'un client n'arrivent pas sur son ticket
feedback-form-hint = Une ou deux phrases suffisent.
feedback-form-context-problem-hosted = Nous joignons la page d'où vous venez, la version du build, et les dernières navigations et appels API. Le tout est envoyé à l'équipe Nosdesk.
feedback-form-context-problem-self-hosted = Nous joignons la page d'où vous venez, la version du build, et les dernières navigations et appels API. Le tout reste sur ce serveur, où ses administrateurs peuvent le lire.
feedback-form-to-hosted = Votre message est envoyé à l'équipe Nosdesk.
feedback-form-to-self-hosted = Votre message reste sur ce serveur, où ses administrateurs peuvent le lire.
feedback-form-cancel = Annuler
feedback-form-send = Envoyer
feedback-form-error = Envoi impossible. Veuillez réessayer dans un instant.
feedback-form-too-long = Ce texte est trop long pour être envoyé. Raccourcissez-le un peu.
feedback-answer-subject = { $from ->
    [hosted] Nosdesk a répondu
   *[other] Les administrateurs de ce serveur ont répondu
} à votre { $kind ->
    [problem] signalement de problème
    [feature] demande de fonctionnalité
   *[other] demande d'aide
}
feedback-answer-shipped-in = Livrée dans la version { $release }.
feedback-answer-shipped = Livrée.
feedback-answer-you-asked = Vous avez écrit :
feedback-answer-view = Vos demandes et leurs réponses : { $url }
admin-nav-bug-reports-title = Retours
admin-nav-bug-reports-description = Signalements de problèmes, demandes de fonctionnalités et demandes d'aide envoyés depuis la page Aide
route-title-admin-bug-reports = Retours
admin-bug-reports-title = Retours
admin-bug-reports-description = Ce que les personnes envoient depuis la page Aide, les plus récents en premier, pour tous les espaces de travail. Répondez à une demande pour définir son état ; la personne la voit dans Vos demandes et reçoit la réponse par e-mail.
admin-bug-reports-forbidden = Cette vue est réservée aux opérateurs de la plateforme.
admin-bug-reports-error-load = Échec du chargement des retours
admin-bug-reports-empty-title = Rien pour l'instant
admin-bug-reports-empty-description = Les signalements, demandes de fonctionnalités et demandes d'aide envoyés depuis la page Aide apparaîtront ici.
admin-bug-reports-anonymous = anon
admin-bug-reports-filter-label = Afficher
admin-bug-reports-filter-all = Tout
admin-bug-reports-filter-unread = Pas encore lus
admin-bug-reports-workspace = Espace de travail { $id }
admin-bug-reports-answered = Réponse : { $answer }
admin-bug-reports-answer = Répondre
admin-bug-reports-answer-title = Répondre à cette demande
admin-bug-reports-answer-state = État
admin-bug-reports-answer-text = Réponse
admin-bug-reports-answer-hint = La personne qui l'a envoyée voit l'état et la réponse dans Vos demandes, et reçoit la réponse par e-mail.
admin-bug-reports-answer-needs-state = Choisissez l'état répondue, prévue, livrée ou refusée pour écrire une réponse.
admin-bug-reports-answer-link = Lien
admin-bug-reports-answer-release = Version
admin-bug-reports-answer-save = Enregistrer
admin-bug-reports-answer-error = Impossible d'enregistrer la réponse.
admin-bug-reports-send-to-nosdesk = Envoyer à Nosdesk
admin-bug-reports-send-to-nosdesk-hint = Envoyer à Nosdesk ouvre un nouveau ticket public sur GitHub avec les mots de la demande et votre version de Nosdesk, rien d'autre. Relisez-le, puis publiez-le avec votre propre compte. Ce serveur n'envoie rien.

# MACHINE TRANSLATION, pending native review
## Configuration : l'état de l'espace de travail, en lignes libellé et valeur.
admin-nav-setup-title = Configuration
nav-setup = Configuration
ticket-list-first-turn-on-form = Activer le formulaire de demande
onboarding-progress-second-factor-title = Ensuite, votre second facteur
onboarding-progress-second-factor-subtitle = Votre compte administrateur est créé. Configurez un second facteur pour vous connecter.
admin-nav-setup-description = La configuration de l'espace de travail, d'un coup d'œil
route-title-admin-setup = Configuration
setup-title = Configuration
setup-load-error = Impossible de charger la configuration. Réessayez dans un instant.
setup-switching = Vous venez d'un autre helpdesk ?
setup-switching-link = Apportez vos données.
setup-checked = Vérifié { $when }
setup-email-title = E-mail
setup-email-write-to = Les clients écrivent à
setup-email-no-address = Aucune adresse configurée pour l'instant
setup-email-sent-from = Les réponses partent de
setup-email-no-sender = Pas encore d'adresse d'envoi, les réponses attendent donc
setup-email-new-mail = Les nouvelles demandes attendent dans
setup-email-new-mail-triage = Tri, sans responsable
setup-email-new-mail-triage-team = Les propriétaires et les administrateurs sont prévenus. La personne qui en prend une se l'attribue.
setup-email-new-mail-triage-solo = Vous êtes prévenu de chacune.
setup-email-route-link = Répartir les demandes automatiquement
setup-email-new-requests = Nouvelles demandes
setup-email-new-mail-rules = Réparties par { $count ->
    [one] une règle
   *[other] { $count } règles
}. Ce qu'elles n'attribuent pas attend dans Tri.
setup-email-rule-failed = { $rule } n'a pas pu attribuer { $count ->
    [one] une demande
   *[other] { $count } demandes
} la semaine dernière : { $reason }
setup-email-rule-failed-no-team-member = personne dans l'équipe ne peut traiter de tickets.
setup-email-rule-failed-ineligible = la personne indiquée ne peut pas recevoir de tickets.
setup-email-rule-failed-other = l'activité des règles en donne la raison.
setup-email-rule-trying-out = { $rule } est à l'essai : elle note ce qu'elle ferait et n'attribue rien.
setup-email-routing-undo = Désactivez une règle et les nouvelles demandes attendent de nouveau dans Tri.
setup-email-nothing-yet = Rien n'est encore arrivé.
setup-email-not-set-up = Aucun e-mail ne peut encore arriver.
setup-email-last-message = Dernier message { $when }.
setup-email-last-reply = Dernière réponse envoyée { $when }.
setup-notifications-title = Notifications
setup-notifications-new-requests = Les nouvelles demandes parviennent aux propriétaires et aux administrateurs
setup-notifications-by-push = sur leur téléphone
setup-notifications-by-email = par e-mail
setup-notifications-by-in-app = dans Nosdesk
setup-notifications-nobody = Personne n'est prévenu
setup-app-title = Application mobile
setup-app-in-use = Utilisée sur ce téléphone
setup-app-none = Installée sur aucun téléphone
setup-app-installed = Installée sur { $phones }
setup-app-iphone = un iPhone
setup-app-android = un téléphone Android
setup-team-title = Équipe
setup-team-only = { $name } seul
setup-team-staff = { $count ->
    [one] 1 membre de l'équipe
   *[other] { $count } membres de l'équipe
}
setup-team-with-invites = { $team }, { $count ->
    [one] 1 invitation en attente
   *[other] { $count } invitations en attente
} depuis le { $since }
setup-regional-title = Région
setup-regional-never-set = { $values }. Jamais confirmé
setup-features-title = Fonctionnalités
setup-features-sla-on = SLA activé
setup-features-sla-off = SLA désactivé
setup-features-all-shown = Toutes les fonctionnalités affichées, { $sla }
setup-features-tucked = { $names } rangés, { $sla }
setup-feature-projects = Projets
setup-feature-assets = Ressources matérielles
setup-feature-docs = Documentation
setup-feature-sizes = Tailles
setup-feature-recurrence = Tickets récurrents
setup-feature-costs = Coûts
setup-form-title = Formulaire de demande
setup-form-off = Formulaire public désactivé
setup-form-on = Activé, ouvert à toute personne ayant le lien
setup-form-on-confirmed = Activé, les expéditeurs confirment d'abord leur adresse
setup-sign-in-title = Connexion au portail
setup-sign-in-email-link = Lien par e-mail
setup-sign-in-with = Lien par e-mail et { $providers }
setup-imports-title = Apportez vos données
setup-imports-none = Rien n'a été importé
setup-imports-done = { $count ->
    [one] 1 import
   *[other] { $count } imports
}, le dernier le { $last }

## Setup flow

route-title-setup-flow = Configurer Nosdesk
setup-flow-back = Retour
setup-flow-skip = Passer la configuration
setup-flow-continue = Continuer
setup-flow-later = Configurer plus tard dans les Paramètres
setup-flow-start = Commencer à utiliser Nosdesk
setup-flow-done = Terminé
setup-flow-copy = Copier
setup-flow-copied = Copié
setup-flow-save-failed = L'enregistrement a échoué. Réessayez, ou configurez-le plus tard dans les Paramètres.

setup-flow-language-title = Langue et heure
setup-flow-language-body = Nosdesk affiche les dates, les échéances et les rappels dans votre fuseau horaire et votre langue.

setup-flow-look-title = Choisissez une apparence
setup-flow-look-body = Suivez votre appareil, ou choisissez clair ou sombre. D'autres thèmes et la taille du texte sont dans les Paramètres.

setup-flow-notifications-title = Soyez averti des nouvelles demandes
setup-flow-notifications-body = Laissez ce navigateur vous prévenir quand une demande arrive ou qu'on a besoin de vous, même si Nosdesk n'est pas l'onglet ouvert.
setup-flow-notifications-pending = Activez les notifications pour être averti des nouvelles demandes
setup-flow-notifications-title-agent = Soyez averti quand on a besoin de vous
setup-flow-notifications-body-agent = Laissez ce navigateur vous prévenir quand un ticket vous est attribué ou qu'on a besoin de vous, même si Nosdesk n'est pas l'onglet ouvert.
setup-flow-notifications-pending-agent = Activez les notifications pour être averti de vos tickets
setup-flow-notifications-allow = Autoriser les notifications
setup-flow-notifications-on = Les notifications sont activées dans ce navigateur.
setup-flow-notifications-blocked = Ce navigateur bloque les notifications de Nosdesk. Vous pouvez les autoriser dans les paramètres du site du navigateur.
setup-flow-notifications-anyway = La cloche et les e-mails vous parviennent dans tous les cas. Vous choisissez ce qui vous interrompt, et pour quoi, dans les Paramètres.

setup-flow-phone-title = Nosdesk sur votre téléphone
setup-flow-phone-body = Répondez aux demandes, ajoutez des photos d'une intervention et recevez les notifications en déplacement.
setup-flow-phone-pending = Installez l'application sur votre téléphone
setup-flow-phone-app-store = App Store
setup-flow-phone-play-store = Google Play
setup-flow-phone-qr-alt = Code QR pour { $store }
setup-flow-phone-server = Adresse du serveur
setup-flow-phone-server-note = Saisissez-la dans l'application quand elle demande à quel Nosdesk vous connecter.

setup-flow-requests-title = Où arrivent les demandes
setup-flow-requests-body = Vos clients écrivent à cette adresse et chaque message devient un ticket. Essayez : envoyez-vous-en un.
setup-flow-requests-pending = Envoyez-vous un premier ticket
setup-flow-requests-pending-no-address = Choisissez où vos clients vous écrivent
setup-flow-requests-body-no-address = Vos clients écrivent à votre adresse d'assistance et chaque message devient un ticket. Connectez ou transférez une boîte mail, et les demandes commencent à arriver.
setup-flow-requests-address = Votre adresse d'assistance
setup-flow-requests-send-yourself = Vous envoyer un ticket
setup-flow-requests-send-yourself-note = Votre messagerie s'ouvre. Votre message arrive comme un ticket de votre part.
setup-flow-requests-no-address = Aucune adresse ne reçoit encore de courrier. Vous pouvez connecter ou transférer une boîte mail depuis la Configuration à tout moment.
setup-flow-requests-form-on = On peut aussi vous écrire via votre formulaire de demande, qui est activé.
setup-flow-requests-form-off = Un formulaire de demande, utilisable sans compte, est prêt quand vous le voulez. Il est désactivé pour l'instant.
setup-flow-requests-write = Une demande qui arrive autrement, par téléphone ou en personne, vous la saisissez vous-même comme ticket.

setup-flow-team-title = Votre équipe
setup-flow-team-body = Invitez les personnes qui répondent aux demandes avec vous. Elles reçoivent un e-mail pour définir leur mot de passe.
setup-flow-team-pending = Invitez votre équipe
setup-flow-team-name = Nom
setup-flow-team-email = E-mail
setup-flow-team-invite = Envoyer l'invitation
setup-flow-team-invited = { $name } ({ $email }) invité
setup-flow-team-failed = L'invitation n'est pas partie.
setup-flow-team-note = Les personnes invitées ici rejoignent l'équipe. Vous pouvez changer les rôles et ajouter des groupes dans Personnes.

setup-flow-bring-data-title = Vous venez d'un autre outil ?
setup-flow-bring-data-body = Apportez vos personnes, vos appareils et votre historique, maintenant ou quand vous serez prêt.
setup-flow-bring-data-sheet = Un tableur
setup-flow-bring-data-sheet-note = Personnes, équipements ou tickets depuis un fichier CSV ou Excel
setup-flow-bring-data-entra = Microsoft Entra ID
setup-flow-bring-data-entra-note = Utilisateurs, groupes et appareils de votre tenant Microsoft
setup-flow-bring-data-nosdesk = Un autre Nosdesk
setup-flow-bring-data-nosdesk-note = Un espace de travail complet, depuis son export
setup-flow-bring-data-fresh = Je pars de zéro

setup-flow-areas-title = Votre service d'assistance
setup-flow-areas-body = Voici ce qu'il contient. Tout reste dans la barre latérale, à portée de main quand vous en avez besoin.
setup-flow-areas-body-set-up = Votre équipe a déjà configuré cet espace de travail. Voici ce qu'il contient, et tout reste dans la barre latérale pour quand vous en aurez besoin.
setup-flow-areas-home = Votre journée : ce qui vous attend, ce qui est dû et ce qui est nouveau
setup-flow-areas-tickets = Toutes les demandes, par e-mail, par le formulaire ou saisies
setup-flow-areas-projects = Les travaux plus importants, découpés en tickets
setup-flow-areas-assets = Appareils et équipements, qui les a et où
setup-flow-areas-people = Vos clients et votre équipe
setup-flow-areas-docs = Des guides pour votre équipe et des réponses pour vos clients

settings-finish-setting-up = Terminer la configuration
settings-finish-see-setup = Tout voir dans la Configuration
## L'accueil comme bienvenue : un espace de travail qui n'a encore jamais eu de ticket.
home-welcome-tickets = Tickets
home-welcome-send-title = Envoyez-vous le premier ticket
home-welcome-send-body = Écrivez à { $address } depuis votre propre adresse. Le message arrive ici comme premier ticket de l'espace de travail, demandé par vous.
home-welcome-send-body-no-reply = Écrivez à { $address } depuis votre propre adresse. Le message arrive ici comme premier ticket de l'espace de travail, demandé par vous. Les réponses aux clients restent dans Nosdesk tant que l'envoi d'e-mails n'est pas configuré.
home-welcome-send-action = Écrire à { $address }
home-welcome-copy-address = Copier l'adresse
home-welcome-copy-link = Copier le lien
home-welcome-copied = Copié
home-welcome-write-instead = Écrire plutôt le ticket ici
home-welcome-send-instead = L'envoyer plutôt par e-mail
home-welcome-set-up-sending = Configurer l'envoi d'e-mails
home-welcome-write-body-admin = Cet espace de travail n'a pas encore de boîte mail, le premier ticket s'écrit donc ici. Une fois une boîte mail connectée, les e-mails qui lui sont envoyés arrivent comme tickets.
home-welcome-write-body = Notez une demande qui vous est parvenue autrement, par téléphone ou en personne.
home-welcome-title-placeholder = De quoi quelqu'un a-t-il besoin ?
home-welcome-write-opens = S'ouvre sur sa propre page, demandé par
home-welcome-create = Créer le ticket
home-welcome-untitled = Ticket sans titre
home-welcome-arrived = Le ticket n° { $number } est arrivé
home-welcome-arrived-reply = Ouvrez-le pour répondre. Une réponse à un client lui est envoyée par e-mail ; une note interne reste dans Nosdesk.
home-welcome-arrived-reply-inside = Ouvrez-le pour répondre. Tant que l'envoi d'e-mails n'est pas configuré, les réponses restent dans Nosdesk.
home-welcome-ways = Comment un ticket arrive
home-welcome-way-email = Par e-mail à
home-welcome-way-email-none = Pas encore d'adresse
home-welcome-email-none = Nosdesk ne lit encore aucune boîte mail pour cet espace de travail.
home-welcome-email-waiting = En réception.
home-welcome-connect-mailbox = Connecter une boîte mail
home-welcome-own-address = Utiliser une adresse de votre propre domaine
home-welcome-way-form = Par le formulaire de demande sur
home-welcome-form-open = Ouvert à toute personne ayant le lien.
home-welcome-form-closed = Fermé. Personne ne peut envoyer de demande par ce formulaire.
home-welcome-form-open-action = Ouvrir le formulaire
home-welcome-form-close = Fermer le formulaire
home-welcome-form-error = Le formulaire de demande n'a pas été modifié
home-welcome-way-import = Depuis un tableur
home-welcome-way-import-what = Tickets, personnes et actifs depuis un fichier .csv ou .xlsx
home-welcome-way-import-quiet = Importés discrètement. Personne ne reçoit d'e-mail.
home-welcome-bring-tickets = Importer des tickets
home-welcome-ticket-error = Le ticket n'a pas été créé
home-welcome-project-error = Le projet n'a pas été créé
home-welcome-page-error = La page n'a pas été créée
home-welcome-asset-error = L'actif n'a pas été créé
home-welcome-area-projects = Projets
home-welcome-area-projects-holds = Des tickets regroupés vers un même objectif, en liste, en tableau ou en chronologie.
home-welcome-area-projects-act = Lancer un projet
home-welcome-area-projects-label = Nom du projet
home-welcome-area-projects-finish = Lancer le projet
home-welcome-area-assets = Actifs
home-welcome-area-assets-holds = Ordinateurs, téléphones et équipements, chacun avec son détenteur et les tickets qui le concernent.
home-welcome-area-assets-act = Ajouter un actif
home-welcome-area-assets-bring = Importer des actifs depuis un tableur
home-welcome-area-people = Personnes
home-welcome-area-people-holds = L'équipe qui répond aux tickets, et les personnes qui demandent.
home-welcome-area-people-act = Ajouter un membre de l'équipe
home-welcome-area-people-bring = Importer des personnes depuis un tableur ou un annuaire
home-welcome-area-docs = Documentation
home-welcome-area-docs-holds = Des pages que votre équipe écrit une fois et lie depuis les tickets.
home-welcome-area-docs-act = Écrire une page
home-welcome-area-docs-label = Titre de la page
home-welcome-area-docs-finish = Créer la page
home-welcome-area-docs-bring = Importer des pages depuis Confluence, BookStack, Notion ou Obsidian

## Settings search: one search over personal and workspace settings, down to
## single rows (frontend/src/components/settings/search/settingsIndex.ts).
## A `-words` message is a comma-separated list of extra search words in this
## language; it is never shown.

settings-search-placeholder = Rechercher dans les paramètres
settings-search-results-label = Paramètres trouvés
settings-search-count = { $count ->
    [0] Aucun paramètre trouvé
    [one] 1 paramètre trouvé
   *[other] { $count } paramètres trouvés
}
settings-search-none = Aucun paramètre ne correspond à « { $query } ».
settings-search-everything = Rechercher « { $query } » partout
settings-search-ask = Le demander, ou obtenir de l'aide

settings-find-profile-details = Nom et photo
settings-find-profile-emails = Adresses e-mail
settings-find-time-zone = Fuseau horaire
settings-find-display-currency = Devise des totaux
settings-find-notification-channels = Comment vous êtes averti
settings-find-two-factor = Authentification à deux facteurs
settings-find-sign-in-methods = Méthodes de connexion
settings-find-setup-email = Où arrivent les demandes
settings-find-setup-notifications = Qui est averti des nouvelles demandes
settings-find-branding-app-name = Nom et couleur
settings-find-guest-request-form = Formulaire de demande
settings-find-guest-org-domains = Domaines e-mail de l'organisation

settings-find-profile-details-words = nom, prénom, photo de profil, avatar
settings-find-profile-pronouns-words = pronoms, pronom
settings-find-profile-signature-words = signature, pied de mail
settings-find-profile-emails-words = adresse e-mail, courriel, e-mail secondaire
settings-find-appearance-theme-words = thème, mode sombre, mode clair, couleurs
settings-find-appearance-text-size-words = taille du texte, police, agrandir, lisibilité
settings-find-appearance-color-blind-words = daltonisme, daltonien, accessibilité, contraste
settings-find-language-language-words = langue, français, anglais, néerlandais
settings-find-language-time-zone-words = fuseau horaire, heure locale, horaire
settings-find-language-currency-words = devise, monnaie, euros, totaux
settings-find-notifications-channels-words = notifications, alertes, avertir, fréquence, résumé
settings-find-notifications-interruptions-words = interruptions, ne pas déranger, fenêtres, bannières
settings-find-security-password-words = mot de passe, changer le mot de passe, oublié
settings-find-security-two-factor-words = double authentification, 2FA, application d'authentification, code
settings-find-security-passkeys-words = clé d'accès, empreinte, biométrie, clé de sécurité
settings-find-security-sign-in-methods-words = connexion, comptes liés, authentification unique
settings-find-security-sessions-words = sessions, appareils, se déconnecter partout
settings-find-setup-email-words = adresse de support, transfert, boîte aux lettres, courriel
settings-find-setup-notifications-words = nouvelles demandes, nouveaux tickets, qui est averti
settings-find-regional-time-zone-words = fuseau horaire, heures de travail, échéances
settings-find-regional-country-words = pays, région, localisation
settings-find-regional-language-words = langue, langue par défaut
settings-find-regional-currency-words = devise, monnaie, coûts, prix
settings-find-regional-exchange-rates-words = taux de change, conversion, BCE
settings-find-branding-app-name-words = nom de l'entreprise, couleur principale, marque
settings-find-branding-logo-words = logo, image, marque
settings-find-branding-favicon-words = icône d'onglet, icône
settings-find-guest-request-form-words = formulaire, formulaire web, soumettre une demande, invités
settings-find-guest-public-docs-words = documentation publique, base de connaissances, centre d'aide, FAQ
settings-find-guest-org-domains-words = domaines, domaine de l'entreprise, organisation
settings-find-notification-push-detail-words = aperçu, écran verrouillé, masquer le contenu, privé
settings-find-system-export-words = exporter, télécharger, sauvegarde, mes données

# Settings search: titles for rows found by name, topics and the reasons
# a related result is offered. `-words` messages are never shown.
settings-search-group-matches = Correspondances
settings-search-group-related = Associés
settings-find-regional-defaults = Région de l’espace de travail
settings-find-user-fields-schema = Champs personnalisés des personnes
settings-find-workflow-states = États des tickets
settings-find-channels-email-status = État de la boîte mail
settings-find-notification-defaults-ticket = Notifications de tickets pour tous
settings-find-requester-sso-provider = Fournisseur de connexion des demandeurs
settings-find-teams-entra = Application Entra pour Teams
settings-find-teams-enable = Activer l’application Teams
settings-find-teams-package = Package de l’application Teams
settings-find-asset-kinds-list = Types d’actifs
settings-find-asset-currency = Devise des coûts d’actifs
settings-find-places-workspace = Lieux de cet espace de travail
settings-find-places-server = Cartes sur ce serveur
settings-find-plugins-browse = Parcourir le registre des plugins
settings-find-auth-providers-list = Fournisseurs de connexion
settings-find-unrouted-count = Messages non acheminés cette semaine
settings-find-bug-reports-filter = Signalements par état
settings-topic-email-words = courriel, e-mail, adresse e-mail, messagerie
settings-topic-alerts-words = alerte, notification, avertissement, rappel
settings-topic-assignment-words = attribution, attribuer, assigner, routage
settings-topic-people-words = personnes, utilisateurs, agents, demandeurs
settings-topic-security-words = sécurité, mot de passe, connexion
settings-topic-branding-words = marque, couleur, apparence
settings-topic-mobile-words = téléphone, mobile, portable
settings-topic-integrations-words = intégration, connecter, extension
settings-topic-hours-words = horaires, heures ouvrées, fuseau horaire, jours fériés
settings-topic-reason-api-keys = Clés pour les scripts et autres systèmes
settings-topic-reason-assigned-notification = Prévenu quand un ticket vous est attribué
settings-topic-reason-audit = Qui a modifié quoi
settings-topic-reason-auto-replies = Réponses automatiques par e-mail
settings-topic-reason-directory = Personnes de votre annuaire
settings-topic-reason-email-domains = Associe les personnes par domaine e-mail
settings-topic-reason-email-notifications = Notifications envoyées par e-mail
settings-topic-reason-erasure = Effacement des données d’une personne
settings-topic-reason-groups = Groupes auxquels les tickets sont attribués
settings-topic-reason-import = Importer depuis d’autres outils
settings-topic-reason-inbound = E-mails entrants
settings-topic-reason-interruptions = Fenêtres et alertes de bureau
settings-topic-reason-lock-screen = Ce qu’affiche l’écran verrouillé
settings-topic-reason-new-requests = Qui est prévenu des nouvelles demandes
settings-topic-reason-notices = Bannières qui signalent une panne aux demandeurs
settings-topic-reason-notification-defaults = Valeurs par défaut pour tout l’espace de travail
settings-topic-reason-outbound = E-mails sortants
settings-topic-reason-own-addresses = Vos propres adresses e-mail
settings-topic-reason-phishing = Ligne anti-hameçonnage dans les e-mails
settings-topic-reason-plugins = Ajouter des fonctions avec des plugins
settings-topic-reason-push-relay = Le push vers les téléphones passe par le relais Cloud
settings-topic-reason-push-to-phone = Push sur votre téléphone
settings-topic-reason-requester-sign-in = Comment les demandeurs se connectent
settings-topic-reason-rules-assign = Les règles peuvent attribuer et acheminer les tickets
settings-topic-reason-server-sign-in = Connexion pour tout le serveur
settings-topic-reason-sessions = Où vous êtes connecté
settings-topic-reason-signature = Ajoutée à vos réponses par e-mail
settings-topic-reason-signed-in-phones = Téléphones sur lesquels vous êtes connecté
settings-topic-reason-sla-group = Les politiques SLA peuvent cibler le groupe de l’assigné
settings-topic-reason-sla-warnings = Avertit avant et après un SLA manqué
settings-topic-reason-starter-rules = Règles prêtes à l’emploi
settings-topic-reason-team = Votre équipe et les demandeurs
settings-topic-reason-teams = Nosdesk dans Microsoft Teams
settings-topic-reason-triage = Prévenu quand une demande n’a personne d’attribué
settings-topic-reason-user-fields = Champs de chaque personne
settings-topic-reason-webhooks = Envoyer des événements à d’autres systèmes
settings-topic-reason-widget = Le widget d’aide sur votre site
settings-topic-reason-working-hours = Heures ouvrées pour le calcul des SLA
settings-topic-reason-workspace-brand = L’apparence de l’espace de travail pour tous
settings-topic-reason-workspace-time-zone = Le fuseau horaire de l’espace de travail
settings-topic-reason-your-notifications = Ce dont vous êtes prévenu, et comment
settings-topic-reason-your-sign-in = Comment vous vous connectez
settings-topic-reason-your-theme = L’apparence de Nosdesk pour vous
settings-topic-reason-your-time-zone = Votre propre fuseau horaire

# Settings home: one place for the person's own settings and the workspace's.
user-menu-settings = Paramètres
settings-group-you = Vous
settings-area-workspace = Espace de travail
settings-home-subtitle = Vos propres paramètres, au même endroit.
settings-home-subtitle-admin = Vos propres paramètres et ceux de l’espace de travail, au même endroit.
settings-home-you-summary = Profil, apparence, langue, notifications, sécurité
