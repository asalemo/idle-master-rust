# Audit de la bibliothèque · 2.2.0

[Accueil](README.fr.md) · [English](AUDIT.md) · [Version 2.2.0](https://github.com/asalemo/idle-master-rust/releases/tag/v2.2.0)

## Pourquoi un jeu manque-t-il dans la file ?

La bibliothèque regroupe les jeux trouvés par Idle Master. La file ne retient que ceux qui peuvent être traités. **0** signifie que Steam indique zéro carte restante. **—** signifie qu’aucun nombre n’est affiché. Consultez le motif sur la même ligne.

## Retrouver un jeu

1. [Connectez-vous à Steam](GUIDE.md#sessions-et-compteurs) et laissez Idle Master lire les badges. Les diagnostics de l’écran de connexion vérifient uniquement le poste.
2. Ouvrez **Diagnostics → Audit de la bibliothèque**. La mention **Au dernier scan** indique que la liste reflète la dernière lecture.
3. Cliquez sur **Inclure les jeux du compte** pour ajouter à la comparaison les jeux renvoyés par Steam, même sans badge détecté. Si le bouton est grisé pendant un passage, vous pouvez consulter les résultats existants et attendre la fin du passage.
4. Saisissez une partie du titre ou l’AppID exact. Pour voir tous les jeux qui partagent un motif, videz la recherche et choisissez ce motif dans le menu **Tous**. Les jeux privés sont masqués par défaut. Choisissez **Jeux privés ignorés** ou recherchez leur AppID exact. Leur titre reste masqué.
5. Pour vérifier un jeu individuellement, saisissez son numéro dans le champ **AppID**, puis cliquez sur **Vérifier cet AppID**. Le résultat apparaît séparément. Cette action ne lance aucun jeu et ne modifie pas la file. Les jeux privés et les badges de soldes reconnus restent exclus.

**Exemple.** Pour une adresse de boutique qui contient `/app/12345/`, saisissez uniquement `12345`. Si la ligne indique **Absent des badges analysés** et que la lecture directe renvoie **2**, revenez à la bibliothèque et cliquez sur **Actualiser**. Si le jeu reste absent, comparez le résultat avec le badge du même compte Steam. La vérification directe ne force pas l’ajout.

## Comprendre le motif

| Motif affiché | Explication et action |
|---|---|
| Prêt à démarrer | Le dernier scan a trouvé des cartes restantes. Vérifiez la sélection et les filtres de la file. |
| Aucune carte restante | Steam indique zéro carte à récupérer pour ce badge. Le jeu reste hors de la file. |
| Jeux privés ignorés | Steam signale ce jeu comme privé. Vous pouvez conserver ce réglage. Après un changement dans Steam, actualisez la bibliothèque. |
| Jeux actifs détectés | Ce jeu était déjà lancé. Actualisez après sa fermeture. Les autres jeux en cours ne bloquent pas toute la file par défaut. |
| Ignoré | Le jeu est exclu de la sélection. Réintégrez-le dans la bibliothèque si vous souhaitez le traiter. |
| Report de 24 h après deux essais sans carte | Attendez la fin du report ou choisissez **Réessayer maintenant**. Un saut manuel ne compte pas comme un essai sans carte. |
| Badges de soldes exclus | L’application a reconnu un badge d’événement. Il ne correspond pas à un jeu à lancer. |
| Absent des badges analysés | Le jeu figure dans une autre source, par exemple la liste du compte. Vérifiez son AppID. Ce motif ne permet pas de déduire le nombre de cartes. |
| Bloc du badge absent | La page individuelle ne contient pas la section attendue. Ouvrez le badge dans Steam pour comparer. |
| Compteur absent du badge, Compteur vide ou Format de compteur inconnu | Le nombre reste incertain. Utilisez **Vérifier les compteurs** si le bouton est disponible. Les valeurs inconnues sont exclues du total. |

## Si les résultats semblent incomplets

- **Liste du compte indisponible. Résultats partiels.** La comparaison se limite aux badges et aux installations locales détectées. Réessayez **Inclure les jeux du compte** plus tard.
- **Lignes de badge illisibles** indique combien de lignes n’ont pas pu être associées à un AppID fiable. Elles ne correspondent pas forcément à autant de jeux manquants.
- L’application poursuit les vérifications individuelles au-delà de 24 jeux. **Terminer avec ces résultats** conserve les résultats obtenus et reporte le reste. Steam peut ralentir les requêtes. L’application réessaie automatiquement dans certaines limites.
- Le **Cache local des badges** est facultatif. Il conserve les compteurs individuels confirmés pendant dix minutes. **Vérifier les compteurs** relit les données sans utiliser ces valeurs.

Si le jeu apparaît mais que le compteur ne baisse pas, consultez [Comprendre un blocage](GUIDE.md#confidentialité-reprise-et-erreurs) ou [Tester les cartes et la rotation](GUIDE.md#vérifier-les-cartes-et-la-rotation). Pour signaler une anomalie, indiquez la version, le système, le motif et, si vous le souhaitez, l’AppID. Ne partagez jamais vos cookies ni votre session Steam.
