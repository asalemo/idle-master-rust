# Idle Master Rust

[Téléchargements](https://github.com/asalemo/idle-master-rust/releases/latest) · [Wiki](https://github.com/asalemo/idle-master-rust/wiki/Accueil) · [Mises à jour](https://github.com/asalemo/idle-master-rust/wiki/Mises-a-jour) · [Mes jeux Steam](https://github.com/asalemo/idle-master-rust/wiki/Audit-de-la-bibliotheque) · [English](../README.md)

Idle Master lit vos badges Steam pour trouver les jeux qui ont encore des cartes à donner. Il signale à Steam que vous jouez à chacun de ces titres, à tour de rôle. Vous pouvez laisser le client Steam ouvert sans télécharger ni lancer les jeux eux-mêmes.

https://github.com/user-attachments/assets/a893d142-f0fe-4da8-86f0-b4a5bf83dc16

*Démonstration de 20 secondes avec des jeux et un compte simulés.*

Dans **Diagnostics → Vérifier un jeu**, comparez les badges aux jeux que Steam renvoie sur demande. Recherchez un titre ou un AppID et filtrez par motif d’exclusion. Vous pouvez vérifier un AppID sans modifier la file ou terminer la lecture progressive en conservant les résultats déjà confirmés.

## Mises à jour et retour arrière

Si vous utilisez la 2.1.0 ou une version antérieure, [installez manuellement la 2.3.1](https://github.com/asalemo/idle-master-rust/releases/tag/v2.3.1) une première fois. Gardez l’installation initiale ou le dossier portable extrait.

1. Dans **Réglages → Mises à jour**, activez **Rechercher automatiquement les mises à jour**. Cette option est désactivée par défaut. Idle Master vérifie les versions une fois par ouverture, après la première lecture réussie des badges. Pour lancer la recherche immédiatement, cliquez sur **Vérifier maintenant**.
2. Cliquez sur **Télécharger** et confirmez. La file continue pendant le téléchargement et la vérification.
3. Attendez le message **Mise à jour prête**, quittez complètement l’application et rouvrez le même raccourci. Vérifiez le numéro de version dans **Réglages**.

Si la nouvelle version échoue avant de confirmer son démarrage, le lanceur essaie la dernière version fonctionnelle, puis l’installation initiale. Seuls les fichiers du programme sont concernés. [Consulter le délai de 60 secondes et les limites du retour arrière](https://github.com/asalemo/idle-master-rust/wiki/Mises-a-jour).

## Pochettes Steam

Dans **Catalogue**, cliquez sur **Charger tous mes jeux** lorsque la file est arrêtée. Recherchez un jeu et cliquez sur son nom pour consulter son badge. Idle Master cherche les images dans le cache de Steam et sur ses serveurs. Vous pouvez désactiver **Afficher les pochettes Steam** dans les réglages.

## Premier essai

Connectez-vous avec Steam Guard ou reprenez votre session mémorisée. Cliquez sur **Lire les badges**, choisissez une pochette, puis **Sélectionner ce jeu seul** et **Démarrer**. La barre du bas indique le jeu actif et le temps écoulé depuis le dernier changement du compteur.

Si vous avez déjà un autre jeu ouvert, Idle Master vous prévient et continue par défaut. Il ignore les jeux privés.

## Pourquoi le compteur reste-t-il à quatre cartes ?

Le chiffre vient du badge Steam. Le temps de jeu peut augmenter sans que le badge bouge. C’est Steam qui décide quand attribuer une carte.

Si un autre jeu attend dans la file, le profil **Équilibré** passe au suivant après une heure sans changement lors du premier essai. Si le compteur descend de quatre à trois, le délai repart de zéro.

Ouvrez **Diagnostics** pour savoir pourquoi la file a changé de jeu. Dans **Statistiques**, vous pouvez vérifier si une nouvelle carte est apparue dans votre inventaire.

Pour voir la rotation sans attendre une heure, [essayez deux jeux avec un délai de trois minutes](GUIDE.md#vérifier-les-cartes-et-la-rotation). Ce réglage raccourcit l’attente entre deux jeux sans accélérer l’attribution des cartes.

## Installation

Choisissez le MSI sous Windows x64, le DMG sur Mac Apple Silicon ou le DEB sous Ubuntu x64. Le [guide d’installation](GUIDE.md#français) couvre aussi les versions portables, l’AppImage Linux et la vérification des fichiers.

Vérifiez le fichier téléchargé avec le manifeste signé `SHA256SUMS.txt` avant installation. Le paquet Windows ne porte pas de signature Authenticode. La version macOS n’est pas notariée.

## Origine

Cette réécriture indépendante en Rust et Tauri s’inspire d’[Idle Master Extended de Jonas Nilson](https://github.com/jonas-med-ett-s/idle_master_extended) et d’[Idle Master de jshackles](https://github.com/jshackles/idle_master). Elle a débuté sur le [fork Windows](https://github.com/asalemo/idle_master_extended_updated/tree/rewrite/rust) et conserve la [licence GPL version 2](../LICENSE). Les composants Steamworks de Valve ont leurs propres conditions. Ce projet est indépendant de Valve.
