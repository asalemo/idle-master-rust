# Idle Master Rust 2.0.0-rc.5

[Wiki en français](https://github.com/asalemo/idle-master-rust/wiki/Accueil) · [Versions publiées](https://github.com/asalemo/idle-master-rust/releases) · [Guide en français](GUIDE.md#français) · [Notes de version](RELEASE.md#français) · [English](README.md)

Idle Master Rust affiche les jeux Steam pour lesquels le badge indique encore des cartes à récupérer. Choisissez une pochette pour consulter le compteur et préparer la file. Pendant le passage, la barre du bas affiche le jeu actif, la durée sans changement et le nombre de cartes estimé. **Diagnostics** explique les interruptions.

[![Idle Master Rust · Steam library](https://github.com/asalemo/idle-master-rust/raw/refs/heads/test/rc5/docs/media/preview.png)](https://github.com/asalemo/idle-master-rust/raw/refs/heads/test/rc5/docs/media/idle-master-fr.mp4)

[Voir la présentation de 25 secondes](https://github.com/asalemo/idle-master-rust/raw/refs/heads/test/rc5/docs/media/idle-master-fr.mp4) · Captures de l’application avec des données simulées, sans son.

## Se repérer dans l’application

| Écran | Utilisation |
| --- | --- |
| Bibliothèque | Cherchez un nom ou un AppID, filtrez les jeux non installés et choisissez **Sélectionner ce jeu seul** pour un premier essai. |
| File de jeux | Vérifiez l’ordre avant de démarrer. **Sauter** passe au titre suivant. **Arrêter** termine le passage. |
| Statistiques | Comparez les baisses du compteur aux cartes vues dans l’inventaire Steam. |
| Diagnostics | Vérifiez les fichiers sans connexion et retrouvez le motif d’un changement de jeu. |
| Réglages | Choisissez la langue, le délai de rotation et les options de reprise. |

## Choisir un téléchargement

| Système | Installation | Version portable |
| --- | --- | --- |
| Windows x64 | MSI avec WebView2 déjà installé | ZIP |
| macOS sur Apple Silicon | DMG | tar.gz |
| Ubuntu 24.04 x64 | DEB | tar.gz |
| Linux x64 | — | AppImage |

Connectez-vous à GitHub et récupérez l’archive **IdleMaster-release** du dernier [contrôle réussi sur test/rc5](https://github.com/asalemo/idle-master-rust/actions/workflows/rust-desktop.yml?query=branch%3Atest%2Frc5). Les fichiers de test sont disponibles 14 jours, sans publication de version. Extrayez l’archive puis choisissez un seul paquet. Le fichier `SHA256SUMS.txt` permet de vérifier l’intégrité du téléchargement. L’éditeur de cette version de test n’a pas de signature vérifiée. Le paquet macOS n’est pas notarié. Respectez les avertissements de votre système.

## File et statistiques

Dans **Réglages → Profil de rotation**, choisissez Équilibré, Tranquille, Grande bibliothèque ou un délai fixe. Les anciens délais restent fixes. Après deux passages sans carte, le jeu est reporté de 24 h. Vous pouvez réessayer tout de suite.

Le [guide de rotation et de statistiques](GUIDE.md#rotation-et-statistiques) explique le suivi du temps Steam, les totaux de l’inventaire et les boosters possibles. Le cache local et la reprise à l’ouverture sont facultatifs.

## Essayer en trois minutes

La bibliothèque devient consultable dès le premier contrôle de confidentialité. Vous pouvez chercher un jeu pendant la vérification des compteurs. **Démarrer** devient disponible lorsque la sélection est prête. **Diagnostics** distingue les badges de soldes connus des compteurs de jeux illisibles.

Le [test de réception et de rotation](GUIDE.md#vérifier-les-cartes-et-la-rotation) compare la baisse du compteur aux nouvelles cartes du même jeu dans l’inventaire. Le bouton de réduction permet de continuer en arrière-plan. Le démarrage à la connexion, les notifications et l’historique sur 30 jours sont facultatifs.

Vérifiez la source proposée puis cliquez sur **Lire les badges**. Sous Windows, la session C# peut être utilisée sans être copiée. L’application consulte automatiquement jusqu’à 24 badges individuels lorsque leur compteur manque dans la liste. **Diagnostics** affiche le bilan et permet de demander une vérification complète.

1. Ouvrez [Diagnostics sans connexion](GUIDE.md#diagnostic-sans-connexion) pour vérifier les fichiers, la bibliothèque et l’activité Steam.
2. Connectez-vous par QR code ou avec une session mémorisée. Le cookie `sessionid` seul ne suffit pas. La saisie manuelle attend la valeur de `steamLoginSecure`. Gardez-la secrète.
3. Choisissez deux jeux et **3 min** pour tester la rotation, puis revenez au profil **Équilibré** pour une utilisation normale. Le délai initial et la poursuite avec avertissement en présence d’autres jeux s’appliquent aux nouveaux profils. Les préférences précédentes sont conservées.
4. Comparez le compteur au badge. Seul l’inventaire Steam confirme la réception d’une carte. Les délais et l’obtention des cartes dépendent de Steam.

Avec **Session mémorisée**, cochez **Lire mes badges à l’ouverture** pour retrouver la bibliothèque au prochain lancement. Cette option ne lance aucun jeu. La reprise de la file se règle séparément. Lors d’une première connexion, attendez la confirmation de mémorisation dans **Diagnostics**.

Les jeux privés sont écartés. Vous pouvez désactiver les pochettes Steam avant la connexion. La recherche automatique de mises à jour est désactivée par défaut.

## Origine

Cette réécriture indépendante en Rust et Tauri s’inspire d’[Idle Master Extended de Jonas Nilson](https://github.com/jonas-med-ett-s/idle_master_extended) et d’[Idle Master de jshackles](https://github.com/jshackles/idle_master). Elle a débuté sur le [fork Windows](https://github.com/asalemo/idle_master_extended_updated/tree/rewrite/rust) et conserve la [licence GPL version 2](LICENSE). Les composants Steamworks de Valve ont leurs propres conditions. Ce projet est indépendant de Valve.
