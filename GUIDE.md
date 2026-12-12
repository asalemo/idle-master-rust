# Idle Master Rust 2.0.0-rc.3

[Français](#français) · [English](#english)

## Français

### Installation

Sur la [page des versions](https://github.com/asalemo/idle-master-rust/releases), choisissez un seul paquet adapté à votre système. Comparez son empreinte au fichier `SHA256SUMS.txt` avec `Get-FileHash` sous Windows, `shasum -a 256` sous macOS ou `sha256sum` sous Linux. Cette version de test n’a pas de signature d’éditeur vérifiée. Suivez les règles de sécurité de votre système.

**Installation classique**

- Sous Windows x64, le MSI installe l’application dans votre profil et ajoute **Idle Master Rust** au menu Démarrer. Vos raccourcis du bureau restent en place. WebView2 doit être présent.
- Sur Mac Apple Silicon, ouvrez le DMG et glissez **Idle Master.app** dans **Applications**. Cette version de test n’a pas été notariée par Apple. Respectez les alertes du système.
- Sous Ubuntu 24.04 x64, ouvrez le DEB dans le gestionnaire de logiciels. Cherchez **Idle Master Rust** dans le menu des applications.

**Version portable**

Extrayez le ZIP ou le fichier tar.gz dans un nouveau dossier.

- **Windows x64** — ouvrez `idle-master-desktop.exe` avec WebView2 installé. Gardez le moteur et `steam_api64.dll` à côté.
- **macOS Apple Silicon** — ouvrez `Idle Master.app`. La signature locale ne remplace pas la notarisation Apple. Si la politique du système bloque l’application, utilisez une compilation locale de confiance.
- **Linux x64** — extrayez avec `tar -xzf` pour conserver les droits d’exécution. Dans une session graphique avec WebKitGTK 4.1, lancez `./idle-master-desktop` depuis le dossier extrait. Laissez le moteur et `libsteam_api.so` dans ce dossier.

En cas d’installation incomplète, extrayez à nouveau tous les fichiers ensemble et choisissez **Vérifier les fichiers**. Le contrôle vérifie la présence et la taille non nulle du moteur et de la bibliothèque Steamworks.

### Langue, affichage et mises à jour

La roue dentée donne accès à dix langues. Le choix s’applique immédiatement. Au-delà de 100 jeux, les flèches permettent de changer de page. La recherche, la sélection des résultats et les totaux portent sur toute la liste. Un clic sur le jeu actif dans la barre du bas affiche sa page.

Dans **Réglages → Mises à jour**, choisissez **Vérifier maintenant** hors simulation. La vérification automatique est désactivée par défaut. Si vous l’activez, elle interroge GitHub une fois par ouverture, après la première lecture réussie des badges, sans transmettre vos données Steam. Seules les versions Rust stables pour votre système sont proposées. Cette version de test utilise un téléchargement manuel. Les préversions sont disponibles sur [GitHub](https://github.com/asalemo/idle-master-rust/releases).

### Première visite sans compte

1. Choisissez **Français** puis **Essayer sans compte**. Ce mode utilise des images locales, sans connexion à Steam. La bibliothèque affiche huit jeux fictifs et 55 cartes restantes. Dans **Diagnostics**, vérifiez qu’un jeu privé a été écarté et qu’un compteur reste inconnu.
2. Ouvrez une pochette. La fiche de droite change sans lancer le jeu. **File de jeux** affiche l’ordre. Utilisez **Placer en tête**, **Exclure** ou **Sélectionner ce jeu seul** pour le modifier. Les filtres et la recherche par nom ou AppID modifient seulement l’affichage. **Sélectionner les résultats** limite le prochain passage aux résultats filtrés. Les installations inconnues disparaissent des deux filtres d’installation.
3. Pour reproduire le scénario de référence, gardez tous les jeux, choisissez **Moins de cartes** et réglez le délai en bas sur **3 min**. Cliquez sur **Simuler**. Le temps est accéléré. Solar Drift conserve 4 cartes pendant 3 minutes simulées. La mention **Bloqué** apparaît et Skyline Valley prend le relais. Son compteur passe de 5 à 3. Le bandeau du bas indique alors 2 cartes obtenues estimées.
4. Cliquez sur une autre pochette. Le jeu actif reste visible en bas. Cliquez sur son nom pour revenir à sa fiche. Ouvrez **Diagnostics** pour retrouver la durée du blocage, puis **Statistiques** pour les résultats par jeu. Testez **Sauter** et **Arrêter**. **Actualiser** recharge la liste après un passage. Les exclusions restent en mémoire dans la session.
5. Le délai s’applique aussi au mode réel. Remettez **2 h** après le test. Le tri par rendement s’appuie sur les observations récentes et repousse les jeux bloqués. L’estimation de durée apparaît après trois baisses cumulées.

### Tester un jeu avec Steam

- Utilisez le même compte dans le client Steam et dans Idle Master. Fermez les autres jeux et les autres outils de ce type avant le test. Choisissez **Changer de session** si vous êtes en simulation. La roue dentée permet de changer de langue et de désactiver les images Steam avant la connexion. Quand elles sont activées, le serveur d’images Steam reçoit les AppID affichés.
- **QR code Steam** — cliquez sur **Se connecter à Steam**, scannez le QR de la fenêtre officielle dans Steam Guard et vérifiez la demande sur votre téléphone. Laissez la fenêtre ouverte et cliquez sur **Utiliser cette connexion** dans les trois minutes. **Arrêter** annule la demande.
- **Saisie manuelle** — utilisez uniquement votre propre valeur de session Steam Community dans le champ masqué puis **Lire les badges**. Ne communiquez jamais cette valeur, un QR ou un mot de passe. **Session mémorisée** réutilise le coffre Rust. La source C# est facultative sous Windows.
- Lire les badges ne lance aucun jeu. Sur le badge Steam du jeu choisi, relevez les cartes restant à obtenir. Comparez au chiffre de la fiche. Choisissez **Sélectionner ce jeu seul**, vérifiez qu’il reste un seul jeu sélectionné, puis **Démarrer**. L’activité peut être visible dans Steam et compter comme du temps de jeu. **Arrêter** termine le passage. Une requête déjà partie peut prendre jusqu’à 20 secondes.
- Une baisse du compteur est une estimation. Vérifiez la réception dans l’inventaire Steam. Un délai de 3 minutes teste la rotation, sans prédire les gains. Steam décide de l’attribution des cartes.

### Vérifier les cartes et la rotation

1. Dans **Réglages**, vérifiez que **Vérifier les nouvelles cartes dans l’inventaire** est activé. Cette option est active par défaut. Les notifications et l’historique sont facultatifs. Revenez à la bibliothèque et choisissez deux jeux non privés. Notez le nombre de cartes restantes sur chaque badge.
2. Réglez la rotation sur **3 min**. Pendant la vérification des compteurs, la bibliothèque provisoire permet la recherche et la consultation. Attendez la sélection finale pour lancer le passage. **Diagnostics** distingue les badges des soldes d’été et d’hiver 2024 des compteurs de jeux absents, vides ou non reconnus.
3. Dans **Statistiques**, comparez les baisses de compteur aux **Cartes vues dans l’inventaire**. Le moteur prend une référence en mémoire au début du passage. Après une baisse, il recherche les nouvelles cartes du même jeu. Un achat ou un échange simultané peut aussi ajouter une carte. Évitez les deux pendant le test. En cas de réponse incomplète, de retard ou d’indisponibilité, vérifiez directement l’inventaire. L’application ne confirme jamais une réception sur la seule baisse du compteur.
4. Après 180 secondes actives sans changement, **Diagnostics** doit indiquer la rotation. Une baisse remet le délai à zéro. Une pause suspend le chronomètre. L’estimation de durée utilise les deux dernières heures actives et demande au moins trois baisses dans cette période.
5. Notez le jeu, les compteurs avant et après, les nouvelles cartes visibles dans Steam, l’heure de rotation et le jeu suivant. Remettez **2 h** après le test. Une rotation sans carte ne confirme aucune attribution.

**Arrière-plan.** Le bouton de réduction masque la fenêtre après création de l’icône. Utilisez son menu pour rouvrir ou quitter. Relancer le programme réaffiche aussi la fenêtre. Fermer normalement termine le passage. Le démarrage à la connexion ouvre uniquement l’application. Il ne valide aucune session et ne lance aucun jeu.

**Données locales.** L’historique facultatif regroupe uniquement les totaux quotidiens confirmés sur cet appareil, tous comptes confondus. Désactivez-le ou utilisez **Effacer l’historique** pour le supprimer. Les journées de plus de 30 jours sont écartées à l’ouverture ou à la prochaine écriture. Les notifications omettent les jeux et le compte. Le système peut les conserver. L’inventaire reste en mémoire pendant le passage.

### Sessions et compteurs

1. Vérifiez le mode proposé avant de cliquer sur **Lire les badges**. Windows propose la session Rust si son fichier existe, ou **C# 1.12** si elle est la seule disponible. Celle-ci reste en lecture seule. Sur macOS et Linux, une préférence indique que vous avez déjà utilisé la session mémorisée. Le coffre reste fermé au démarrage.
2. Steam vérifie la session choisie à la lecture. Si elle est absente ou refusée, sélectionnez une autre source, le QR code ou la saisie manuelle. L’application ne change jamais de source en cas d’erreur. Le bouton **Arrêter** interrompt la lecture.
3. Après la liste, la barre de progression indique les contrôles individuels. L’application espace les requêtes et vérifie automatiquement jusqu’à 24 compteurs incomplets de jeux non privés. Dans **Diagnostics**, consultez les compteurs confirmés, ceux encore inconnus et les vérifications différées. **Vérifier les compteurs** effectue une passe complète.
4. Seuls les nombres confirmés entrent dans le total. Un zéro écarte le jeu. Un compteur illisible reste inconnu. Au démarrage, seuls les compteurs manquants de la sélection sont revérifiés avant la mise en file.

### Confidentialité, reprise et erreurs

**Mémoriser sur cet appareil** est facultatif. Sans cette option, changer de session ou fermer l’application efface la session temporaire. Avec cette option, la session validée est protégée par le système. **Réglages → Oublier la session** demande confirmation puis supprime la session Rust et sa file locale. Cela ne révoque pas la session chez Steam. Les diagnostics sont en mémoire et ne contiennent aucun secret. Les préférences sont locales.

**Conserver la file en cas d’interruption** est désactivé par défaut et se règle séparément en simulation et en session mémorisée. Activez cette option, démarrez, sautez un jeu, puis arrêtez pendant le second. Relisez la liste dans le même mode. **Restaurer la file** charge la sélection pour vérification. Seul **Reprendre** démarre le passage. Les compteurs de temps et les statistiques redémarrent à zéro.

En mode réel, le coffre contient le numéro de compte, la date et les AppID restants. La reprise est possible pendant 24 h après la dernière transition. L’expiration interdit la reprise sans effacement immédiat. Un nouveau passage remplace la sauvegarde. Terminer la file, désactiver la reprise ou choisir **Effacer la file sauvegardée** la supprime. La simulation utilise un fichier séparé avec des numéros fictifs. La reprise est indisponible en session temporaire et avec la source C#.

Si un autre jeu est détecté, la pause automatique peut suspendre le passage. La durée de la pause ne compte pas pour la rotation. À la reprise, le délai continue si le compteur est inchangé. Un changement du compteur relance le délai complet. **Diagnostics → Vérifier les compteurs** permet de contrôler les badges non résolus hors simulation. Si la confidentialité ne peut pas être vérifiée ou si la session a expiré, le passage s’arrête. Vérifiez la connexion, puis relisez les badges. L’application ne reprend jamais seule après un plantage.

## English

### Installation

On the [releases page](https://github.com/asalemo/idle-master-rust/releases), choose one package for your system. Compare its hash with `SHA256SUMS.txt` using `Get-FileHash` on Windows, `shasum -a 256` on macOS or `sha256sum` on Linux. This release candidate has no verified publisher signature. Follow your system’s security policy.

**Install the application**

- On Windows x64 the MSI installs for the current user and adds **Idle Master Rust** to the Start menu. Desktop shortcuts stay untouched. WebView2 must be available.
- On Apple Silicon open the DMG and drag **Idle Master.app** into **Applications**. This release candidate lacks Apple notarization. Follow system warnings.
- On Ubuntu 24.04 x64 open the DEB with your package manager and find **Idle Master Rust** in the application menu.

**Use the portable build**

Extract the inner ZIP or tar.gz into a fresh folder.

- **Windows x64** — launch `idle-master-desktop.exe` with WebView2 installed. Keep the engine and `steam_api64.dll` beside it.
- **macOS Apple Silicon** — open `Idle Master.app`. The app has an ad hoc signature and lacks Apple notarization. If your system policy blocks it, use a trusted local build.
- **Linux x64** — extract with `tar -xzf` to preserve executable permissions. Run `./idle-master-desktop` in a graphical session with WebKitGTK 4.1. Keep the engine and `libsteam_api.so` in the same folder.

If the installation is incomplete, extract everything together and choose **Check files**. This checks that the engine and Steamworks library are present and nonempty.

### Language, browsing and updates

Choose any of ten languages using the gear icon. The interface switches immediately. Above 100 games, the arrows change the page. Search, select matches and totals still cover the whole list. Click the current game in the bottom bar to return to its page.

Use **Settings → Updates → Check now** outside simulation. Automatic checks are off by default. When enabled the app contacts GitHub once per launch after the first successful badge scan, without sending Steam data. The check looks for stable Rust builds for your platform. This release candidate uses manual downloads. Find other prereleases on [GitHub](https://github.com/asalemo/idle-master-rust/releases).

### First visit without an account

1. Select **English** and **Try without an account**. This mode uses local artwork and makes no Steam requests. Expect eight sample games with 55 cards left. **Diagnostics** shows one private exclusion and one unknown counter.
2. Select a cover to inspect it. This starts no game. **Queue** shows the order. Use **Move to top**, **Exclude** or **Select only this game** to change the selection. Searching by name or AppID and filtering affect visibility only. **Select matches** restricts the next pass. Both installation filters omit unknown installations.
3. For the reference test, keep all games, choose **Fewest cards** and set the bottom rotation delay to **3 min**. Choose **Simulate**. Time is accelerated. Solar Drift stays at 4 cards for 3 simulated minutes, becomes **Stalled**, and gives way to Skyline Valley. Its count goes from 5 to 3. The bottom bar now shows 2 estimated cards earned.
4. Inspect another cover. The active game stays visible below. Click its name to return to its details. Check the duration in **Diagnostics** and per-game results in **Statistics**. Exercise **Skip** and **Stop**. **Refresh** reloads the full library after a pass. Exclusions remain in memory for this session.
5. The rotation delay also applies to live games. Reset it to **2 h** after testing. Recent yield uses session observations and moves stalled games back. Estimated hours require at least three observed drops.

### Test one game with Steam

- Use the same account in the Steam desktop client and Idle Master. Close other games and idlers before the test. Choose **Change session** to leave simulation. The settings gear lets you change language or disable Steam artwork before signing in. When enabled, the Steam image server receives displayed AppIDs.
- **Steam QR code** — choose **Sign in to Steam**, scan the QR from the official Steam window with Steam Guard and review the request on your phone. Leave the window open and choose **Use this session** within three minutes. **Stop** cancels the request.
- **Manual entry** — use only your own Steam Community session value in the masked field, then **Read badges**. Never share that value, a QR or a password. **Saved session** uses the Rust vault. The C# source is optional on Windows.
- Reading badges starts no game. Compare the selected game's remaining drops with its Steam badge. Choose **Select only this game**, verify that exactly one game is selected and choose **Start**. Activity can be visible on Steam and affect playtime. **Stop** ends the pass. A pending request can take up to 20 seconds to finish.
- Decreases are estimates. Check inventory for actual deliveries. Three minutes tests rotation. Steam decides when to award cards.

### Verify cards and rotation

1. In **Settings**, leave **Check new cards in Steam inventory** enabled. This is on by default. Notifications and history are optional. Pick two non-private games and note each Steam badge count.
2. Set rotation to **3 min**. You can browse and search the preliminary library while individual checks run. Wait for the final selection before starting. **Diagnostics** separates the 2024 Summer and Winter Sale badges from absent, empty and unrecognized game counters.
3. In **Statistics**, compare decreases with **Cards seen in inventory**. The engine takes an in-memory baseline at the beginning of the pass. After a decrease it looks for new cards from the same game. Trades or purchases may add cards too, so avoid both during the test. If Steam is slow or returns an incomplete inventory, check Steam directly. A badge decrease alone never confirms receipt.
4. After 180 active seconds without a change, **Diagnostics** should show the rotation. A decrease resets the timer. Pauses suspend it. The estimate uses the last two active hours and requires at least three drops during that time.
5. Record the game, before and after counts, new cards visible in Steam, rotation time and next game. Restore **2 h** after testing. Rotation without a new card does not confirm delivery.

**Background operation.** The tray button hides the window after creating the icon. Restore or quit from its menu. Relaunching the program also restores it. Closing the window normally ends the pass. Login startup opens only the application and never signs in or starts games.

**Local data.** Optional history stores daily confirmed totals across all accounts on this device. Disable it or use **Clear history** to delete it. Days outside the last 30 calendar days are removed on startup or the next write. Notifications omit account and game names. Your operating system may retain them. Inventory data stays in memory during the pass.

### Saved sessions and counters

Windows suggests the saved Rust session if the file exists, or **C# 1.12** if only that file exists. The C# source is read-only. On macOS and Linux a preference remembers previous use of a saved session without unlocking the vault at startup. Check the source, then choose **Read badges** to validate it with Steam. If it is missing or rejected, choose another source, QR code or manual entry. No other source is tried automatically.

After the list loads, the progress bar tracks individual checks. Idle Master spaces out requests and checks up to 24 non-private games with unclear counters. **Diagnostics** shows confirmed counters, remaining unknowns and deferred checks. **Check counters** runs a full pass. Zero removes a game from the queue. Unreadable counts remain unknown and do not enter the total. Starting a pass rechecks missing counts only for selected games.

### Privacy, recovery and errors

**Remember on this device** is optional. Changing session or closing the app clears a temporary session. Opting in uses protected system storage after validation. **Settings → Forget session** asks for confirmation before removing the Rust session and its local queue. This does not revoke a session on Steam. Diagnostics stay in memory and exclude secrets. Preferences are local.

**Save the queue if interrupted** defaults to off, with separate controls for simulation and saved sessions. Enable it, start a pass, skip one game and stop during the second. Refresh in the same mode. **Restore queue** loads the selection for review. Only **Resume** starts a fresh pass. Timers and statistics start over.

For live use, the vault protects the account number, timestamp and remaining AppIDs. A snapshot is valid for 24 hours after the last game boundary. Expiration prevents reuse without immediate erasure. A new run replaces it. Completion, disabling recovery or **Delete saved queue** clears it. Simulation uses a separate file with synthetic IDs. Temporary sessions and C# imports cannot opt in.

Detection of another game can pause a pass. The rotation timer excludes paused time. It continues when the badge count is unchanged on resume and resets when the count has changed. **Diagnostics → Check counters** checks unresolved badges outside simulation. Failed privacy checks and expired sessions stop a pass. Check your connection and read the badges again. There is no unattended restart after a crash.
