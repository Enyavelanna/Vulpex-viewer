## Vulpex catalogue: messages of the Vulpex fork, appended to fr.ftl at build time (crates/aurora-i18n/build.rs).

ping-you = Vous
ping-resident = Résident
ping-on-my-way = J’arrive
ping-on-my-way-action = J’arrive
ping-responding = { $count } en route
ping-cancel = Annuler le ping
ping-local = Visible par vous seul
ping-queued = En attente de partage
ping-attempted = Partagé · les réponses indiquent qui participe
ping-failed = Partage impossible · ping visible par vous seul
ping-no-surface = Aucune surface visée
ping-wait = Recharge
ping-ready = Prêt
ping-release = Relâchez
ping-choose = Choisissez
ping-wheel-help = Relâchez pour placer · centre, Échap ou clic droit pour annuler
ping-gesture-help =
    Appui : place un ping, un Contact si vous visez un résident.
    Double appui : transforme votre dernier ping en Contact.
    Appui maintenu : ouvre la roue des pings.
    Appui sur le ping d’un allié : vous répondez. Sur le vôtre : vous l’annulez.
ping-active = Pings actifs et réponses
ping-auto-contact = Choisir Contact en visant un résident
ping-double-tap = Deux appuis transforment un ping en Contact
ping-aim-fade = Estomper les pings près du viseur en vue subjective
ping-none = Aucun ping actif
combat-preferences-title = Combat 2.0
combat-preferences-about = Tout ce qui concerne le combat se règle ici : retours, récompenses et outils tactiques. Le journal de combat se lit aussi dans Conversations.
combat-asset = UUID du son
tactical-title = Mini-carte de combat
tactical-icon-pin = Marqueur
tactical-icon-person = Personne
tactical-icon-team = Équipe
tactical-icon-danger = Danger
tactical-icon-objective = Drapeau
tactical-enemy = Contact
tactical-objective = Objectif
tactical-help = Aide / Regroupement
tactical-ping = Ping
tactical-markers = Marqueurs et zones sur la carte
tactical-pings = Pings
tactical-labels = Afficher les libellés
tactical-distances = Afficher les distances
tactical-key = Touche de ping : cliquez, puis appuyez sur une touche ou un bouton de souris (milieu, précédent, suivant). Échap annule.
tactical-hold = Appui pour la roue
tactical-add = Ajouter un marqueur ici
tactical-remove = Supprimer
tactical-send = Envoyer les marqueurs sélectionnés
combat-title = Combat
combat-journal = Tenir un journal de combat
combat-kill-sound = Son de kill
combat-volume = Volume
combat-feed = Fil des kills
combat-size = Taille
combat-duration = Durée
combat-opacity = Opacité
combat-entries = Lignes affichées
combat-horizontal = Position horizontale
combat-vertical = Position verticale
combat-shift-walk = Maj inverse marche / course
combat-shift-walk-help = Quand le mode Combat est actif, maintenir Maj inverse l’allure : avec « Toujours courir » vous marchez, sans vous courez. Relâchez pour revenir.
combat-zoom-sensitivity = Sensibilité en visée zoomée
combat-zoom-sensitivity-help = En vue subjective zoomée (bouton droit maintenu), ralentit la rotation pour que la vue défile à l’écran aussi vite que sans zoom. 0 % garde la rotation normale.
combat-zoom-sensitivity-slider = Ralentissement
combat-alt-cam-sensitivity = Vitesse de la caméra Alt
combat-alt-cam-sensitivity-help = La vitesse à laquelle la caméra suit la souris quand vous maintenez Alt (orbite, zoom, panoramique) en troisième personne et dans la vue objet. C’est réglé à part de la sensibilité de la souris, qui reste pour la visée ; 1 × correspond à la vitesse du viewer Second Life.
combat-alt-cam-sensitivity-slider = Vitesse
combat-killmarker-switch = Afficher un marqueur à chaque kill confirmé
combat-kill-sound-switch = Jouer un son à chacun de vos kills
combat-feed-switch = Afficher le fil des kills à l’écran
combat-killmarker = Marqueur de kill
combat-kill-confirm = Confirmation de kill
combat-kill-confirm-switch = Nommer vos kills sous le réticule
combat-kill-confirm-you = Tu
combat-scoreboard = Tableau des scores
combat-scoreboard-switch = Afficher le tableau de la session tant que la touche est maintenue
combat-scoreboard-key = Touche du tableau
combat-scoreboard-friendly = Alliés
combat-scoreboard-hostile = Hostiles
combat-scoreboard-you = Vous
combat-scoreboard-help = Maintenez la touche pour voir tous ceux qui ont combattu dans cette session, camp contre camp : victimes (K), morts (D) et leur rapport. Tuer quelqu’un de son propre camp retire une victime. Cliquez sur le nom d’un camp pour le changer. Rien n’est envoyé.
combat-scoreboard-kills = K
combat-scoreboard-deaths = D
combat-scoreboard-ratio = K/D
combat-scoreboard-total = Total
combat-scoreboard-rename = Renommer ce camp, sur votre écran seulement
combat-scoreboard-rename-keys = Entrée garde le nom, Échap le laisse comme avant. Vide, le nom habituel revient.
combat-scoreboard-count = { $count ->
    [0] Personne n’a encore combattu dans cette session.
    [one] { $count } résident dans le tableau.
   *[other] { $count } résidents dans le tableau.
    }
combat-scoreboard-save-title = Enregistrer le tableau des scores
combat-scoreboard-save-png = Enregistrer en PNG…
combat-scoreboard-save-csv = Enregistrer en CSV…
combat-scoreboard-reset = Remettre à zéro
combat-scoreboard-reset-title = Remettre le tableau à zéro ?
combat-scoreboard-reset-body = Les victimes et les morts de tous repartent de zéro, sur votre écran seulement. C’est définitif. Vos médailles et le journal de combat restent.
combat-rez-queue = REZ EN ATTENTE — TIR IMPOSSIBLE
combat-rez-queue-warning = Alerte de file de rez
combat-rez-queue-warning-help = S’affiche sous le réticule tant que la région signale des téléchargements d’assets en attente. Disparaît quand la file se vide ou que les rapports deviennent indisponibles.
combat-hp = Barre de vie
combat-hp-help = Une seule barre pour les points de vie qui comptent. Assis dans un véhicule avec un blindage LBA ou LLCS2, elle montre le blindage du véhicule : Combat 2.0 ne vous blesse pas tant que vous y êtes assis. Partout ailleurs où les dégâts sont activés, elle montre votre propre santé Combat 2.0. Rien n’est demandé au véhicule ni à la région.
combat-hp-switch = Afficher la barre de vie
combat-hp-test = Aperçu et déplacement à l’écran
combat-hp-test-help = Affiche une barre d’exemple qui perd sans cesse des points de vie, pour voir chaque réglage aussitôt. Faites-la glisser où vous voulez.
combat-hp-test-hint = Faites glisser la barre où vous la voulez
combat-hp-section-sources = Ce qu’elle montre
combat-hp-vehicle = Blindage du véhicule (LBA, LLCS2)
combat-hp-vehicle-help = Le blindage écrit au-dessus du véhicule où vous êtes assis, jamais celui d’un autre à côté.
combat-hp-health = Ma santé Combat 2.0
combat-hp-health-help = Là où les dégâts sont activés, quand vous n’êtes pas assis dans un véhicule blindé.
combat-hp-vehicle-label = Véhicule
combat-hp-health-label = Santé
combat-hp-last-seen = dernière lecture
combat-hp-section-look = Apparence
combat-hp-look = Style
combat-hp-look-bar = Barre
combat-hp-look-segments = Segments
combat-hp-look-ring = Anneau
combat-hp-look-numbers = Chiffres
combat-hp-segments = Nombre de segments
combat-hp-width = Largeur
combat-hp-height = Épaisseur
combat-hp-text-size = Taille du texte
combat-hp-numbers = Chiffres
combat-hp-numbers-none = Aucun
combat-hp-numbers-value = 180 / 250
combat-hp-numbers-percent = %
combat-hp-numbers-both = Les deux
combat-hp-label = Afficher le nom
combat-hp-vehicle-name = Nom dans un véhicule
combat-hp-health-name = Nom pour ma santé
combat-hp-panel = Panneau de verre derrière
combat-hp-section-colors = Couleurs
combat-hp-themed = Couleurs du thème
combat-hp-themed-help = Le vert, l’ambre et le rouge du thème. Désactivez pour choisir les vôtres.
combat-hp-high = Haut
combat-hp-mid = Moyen
combat-hp-low = Bas
combat-hp-mid-at = Moyen à partir de
combat-hp-low-at = Bas à partir de
combat-hp-blend = Fondre les couleurs
combat-hp-blend-help = La couleur glisse de l’une à l’autre au lieu de changer d’un coup.
combat-hp-section-effects = Effets
combat-hp-trail = Traînée des dégâts
combat-hp-trail-help = La part perdue reste un instant après un coup, puis s’efface, pour voir ce qu’il a coûté.
combat-hp-flash = Éclair à chaque coup
combat-hp-flash-color = Couleur de l’éclair
combat-hp-shake = Secousse à chaque coup
combat-hp-pulse = Pulsation quand c’est bas
combat-hp-section-visibility = Quand elle s’affiche
combat-hp-hide-full = Masquer quand elle est pleine
combat-hp-mouselook-only = Seulement en vue subjective
combat-hp-snap = Aimanter aux bords et au milieu
combat-hp-section-sounds = Sons
combat-hp-hit-sound = Son à chaque coup
combat-hp-low-sound = Son quand c’est bas
combat-hp-low-sound-help = Joué une fois quand les points de vie passent sous le seuil bas.
combat-suicide = suicide
combat-environment = environnement
combat-journal-error = Le journal de combat n’a pas pu être enregistré. Les événements de cette session restent disponibles.
combat-loss = { $count ->
    [one] Combat : { $count } événement manqué. Les séries de kills peuvent être inexactes.
   *[other] Combat : { $count } événements manqués. Les séries de kills peuvent être inexactes.
    }
combat-rewards = Annonces et médailles des récompenses
combat-voices = Sons d’annonce des récompenses
combat-medals = Bannière de médaille
combat-mode = Mode combat
tactical-tools-note = Active les outils de combat de la mini-carte : le radar, les marqueurs et les pings.
ping-group-placing = Placer des pings
ping-key = Touche de ping
ping-key-press = Appuyez sur une touche ou un bouton · Échap annule
tactical-hold-help = Durée d’appui avant l’ouverture de la roue des pings.
ping-duration = Durée d’un ping
ping-duration-help = Durée d’affichage d’un ping à l’écran et sur la mini-carte.
ping-group-aiming = Visée
ping-group-screen = À l’écran
ping-group-kinds = Types de ping
ping-group-sound = Son des pings
ping-sound = Jouer un son pour les pings
ping-group-status = État
ping-cooldown-left = Prochain ping dans { $seconds } s
sharing-summary-not-receiving = Réception désactivée
sharing-group-loading = Chargement des membres du groupe…
sharing-no-group = Aucun groupe actif. Choisissez-en un dans vos groupes.
sharing-away = Pas à proximité
sharing-search = Chercher un résident
sharing-group-members = { $count } membres · { $nearby } à proximité
sharing-send-title = Envoyer des ensembles de marqueurs
sharing-send-set = Ensemble actif : { $name } · { $count } marqueurs · { $selected } sélectionnés
sharing-send-off = L’envoi est désactivé.
sharing-send-nobody = Personne dans cette région ne le recevrait : ajoutez des alliés ou incluez votre groupe.
sharing-send-reach = { $count ->
    [one] Envoyé à { $count } résident.
   *[other] Envoyé à { $count } résidents.
    }
sharing-progress = Envoi… { $done } / { $total }
sharing-inbox = Ensembles reçus
sharing-inbox-empty = Rien reçu pour l’instant.
sharing-inbox-line = De { $sender } · { $count } marqueurs · { $shapes }
sharing-dismiss = Ignorer
combat-card-reset = Remettre cette carte par défaut
combat-undo-reset = Carte « { $card } » remise par défaut
combat-undo-sides = { $count ->
    [one] { $count } marque effacée
   *[other] { $count } marques effacées
    }
combat-undo-sides-marked = { $count ->
    [one] { $count } résident marqué allié
   *[other] { $count } résidents marqués alliés
    }
combat-undo-set = Ensemble « { $name } » supprimé
sides-clear-confirm-title = { $count ->
    [one] Effacer { $count } marque ?
   *[other] Effacer { $count } marques ?
    }
sides-clear-confirm-away = { $away ->
    [one] { $away } d’entre eux n’est pas à proximité. Vous ne pourrez les marquer à nouveau qu’une fois à portée.
   *[other] { $away } d’entre eux ne sont pas à proximité. Vous ne pourrez les marquer à nouveau qu’une fois à portée.
    }
sides-clear-confirm = Effacer les marques
tactical-remove-set-title = Supprimer l’ensemble « { $name } » ?
tactical-remove-set-body = { $count ->
    [one] Son marqueur et ses calques sont supprimés avec lui.
   *[other] Ses { $count } marqueurs et ses calques sont supprimés avec lui.
    }
tactical-remove-set = Supprimer l’ensemble
combat-turn-on-mode = Activer le mode combat
combat-turn-on-tools = Activer les outils de la mini-carte
combat-turn-on-pings = Activer les pings
combat-overview-count = { $count } fonctions sur { $total } activées
combat-overview-tactical = Outils tactiques
tactical-edit-help = Faites glisser les marqueurs sur la mini-carte pour les déplacer ou les modifier.
tactical-on-map = Sur la carte
tactical-markers-list = Marqueurs
tactical-markers-empty = Aucun marqueur dans cet ensemble. Ajoutez-en un ici ou dessinez sur la mini-carte.
combat-editor-pin = Épingle
combat-editor-polygon = Zone
combat-editor-arrow = Flèche
combat-editor-route = Itinéraire
combat-editor-text = Texte
combat-editor-measure = Règle
combat-editor-redo = Rétablir
combat-editor-zoom-in = Zoom avant
combat-editor-zoom-out = Zoom arrière
combat-editor-snap-objects = Aimanter aux marqueurs
combat-editor-hint-select = Cliquez pour sélectionner, faites glisser pour déplacer ou encadrer. Tirez une poignée pour modifier, ou un nom sélectionné pour le déplacer.
combat-editor-hint-pin = Cliquez pour poser une épingle lettrée.
combat-editor-hint-circle = Cliquez pour un point, ou faites glisser du centre vers le bord pour un cercle.
combat-editor-hint-rect = Faites glisser d’un coin à l’autre. Maj pour un carré.
combat-editor-hint-polygon = Cliquez les coins. Cliquez le premier, double-cliquez ou appuyez sur Entrée pour fermer.
combat-editor-hint-arrow = Faites glisser de la queue vers la pointe.
combat-editor-hint-route = Cliquez les points de l’itinéraire. Double-clic ou Entrée pour terminer.
combat-editor-hint-freehand = Faites glisser pour dessiner à main levée.
combat-editor-hint-text = Cliquez pour poser un texte, puis écrivez-le.
combat-editor-hint-measure = Cliquez des points pour mesurer une distance. Clic droit pour effacer.
combat-editor-hint-erase = Cliquez un marqueur pour le supprimer.
combat-editor-measure-total = { $total } m
combat-editor-selected = { $count ->
    [one] { $count } sélectionné
   *[other] { $count } sélectionnés
    }
combat-editor-properties = Propriétés
combat-editor-layers = Calques
combat-editor-set = Ensemble
combat-editor-new-markers = Nouveaux marqueurs
combat-editor-presets = Préréglages
combat-editor-fill = Remplissage
combat-editor-solid = Plein
combat-editor-dashed = Tirets
combat-editor-dotted = Points
combat-editor-text-size = Taille du texte
combat-editor-show-name = Afficher le nom sur la carte
combat-editor-layer = Calque
combat-editor-badge = Lettre ou numéro
combat-editor-icon = Icône
combat-editor-duplicate = Dupliquer
combat-editor-align = Aligner
combat-editor-align-left = Aligner à gauche
combat-editor-align-center = Centrer horizontalement
combat-editor-align-right = Aligner à droite
combat-editor-align-top = Aligner en haut
combat-editor-align-middle = Centrer verticalement
combat-editor-align-bottom = Aligner en bas
combat-editor-layers-help = Tous les marqueurs, de l’avant vers l’arrière. Clic pour sélectionner, double-clic pour renommer. L’œil masque, le cadenas fige, les flèches changent l’ordre. Les nouveaux marqueurs vont dans le calque dont le crayon est allumé.
combat-editor-layer-visible = Afficher ou masquer
combat-editor-layer-locked = Verrouiller ou déverrouiller
combat-editor-layer-active = Les nouveaux marqueurs vont ici
combat-editor-layer-add = Ajouter un calque
combat-editor-select-all = Tout sélectionner
combat-editor-clear = Vider l’ensemble
combat-layer-zones = Zones
combat-layer-routes = Itinéraires
combat-layer-callouts = Annonces
combat-preset-spawn = Apparition
combat-preset-objective = Objectif
combat-preset-danger = Danger
combat-preset-cover = Couvert
combat-preset-attack = Axe d’attaque
combat-preset-callout = Annonce
combat-editor-name-hint = Nom (facultatif)
combat-editor-text-placeholder = Texte
combat-editor-row-up = Avancer
combat-editor-row-down = Reculer
combat-editor-label-reset = Remettre le nom à sa place
combat-minimap-add-pin = Ajouter une épingle ici
combat-minimap-add-point = Ajouter un point ici
combat-editor-objects = Objets
combat-editor-parcels = Limites de parcelles
tactical-marker-hide = Masquer sur la carte
tactical-marker-show = Afficher sur la carte
tactical-send-tick = Inclure à l’envoi des marqueurs sélectionnés
combat-editor-export-title = Image de la carte
combat-editor-export-help = Enregistre le relief, les marqueurs, une légende des épingles, l’échelle et le nord en PNG, à partager.
combat-editor-export-with-title = Nom de la région et de l’ensemble
combat-editor-export-with-legend = Légende des épingles
combat-editor-export-image = Enregistrer l’image…
combat-editor-exporting = Enregistrement de l’image…
combat-export-legend = Légende
combat-editor-file-title = Fichier d’ensemble
combat-editor-file-help = Garde un ensemble entier, calques compris, dans un fichier, ou en importe un comme nouvel ensemble.
combat-editor-export-set = Exporter l’ensemble…
combat-editor-import-set = Importer un ensemble…
combat-editor-file-saved = Enregistré : { $name }
combat-editor-file-failed = Le fichier n’a pas pu être enregistré.
combat-editor-file-imported = Importé : { $name }
combat-editor-file-unreadable = Ce fichier n’est pas un ensemble de marqueurs que Vulpex sait lire.
combat-page-feedback = Retours
combat-journal-title = Journal de combat
combat-page-rewards = Récompenses
combat-page-sharing = Partage
combat-page-sets = Ensembles de marqueurs
tactical-local = Moi seul
tactical-send-set = Envoyer tout l’ensemble
tactical-import-copy = Enregistrer comme copie
tactical-tools = Outils de combat de la mini-carte
tactical-edit = Modifier les marqueurs sur la mini-carte
tactical-set-default = Nouvel ensemble
tactical-set-new = Nouvel ensemble
tactical-set-numbered = Ensemble { $number }
tactical-set-name = Nom
tactical-set-duplicate = Dupliquer l’ensemble
tactical-set-unassigned = Marqueurs sans ensemble
tactical-set-assign = Enregistrer comme nouvel ensemble pour cette région
tactical-set-region-required = Entrez dans une région pour gérer ses ensembles de marqueurs.
combat-reward-studio = Atelier des récompenses
combat-reward-no-image = Aucune image
combat-reward-sound-ready = Son
combat-reward-image-ready = Médaille
combat-reward-family-rapid = Enchaînements
combat-reward-family-streak = Séries
combat-reward-family-rivalry = Événements
combat-reward-complete = Son + image
combat-reward-sound-only = Son
combat-reward-image-only = Image
combat-reward-empty = Non configuré
combat-reward-optional-sound = UUID du son (facultatif)
combat-reward-optional-image = UUID de l’image de médaille (facultatif)
combat-reward-behaviour = Déclenchement
combat-reward-confirmed = Kill confirmé
combat-reward-rule-double = 2 kills à moins de 5 secondes d’intervalle.
combat-reward-rule-triple = 3 kills d’affilée, chacun à moins de 5 secondes du précédent.
combat-reward-rule-revenge = Vous tuez quelqu’un qui vous a tué 5 fois de suite.
combat-reward-rule-dominating = Vous tuez 5 fois de suite la même personne, sans qu’elle vous tue entre-temps.
combat-editor-open = Ouvrir l’éditeur de région
combat-editor-title = Éditeur de marqueurs de région
combat-editor-select = Sélection / déplacement
combat-editor-undo = Annuler
combat-editor-fit = Afficher toute la région
combat-editor-help = Choisissez un outil à gauche, ou appuyez sur sa touche. Espace ou clic droit glissé déplace la carte, la molette zoome, Échap annule. Les modifications sont enregistrées dans l’ensemble actif.
tactical-offscreen-pings = Flèches vers les pings hors écran
tactical-offscreen-pings-help = Affiche au bord de la vue des flèches vers les pings hors champ. Quatre directions au maximum ; les directions proches sont regroupées.
ping-label-plate = Fond des étiquettes
ping-label-plate-help = Opacité de la plaque derrière l’étiquette d’un ping. À 0 %, l’étiquette est dans la couleur du ping, sans fond. À partir de { $percent } %, elle se lit sur n’importe quel mur.
combat-editor-round = Point / zone ronde
combat-editor-radius = Rayon
combat-editor-radius-zero = Rayon 0 = un marqueur de point.
combat-editor-width = Largeur
combat-editor-height = Hauteur
combat-editor-angle = Angle
combat-editor-rectangle = Rectangle
combat-editor-freehand = Tracé libre
combat-editor-erase = Gomme
combat-editor-grid = Grille
combat-editor-snap = Aimanter à la grille
combat-editor-hatch = Zone hachurée
combat-sound-uuid = UUID du son
combat-asset-wrong = Ce n’est pas un UUID de ressource : rien ne sera joué ni affiché. Un UUID compte 36 caractères, comme 01234567-89ab-cdef-0123-456789abcdef.
combat-test-sound = Jouer ce son
combat-medal-image-uuid = UUID de l’image de médaille
combat-test-reward = Tester le son et la médaille
combat-rules = Règles des récompenses
combat-rules-about = Enchaînements : kills à moins de 5 secondes d’intervalle. Séries : 10, 20, 30 et 50 kills sans mourir. Événements : Revanche, Domination, et Série stoppée quand vous mettez fin à la série de 5 kills ou plus de quelqu’un. Un kill donne une seule annonce, la plus grosse médaille (série, puis événement, puis enchaînement) ; les autres apparaissent en petites pastilles. Seules les morts confirmées comptent. Un événement manqué remet à zéro ce qui n’est plus certain.
combat-award-double = Double kill
combat-award-triple = Triple kill
combat-award-revenge = Revanche
combat-award-dominating = Domination
tactical-line = Ligne
tactical-map-level = Votre niveau
tactical-map-level-help = Jusqu’où au-dessus et au-dessous de vous les blocs et les avatars comptent comme votre niveau. Au-delà, c’est un autre niveau.
tactical-map-grid = Quadrillage
tactical-map-grid-help = Dessine le quadrillage et le nom des cases (A1…) sur la carte. Votre case reste affichée en bas du disque.
tactical-map-names = Noms
tactical-map-names-help = Écrit le nom des alliés et la distance des autres à côté d’eux sur la carte.
tactical-map-rings = Cercles de distance
tactical-map-rings-help = Dessine les cercles et leurs distances dans le radar.
tactical-map-levels = Autres niveaux
tactical-map-levels-help = Indique en bas du radar à quelle distance sont les constructions au-dessus ↑ et au-dessous ↓ de votre niveau.
tactical-map-meters = { $value } m
tactical-map-build-up = ↑ { $distance } m
tactical-map-build-down = ↓ { $distance } m
tactical-map-hide-far = Masquer les contacts très en hauteur
tactical-map-hide-far-help = Masque les points des joueurs bien plus haut ou plus bas que vous, comme les autres maps empilées au-dessus de la même sim. Les contacts dont la hauteur est inconnue restent affichés.
tactical-map-hide-height = Distance de masquage
tactical-map-hide-height-help = Les joueurs situés à au moins cette distance en mètres au-dessus ou en dessous de vous ne sont pas dessinés sur le radar.
tactical-map-background = Fond du radar
tactical-map-background-help = À quel point le fond sombre du radar est opaque. Plus bas, le monde apparaît un peu derrière.
tactical-map-fill-opacity = Opacité des blocs
tactical-map-fill-opacity-help = À quel point les remplissages gris des bâtiments et des murs sont opaques. Plus bas, la scène derrière le radar se voit à travers. Leurs bords restent nets.
tactical-map-clear-outside = Transparent hors de la sim
tactical-map-clear-outside-help = Ne dessine le fond du radar que sur la sim où vous êtes. Au-delà de son bord rien n'est peint, le monde apparaît donc à travers.
tactical-map-show-invisible = Afficher les objets invisibles
tactical-map-show-invisible-help = Dessiner les objets dont toutes les faces sont transparentes, comme les déclencheurs cachés et les murs invisibles. Désactivé, le radar les omet. Les objets fantômes restent toujours visibles, en filigrane.
tactical-map-color-prims = Colorer les prims
tactical-map-color-prims-help = Colorer les prims du radar selon le propriétaire et le type, comme la mini-carte : les vôtres, ceux d'un groupe, physiques, scriptés. Désactivé, ils sont tous du même gris neutre.
tactical-map-limit-below = Limiter la profondeur
tactical-map-limit-below-help = Ne plus dessiner les prims situés loin sous vous. Désactivé, tout ce qui est en dessous est dessiné, de plus en plus estompé.
tactical-map-below-limit = Limite de profondeur
tactical-map-below-limit-help = Les prims situés au moins à cette distance en mètres sous vous ne sont pas dessinés sur le radar.
tactical-cooldown = Un ping toutes les 3 secondes
tactical-draw-help = Cliquez le départ, puis l’arrivée · Échap pour annuler

tactical-share-error = L’envoi a échoué ou n’est pas terminé. Vérifiez les destinataires, la région et les marqueurs, puis réessayez.
combat-menu-ping = Envoyer un ping
combat-menu-draw = Dessiner une forme
combat-editor-map = Carte
combat-map-title = Ce qu’il y a sous les marqueurs
combat-map-help = Choisissez un style, puis changez chaque élément. L’image de la carte suit ces choix.
combat-map-preset-tactical = Tactique
combat-map-preset-detailed = Détaillé
combat-map-preset-clean = Épuré
combat-map-ground = Sol
combat-map-ground-shaded = Relief
combat-map-ground-flat = Uni
combat-map-dim = Luminosité
combat-map-dim-help = Assombrit le sol pour que les marqueurs ressortent.
combat-map-objects-help = Les bâtiments et objets posés sur la région.
combat-map-parcels-help = Les limites entre les parcelles.
combat-editor-export-transparent = Marqueurs seuls, sur fond transparent
combat-editor-export-transparent-help = Pas de sol : placez le dessin sur une autre image.
combat-editor-file-with-view = Garder l’aspect de la carte
combat-editor-file-with-view-help = Le fichier garde aussi le sol, les objets, les limites de parcelles et la grille ; l’importer les applique.
combat-award-quad = Quadruple kill
combat-award-penta = Pentakill
combat-award-streak10 = Série de 10
combat-award-streak20 = Série de 20
combat-award-streak30 = Série de 30
combat-award-streak50 = Série de 50
combat-award-shutdown = Série stoppée
combat-reward-rule-quad = 4 kills d’affilée, chacun à moins de 5 secondes du précédent.
combat-reward-rule-penta = 5 kills d’affilée, chacun à moins de 5 secondes du précédent.
combat-reward-rule-streak10 = 10 kills sans mourir.
combat-reward-rule-streak20 = 20 kills sans mourir.
combat-reward-rule-streak30 = 30 kills sans mourir.
combat-reward-rule-streak50 = 50 kills sans mourir.
combat-reward-rule-shutdown = Vous tuez quelqu’un qui était sur une série de 5 kills ou plus.
combat-reward-off = Désactivée
combat-reward-family-on = Médailles de cette famille
combat-reward-family-on-help = Désactivées : aucune n’est annoncée, affichée ni listée.
combat-reward-family-volume = Volume
combat-reward-family-volume-help = Le volume de cette famille, par rapport au volume général.
combat-reward-enabled = Cette médaille est active
combat-reward-enabled-help = Désactivée : elle n’est plus annoncée, affichée ni listée.
combat-reward-name = Nom
combat-reward-name-reset = Revenir au nom d’origine
combat-banner-title = Bannière
combat-banner-chips = Afficher les autres médailles
combat-banner-chips-help = Quand un kill rapporte plusieurs médailles, la plus grosse est annoncée et les autres s’affichent dessous, en petit.
combat-banner-scale = Taille
combat-banner-seconds = Durée
combat-banner-top = Distance du haut
combat-banner-calm = Animation calme
combat-banner-calm-help = La bannière ne fait que s’estomper : elle ne glisse pas et ne grandit pas.
combat-feed-medals = Médailles de tous
combat-feed-medals-help = Liste les médailles gagnées par n’importe qui sur la région, dans le fil des kills et le journal de combat.
combat-page-sides = Camps
tactical-sides = Camps
sides-title = Camps
sides-pings = Pings
sides-pings-off = Les pings sont désactivés. Activez-les dans « Pings et marqueurs ».
sides-summary-friendly = { $count ->
    [one] { $count } allié
   *[other] { $count } alliés
    }
sides-summary-hostile = { $count ->
    [one] { $count } hostile
   *[other] { $count } hostiles
    }
sides-summary-unmarked = { $count ->
    [one] { $count } non marqué
   *[other] { $count } non marqués
    }
sides-legend-help = Couleurs et formes utilisées sur la mini-carte
sides-color-friendly = Allié
sides-color-hostile = Hostile
sides-color-unmarked = Non marqué
sides-class-friendly = Résident allié
sides-class-hostile = Résident hostile
sides-class-unmarked = Résident non marqué
sides-groups = Groupes autour de moi
sides-groups-help = Groupes affichés sur les résidents près de vous. La position choisie pour un résident l’emporte toujours sur son groupe.
sides-groups-none = Aucun groupe autour de vous.
sides-groups-count = { $count ->
    [one] { $count } résident
   *[other] { $count } résidents
    }
sides-not-here = pas ici
sides-worn-group = Mon groupe porté est allié
sides-worn-group-help = Tous les membres du groupe que vous portez sont alliés, sauf si vous en décidez autrement.
sides-group-loading = Chargement des membres du groupe…
sides-residents = Résidents
sides-personal-help = Le marquage individuel prime sur les groupes. Efface-le pour rétablir les règles de groupe.
sides-group-none = Aucun
sides-custom = Perso
sides-stack = Tout le monde ici ({ $count })
sides-unmark = Effacer le marquage
sides-map-color-help = Seule la couleur sur la mini-carte tactique change. Le camp et le partage des pings restent inchangés.
sides-reset-color = Couleur du camp
sides-saved = Couleurs enregistrées (10 maximum)
sides-save = Enregistrer la couleur
sides-remove = Retirer la couleur
sides-group-friendly = Groupe : allié
sides-group-hostile = Groupe : hostile
sides-no-mark = Non marqué
sides-overview = Les alliés partagent les pings. Les couleurs personnalisées ne changent que la mini-carte tactique.
sides-stance-friendly = Allié
sides-stance-hostile = Hostile
sides-hint-set = Choisi par vous
sides-nobody-nearby = Personne à proximité.
sides-no-match = Aucun résident ne correspond.
sides-add-nearby = Marquer tout le monde autour allié
sides-add-nearby-short = Marquer tout allié
sides-clear = Effacer les marques
sides-clear-short = Effacer les marques
sides-minimap = Mini-carte
combat-feed-style = Style
combat-feed-style-compact = Compact
combat-feed-style-cards = Cartes
combat-feed-filter = Afficher
combat-feed-filter-help = De qui le fil liste les kills.
combat-feed-filter-all = Tout le monde
combat-feed-filter-mine = Moi seulement
combat-feed-filter-friendly = Alliés et moi
combat-feed-always-mine = Toujours afficher mes kills et mes morts
combat-feed-avatars-only = Avatars seulement
combat-feed-damage = Nommer le type de dégâts
combat-feed-damage-help = Affiche Feu ou Tranchant au lieu d’un numéro. Les types personnalisés restent des numéros.
combat-feed-snap = Aimanter aux bords au déplacement
combat-feed-test = Mode test : déplacer le fil
combat-feed-test-help = Affiche de faux kills que vous pouvez faire glisser où vous voulez sur l’écran.
combat-feed-test-hint = Faites glisser le fil où vous voulez
combat-feed-test-done = Terminé
combat-feed-friendly = tir ami
damage-impact = Impact
damage-generic = Générique
damage-acid = Acide
damage-bludgeoning = Contondant
damage-cold = Froid
damage-electric = Électrique
damage-fire = Feu
damage-force = Force
damage-necrotic = Nécrotique
damage-piercing = Perforant
damage-poison = Poison
damage-psychic = Psychique
damage-radiant = Radiant
damage-slashing = Tranchant
damage-sonic = Sonique
damage-emotional = Émotionnel
sharing-who = Qui reçoit
sharing-who-help = Seuls les résidents de votre région reçoivent quelque chose. Vos pings vont à vos alliés, et vous acceptez les leurs. Les ensembles de marqueurs vont aux résidents cochés dans l’onglet Camps et à votre groupe porté s’il est allié.
sharing-manage-sides = Gérer les camps
combat-feed-section-look = Apparence
combat-feed-section-filters = Quels kills
combat-feed-section-contents = Contenu d’une ligne
combat-feed-section-position = Position

# The crash window without GitHub (crates/aurora-viewer/src/vulpex/crash.rs)
vulpex-crash-preview-explanation = Ce texte reste sur cet ordinateur jusqu’à ce que vous le copiiez. Collez-le là où l’équipe Vulpex lit les rapports.
vulpex-crash-copy = Copier le rapport
vulpex-crash-copied = Rapport copié. Envoyez-le à l’équipe Vulpex.
vulpex-crash-copied-discord = Rapport copié. Collez-le sur le Discord de Vulpex.
vulpex-crash-copied-github = Rapport copié. Collez-le dans un nouveau ticket GitHub. Tout le monde pourra le lire.
vulpex-open-discord = Ouvrir Discord
vulpex-open-github = Ouvrir GitHub

# The login screen's version label (crates/aurora-viewer/src/ui/login/chrome.rs)
vulpex-login-version = Vulpex Viewer v{ $value0 }
vulpex-login-enter-key = Entrée
vulpex-login-keys-hint = pour se connecter   ·   ← →  un autre compte
vulpex-login-keys-hint-add = pour ajouter un compte
vulpex-login-background = Image de fond
vulpex-login-background-choose = Choisir une image…
vulpex-login-background-reset = Utiliser la photo du profil

# The window title (crates/aurora-viewer/src/cli.rs)
vulpex-window-title = { "Vulpex Viewer " }{ $version }
vulpex-window-title-named = { "Vulpex Viewer " }{ $version }{ " - " }{ $t }

# The northern lights' brand preset (crates/aurora-viewer/src/ui/weather_window.rs)
vulpex-weather-northern-lights-colours-choice-tip = Toute verte, verte sous du violet, sous du rouge comme lors d’un fort orage magnétique, ou le cuivre sous l’abricot de Vulpex

# The Vulpex team's staff mark (crates/aurora-viewer/src/vulpex/staff.rs)
vulpex-nameplate-staff = Vulpex Team
vulpex-nameplate-staff-tooltip = Membre de l'équipe de Vulpex Viewer
vulpex-nameplate-tester = Vulpex Tester
vulpex-nameplate-tester-tooltip = Testeur de Vulpex Viewer

# The SLMC activity window (crates/aurora-viewer/src/vulpex/ui/slmc_window.rs)
slmc-title = Activité SLMC
slmc-waiting = Pas encore de liste SLMC. Elle est récupérée toutes les deux minutes tant que cette fenêtre est ouverte.
slmc-relay-missing = Cette version n'a pas de relais SLMC configuré : il n'y a pas de liste à afficher.
slmc-relay-failed = La liste SLMC n'a pas pu être récupérée. Vulpex réessaie toutes les deux minutes.
slmc-relay-stale = La dernière récupération a échoué : voici la dernière liste reçue.
slmc-age-now = à l'instant
slmc-age-minutes = il y a { $minutes } min
slmc-age-hours = il y a { $hours } h
slmc-status-normal = Région de combat
slmc-status-neutral = Région neutre
slmc-status-continent = Région du continent
slmc-status-safe = Terrain sûr : pas de dégâts au point d'arrivée
slmc-status-restricted = Restreint : une liste d'accès au point d'arrivée
slmc-board-count = Nombre lu sur le panneau de la région : la carte n'a pas encore répondu
slmc-click-teleport = Cliquez pour vous téléporter
slmc-players-total = { $count ->
    [one] 1 joueur
   *[other] { $count } joueurs
}
slmc-regions-active = { $count ->
    [one] 1 région active
   *[other] { $count } régions actives
}
slmc-players = { $count ->
    [one] joueur
   *[other] joueurs
}
slmc-live = En direct
slmc-stale = Ancienne
slmc-live-tip = La liste est récupérée toutes les deux minutes tant que cette fenêtre est ouverte.
slmc-busiest = Région la plus active
slmc-quiet = Régions calmes ({ $count })
slmc-tag-continent = Continent
slmc-tag-neutral = Neutre
slmc-tag-safe = Terrain sûr
slmc-tag-restricted = Restreint
slmc-footer = Mise à jour toutes les 2 minutes · source : panneaux SLMC
combat-menu-markers = Marqueurs
# Combat window pages (phase 2)
combat-page-hud = HUD
combat-page-map = Carte
combat-page-pings-markers = Pings et marqueurs
sharing-mode = Partage
sharing-mode-off = Désactivé
sharing-mode-receive = Réception
sharing-mode-send = Envoi
sharing-mode-both = Envoi et réception
sharing-state-off = Le partage est désactivé : vous n’envoyez rien et ne recevez rien.
sharing-state-both = { $count ->
    [one] Vous envoyez à { $count } résident allié de cette région et recevez de sa part.
   *[other] Vous envoyez à { $count } résidents alliés de cette région et recevez de leur part.
}
sharing-state-send = { $count ->
    [one] Vous envoyez à { $count } résident allié de cette région. Vous n’acceptez rien.
   *[other] Vous envoyez à { $count } résidents alliés de cette région. Vous n’acceptez rien.
}
sharing-state-receive = Vous recevez des résidents alliés. Vous n’envoyez rien.
sharing-state-nobody = Aucun résident allié dans cette région.
sharing-state-loading = Chargement des membres du groupe…
sides-pings-state = Pings : { $state }
sides-pings-state-sending = Envoi aux résidents alliés
sides-pings-state-off = Aucun envoi
combat-mode-off-banner = Le mode combat est désactivé : rien n’est envoyé ni reçu.
combat-tools-off-banner = Les outils de combat de la mini-carte sont désactivés : les pings et le partage en ont besoin.
combat-pings-off-banner = Les pings sont désactivés. Activez-les pour envoyer ou recevoir.
sides-manage-sharing = Gérer le partage
tactical-radar-contents-title = Ce que montre le radar
tactical-radar-look-title = L'apparence du radar
combat-page-awards = Récompenses
combat-award-export-button = Exporter vers une note
combat-award-load-button = Charger depuis une note
combat-award-notecard-export-title = Exporter les récompenses vers une note
combat-award-notecard-load-title = Charger les récompenses depuis une note
combat-award-notecard-export-help = Enregistre dans une note les noms, interrupteurs, UUID de sons et UUID d'images des onze médailles. Donnez-la à un ami, ou chargez-la sur un autre compte.
combat-award-notecard-load-help = Choisissez une note faite avec Exporter. Ses médailles remplacent les vôtres ; les interrupteurs et volumes des familles restent.
combat-award-notecard-export = Exporter
combat-award-notecard-load = Charger
combat-award-notecard-default-name = Récompenses Vulpex
combat-award-notecard-saved = Enregistrée dans votre dossier Notes.
combat-award-notecard-loaded = { $count ->
    [one] { $count } médaille chargée.
   *[other] { $count } médailles chargées.
}
combat-award-notecard-invalid = Ce n'est pas une note de récompenses Vulpex, ou un identifiant y est faux. Rien n'a été modifié.
combat-name-tags = Plaques de nom
combat-name-tags-help = Mode Combat uniquement. Garde les plaques de nom au-dessus des résidents en vue subjective, et colore celles des alliés et des ennemis avec la couleur de leur camp (Combat > Camps).
combat-mouselook-tags = Garder les plaques en vue subjective
combat-side-tags = Colorer les plaques selon le camp
combat-page-history = Historique
combat-history-title = Sessions passées
combat-history-help = Lues dans les journaux de combat enregistrés sur ce PC. Seules les sessions où le journal était activé y figurent.
combat-history-folder = Ouvrir le dossier
combat-history-refresh = Actualiser
combat-history-view = Voir les sessions passées
combat-history-failed = Impossible d’ouvrir les journaux de combat.
combat-history-loading = Lecture des journaux de combat…
combat-history-empty = Aucune session pour l’instant. Votre prochain combat apparaîtra ici.
combat-history-empty-off = Aucune session pour l’instant. Activez le journal de combat pour garder vos prochains combats.
combat-history-sessions = Sessions
combat-history-row = { $date } · { $kills } K / { $deaths } M
combat-history-score = { $kills } K / { $deaths } M
combat-history-kills = Kills
combat-history-deaths = Morts
combat-history-ratio = Ratio K/M
combat-history-length = De la première à la dernière mort
combat-history-minutes = { $count } min
combat-history-medals = Médailles
combat-history-weapons = Vos armes
combat-history-residents = Autres résidents
combat-history-more = { $count ->
    [one] et { $count } autre
   *[other] et { $count } autres
}
combat-history-note = Les tirs alliés comptent ici comme des kills, car le journal ne garde pas les camps.
combat-history-unread = { $count ->
    [one] { $count } ligne de ce journal n’a pas pu être lue.
   *[other] { $count } lignes de ce journal n’ont pas pu être lues.
}

# Le guide de démarrage
combat-guide-title = Guide de combat
combat-guide-open = Ouvrir le guide
combat-guide-skip = Passer
combat-guide-progress = Étape { $step } sur { $total }
combat-guide-turn-on = Activer
combat-guide-start = Bienvenue
combat-guide-aim = Marqueur et viseur
combat-guide-keys = Touches
combat-guide-more = Autres outils
combat-guide-start-title = Bienvenue dans le combat Vulpex
combat-guide-start-text = Un tour rapide des outils de combat. Tout est facultatif : activez ce qui vous plaît, passez le reste, et suivez les étapes dans l’ordre que vous voulez. Vous pouvez rouvrir ce guide depuis Combat › Vue d’ensemble.
combat-guide-mode-help = L’interrupteur principal. Tant qu’il est désactivé, aucun outil de combat ne fonctionne et rien n’est envoyé ni reçu.
combat-guide-bridge = Bridge Vulpex
combat-guide-bridge-help = Un petit badge que porte votre avatar. Il lit les kills de la région et transporte vos pings : le fil des kills, les récompenses et les pings en ont besoin. Vulpex le crée et vous le fait porter ; dans votre inventaire, il s’appelle « #Aurora Bridge ».
combat-guide-bridge-ready = Le bridge Vulpex est porté et fonctionne.
combat-guide-bridge-starting = Le bridge Vulpex se prépare. Cela peut prendre une minute après la connexion.
combat-guide-bridge-stopped = Le bridge Vulpex ne répond pas.
combat-guide-bridge-repair = Réparer
combat-guide-bridge-off = Le bridge Vulpex est désactivé.
combat-guide-feed-title = Voir qui a tué qui
combat-guide-feed-text = Le fil des kills liste les kills de la région sur votre écran. Pour le placer, activez le mode test ci-dessous, faites glisser le fil où vous voulez, puis désactivez le mode test.
combat-guide-aim-title = Savoir que le kill est pour vous
combat-guide-aim-text = Le marqueur de kill est une croix qui apparaît un instant au milieu de l’écran quand votre kill est confirmé. L’aperçu le montre autour de votre viseur, même quand il est désactivé.
combat-guide-crosshair-open = Réglages du viseur
combat-guide-hp-title = Garder un œil sur votre vie
combat-guide-sides-title = Distinguer alliés et ennemis
combat-guide-sides-text = L’onglet Camps décide qui est avec vous. Il donne leur marque aux résidents sur la mini-carte, trie le tableau des scores et choisit qui reçoit vos pings. Vous seul voyez les camps que vous réglez.
combat-guide-sides-kinds = Les trois camps
combat-guide-sides-friendly = Allié : dans votre équipe. Il reçoit vos pings, et vous pouvez recevoir les siens.
combat-guide-sides-hostile = Hostile : contre vous. Il ne reçoit jamais vos pings.
combat-guide-sides-unmarked = Non marqué : tous ceux que vous n’avez pas classés.
combat-guide-sides-choose = Choisir qui est qui
combat-guide-sides-choose-help = Le plus rapide est de porter le groupe de votre équipe. Dans l’onglet Camps, vous pouvez aussi marquer un résident, ou tous ceux qui portent un titre de groupe. Un clic droit sur la mini-carte marque aussi un résident.
combat-guide-sides-open = Ouvrir Camps
combat-guide-pings-title = Montrer à l’équipe où regarder
combat-guide-pings-text = Un ping marque un endroit dans le monde et sur la mini-carte pendant quelques secondes : un ennemi, un objectif ou un appel à l’aide.
combat-guide-pings-use = Ping avec { $key }
combat-guide-pings-share = Partager les pings avec vos amis
combat-guide-pings-share-help = Les pings passent par le bridge Vulpex que vous portez, et seulement dans votre région. Vos amis doivent suivre ces quatre mêmes étapes, et vous marquer comme allié eux aussi.
combat-guide-pings-on = Les pings sont activés
combat-guide-pings-both = Le partage envoie et reçoit
combat-guide-pings-friends = { $count ->
    [0] Un résident allié est dans cette région
    [one] { $count } résident allié est dans cette région
   *[other] { $count } résidents alliés sont dans cette région
}
combat-guide-pings-ready = Tout est prêt de votre côté.
combat-guide-awards-title = Fêter vos séries
combat-guide-awards-text = Doublés, séries, vengeances et autres peuvent afficher une médaille à l’écran et jouer un son. Vous seul les voyez et les entendez.
combat-guide-set = Récompenses toutes prêtes
combat-guide-set-help = Un son et une image pour chacune des 11 récompenses. Vous pourrez les changer ensuite.
combat-guide-set-use = Utiliser cet ensemble
combat-guide-example = Voir un exemple
combat-guide-set-used = Vous utilisez cet ensemble.
combat-guide-set-off = Activez la bannière de médaille ou les sons ci-dessus pour le voir ou l’entendre.
combat-guide-set-replace-title = Remplacer vos récompenses ?
combat-guide-set-replace-body = Certaines récompenses ont déjà un son, une image ou un nom à vous. Cet ensemble les remplace.
combat-guide-set-undo = Récompenses appliquées
combat-guide-awards-open = Tous les réglages des récompenses
combat-guide-keys-title = Choisir vos touches
combat-guide-keys-text = Cliquez sur une touche, puis appuyez sur la nouvelle touche ou le bouton de souris. Échap garde l’ancienne.
combat-guide-keys-combat = Touches de combat
combat-guide-keys-viewer = Bouger et parler
combat-guide-keys-viewer-help = Les raccourcis du viewer utiles en combat. Chacun peut avoir deux touches.
combat-guide-keys-open = Tous les raccourcis
combat-guide-key-shared = Cette touche sert aussi à : { $actions }
combat-guide-key-same = Le ping et le tableau des scores sont sur la même touche.
combat-guide-more-title = Quelques outils de plus
combat-guide-more-text = Utiles une fois le combat commencé. Là aussi, n’activez que ce que vous voulez.
combat-guide-scoreboard-help = Maintenez { $key } pour voir les kills et les morts de tous ceux qui ont combattu dans cette session.
combat-guide-journal-help = Garde vos combats dans des fichiers sur cet ordinateur, pour les revoir dans Historique.
combat-guide-map = Mini-carte et marqueurs
combat-guide-map-help = Changez l’apparence de la mini-carte de combat, ou placez-y vos propres marqueurs.
combat-guide-map-open = Réglages de la carte
combat-guide-markers-open = Pings et marqueurs
