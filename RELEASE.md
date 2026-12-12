# Idle Master Rust 2.0.0-rc.5

[Inventory test](GUIDE.md#verify-cards-and-rotation) · [Test de réception](GUIDE.md#vérifier-les-cartes-et-la-rotation)

| Platform | Installer | Portable |
| --- | --- | --- |
| Windows x64 | `IdleMaster-2.0.0-rc.5-win32-x64.msi` | `IdleMaster-2.0.0-rc.5-win32-x64.zip` |
| macOS Apple Silicon | `IdleMaster-2.0.0-rc.5-darwin-arm64.dmg` | `IdleMaster-2.0.0-rc.5-darwin-arm64.tar.gz` |
| Ubuntu 24.04 x64 | `IdleMaster-2.0.0-rc.5-linux-x64.deb` | `IdleMaster-2.0.0-rc.5-linux-x64.tar.gz` |
| Linux x64 | — | `IdleMaster-2.0.0-rc.5-linux-x64.AppImage` |

## English

**Test branch only.** [Rotation and statistics](GUIDE.md#rotation-and-statistics) covers adaptive profiles, Steam playtime, deferrals, inventory totals, potential boosters, optional caching and opt-in recovery. Linux x64 adds an AppImage with offline checks on Debian 12 and Fedora 44.

You can now browse during badge checks, minimize to the tray and compare estimated drops with new inventory cards. The app separates known sale badges from missing game counters. Settings include optional login startup, card notifications and 30 days of daily totals. The estimate uses recent active time.

This release candidate checks up to 24 unclear badge counts automatically and shows the results in Diagnostics. It suggests a saved sign-in source without opening the vault at startup by default. On Windows you can use the existing C# session in read-only mode. Choose one package above, check its hash against `SHA256SUMS.txt` and follow the included guide. Windows requires WebView2.

- Explore the library in ten languages, search across pages and choose a single game or a queue.
- Use Steam Guard QR sign-in or manual entry. Saving the session and restoring a queue are separate choices.
- Private games are skipped. Other games trigger a warning. Automatic pause is optional. The footer shows elapsed time and local Steam tracking. Diagnostics explains stalled games.
- Choose **Diagnostics** before signing in to check the installation and detected activity. Use the Steam QR code or a saved session. A `sessionid` alone cannot sign you in. The default rotation is one hour with no change. Earlier preferences are preserved.

**Testing limits.** The automated tests use synthetic data. Live sign-in and drops still need testing. These files have no verified publisher signature. The macOS application has an ad hoc signature and lacks notarization. Follow your system’s security guidance. Do not share session cookies, QR codes or account information in bug reports.

## Français

**Branche de test uniquement.** Le [guide de rotation et de statistiques](GUIDE.md#rotation-et-statistiques) présente les profils adaptatifs, le temps Steam, les reports, les réceptions, les boosters possibles, le cache et la reprise facultative. Une AppImage Linux x64 complète les paquets avec des contrôles hors ligne sur Debian 12 et Fedora 44.

Vous pouvez parcourir la bibliothèque pendant les contrôles, réduire la fenêtre et comparer les gains estimés aux cartes apparues dans l’inventaire. Les badges de soldes connus sont classés séparément. Le démarrage à la connexion, les notifications et les totaux quotidiens sur 30 jours sont facultatifs. L’estimation repose sur le temps actif récent.

Cette version vérifie automatiquement jusqu’à 24 compteurs incomplets et affiche le bilan dans Diagnostics. Par défaut, elle propose une source de connexion sans ouvrir le coffre au démarrage. Sous Windows, la session C# reste accessible en lecture seule. Choisissez un seul paquet dans le tableau, vérifiez son empreinte avec `SHA256SUMS.txt` puis suivez le guide inclus. Windows nécessite WebView2.

- Parcourez les jeux en dix langues et choisissez un seul jeu ou une file.
- Connectez-vous par QR code Steam Guard ou saisie manuelle. La mémorisation de la session et la reprise de la file sont indépendantes.
- Les jeux privés sont ignorés. Les autres jeux déclenchent un avertissement. La pause est facultative. Le bandeau indique le temps écoulé et le suivi local par Steam.
- Choisissez **Diagnostics** avant de vous connecter pour vérifier les fichiers et l’activité locale. Utilisez le QR code Steam ou une session mémorisée. Le cookie `sessionid` seul ne suffit pas. La rotation initiale est de 1 h sans changement. Les anciens réglages sont conservés.

**Limites du test.** Les contrôles automatisés utilisent des données fictives. La connexion réelle et les cartes restent à vérifier. Les paquets n’ont pas de signature d’éditeur vérifiée. L’application macOS n’est pas notariée. Respectez les avertissements du système. Ne joignez jamais de cookie, de QR code ou d’information de compte à un rapport de bug.
