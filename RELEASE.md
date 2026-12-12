# Idle Master Rust 2.0.0-rc.3

[Inventory test](GUIDE.md#verify-cards-and-rotation) · [Test de réception](GUIDE.md#vérifier-les-cartes-et-la-rotation)

| Platform | Installer | Portable |
| --- | --- | --- |
| Windows x64 | `IdleMaster-2.0.0-rc.3-win32-x64.msi` | `IdleMaster-2.0.0-rc.3-win32-x64.zip` |
| macOS Apple Silicon | `IdleMaster-2.0.0-rc.3-darwin-arm64.dmg` | `IdleMaster-2.0.0-rc.3-darwin-arm64.tar.gz` |
| Ubuntu 24.04 x64 | `IdleMaster-2.0.0-rc.3-linux-x64.deb` | `IdleMaster-2.0.0-rc.3-linux-x64.tar.gz` |

## English

You can now browse during badge checks, minimize to the tray and compare estimated drops with new inventory cards. The app separates known sale badges from missing game counters. Settings include optional login startup, card notifications and 30 days of daily totals. The estimate uses recent active time.

This release candidate checks up to 24 unclear badge counts automatically and shows the results in Diagnostics. It suggests a saved sign-in source without opening the vault at startup. On Windows you can use the existing C# session in read-only mode. Choose one package above, check its hash against `SHA256SUMS.txt` and follow the included guide. Windows requires WebView2.

- Explore the library in ten languages, search across pages and choose a single game or a queue.
- Use Steam Guard QR sign-in or manual entry. Saving the session and restoring a queue are separate choices.
- Private games are skipped. The timer pauses during detected conflicts and continues if the count is unchanged. Diagnostics explains stalled games.
- Choose **Try without an account → 3 min → Simulate** first. Restore **2 h** afterwards. A decrease in the badge counter estimates drops. Check the Steam inventory for actual awards.

**Testing limits.** The automated tests use synthetic data. Live sign-in and drops still need testing. These files have no verified publisher signature. The macOS application has an ad hoc signature and lacks notarization. Follow your system’s security guidance. Do not share session cookies, QR codes or account information in bug reports.

## Français

Vous pouvez parcourir la bibliothèque pendant les contrôles, réduire la fenêtre et comparer les gains estimés aux cartes apparues dans l’inventaire. Les badges de soldes connus sont classés séparément. Le démarrage à la connexion, les notifications et les totaux quotidiens sur 30 jours sont facultatifs. L’estimation repose sur le temps actif récent.

Cette version vérifie automatiquement jusqu’à 24 compteurs incomplets et affiche le bilan dans Diagnostics. Elle propose une source de connexion sans ouvrir le coffre au démarrage. Sous Windows, la session C# reste accessible en lecture seule. Choisissez un seul paquet dans le tableau, vérifiez son empreinte avec `SHA256SUMS.txt` puis suivez le guide inclus. Windows nécessite WebView2.

- Parcourez les jeux en dix langues et choisissez un seul jeu ou une file.
- Connectez-vous par QR code Steam Guard ou saisie manuelle. La mémorisation de la session et la reprise de la file sont indépendantes.
- Les jeux privés sont ignorés. La rotation se met en pause si un autre jeu est détecté et conserve le temps écoulé si le compteur reste identique.
- Commencez par **Essayer sans compte → 3 min → Simuler** puis remettez **2 h**. Consultez **Diagnostics** en cas de blocage. Seul l’inventaire Steam confirme les cartes reçues.

**Limites du test.** Les contrôles automatisés utilisent des données fictives. La connexion réelle et les cartes restent à vérifier. Les paquets n’ont pas de signature d’éditeur vérifiée. L’application macOS n’est pas notariée. Respectez les avertissements du système. Ne joignez jamais de cookie, de QR code ou d’information de compte à un rapport de bug.
