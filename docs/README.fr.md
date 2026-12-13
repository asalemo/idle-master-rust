# Idle Master Rust

[Téléchargements](https://github.com/asalemo/idle-master-rust/releases/tag/v2.0.0) · [Wiki](https://github.com/asalemo/idle-master-rust/wiki/Accueil) · [English](../README.md)

Idle Master lit vos badges Steam pour trouver les jeux qui ont encore des cartes à donner. Il signale à Steam que vous jouez à chacun de ces titres, à tour de rôle. Vous pouvez laisser le client Steam ouvert sans télécharger ni lancer les jeux eux-mêmes.

[![Voir la démonstration en français](https://raw.githubusercontent.com/asalemo/idle-master-rust/v2.0.0/docs/videos/FR.jpg)](https://github.com/asalemo/idle-master-rust/releases/download/v2.0.0/IdleMaster-2.0.0-FR.mp4)

[Voir la démonstration en français · 20 s · MP4](https://github.com/asalemo/idle-master-rust/releases/download/v2.0.0/IdleMaster-2.0.0-FR.mp4) — Compte et jeux simulés.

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

Vérifiez le fichier de la version **2.0.0** avec `SHA256SUMS.txt` avant installation. Les versions Windows et Linux ne sont pas signées. La version macOS n’est pas notariée.

## Origine

Cette réécriture indépendante en Rust et Tauri s’inspire d’[Idle Master Extended de Jonas Nilson](https://github.com/jonas-med-ett-s/idle_master_extended) et d’[Idle Master de jshackles](https://github.com/jshackles/idle_master). Elle a débuté sur le [fork Windows](https://github.com/asalemo/idle_master_extended_updated/tree/rewrite/rust) et conserve la [licence GPL version 2](../LICENSE). Les composants Steamworks de Valve ont leurs propres conditions. Ce projet est indépendant de Valve.
