# Idle Master Rust 2.0.0 · release draft

## English

Find the games that still have Steam trading cards available. Start with one game or build a queue across your library. Idle Master skips private games and moves on after a configurable period without a badge change. Diagnostics shows the reason for each move. Statistics separates badge estimates from cards observed in your inventory.

Choose the MSI or ZIP on Windows x64, the DMG or portable archive on Apple Silicon, or the DEB, AppImage or portable archive on Linux x64. Compare the download with SHA256SUMS.txt before installing. Open the Steam client, sign in through Steam Guard and read your badges. Saving a session is optional. [Getting started](https://github.com/asalemo/idle-master-rust/wiki/Home)

## Français

Retrouvez les jeux qui ont encore des cartes Steam à donner. Essayez un seul jeu ou préparez une file. Idle Master écarte les jeux privés et passe au suivant si le compteur reste bloqué pendant le délai choisi. Diagnostics explique chaque changement. Statistiques distingue les baisses de compteur des cartes observées dans votre inventaire.

Choisissez le MSI ou le ZIP sous Windows x64, le DMG ou l’archive portable sur Mac Apple Silicon, le DEB, l’AppImage ou l’archive portable sous Linux x64. Vérifiez le téléchargement avec SHA256SUMS.txt. Ouvrez Steam, connectez-vous via Steam Guard puis lisez les badges. La mémorisation est facultative. [Guide de démarrage](https://github.com/asalemo/idle-master-rust/wiki/Accueil)

---

## Maintainer checklist · exclude this section from the release description

- [ ] Record a live pass with two eligible games. Compare a badge with inventory, check the 180-second rotation and confirm Stop closes the helper. Record results without account details.
- [ ] Check session save, restart, expiry and deletion on each native platform. Test a clean install, upgrade from the candidate and removal. Document signing and notarization status for each package.
- [ ] Verify Steamworks runtime redistribution permissions and bundled notices. Keep manual downloads unless the update signing key and verification are configured.
- [ ] Synchronize both Cargo manifests and lockfiles, Tauri configuration, UI, guides, release notes and installer versions. Replace branch artifact links with stable downloads. Check the first stable version sorts above every candidate.
- [ ] Rebuild the exact release commit on all three platforms. Verify seven packages, checksums and AppImage compatibility. Record the workflow URL and commit here.
- [ ] Review the final asset list and bilingual notes before creating any public tag or release.
