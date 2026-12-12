# Idle Master Rust 2.0.0-rc.5

[Versions publiées](https://github.com/asalemo/idle-master-rust/releases) · [Guide en français](GUIDE.md#français) · [Notes de version](RELEASE.md#français) · [English](README.md)

Idle Master Rust affiche les jeux Steam pour lesquels le badge indique encore des cartes à récupérer. Choisissez une pochette pour consulter le compteur et préparer la file. Pendant le passage, la barre du bas affiche le jeu actif, la durée sans changement et le nombre de cartes estimé. **Diagnostics** explique les interruptions.

## Choisir un téléchargement

| Système | Installation | Version portable |
| --- | --- | --- |
| Windows x64 | MSI avec WebView2 déjà installé | ZIP |
| macOS sur Apple Silicon | DMG | tar.gz |
| Ubuntu 24.04 x64 | DEB | tar.gz |

Téléchargez un seul paquet dans les [versions publiées](https://github.com/asalemo/idle-master-rust/releases). Le fichier `SHA256SUMS.txt` permet de vérifier l’intégrité du téléchargement. L’éditeur de cette version de test n’a pas de signature vérifiée. Le paquet macOS n’est pas notarié. Respectez les avertissements de votre système.

## Essayer en trois minutes

La bibliothèque devient consultable dès le premier contrôle de confidentialité. Vous pouvez chercher un jeu pendant la vérification des compteurs. **Démarrer** devient disponible lorsque la sélection est prête. **Diagnostics** distingue les badges de soldes connus des compteurs de jeux illisibles.

Le [test de réception et de rotation](GUIDE.md#vérifier-les-cartes-et-la-rotation) compare la baisse du compteur aux nouvelles cartes du même jeu dans l’inventaire. Le bouton de réduction permet de continuer en arrière-plan. Le démarrage à la connexion, les notifications et l’historique sur 30 jours sont facultatifs.

Vérifiez la source proposée puis cliquez sur **Lire les badges**. Sous Windows, la session C# peut être utilisée sans être copiée. L’application consulte automatiquement jusqu’à 24 badges individuels lorsque leur compteur manque dans la liste. **Diagnostics** affiche le bilan et permet de demander une vérification complète.

1. Ouvrez [Diagnostics sans connexion](GUIDE.md#diagnostic-sans-connexion) pour vérifier les fichiers, la bibliothèque et l’activité Steam.
2. Connectez-vous par QR code ou avec une session mémorisée. Le cookie `sessionid` seul ne suffit pas. La saisie manuelle attend la valeur de `steamLoginSecure`. Gardez-la secrète.
3. Choisissez deux jeux et **3 min** pour tester la rotation, puis revenez à **1 h** pour une utilisation normale. Le délai initial et la poursuite avec avertissement en présence d’autres jeux s’appliquent aux nouveaux profils. Les préférences précédentes sont conservées.
4. Comparez le compteur au badge. Seul l’inventaire Steam confirme la réception d’une carte. Les délais et l’obtention des cartes dépendent de Steam.

La mémorisation de la session et la sauvegarde de la file sont facultatives et indépendantes. Les jeux privés sont écartés. Vous pouvez désactiver les pochettes Steam avant la connexion. La recherche automatique de mises à jour est désactivée par défaut.

## Origine

Cette réécriture indépendante en Rust et Tauri s’inspire d’[Idle Master Extended de Jonas Nilson](https://github.com/jonas-med-ett-s/idle_master_extended) et d’[Idle Master de jshackles](https://github.com/jshackles/idle_master). Elle a débuté sur le [fork Windows](https://github.com/asalemo/idle_master_extended_updated/tree/rewrite/rust) et conserve la [licence GPL version 2](LICENSE). Les composants Steamworks de Valve ont leurs propres conditions. Ce projet est indépendant de Valve.
