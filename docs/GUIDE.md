# Idle Master Rust 2.3.1

[Français](#français) · [English](#english)

## Français

### Installation

Sur la [page des versions](https://github.com/asalemo/idle-master-rust/releases), choisissez le paquet adapté à votre système. Comparez son empreinte au fichier `SHA256SUMS.txt` avec `Get-FileHash` sous Windows, `shasum -a 256` sous macOS ou `sha256sum` sous Linux. Cette version n’a pas de signature d’éditeur vérifiée. Suivez les règles de sécurité de votre système.

**Installation classique**

- Sous Windows x64, le MSI installe l’application dans votre profil et ajoute **Idle Master Rust** au menu Démarrer. Vos raccourcis du bureau restent en place. WebView2 doit être présent.
- Sur Mac Apple Silicon, ouvrez le DMG et glissez **Idle Master.app** dans **Applications**. Cette version n’a pas été notariée par Apple. Respectez les alertes du système.
- Sous Ubuntu 24.04 x64, ouvrez le DEB dans le gestionnaire de logiciels. Cherchez **Idle Master Rust** dans le menu des applications.

**Version portable**

Extrayez le ZIP ou le fichier tar.gz dans un nouveau dossier.

- **Windows x64** — ouvrez `idle-master-desktop.exe` avec WebView2 installé. Gardez le moteur et `steam_api64.dll` à côté.
- **macOS Apple Silicon** — ouvrez `Idle Master.app`. La signature locale ne remplace pas la notarisation Apple. Si la politique du système bloque l’application, utilisez une compilation locale de confiance.
- **Linux x64** — extrayez avec `tar -xzf` pour conserver les droits d’exécution. Dans une session graphique avec WebKitGTK 4.1, lancez `./idle-master-desktop` depuis le dossier extrait. Laissez le moteur et `libsteam_api.so` dans ce dossier.

En cas d’installation incomplète, extrayez à nouveau tous les fichiers ensemble et choisissez **Vérifier les fichiers**. Le contrôle vérifie la présence et la taille non nulle du moteur et de la bibliothèque Steamworks.

**AppImage Linux x64.** Utilisez GTK 3, WebKitGTK 4.1, D-Bus et OpenSSL 3 sur le système hôte. Le coffre facultatif nécessite Secret Service. Après vérification du fichier, exécutez `chmod +x IdleMaster-2.3.1-linux-x64.AppImage` puis `./IdleMaster-2.3.1-linux-x64.AppImage`. Sans FUSE, ajoutez `--appimage-extract-and-run`. Ajoutez ensuite `--self-test` pour contrôler les bibliothèques et le moteur hors ligne sans ouvrir Steam. Les contrôles Debian 12 et Fedora 44 utilisent cette dernière commande.

## Pochettes Steam

Dans **Catalogue**, cliquez sur **Charger tous mes jeux** lorsque la file est arrêtée. Recherchez un jeu et cliquez sur son nom pour consulter son badge. Idle Master cherche les images dans le cache de Steam et sur ses serveurs. Vous pouvez désactiver **Afficher les pochettes Steam** dans les réglages.

### Langue, affichage et mises à jour

La roue dentée donne accès à dix langues. Le choix s’applique immédiatement. Au-delà de 100 jeux, les flèches permettent de changer de page. La recherche, la sélection des résultats et les totaux portent sur toute la liste. Un clic sur le jeu actif dans la barre du bas affiche sa page.

Dans **Réglages → Mises à jour**, choisissez **Vérifier maintenant**. La vérification automatique est désactivée par défaut. Si vous l’activez, elle interroge GitHub une fois par ouverture, après la première lecture réussie des badges, sans transmettre vos données Steam. Seules les versions Rust stables pour votre système sont proposées. Dès la 2.2.0, cliquez sur **Télécharger** puis confirmez pour préparer une version stable plus récente. La file continue. Attendez la confirmation, quittez complètement l’application (la réduire ne suffit pas), puis ouvrez le même raccourci. Votre installation initiale reste le point d’entrée. Les paquets vérifiés sont stockés sous votre dossier personnel dans `.idle-master-updates`. Conservez le dossier initial, même en mode portable. Les préférences et la session mémorisée restent à leur emplacement habituel. Si la vérification échoue, l’application conserve la version actuelle. En cas d’échec au démarrage avant confirmation, elle tente la version précédente. Une installation antérieure à la 2.2.0 doit être mise à niveau manuellement une fois. Les préversions sont disponibles sur [GitHub](https://github.com/asalemo/idle-master-rust/releases).

### Diagnostic sans connexion

Choisissez **Diagnostics** sur l’écran de connexion. L’application contrôle les fichiers installés, la lecture de l’index de la bibliothèque Steam et le nombre de jeux actifs détectés localement. Elle affiche le délai de rotation. **Actualiser** relance ces vérifications. Aucune connexion au compte, ouverture du coffre ou mise en jeu n’est nécessaire. « Non vérifié » signifie que l’information manque.

**Jeux en arrière-plan.** Par défaut, Idle Master poursuit la file avec un avertissement et ignore les jeux déjà en cours. Un seul jeu est géré à la fois. Si vous avez choisi la pause automatique, **Continuer quand même** désactive cette option. Le délai initial est de **1 h** sans changement. Vos réglages précédents sont conservés. Une rotation plus courte fait avancer la file plus vite sans accélérer les gains.

**Suivi par Steam** signifie que le client local détecte le jeu. La barre du bas affiche le temps écoulé entre les lectures. **Diagnostics** indique les changements de suivi. Une perte de suivi local ne suffit pas à conclure que le jeu est arrêté. Vérifiez le badge et l’inventaire. Une fois le compteur à zéro, rejouer ne renouvelle généralement pas le quota. Les [boosters Steam](https://steamcommunity.com/tradingcards/faq/?l=french) sont distribués aléatoirement aux comptes éligibles.

### Tester un jeu avec Steam

- Utilisez le même compte dans le client Steam et dans Idle Master. Pour isoler ce test uniquement, fermez les autres jeux si possible. La roue dentée permet de changer de langue et de désactiver les images Steam avant la connexion. Quand elles sont activées, le serveur d’images Steam reçoit les AppID affichés.
- **QR code Steam** — cliquez sur **Se connecter à Steam**, scannez le QR de la fenêtre officielle dans Steam Guard et vérifiez la demande sur votre téléphone. Laissez la fenêtre ouverte et cliquez sur **Utiliser cette connexion** dans les trois minutes. **Arrêter** annule la demande.
- **Saisie manuelle** — le cookie `sessionid` ne suffit pas. Préférez le QR code. En saisie manuelle, utilisez uniquement votre propre valeur `steamLoginSecure` dans le champ masqué puis **Lire les badges**. Ne communiquez jamais cette valeur, un QR ou un mot de passe. **Session mémorisée** réutilise le coffre Rust. La source C# est facultative sous Windows.
- Lire les badges ne lance aucun jeu. Sur le badge Steam du jeu choisi, relevez les cartes restant à obtenir. Comparez au chiffre de la fiche. Choisissez **Sélectionner ce jeu seul**, vérifiez qu’il reste un seul jeu sélectionné, puis **Démarrer**. L’activité peut être visible dans Steam et compter comme du temps de jeu. **Arrêter** termine le passage. Une requête déjà partie peut prendre jusqu’à 20 secondes.
- Une baisse du compteur est une estimation. Vérifiez la réception dans l’inventaire Steam. Un délai de 3 minutes teste la rotation, sans prédire les gains. Steam décide de l’attribution des cartes.

### Vérifier les cartes et la rotation

1. Dans **Réglages**, vérifiez que **Vérifier les nouvelles cartes dans l’inventaire** est activé. Cette option est active par défaut. Les notifications et l’historique sont facultatifs. Revenez à la bibliothèque et choisissez deux jeux non privés. Notez le nombre de cartes restantes sur chaque badge.
2. Réglez la rotation sur **3 min**. Pendant la vérification des compteurs, la bibliothèque provisoire permet la recherche et la consultation. Attendez la sélection finale pour lancer le passage. **Diagnostics** distingue les badges des soldes d’été et d’hiver 2024 des compteurs de jeux absents, vides ou non reconnus.
3. Dans **Statistiques**, comparez les baisses de compteur aux **Cartes vues dans l’inventaire**. Le moteur prend une référence en mémoire au début du passage. Après une baisse, il recherche les nouvelles cartes du même jeu. Un achat ou un échange simultané peut aussi ajouter une carte. Évitez les deux pendant le test. En cas de réponse incomplète, de retard ou d’indisponibilité, vérifiez directement l’inventaire. L’application ne confirme jamais une réception sur la seule baisse du compteur.
4. Après 180 secondes actives sans changement, **Diagnostics** doit indiquer la rotation. Une baisse remet le délai à zéro. Une pause suspend le chronomètre. L’estimation de durée utilise les deux dernières heures actives et demande au moins trois baisses dans cette période.
5. Notez le jeu, les compteurs avant et après, les nouvelles cartes visibles dans Steam, l’heure de rotation et le jeu suivant. Remettez **1 h** après le test. Une rotation sans carte ne confirme aucune attribution.

**Arrière-plan.** Le bouton de réduction masque la fenêtre après création de l’icône. Utilisez son menu pour rouvrir ou quitter. Relancer le programme réaffiche aussi la fenêtre. Fermer normalement termine le passage. Par défaut, le démarrage à la connexion ouvre uniquement l’application. La reprise à l’ouverture est un choix distinct.

**Données locales.** L’historique facultatif regroupe uniquement les totaux quotidiens confirmés sur cet appareil, tous comptes confondus. Désactivez-le ou utilisez **Effacer l’historique** pour le supprimer. Les journées de plus de 30 jours sont écartées à l’ouverture ou à la prochaine écriture. Les notifications omettent les jeux et le compte. Le système peut les conserver. L’inventaire reste en mémoire pendant le passage.

### Comprendre un passage sans carte

Dans **Catalogue**, utilisez le bouton de chargement des jeux du compte lorsque la file est arrêtée. Filtrez les jeux installés, puis ouvrez une ligne pour consulter le badge. Un compteur à zéro épuise les cartes normales. Un tiret indique une valeur inconnue. Vérifiez le badge individuellement en cas de doute. Demandez la liste des boosters pour voir les jeux dont Steam confirme l’éligibilité. La distribution est aléatoire.

Dans les statistiques, le bilan suit les jeux dans l’ordre du passage. Comparez les baisses du badge, les confirmations dans l’inventaire et le temps de jeu indiqué par Steam. Si la vérification d’inventaire est activée, le moteur la relance aussi au premier relevé après dix minutes sans baisse. Un achat ou un échange peut expliquer une nouvelle carte sans baisse.

Dans **Diagnostics**, consultez le dernier contrôle et sélectionnez le texte du rapport anonymisé pour le copier avant de fermer ou de démarrer un nouveau passage. Il reste en mémoire. Après trois rotations sans gain, vérifiez la connexion et le suivi Steam. Les profils équilibré et grande bibliothèque peuvent avancer après trois contrôles sans suivi et un temps Steam inchangé au-delà de sa précision, au minimum quinze minutes. Un retard de Steam reste possible.

### Rotation et statistiques

1. Dans **Réglages → Profil de rotation**, **Équilibré** démarre à 60 min. **Grande bibliothèque** commence à 30 min et active le tri par rendement. Après avoir observé une baisse totale d’au moins deux cartes pour ce jeu, le moteur attend deux fois le temps actif moyen par carte, arrondi à la minute supérieure. Il reste entre 30 et 120 min en mode équilibré ou entre 15 et 45 min en grande bibliothèque. **Tranquille** attend 2 h. Modifier le délai choisit le mode fixe. Le bandeau du jeu affiche la limite appliquée.
2. **Diagnostics** lit le temps de jeu sur le badge en même temps que le compteur. Une durée inchangée sur plusieurs relevés pendant 15 min, ou 65 min pour un affichage à l’heure près, est un indice. Steam peut retarder la mise à jour. Une valeur indisponible ne prouve aucun blocage et ne déclenche pas la rotation.
3. Pour vérifier le report, sélectionnez un jeu, fixez **3 min** et laissez deux passages se terminer sans baisse. Relancez le même jeu entre les passages. Le jeu reste visible et sort de la sélection pour 24 h. Utilisez **Réessayer maintenant** ou réintégrez-le individuellement. Une baisse remet les tentatives à zéro. Un saut manuel ne compte pas.
4. **Statistiques** distingue les baisses de compteur des cartes vues dans l’inventaire. Les totaux du jour et de la semaine depuis lundi utilisent l’heure locale et les réceptions observées depuis l’ouverture ou enregistrées sur cet appareil. Le rythme horaire du passage exclut les pauses. **Boosters possibles** liste les jeux non privés dont le compteur vérifié est à zéro. Recherchez un titre ou un AppID. Seul [Steam](https://steamcommunity.com/tradingcards/faq/?l=french) confirme l’éligibilité.
5. Le **Cache local des badges** est désactivé par défaut. Activez-le puis actualisez deux fois dans les 10 min. Les compteurs individuels réutilisés pour des lignes ambiguës sont indiqués dans Diagnostics. **Vérifier les compteurs**, la reprise automatique et le lancement utilisent des données fraîches. Les AppID, durées, baisses, tentatives et dernier compteur associés à une empreinte de compte restent utilisables 24 h. Les données expirées sont écartées à la lecture. Désactiver le cache efface la copie locale. Sans cache, l’apprentissage et les reports restent en mémoire uniquement.
6. Pour essayer **Reprendre à l’ouverture**, mémorisez la session Rust et activez la sauvegarde de la file. Après un arrêt manuel, cochez à nouveau la reprise automatique, puis rouvrez l’application. Elle valide le compte et la sélection sauvegardée. Les jeux de cette file passent en premier parmi les vérifications automatiques de compteurs manquants. Les jeux reportés sont écartés. Le nombre affiché indique combien de jeux restent admissibles, dans l’ordre sauvegardé. Si la file est vide, aucun autre jeu de la bibliothèque ne prend leur place. Cliquez sur **Annuler** pendant les 10 s ou laissez démarrer la file. Sans sauvegarde valide, aucun jeu ne démarre. **Arrêter** désactive la reprise automatique.

### Sessions et compteurs

1. Vérifiez le mode proposé avant de cliquer sur **Lire les badges**. Windows propose la session Rust si son fichier existe, ou **C# 1.12** si elle est la seule disponible. Celle-ci reste en lecture seule. Sur macOS et Linux, une préférence indique que vous avez déjà utilisé la session mémorisée. Le coffre reste fermé au démarrage sauf si vous activez la lecture des badges ou la reprise de la file à l’ouverture.
2. Steam vérifie la session choisie à la lecture. Si elle est absente ou refusée, sélectionnez une autre source, le QR code ou la saisie manuelle. L’application ne change jamais de source en cas d’erreur. Le bouton **Arrêter** interrompt la lecture.
3. Dans **Diagnostics → Vérifier un jeu**, sélectionnez **Charger tous mes jeux** pour comparer les badges aux jeux que Steam renvoie. Les titres privés restent masqués. Pour les retrouver, filtrez par jeux privés ou cherchez un AppID exact. Une absence de badge ne prouve pas qu’il reste zéro carte. Saisissez un AppID et cliquez sur **Vérifier le badge** pour une lecture directe, sans lancement ni changement de file. Si la liste du compte est indisponible, les résultats couvrent les badges et les installations locales détectées.

   Pendant la lecture, **Terminer avec ces résultats** garde les vérifications déjà faites. Le cache facultatif mémorise chaque compteur confirmé pendant dix minutes. Une interruption réseau temporaire relance la requête concernée. En cas de limitation, le moteur attend jusqu’à deux fois, avec un maximum de 120 s par attente. Si Steam demande davantage, réessayez plus tard.

   Après la liste, la barre de progression indique les contrôles individuels. L’application espace les requêtes et vérifie automatiquement tous les compteurs incomplets de jeux non privés. Dans **Diagnostics**, consultez les compteurs confirmés, ceux encore inconnus et les vérifications différées. **Vérifier les compteurs** effectue une passe complète.
4. Seuls les nombres confirmés entrent dans le total. Un zéro écarte le jeu. Un compteur illisible reste inconnu. Au démarrage, seuls les compteurs manquants de la sélection sont revérifiés avant la mise en file.

### Confidentialité, reprise et erreurs

Pour ouvrir directement la bibliothèque, choisissez **Session mémorisée**, cochez **Lire mes badges à l’ouverture** puis cliquez sur **Lire les badges**. Cette option se trouve aussi dans **Réglages** et ne lance aucun jeu. La reprise automatique de la file inclut déjà cette lecture. Si vous avez collé un `sessionid` seul, **Utiliser la session mémorisée** efface la saisie et vérifie la session Rust disponible. Si Steam la refuse, reconnectez-vous par QR code.

**Mémoriser sur cet appareil** est facultatif. Pour une nouvelle connexion, attendez la fin de la lecture et vérifiez dans **Diagnostics** que la session a été mémorisée. Au prochain accès, **Session mémorisée acceptée par Steam** confirme sa réutilisation. Sans cette option, changer de session ou fermer l’application efface la session temporaire. Avec cette option, la session validée est protégée par le système. **Réglages → Oublier la session** demande confirmation puis supprime la session Rust et sa file locale. Cela ne révoque pas la session chez Steam. Les diagnostics sont en mémoire et ne contiennent aucun secret. Les préférences sont locales.

**Conserver la file en cas d’interruption** est désactivé par défaut et nécessite une session mémorisée. Activez cette option, démarrez, sautez un jeu, puis arrêtez pendant le second. Relisez la liste dans le même mode. **Restaurer la file** charge la sélection pour vérification. En mode manuel, **Reprendre** démarre le passage. Les compteurs de temps et les statistiques redémarrent à zéro.

En mode réel, le coffre contient le numéro de compte, la date et les AppID restants. La reprise est possible pendant 24 h après la dernière transition. L’expiration interdit la reprise sans effacement immédiat. Un nouveau passage remplace la sauvegarde. Terminer la file, désactiver la reprise ou choisir **Effacer la file sauvegardée** la supprime. La reprise est indisponible en session temporaire et avec la source C#.

Si un autre jeu est détecté, la pause automatique peut suspendre le passage. La durée de la pause ne compte pas pour la rotation. À la reprise, le délai continue si le compteur est inchangé. Un changement du compteur relance le délai complet. **Diagnostics → Vérifier les compteurs** permet de contrôler les badges non résolus. Si la confidentialité ne peut pas être vérifiée ou si la session a expiré, le passage s’arrête. Vérifiez la connexion, puis relisez les badges. La reprise automatique nécessite votre accord préalable.

## English

### Installation

On the [releases page](https://github.com/asalemo/idle-master-rust/releases), choose one package for your system. Compare its hash with `SHA256SUMS.txt` using `Get-FileHash` on Windows, `shasum -a 256` on macOS or `sha256sum` on Linux. This build has no verified publisher signature. Follow your system’s security policy.

**Install the application**

- On Windows x64 the MSI installs for the current user and adds **Idle Master Rust** to the Start menu. Desktop shortcuts stay untouched. WebView2 must be available.
- On Apple Silicon open the DMG and drag **Idle Master.app** into **Applications**. This build lacks Apple notarization. Follow system warnings.
- On Ubuntu 24.04 x64 open the DEB with your package manager and find **Idle Master Rust** in the application menu.

**Use the portable build**

Extract the inner ZIP or tar.gz into a fresh folder.

- **Windows x64** — launch `idle-master-desktop.exe` with WebView2 installed. Keep the engine and `steam_api64.dll` beside it.
- **macOS Apple Silicon** — open `Idle Master.app`. The app has an ad hoc signature and lacks Apple notarization. If your system policy blocks it, use a trusted local build.
- **Linux x64** — extract with `tar -xzf` to preserve executable permissions. Run `./idle-master-desktop` in a graphical session with WebKitGTK 4.1. Keep the engine and `libsteam_api.so` in the same folder.

If the installation is incomplete, extract everything together and choose **Check files**. This checks that the engine and Steamworks library are present and nonempty.

## Steam artwork

Open **Catalog** and choose **Include account games** while the queue is stopped. Select a title to inspect its badge. Idle Master checks Steam’s local cache and requests missing artwork from Steam. Turn off artwork in Settings to disable both.

### Language, browsing and updates

Choose any of ten languages using the gear icon. The interface switches immediately. Above 100 games, the arrows change the page. Search, select matches and totals still cover the whole list. Click the current game in the bottom bar to return to its page.

Use **Settings → Updates → Check now**. Automatic checks are off by default. When enabled the app contacts GitHub once per launch after the first successful badge scan, without sending Steam data. The check looks for stable Rust builds for your platform. From 2.2.0 onward, choose **Download** and confirm to prepare a newer stable release. The queue keeps running. Wait for confirmation, quit completely (minimizing is not enough), then reopen the same shortcut. Your original installation remains the entry point. Verified packages live in `.idle-master-updates` under your home folder. Keep the original folder, even for portable builds. Preferences and saved sessions remain in place. If verification fails, the current version stays active. If startup fails before confirmation, the launcher tries the previous version. Versions older than 2.2.0 require a one-time manual upgrade. Find other prereleases on [GitHub](https://github.com/asalemo/idle-master-rust/releases).

**Linux x64 AppImage.** The host provides GTK 3, WebKitGTK 4.1, D-Bus and OpenSSL 3. Optional storage needs Secret Service. After verification, run `chmod +x IdleMaster-2.3.1-linux-x64.AppImage`, then `./IdleMaster-2.3.1-linux-x64.AppImage`. Without FUSE, append `--appimage-extract-and-run`. Append `--self-test` to check libraries and the offline engine without starting Steam. The Debian 12 and Fedora 44 checks use this command.

### Diagnostics without signing in

Choose **Diagnostics** on the sign-in screen. It checks the bundled files, readability of the local Steam library index and detected active game count. It also shows your rotation delay. **Refresh** repeats these checks without signing in, unlocking a vault or starting a game. Unverified means the information is unavailable.

**Background games.** Idle Master continues with a warning by default and skips games already running. It manages one game at a time. If you enabled automatic pause, **Continue anyway** disables that preference. The initial rotation delay is **1 h** with no change. Existing preferences are preserved. A shorter delay moves through the queue sooner without accelerating drops.

**Tracked by Steam** means the local client detects the game. The bottom bar shows elapsed time between badge checks. **Diagnostics** records tracking changes. A missing signal alone cannot prove that the game stopped. Check the badge and inventory. Ordinary play generally does not replenish drops once the counter reaches zero. [Steam boosters](https://steamcommunity.com/tradingcards/faq/?l=english) are randomly distributed to eligible accounts.

### Test one game with Steam

- Use the same account in the Steam desktop client and Idle Master. For this isolated test only, close other games if practical. The settings gear lets you change language or disable Steam artwork before signing in. When enabled, the Steam image server receives displayed AppIDs.
- **Steam QR code** — choose **Sign in to Steam**, scan the QR from the official Steam window with Steam Guard and review the request on your phone. Leave the window open and choose **Use this session** within three minutes. **Stop** cancels the request.
- **Manual entry** — a `sessionid` alone cannot authenticate you. Prefer the QR code. For manual entry, use only your own `steamLoginSecure` value in the masked field, then **Read badges**. Never share that value, a QR or a password. **Saved session** uses the Rust vault. The C# source is optional on Windows.
- Reading badges starts no game. Compare the selected game's remaining drops with its Steam badge. Choose **Select only this game**, verify that exactly one game is selected and choose **Start**. Activity can be visible on Steam and affect playtime. **Stop** ends the pass. A pending request can take up to 20 seconds to finish.
- Decreases are estimates. Check inventory for actual deliveries. Three minutes tests rotation. Steam decides when to award cards.

### Verify cards and rotation

1. In **Settings**, leave **Check new cards in Steam inventory** enabled. This is on by default. Notifications and history are optional. Pick two non-private games and note each Steam badge count.
2. Set rotation to **3 min**. You can browse and search the preliminary library while individual checks run. Wait for the final selection before starting. **Diagnostics** separates the 2024 Summer and Winter Sale badges from absent, empty and unrecognized game counters.
3. In **Statistics**, compare decreases with **Cards seen in inventory**. The engine takes an in-memory baseline at the beginning of the pass. After a decrease it looks for new cards from the same game. Trades or purchases may add cards too, so avoid both during the test. If Steam is slow or returns an incomplete inventory, check Steam directly. A badge decrease alone never confirms receipt.
4. After 180 active seconds without a change, **Diagnostics** should show the rotation. A decrease resets the timer. Pauses suspend it. The estimate uses the last two active hours and requires at least three drops during that time.
5. Record the game, before and after counts, new cards visible in Steam, rotation time and next game. Restore **1 h** after testing. Rotation without a new card does not confirm delivery.

**Background operation.** The tray button hides the window after creating the icon. Restore or quit from its menu. Relaunching the program also restores it. Closing the window normally ends the pass. Login startup only opens the application by default. Resume on open is a separate choice.

**Local data.** Optional history stores daily confirmed totals across all accounts on this device. Disable it or use **Clear history** to delete it. Days outside the last 30 calendar days are removed on startup or the next write. Notifications omit account and game names. Your operating system may retain them. Inventory data stays in memory during the pass.

### Saved sessions and counters

Windows suggests the saved Rust session if the file exists, or **C# 1.12** if only that file exists. The C# source is read-only. On macOS and Linux a preference remembers previous use of a saved session without unlocking the vault at startup unless you opt into reading badges or resuming a queue on startup. Check the source, then choose **Read badges** to validate it with Steam. If it is missing or rejected, choose another source, QR code or manual entry. No other source is tried automatically.

To open the library directly next time, choose **Saved session**, enable **Read my badges on startup**, then click **Read badges**. This option is also available in **Settings**. It starts no games. Automatic queue recovery already includes this check. If you entered only a `sessionid`, **Use saved session** clears the field and verifies the available Rust session. If Steam rejects it, sign in again using the QR code.

When you choose **Remember on this device**, wait for the badge scan to finish. **Diagnostics** confirms when the session is saved and when Steam accepts it on a later visit.

Open **Diagnostics → Library audit** and choose **Include account games** to compare badges with the games Steam returns. Private titles stay hidden. Filter by private games or search for an exact AppID. A missing badge does not establish zero remaining drops. Enter an AppID and choose **Check this AppID** for a direct read without launching or changing the queue. If Steam cannot return the account list, results cover badge pages and detected local installations.

**Finish with current results** keeps completed checks. The optional cache saves each confirmed counter for ten minutes. Temporary network failures retry the affected request. Rate limits allow up to two waits of at most 120 seconds each. If Steam asks for longer, try again later.

After the list loads, the progress bar tracks individual checks. Idle Master spaces out requests and checks all non-private games with unclear counters. **Diagnostics** shows confirmed counters, remaining unknowns and deferred checks. **Check counters** runs a full pass. Zero removes a game from the queue. Unreadable counts remain unknown and do not enter the total. Starting a pass rechecks missing counts only for selected games.

### Investigate a pass without drops

Open **Catalog** while the queue is stopped and load the account library. Filter by installation and select a game to inspect its badge. Zero means no regular drops remain. A dash means unknown. Check the badge individually if necessary. Request booster eligibility to see positive matches from Steam. Boosters are awarded randomly.

In statistics, compare badge decreases, inventory confirmations and Steam playtime in queue order. With inventory checks enabled, the engine also checks at the first reading after ten minutes without a decrease. Trades and purchases can produce new cards without a badge change.

In **Diagnostics**, review the last observation and select the anonymous report to copy it before closing or starting another pass. It stays in memory. After three stalled games without drops, check connectivity and Steam tracking. Balanced and large library profiles can rotate early after three negative tracking samples and unchanged Steam time beyond its reporting precision, at least fifteen minutes. Steam updates can be delayed.

### Rotation and statistics

1. In **Settings → Rotation profile**, **Balanced** starts at 60 min. **Large library** starts at 30 min and selects yield sorting. After observing at least two drops for a game, the engine waits twice its mean active time per card, rounded up to a minute and limited to 30–120 min or 15–45 min respectively. **Quiet** waits 2 h. Changing the delay selects fixed mode. The footer shows the applied limit.
2. **Diagnostics** reads Steam playtime alongside the badge. Several unchanged readings over 15 min, or 65 min for whole hours, are a hint. Steam updates can lag. Missing or unchanged playtime never causes rotation by itself.
3. To test deferral, select one game, set **3 min**, and complete two passes with no drops, starting it again between passes. It stays visible but leaves the selection for 24 h. Choose **Retry now** or add the game individually. Progress resets attempts. Manual skips do not count.
4. **Statistics** separates badge decreases from new inventory cards. Today and week since Monday use local time and receipts since launch or saved on this device. The hourly rate excludes pauses. **Possible booster packs** lists non-private games with explicit zero counts. Search by name or AppID. Only [Steam](https://steamcommunity.com/tradingcards/faq/) confirms eligibility.
5. **Local badge cache** defaults to off. Enable it and refresh twice within 10 min. Diagnostics shows reused individual counts for ambiguous rows. **Check counters**, automatic recovery and live starts always get fresh data. AppIDs, durations, drops, attempts and last counts linked to an account fingerprint are usable for 24 h. Expired data is discarded on read. Disabling the cache erases the stored copy. Without it, learning and deferrals last only in memory.
6. To test **Resume on open**, remember a Rust session and enable queue saving. After a manual stop, re-enable automatic recovery and reopen the app. It verifies the account and saved selection. Saved games get priority within the automatic checks for missing counters. The displayed count excludes deferred games and the remaining games keep their saved order. If none qualify, no other library game replaces them. Choose **Cancel** within 10 s or let the pass begin. Without a valid snapshot no game starts. **Stop** disables automatic recovery.

### Privacy, recovery and errors

**Remember on this device** is optional. Changing session or closing the app clears a temporary session. Opting in uses protected system storage after validation. **Settings → Forget session** asks for confirmation before removing the Rust session and its local queue. This does not revoke a session on Steam. Diagnostics stay in memory and exclude secrets. Preferences are local.

**Save the queue if interrupted** defaults to off and requires a saved session. Enable it, start a pass, skip one game and stop during the second. Refresh in the same mode. **Restore queue** loads the selection for review. In manual mode, **Resume** starts a fresh pass. Timers and statistics start over.

For live use, the vault protects the account number, timestamp and remaining AppIDs. A snapshot is valid for 24 hours after the last game boundary. Expiration prevents reuse without immediate erasure. A new run replaces it. Completion, disabling recovery or **Delete saved queue** clears it. Temporary sessions and C# imports cannot opt in.

Detection of another game can pause a pass. The rotation timer excludes paused time. It continues when the badge count is unchanged on resume and resets when the count has changed. **Diagnostics → Check counters** checks unresolved badges. Failed privacy checks and expired sessions stop a pass. Check your connection and read the badges again. Unattended recovery requires prior opt-in.
