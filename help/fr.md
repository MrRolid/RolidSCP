# Aide de RolidSCP

RolidSCP est un gestionnaire de fichiers à deux panneaux pour les disques locaux et les serveurs SFTP.
Chaque panneau a des onglets ; un onglet est un emplacement (un dossier local ou un dossier sur un
serveur) avec son propre nom et sa propre couleur. Toutes les fonctions se trouvent dans les menus, la
plupart aussi dans la barre d'outils et dans la barre des touches de fonction en bas. La liste de tous
les raccourcis clavier se trouve sur la deuxième page de cette fenêtre.

**F10** ouvre la barre de menus sans souris : **←** **→** passent d'un menu à l'autre, **↑** **↓**
parcourent les éléments, **→** entre dans un sous-menu, **Entrée** choisit un élément, **Échap** ferme
le menu.

Avec un lecteur d'écran (Orca), la liste annonce l'élément sous le curseur (son nom, « dossier » ou la
taille, et s'il est sélectionné), les boutons et les dialogues leur nom.

## Panneaux et onglets

- **Tab** passe du panneau gauche au panneau droit et inversement. Le panneau actif a un en-tête plus
  marqué.
- **Enter** ou un double-clic ouvre un dossier, une archive (comme dossier en lecture seule) ou un
  fichier dans son application par défaut. Les programmes et les scripts ne sont jamais lancés sans
  demander ; les fichiers sur un serveur ne sont jamais exécutés. **Backspace** remonte d'un niveau.
- **Ctrl+T** ouvre un menu pour un nouvel onglet : dossier personnel, favoris, serveurs enregistrés et
  emplacements récents ; tapez pour le filtrer. **Ctrl+W** ferme l'onglet, **Ctrl+Tab** passe d'un
  onglet à l'autre. Un clic droit sur un onglet propose Dupliquer, Renommer, Couleur, Fermer et Fermer
  les autres onglets ; un double-clic le renomme. L'info-bulle d'un onglet montre son serveur, son
  adresse et son chemin. **Ctrl+K** trouve un onglet ou un serveur enregistré par son nom.
- Menus contextuels au clavier : **Shift+F10** ou la touche **Menu** ouvre le menu de l'élément sous le
  curseur (sur `..` ou dans un dossier vide, le menu du dossier), **Ctrl+Shift+F10** ou **Ctrl+Menu** le
  menu de l'onglet actif. **↑ ↓** déplacent, **→** ouvre un sous-menu (dans Changer la couleur, **↓**
  ou **Tab** parcourent les couleurs), **Entrée** choisit, **Échap** ferme. Les deux sont aussi dans
  la barre de menus : **Fichier → Menu contextuel de l'élément…** et **Paramètres → Menu de
  l'onglet…**.
- **Ctrl+D** ajoute le dossier aux favoris ou l'en retire. Les favoris et les dossiers récents sont
  dans le menu du bouton ★ de la barre (`*` quand la barre est masquée) ; **Fichier → Dossiers
  favoris…** permet de les nommer et de les ordonner.
- Dans le menu **Ctrl+T** (et le bouton **+** près des onglets), les favoris sont toujours affichés :
  **＋ Ajouter le dossier actuel** ajoute le dossier du panneau actif (aussi sur un serveur), ✏ renomme un
  favori et 🗑 le retire (cliquez encore une fois pour confirmer, **Échap** revient en arrière).
- Commencez à taper pour filtrer la liste ; **Esc** efface le filtre.
- **Ctrl+F1**, **Ctrl+F2** et **Ctrl+Shift+F1** basculent entre la vue courte, la vue détaillée et
  les miniatures. **Alt+←** et **Alt+→** reculent et avancent dans l'historique des dossiers.
- Toutes les boîtes de dialogue fonctionnent de la même façon : **Entrée** active le bouton mis en
  évidence, **Échap** ou ✕ annule, **Tab** passe d'un champ à l'autre. On déplace une boîte de dialogue
  par sa barre de titre ; ⓘ affiche plus d'aide.
- Les onglets, les couleurs et les dossiers sont enregistrés en permanence et restaurés au prochain
  démarrage.
- Au-dessus de chaque panneau se trouve une barre : une liste déroulante des dossiers du chemin depuis
  la racine (**Alt+↓** ; flèches, **Entrée**, **Échap**), pour un panneau local aussi les disques de
  cet ordinateur avec leur taille ; puis Précédent, Suivant, Niveau supérieur, Dossier racine
  (**`Ctrl+\`**), Dossier personnel (**Ctrl+H**), Actualiser et les favoris (★). Dans une archive, la
  liste commence par le dossier où se trouve l'archive ; dans les résultats d’une recherche, elle n’est
  pas disponible. **Affichage → Barre au-dessus des panneaux** masque la barre ; les boutons `/ .. ~ *`
  reviennent alors dans la ligne du chemin.
- Chaque partie du chemin est un bouton : un clic ouvre ce dossier (aussi sur un serveur et dans une
  archive ; un clic sur le dossier où vous êtes l'actualise), le bouton du milieu l'ouvre dans un
  nouvel onglet à côté de l'onglet actuel, et la partie sous la souris est mise en évidence. Un
  chemin trop long pour la ligne est raccourci par la gauche avec « … » (un clic dessus ouvre la
  liste déroulante du chemin) ; la dernière partie reste toujours entière. Pour saisir un chemin,
  double-cliquez sur la partie vide de la ligne, cliquez sur le crayon à son extrémité ou appuyez
  sur **Ctrl+G**.
- À droite, la ligne du chemin montre l'espace libre du disque (une fine barre et « Libre : X sur Y
  »), son système de fichiers (ext4, btrfs, nfs4, fuse.sshfs…) et, pour les disques de cet
  ordinateur, un badge avec l'état du disque ; dans un panneau étroit, « Libre : » disparaît
  d'abord, puis la taille du disque, puis le système de fichiers. Dans une archive, elle montre le
  disque où se trouve l'archive. Un clic ouvre le détail.
- L’espace libre est l’espace dont vous disposez, le même nombre que celui de `df` (« Avail »).
  Survolez-le pour voir la taille du disque, le pourcentage utilisé tel que `df` le calcule et, s’il
  y en a, l’espace réservé au système, que seul l’administrateur peut utiliser. Sous 10 % du disque
  ou 25 Go (le plus petit des deux), le texte est un badge ambre ; sous 5 % ou 10 Go, et toujours à
  0, un badge rouge. Là où cette couleur ne ressortirait pas sur la ligne du chemin, le badge est
  inversé : sombre avec un texte ambre, ou blanc avec un texte rouge. Le nombre se met à jour tout seul : sur les disques de cet ordinateur toutes
  les 3 s (toutes les 10 s quand la fenêtre n’a pas le focus), sur les serveurs et les disques
  réseau toutes les 30 s, et aussitôt qu’un transfert ou une autre opération du programme se
  termine.
- Un clic droit sur l'espace vide de la liste (ou sur `..`) propose **Nouveau fichier…**, **Nouveau
  dossier**, **Actualiser**, **Ajouter le dossier aux favoris**, **Ouvrir un terminal ici** et
  **Propriétés du disque…** (espace libre, système de fichiers et état du disque).
- Dans la liste détaillée, de fines lignes séparent les colonnes. Faites glisser une ligne entre les
  titres des colonnes pour changer la largeur de la colonne à sa droite ; un double clic ajuste la
  colonne à son contenu. Nom occupe le reste du panneau et s’élargit donc avec la fenêtre ; dans un
  panneau étroit, Permissions puis Modifié sont masqués. Les largeurs sont gardées séparément pour le
  panneau de gauche et celui de droite (même après un redémarrage) ; **Affichage → Réinitialiser la
  largeur des colonnes** rétablit les valeurs par défaut. Un nom ou une extension qui ne tient pas se
  termine par « … » ; survolez-le pour le voir en entier.
- Les listes se tiennent à jour toutes seules. Un dossier de cet ordinateur montre en un instant les
  changements faits par d’autres programmes. Un dossier sur un serveur (ou sur un disque réseau) est
  actualisé quand vous y revenez – un autre onglet, l’autre panneau ou le retour dans la fenêtre – si la
  liste date de plus de 5 secondes, et tant que la fenêtre est active, aussi toutes les 30 secondes
  (**Affichage → Actualisation automatique** : désactivée, 10 s, 30 s, 1 min ou 5 min ; un dossier de
  plus de 20 000 éléments au plus toutes les 5 minutes). Le curseur, les sélections, la position de
  défilement, le tri et les tailles de dossiers calculées restent. Rien n’est actualisé pendant que vous
  renommez dans la liste, faites glisser ou qu’un dialogue est ouvert, et une connexion perdue n’est pas
  réessayée. Après vos propres opérations, tous les onglets qui montrent le dossier sont actualisés ;
  **Ctrl+R** actualise tout de suite.

## Sélection des fichiers

- **Insert**, **Space** ou **Ctrl+clic** sélectionne un élément ; **Ctrl+A** sélectionne tout ou rien.
- **Shift+clic** sélectionne les éléments du dernier cliqué ou sélectionné jusqu’à celui que vous
  cliquez. **Shift** avec **↑ ↓ PgUp PgDn Home End** sélectionne de là jusqu’au curseur pendant qu’il
  se déplace ; en revenant, seul ce que cette plage a sélectionné est désélectionné. **Outils →
  Sélectionner jusqu’au début / Sélectionner jusqu’à la fin** fait la même chose que **Shift+Home** et
  **Shift+End**. Un clic sans touche déplace le curseur et garde la sélection. Le début de la plage est
  retrouvé par son nom après une actualisation, un tri ou le filtre rapide ; `..` n’est jamais
  sélectionné. Le glisser copie toujours, et **Shift** maintenue au moment de déposer les fichiers les
  déplace (Shift+clic seul ne déplace jamais rien).
- **Num+** sélectionne un groupe par un masque comme `*.jpg;*.png`, **Alt+−** désélectionne un
  groupe, **Alt+I** inverse la sélection.
- Les dialogues de masque de **Num+** et **Alt+−** retiennent le dernier masque et l'état de
  **Inclure les dossiers**, chacun pour soi et aussi après un redémarrage. Sur un serveur marqué
  comme production, **Inclure les dossiers** est toujours désactivé à l'ouverture du dialogue, et le
  choix fait alors n’est pas retenu.
- La ligne sous la liste indique le nombre d'éléments sélectionnés et leur taille.
- **Alt+Space** (ou **Shift+Space**) calcule la taille du dossier sous le curseur ou des dossiers
  sélectionnés, **Alt+Shift+Enter** celle de tous les dossiers du panneau.

## Copier, déplacer, renommer

- **F5** copie les éléments sélectionnés (ou l'élément sous le curseur) vers le dossier de l'autre
  panneau, **F6** les déplace. Les deux fonctionnent entre disques et serveurs, et aussi entre deux
  serveurs.
- Le dossier cible de la copie et du déplacement peut être modifié, choisi parmi les cibles récentes ou
  sélectionné avec **Parcourir…** (sur le disque ou sur le serveur).
- Faites glisser des fichiers avec la souris vers l'autre panneau, sur un dossier, sur `..` ou sur un
  onglet (maintenez-les au-dessus d'un onglet pour l'afficher). Glisser copie, avec **Shift** déplace,
  **Échap** annule le glissement. La boîte de dialogue Copier ou Déplacer demande toujours d'abord.
- Lorsqu'un fichier existe déjà dans la cible, vous choisissez : ignorer, écraser seulement les plus
  anciens, écraser, ou reprendre un transfert interrompu. Le choix par défaut se règle dans le menu
  Paramètres.
- Les fichiers sont écrits sous un nom temporaire et renommés une fois complets : un transfert
  interrompu ne laisse donc jamais un fichier à moitié écrit sous le vrai nom.
- La reprise ne continue qu’un fichier partiel (`.filepart`) du même fichier source : son chemin, sa
  taille et sa date de modification sont gardés à côté. Un fichier partiel d’une autre source ou
  d’une source inconnue n’est pas touché et est signalé ; choisissez **Écraser** pour recommencer.
- Quand la cible contient le fichier partiel d’un fichier que vous copiez ou déplacez, la fenêtre le
  dit et **Reprendre** est présélectionné là où **Écraser** le serait autrement, ou là où le fichier
  lui-même n’est pas encore dans la cible. Votre propre choix n’est jamais modifié.
- Un fichier d’un disque local compte comme modifié même si sa taille et sa date de modification sont
  les mêmes : le programme regarde aussi son numéro sur le disque (inode) et l’heure du dernier
  changement de son état, les deux heures en nanosecondes. Il n’est alors pas repris et un déplacement
  ne le supprime pas. Les serveurs n’indiquent que la taille et des secondes entières.
- **Pourquoi un fichier est parfois renvoyé depuis le début :** après une coupure, un fichier
  interrompu reprend depuis son fichier partiel. Avant cela, la nouvelle connexion termine sur le
  serveur la session de l’ancienne connexion, afin que rien de ce que l’ancienne connexion a envoyé ne
  puisse y arriver en retard. Quand ce n’est pas possible (un serveur sans shell, par exemple un compte
  SFTP uniquement) et que la connexion passe par un proxy ou une commande proxy, reprendre n’est pas
  sûr : le proxy peut encore livrer les dernières requêtes de l’ancienne connexion. Le fichier est
  alors renvoyé depuis le début sous un nom de fichier partiel propre (`nom.r….filepart`) ; la file et
  le journal l’indiquent. Les fichiers partiels laissés ainsi sont supprimés à la fin du transfert et à
  la connexion suivante, mais seulement ceux que le programme a notés et qui sont encore tels qu’ils
  ont été notés. Une requête tardive peut encore laisser ensuite un fichier partiel vide ; il n’est
  jamais repris. Sur ces serveurs, supprimer, renommer et créer des dossiers juste après une coupure à
  travers un proxy ne sont pas non plus protégés contre les requêtes tardives.
- Quand le disque cible est plein ou que le quota disque est épuisé, le transfert s’arrête et le dit ;
  un fichier plus ancien du même nom reste tel quel et la partie écrite est conservée. Libérez de
  l’espace et appuyez sur **Réessayer** dans la file des transferts : le transfert reprend là où il
  s’est arrêté. Un serveur ne signale souvent que « Failure » ; le programme regarde alors l’espace
  libre sur le serveur.
- Avant une copie, ou un déplacement vers un autre disque ou serveur, le programme compte la taille
  des fichiers (au plus 3 s) et regarde l’espace disponible sur la cible. S’ils ne tiennent pas, il
  indique l’espace nécessaire et l’espace disponible, et demande : **Annuler** est présélectionné et
  Entrée annule ; **Copier quand même** (**Déplacer quand même**) lance le transfert, par exemple
  quand il écrase des fichiers et a donc besoin de moins. Un déplacement sur le même disque n’est
  qu’un renommage et n’est pas vérifié.
- Un déplacement entre disques ou serveurs ne supprime un fichier source que s’il n’a pas changé
  pendant le transfert (taille et date de modification) et que la copie a la même taille. Avec
  **Vérifier par somme de contrôle avant de supprimer la source** (activé par défaut, aussi entre
  disques locaux), la copie est d’abord écrite sur le disque, relue depuis celui-ci et comparée ;
  une différence est signalée et la source reste. La file des transferts nomme ces étapes
  (**Écriture de la copie sur le disque**, **Vérification avant la suppression de l'original**,
  **Suppression de l'original**) et le temps restant en tient compte. Pendant ce temps, le fichier est
  aux deux endroits. **Annuler** avant le début de la suppression conserve tous les originaux ; les
  copies terminées restent aussi dans la cible. Pour terminer un tel déplacement, déplacez à nouveau
  les mêmes éléments avec **Reprendre un transfert interrompu** : rien n’est recopié, les copies sont
  seulement vérifiées.
- **F2** ou **Shift+F6** renomme directement dans la liste : le nom sans l'extension est sélectionné,
  **Enter** confirme, **Esc** annule.
- **F7** crée un dossier. **F8** met les fichiers des disques de cet ordinateur à la corbeille du
  bureau (avec confirmation) : les gestionnaires de fichiers la montrent et peuvent restaurer les
  fichiers ; un fichier sur un autre disque va dans la corbeille propre à ce disque, et là où il n'y en
  a pas (disque en lecture seule), rien n’est supprimé et le programme le dit. **Shift+F8** supprime
  définitivement ; les fichiers sur un serveur sont toujours supprimés définitivement (la question dit
  SUR LE SERVEUR). La corbeille peut être désactivée dans **Paramètres → Copie et déplacement**. La suppression
  s’exécute dans la file des transferts avec le nombre d’éléments supprimés ; **Annuler** l’arrête (ce
  qui est déjà supprimé le reste).
- Les tubes (FIFO), sockets, périphériques et liens symboliques qui ne mènent nulle part (cible
  absente ou boucle) ne sont pas copiés : ils sont ignorés et listés dans le rapport final, le reste
  de la copie continue.
- Les noms inhabituels sont copiés à l’identique : sauts de ligne, barre oblique inverse, noms de
  255 octets et, sur les disques de cet ordinateur, noms qui ne sont pas en UTF-8 valide. La liste
  les affiche sur une ligne : caractères de contrôle comme `\n` ou `\t`, chaque octet invalide comme
  `\xFF`. Un nom qui n’est pas en UTF-8 valide ne peut pas être envoyé à un serveur (SFTP prend les
  noms comme du texte) ; c’est signalé.
- La file de transferts exécute jusqu'à trois transferts à la fois. La limite de vitesse se trouve
  dans la boîte de dialogue de copie. La vitesse d'un transfert s'affiche 2 s après que les premiers
  octets bougent ; le temps restant, une fois la vitesse stable (après 10 à 30 s).
- **Ce qu'une copie conserve** en plus du contenu : les permissions (lecture, écriture, exécution ;
  setuid, setgid et sticky sont omis) et la date de modification. Elle ne conserve pas le propriétaire
  ni le groupe (la copie appartient à l'utilisateur qui l'écrit), les ACL, les attributs étendus (ni les
  étiquettes SELinux ni les capabilities de fichier) ni les liens physiques (chaque lien devient un
  fichier à part). SFTP ne peut pas du tout transmettre les ACL ni les attributs étendus. Un fichier
  écrasé est remplacé par un nouveau, ses propres ACL et attributs disparaissent donc aussi ; le nouveau
  fichier reçoit ce que le dossier donne aux nouveaux fichiers (par exemple une ACL par défaut).
- **Les dates** sont affichées dans le fuseau horaire de cet ordinateur, celles des fichiers d'un
  serveur aussi, quel que soit le fuseau du serveur. **Écraser seulement les plus anciens** compare les
  dates à la seconde près, indépendamment des fuseaux horaires. Une copie garde la date de sa source,
  une horloge de serveur déréglée ne gêne donc pas pour les fichiers copiés ; elle gêne pour les
  fichiers modifiés sur le serveur, qui reçoivent l'heure du serveur : si son horloge avance d’une
  heure, un fichier modifié là-bas paraît plus récent d’une heure.
- **Glisser vers d'autres applications** (X11) : faites glisser des fichiers ou des dossiers hors de la
  fenêtre, par exemple vers un gestionnaire de fichiers ou un éditeur. Les fichiers locaux sont copiés,
  avec **Shift** déplacés. Les fichiers d'un serveur ou d’une archive sont seulement copiés : une
  application qui prend en charge l'enregistrement direct (XDS) les reçoit téléchargés dans son dossier
  par la file des transferts ; sinon ils sont d'abord téléchargés dans un dossier temporaire privé (au-delà
  de 1 Gio, une confirmation est demandée), supprimé quand plus rien ne l'utilise et à la fermeture.
  Certaines applications n'attendent les fichiers qu'environ 30 secondes : un gros téléchargement peut
  donc échouer par ce chemin. De retour au-dessus de la fenêtre, le glisser continue à l'intérieur ;
  **Échap** l'annule. Sous Wayland, voir **Glisser-déposer sous Wayland** plus bas.

## Glisser-déposer sous Wayland <!-- wayland -->

- Sous Wayland, on ne peut pas encore glisser des fichiers vers d'autres programmes ni depuis eux (un
  gestionnaire de fichiers, un logiciel de courrier, une messagerie), dans aucun sens. La bibliothèque
  de fenêtres sur laquelle repose le programme n'a pas de glisser-déposer sous Wayland ; sa prochaine
  version l'a, et le programme l'utilisera quand elle sera prête. Le glissement entre les panneaux et
  les onglets fonctionne.
- **Le remède :** afficher la fenêtre par XWayland, comme une fenêtre X11. Le glissement fonctionne
  alors partout où le bureau le transmet entre programmes X11 et Wayland. GNOME le fait dans les deux
  sens (testé) ; dans un test avec KDE Plasma (KWin 6.3), on pouvait glisser des fichiers dans le
  programme, mais pas en dehors, comme pour les autres programmes X11.
- Activez **Paramètres → Glisser-déposer → Sous Wayland, utiliser X11 (XWayland)** et relancez le
  programme. C'est désactivé par défaut. Ou lancez-le une fois ainsi depuis un terminal :
  `WAYLAND_DISPLAY= rolidscp` (deb et rpm), ou `WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage` avec
  le nom de votre AppImage.
- **Ce que vous perdez :** le texte est moins net avec une mise à l'échelle fractionnaire (par exemple
  125 % ou 150 %) : XWayland dessine la fenêtre à l'échelle 1 et le bureau l'étire ; à 100 % et 200 %
  il reste net. Avec des écrans à des échelles différentes, la fenêtre a une seule échelle pour tous.
  **D'autres programmes X11 peuvent lire ce que vous tapez dans la fenêtre, le mot de passe principal
  aussi** ; une fenêtre Wayland sépare les programmes. Le presse-papiers et les méthodes de saisie
  passent par XWayland.
- La première fois que vous glissez des fichiers hors de la fenêtre sous Wayland, la ligne en bas de
  la fenêtre dit que cela ne fonctionne pas ; **Que faire…** ouvre cette partie de l'aide. **Aide →
  Glisser-déposer sous Wayland…** l'affiche aussi, avec ce sur quoi la fenêtre tourne maintenant.

## Serveurs

- **Ctrl+O** ouvre le gestionnaire de serveurs. Saisissez le serveur sous la forme `host` ou
  `user@host:port`, enregistrez-le avec un nom et une couleur d'onglet (**Enregistrer le serveur**), puis connectez-vous
  avec **Enter**.
- **Dupliquer…** sous la liste des serveurs enregistrés crée une copie avec tous ses réglages sous un
  nouveau nom (« Web (copie) »). Si le serveur a un mot de passe enregistré, vous choisissez s'il est
  copié aussi (il faut alors le mot de passe principal) ; par défaut, il ne l'est pas. Les
  modifications non enregistrées du formulaire ne sont pas copiées.
- Marquez un serveur comme **serveur de production** : ses onglets ont un en-tête rouge et les actions
  dangereuses demandent une confirmation supplémentaire (la suppression ne peut pas être confirmée avec
  Enter).
- Sur un serveur de production, la copie, l’envoi, le déplacement et la création d’un dossier ne se
  confirment pas non plus avec Entrée, et la copie ne commence jamais par Écraser (Ignorer les
  existants est présélectionné).
- **Se connecter via** un autre serveur enregistré (un serveur de rebond, ProxyJump dans OpenSSH) :
  le programme se connecte d'abord à ce serveur, avec sa propre clé ou son mot de passe enregistré,
  puis de là au serveur cible. L'adresse du serveur cible est alors celle que voit le serveur de
  rebond, par exemple une adresse de son réseau local. Les clés des deux serveurs sont vérifiées, et
  une question sur une clé inconnue indique duquel il s'agit. Un serveur de rebond peut lui-même en
  avoir un (au plus quatre à la suite). Après une coupure, la connexion est rétablie par le même
  chemin, et le terminal (**Ctrl+P**) passe aussi par là. Un serveur enregistré par lequel passent
  d'autres serveurs ne peut pas être supprimé tant qu’ils n'ont pas un autre chemin.
- **Hôtes de `~/.ssh/config`** (Paramètres → Hôtes de ~/.ssh/config…, ou le groupe sous les
  serveurs enregistrés dans le gestionnaire de serveurs) : les entrées `Host` de votre
  `~/.ssh/config` sans caractères génériques, en lecture seule. Le fichier est relu à l'ouverture du
  gestionnaire et à chaque connexion, et n’est jamais modifié. Sont repris `HostName`, `Port`,
  `User`, `IdentityFile`, `IdentitiesOnly`, `ProxyJump`, `ProxyCommand` (voir plus bas), `HostKeyAlias`, `ConnectTimeout`,
  `UserKnownHostsFile` et `GlobalKnownHostsFile` (lus seulement), avec `Host`, `Match` (`host`,
  `originalhost`, `user`, `localuser`, `all`) et `Include`, comme dans OpenSSH. Un bloc `Match exec`
  est ignoré (il exécuterait une commande), et les réglages qui affaibliraient la vérification des
  clés des serveurs (`StrictHostKeyChecking no`, `UserKnownHostsFile /dev/null`, anciens algorithmes
  ajoutés avec `+`) ne sont pas appliqués : l'hôte affiche ⚠ et ce qui a été laissé de côté. Les
  autres mots-clés vont seulement dans le journal. **Enregistrer comme serveur** fait de l'hôte (et
  de ses serveurs de rebond) un serveur enregistré ordinaire ; le fichier ne le modifie plus. Les
  serveurs enregistrés ne reprennent jamais rien du fichier.
- **Commande de proxy** (ProxyCommand dans OpenSSH) : un serveur enregistré peut être atteint par
  une commande au lieu d’une connexion directe, par exemple `nc -X connect -x proxy:3128 %h %p`.
  Elle est lancée avec `sh -c` sur cet ordinateur (`%h`, `%p`, `%r` sont l'adresse, le port et
  l'utilisateur, `%%` un signe pourcent), sa sortie d'erreur va dans le journal et explique une
  connexion échouée, et elle est arrêtée quand la connexion se termine. Une commande saisie dans le
  gestionnaire de serveurs est lancée sans question. Un `ProxyCommand` de `~/.ssh/config` est
  affiché entièrement rempli et n’est lancé qu'après votre confirmation ; c'est exactement ce texte
  qui est retenu, et si le fichier le change, la question est reposée (une reconnexion ne lance
  jamais d'elle-même une commande modifiée). Une commande de proxy et **Se connecter via**
  s'excluent, comme dans OpenSSH.
- **Plusieurs chemins vers un serveur** (menu Paramètres → Chemins vers ce serveur…, ou **Autres
  chemins** dans le gestionnaire de serveurs) : un serveur enregistré peut être atteint par plus d’un
  chemin, par exemple par son adresse sur le réseau local et de l’extérieur via un serveur de rebond
  ou un proxy. Chaque chemin a sa propre adresse et son port et au plus un parmi : un serveur de
  rebond, un proxy, une commande de proxy ; l’utilisateur, la clé et le mot de passe sont ceux du
  serveur. Les chemins sont essayés dans l’ordre, l’adresse ci-dessus d’abord ; chaque chemin sauf le
  dernier a 3 secondes, et seul un chemin qui ne peut pas être connecté passe au suivant. La clé du
  serveur est vérifiée sous le nom du premier chemin sur tous les chemins : une autre clé sur
  n’importe quel chemin refuse la connexion, et aucun autre chemin n’est essayé. Le chemin utilisé
  est affiché dans la barre au-dessus du panneau et dans l’info-bulle de l’onglet ; après une
  coupure, la connexion repart du premier chemin. Les hôtes de `~/.ssh/config` ont le seul chemin que
  donne le fichier.
- Le terminal (Ctrl+P) d’un serveur à plusieurs chemins prend le chemin de la connexion du
  panneau ; sans connexion, il prend le premier chemin qui répond à une courte vérification (3
  secondes pour chacun sauf le dernier), et ssh vérifie lui aussi la clé sous le nom du premier
  chemin.
- **Proxy** (SOCKS5 ou HTTP CONNECT) : dans le gestionnaire de serveurs, un serveur enregistré peut
  passer par un proxy : « celui par défaut des Paramètres », « aucun proxy » ou le sien (adresse,
  port, utilisateur et mot de passe facultatifs). Le proxy par défaut se règle dans Paramètres →
  **Proxy par défaut…** (la section Proxy par défaut de la fenêtre des paramètres, enregistrée avec son bouton Enregistrer, le mot de passe seulement dans les mots de passe enregistrés) ; les connexions rapides l'utilisent aussi. Le proxy résout le nom du
  serveur, donc les noms que seul son réseau connaît fonctionnent aussi. Seule la première connexion
  qui quitte cet ordinateur passe par lui : le serveur lui-même ou le premier serveur de rebond. Les
  variables d'environnement `ALL_PROXY` et `https_proxy` ne sont pas utilisées. Le mot de passe du
  proxy n’est gardé que dans les mots de passe enregistrés (derrière le mot de passe principal) ; un
  proxy HTTP le reçoit en clair, c'est pourquoi le mot de passe d'un proxy HTTP n’est enregistré
  qu'après confirmation d'un avertissement. Le terminal (Ctrl+P) suit le même chemin : ssh reçoit ce
  programme comme `ProxyCommand`, et le mot de passe enregistré du proxy lui est transmis comme un
  mot de passe ssh, jamais sur une ligne de commande. Un proxy ne peut pas être combiné avec une
  commande proxy ; les hôtes de `~/.ssh/config` prennent leur chemin dans le fichier.
- La clé du serveur est vérifiée dans deux listes : la liste des serveurs connus propre au
  programme (`~/.config/rolidscp/known_hosts`) et `~/.ssh/known_hosts`, que le programme lit seulement
  et ne modifie jamais. Une nouvelle clé n’est ajoutée à la liste du programme qu'après confirmation
  de son empreinte ; une clé modifiée est refusée, de même qu'une clé marquée `@revoked`. Quand les
  deux listes ne s'accordent pas sur un serveur (l'une a la clé envoyée par le serveur, l'autre une
  clé différente), le programme ne se connecte pas et indique les deux lignes : demandez à
  l'administrateur du serveur quelle clé est la bonne et supprimez la mauvaise ligne. La liste du
  système `/etc/ssh/ssh_known_hosts`, tenue par l'administrateur, est lue comme troisième liste
  (aussi par le terminal) et jamais modifiée ; si elle ne peut pas être lue, elle est ignorée.
- La connexion essaie ssh-agent, vos clés, puis le mot de passe. Les mots de passe enregistrés sont
  conservés chiffrés, protégés par un mot de passe principal.
- Les mots de passe enregistrés se verrouillent à nouveau après un délai réglable depuis leur dernière
  utilisation (Paramètres → Mot de passe principal (mots de passe enregistrés) → Verrouiller
  automatiquement, 60 secondes par défaut) ; la barre d'état affiche le temps restant. Le verrouillage
  efface aussi les mots de passe gardés pour la reconnexion.
- Si la connexion est coupée, RolidSCP se reconnecte de lui-même et les transferts interrompus
  reprennent. Un transfert continue tant qu'il progresse entre les coupures ; après cinq coupures
  d'affilée sans progrès, il s'arrête et vous pouvez le relancer depuis la file d'attente.
- Juste après la connexion, le programme apprend quel processus du serveur sert la connexion (une
  courte commande, seulement là où le serveur a un shell). Après une coupure, la nouvelle connexion
  termine ce processus et ses enfants sur le serveur avant que quoi que ce soit ne soit de nouveau
  écrit, de sorte que le serveur refuse les requêtes de l’ancienne connexion encore en route. Seul ce
  processus est terminé, vérifié par son numéro et son heure de démarrage ; quand le programme n’est
  pas sûr, il ne termine rien. Le journal indique ce qui a été terminé ou pourquoi non.
- Quand rien ne vient du serveur pendant 15 secondes alors que le programme l'attend, la connexion
  est considérée comme morte et rétablie aussitôt (une courte vérification après 5 secondes
  distingue un serveur lent d’une ligne morte). Dans les trois premières minutes après une coupure,
  une tentative a lieu toutes les quelques secondes, puis toutes les 10 secondes, et après dix
  minutes toutes les 30 secondes. Un envoi reprend à la dernière partie confirmée par le serveur.
- Une connexion que rien n'attend (une fenêtre inactive) est surveillée aussi : quand le serveur ne
  répond pas pendant 15 secondes, elle est considérée comme perdue et rétablie. Après un changement
  de réseau (autre Wi-Fi, câble branché ou débranché, VPN) et au réveil de l'ordinateur, tous les
  serveurs sont interrogés aussitôt, et une connexion qui ne répond pas en 5 secondes est rétablie.
- Il en va de même quand le câble réseau est débranché pendant plusieurs minutes ou que le serveur
  se met en veille : le programme continue d’essayer, et le transfert reprend dès que le serveur est
  de nouveau joignable.
- Sur un serveur sans shell ou sans certains outils (`du`, `find`, `df`, `sha256sum`, par exemple
  BusyBox ou un compte SFTP seul), tout passe par SFTP seul : la taille des dossiers et la recherche
  en parcourant les dossiers, les sommes de contrôle en lisant les fichiers.
- Un serveur défaillant ou malveillant ne peut pas faire écrire le programme hors du dossier cible :
  les noms contenant `/`, `..` ou vides sont refusés, les caractères de contrôle des noms sont
  affichés comme `\xNN`. Une liste de dossier de plus de 5 millions d'éléments est arrêtée, et un
  fichier que le serveur envoie bien au-delà de sa taille n’est pas pris.
- **Ctrl+P** ouvre le terminal du système (`$TERMINAL` ou `x-terminal-emulator`) dans le dossier du
  panneau. Sur un serveur, il lance `ssh` dans ce dossier, avec la même vérification de la clé du
  serveur que RolidSCP (une clé inconnue ou modifiée met fin à la connexion). Un mot de passe
  enregistré est transmis par un assistant à usage unique (`SSH_ASKPASS`) qui ne répond qu'à la
  demande de mot de passe de ce serveur, une seule fois ; si les mots de passe sont verrouillés, le
  mot de passe principal est demandé d'abord, sinon ssh le demande lui-même. Pour un serveur de
  production, une confirmation est demandée avant. Le mot de passe ne passe jamais par une ligne de
  commande, un fichier ou le journal.
- Le terminal passe par le même chemin que le panneau. Pour un serveur enregistré, `ssh` ne lit
  pas `~/.ssh/config` (`-F /dev/null`) et reçoit tous les réglages du programme : adresse, port,
  utilisateur, clé, serveurs de rebond. Pour un hôte de `~/.ssh/config`, il lance `ssh` avec le nom
  de cet hôte et le fichier, mais la vérification des clés du programme vient en premier sur la ligne
  de commande et l'emporte, aussi pour les serveurs de rebond.
- Après la connexion, le programme demande l'heure au serveur (`date -u +%s`, seulement si le serveur
  a un shell, 5 secondes au plus). Si l'horloge du serveur est décalée de plus d’une minute, la ligne
  du bas le signale une fois, l'info-bulle de l'onglet l'affiche et les dialogues de copie et de
  déplacement avertissent sous « Écraser les plus anciens » : les fichiers modifiés sur ce serveur ont
  des dates décalées d'autant. L'avertissement se désactive dans **Paramètres → Connexions aux
  serveurs**.
- **Ctrl+L** ramène le panneau actif sur le disque local.

## Afficher des fichiers (F3)

- **F3** ouvre le fichier dans la visionneuse, une fenêtre à part (plusieurs peuvent être ouvertes à
  la fois). Elle est aussi dans le menu contextuel, le menu Fichier et la barre des touches. La
  visionneuse n'exécute jamais rien et ne charge rien de l'extérieur : HTML, XML et SVG sont affichés
  comme du texte.
- Les fichiers de toute taille s'ouvrent aussitôt : seule la partie à l'écran est lue. Un fichier sur
  un serveur n’est pas téléchargé en entier ; un fichier dans une archive est d'abord extrait dans un
  fichier temporaire. Les numéros de ligne avec **~** sont estimés tant que les lignes ne sont pas
  comptées.
- **1**, **2** et **3** passent du texte à l'hexadécimal et à l'image ; les fichiers binaires
  s'affichent d'eux-mêmes en hexadécimal.
- **W** renvoie les lignes à la ligne, **N** affiche les numéros de ligne, **Ctrl+G** va à une ligne,
  à un pourcentage ou à une position, **Ctrl+Home** et **Ctrl+End** vont au début et à la fin. Les
  menus Encodage et Coloration changent l'encodage et le langage de la coloration syntaxique
  (désactivée au-delà de 20 Mo, voir **Paramètres → Paramètres… → Visionneuse (F3)**).
- **F** suit la fin d'un fichier qui grandit, aussi sur un serveur ; remonter met le suivi en pause.
  Quand le fichier change, une barre propose de le recharger. Une connexion perdue est signalée par
  une barre et l'affichage reprend tout seul dès son retour.
- **Ctrl+F** ou **F7** recherche du texte (casse, mots entiers, expression régulière) ; **F3** et
  **Shift+F3** vont à l'occurrence suivante et précédente. Tout le fichier est fouillé en arrière-plan ;
  sur un serveur, `grep` cherche sur place quand c'est possible, sinon le fichier est lu par SFTP, et
  la barre de recherche indique la méthode.
- Sélectionnez à la souris ou avec Shift et les flèches ; **Ctrl+C** copie la sélection (32 Mo au plus).
- Images (JPEG, PNG, GIF aussi animé, WebP, BMP) : **F** ajuste l'image à la fenêtre, **0** l'affiche
  à 100 %, la molette zoome, le glisser la déplace, **R** et **L** font pivoter l'affichage, les
  flèches et **PgUp**/**PgDn** montrent l'image précédente et suivante du dossier. Une image sur un
  serveur n’est téléchargée que jusqu'à 50 Mo (réglable).
- **F4** modifie le fichier comme dans le panneau ; **Esc** ou **Q** ferme la visionneuse.

## Modifier et ouvrir des fichiers

- **F4** ouvre le fichier dans un éditeur externe. Un fichier d'un serveur y est renvoyé après chaque
  enregistrement ; s'il a été modifié sur le serveur entre-temps, on vous demande quoi faire.
- La copie locale est conservée dans un dossier privé sur le disque (`~/.local/state/rolidscp/edit`,
  pour vous seul) et supprimée à la fin de la modification. Un envoi qui échoue pour une autre
  raison qu’une connexion perdue est réessayé deux fois, puis signalé. L’heure du dernier envoi est
  affichée avec les secondes.
- Un serveur sans renommage atomique reçoit un fichier modifié par étapes (l’original est d’abord
  mis de côté). Si la connexion ou le programme s’interrompt entre-temps, l’étape est terminée ou
  annulée à la connexion suivante à ce serveur, et vous êtes informé des fichiers concernés.
- **Shift+F4** (aussi **Fichier → Nouveau fichier…** et le menu contextuel) crée un nouveau fichier et
  l'ouvre dans l'éditeur externe. Le nom sous le curseur est proposé. Sur cet ordinateur, le fichier vide
  est créé aussitôt ; sur un serveur, il l'est au premier enregistrement, donc fermer l'éditeur sans
  enregistrer ne crée rien. Un nom existant ouvre ce fichier pour modification.
- **Shift+Enter** ou le menu contextuel (clic droit) propose **Ouvrir avec…**, les permissions
  (**Ctrl+Shift+A**) et la copie du nom, du chemin ou de l'adresse `sftp://` dans le presse-papiers.
- Après un enregistrement dans l’éditeur (**F4**, **Shift+F4**), la taille et la date d’un fichier de
  cet ordinateur sont mises à jour dans le panneau.

## Archives

- **Alt+F5** compresse les éléments sélectionnés en zip, 7z, tar, tar.gz ou tar.zst, avec un mot de
  passe en option (zip et 7z).
- **Alt+F9** extrait une archive dans l'autre panneau, avec une protection contre les chemins
  dangereux et les bombes d'archive. **Alt+Shift+F9** teste une archive.
- Une compression ou une extraction interrompue par un plantage ou l'arrêt forcé du programme ne
  laisse son fichier `.filepart` inachevé que jusqu'au prochain démarrage du programme, qui le
  supprime.
- **Enter** sur une archive l'ouvre comme dossier en lecture seule ; **F5** en copie des fichiers vers
  l'extérieur.
- Les dates dans un zip sont gardées à la seconde près et en UTC (comme le fait Info-ZIP), elles sont
  donc justes dans un autre fuseau horaire aussi. Un zip d'un programme qui n'écrit que l’ancienne heure
  DOS (sans fuseau horaire, secondes paires seulement) est lu dans le fuseau horaire de cet ordinateur.

## Recherche et sommes de contrôle

- **Ctrl+F7** (ou **Ctrl+F**) recherche par nom (masque, texte ou expression régulière) et par
  contenu. Sur un serveur, la recherche s'exécute sur place avec `find` et `grep` si possible.
- Les sommes de contrôle (MD5, SHA-1, SHA-256, SHA-512, BLAKE3, CRC32) se trouvent dans le menu
  Fichier et dans le menu contextuel ; elles peuvent être enregistrées au format de `sha256sum -c`.

## État du disque (SMART)

- Le badge de la ligne du chemin montre l'état du disque : **OK**, **avertissement** (orange) ou
  **critique** (rouge). Un clic affiche une explication claire et un conseil.
- Le détail montre le modèle et le numéro de série, le type (HDD, SSD, NVMe), l'usure et la durée de
  vie restante estimée, la température, la durée de fonctionnement, les mises sous tension, les arrêts
  inattendus, les secteurs défectueux et instables, les erreurs de transfert (CRC ; en général un câble
  ou un connecteur) et les données écrites. Tous les attributs sont dans la partie Avancé.
- Les données viennent d'UDisks2 (sans droits d'administrateur), ou de `smartctl` s'il fonctionne
  sans eux. Elles sont lues en arrière-plan, au plus une fois par jour et par disque (gardées dans
  `~/.cache/rolidscp/smart.json`) ; **Recharger** relit le disque tout de suite.
- La lecture de l'état ne demande jamais de mot de passe : chaque requête à UDisks2 indique de ne pas
  demander, et sans le droit la donnée n'est simplement pas affichée. Tant qu'une autre session est à
  l'écran (par exemple après Ctrl+Alt+F8), rien n'est lu ; le badge garde sa dernière valeur et le
  disque est relu à votre retour.
- Avertissement : usure d'un SSD à partir de 60 %, des secteurs défectueux, instables ou illisibles,
  un disque dur à partir de 45 °C ou un SSD à partir de 60 °C. Critique : usure à partir de 95 %, plus
  de 50 secteurs défectueux ou un nombre qui augmente, un disque dur à partir de 55 °C ou un SSD à
  partir de 75 °C, un avertissement critique NVMe ou une réserve faible, un autotest échoué. La
  température est vérifiée toutes les 5 minutes.
- Les systèmes de fichiers réseau, les disques virtuels et les adaptateurs USB sans SMART ont un badge
  gris ; son info-bulle et le détail disent pourquoi.
- Le badge est une petite icône de pouls : gris quand l’état est inconnu, vert quand le disque va bien,
  orange ou rouge avec la raison la plus grave à côté (par exemple « Usure 87 % », « Secteurs
  défectueux » ou « 61 °C »). Survolez-le pour voir toutes les raisons. La barre de l’espace libre
  devient orange puis rouge aux mêmes seuils que l’espace libre de la ligne du chemin.

## Paramètres

- **Paramètres → Paramètres…** (**Ctrl+,**) ouvre les paramètres dans une fenêtre à part. À gauche, un
  arbre de sections : Apparence (langue et dates, police, panneaux, jeu de couleurs, couleurs par type de fichier,
  miniatures), Fichiers (copie et déplacement, archives, glisser-déposer), Outils (visionneuse, éditeur externe) et
  Serveurs et sécurité (connexions aux serveurs, mots de passe enregistrés).
- Le champ du haut (**Ctrl+F**) trouve un paramètre dans toutes les sections à la fois, en anglais ou
  dans la langue de la fenêtre, avec ou sans accents ; **Échap** vide le champ.
- **Enregistrer** enregistre et ferme la fenêtre, **Appliquer** enregistre et la laisse ouverte,
  **Annuler** ou la fermeture de la fenêtre abandonne les modifications. L'enregistrement ne change
  que ce que vous avez modifié dans la fenêtre : ce qui a été changé entre-temps dans les menus ou
  dans une autre fenêtre du programme est conservé. Les menus gardent leurs éléments rapides (limite
  de vitesse, choix en cas de conflit, actualisation automatique, éditeur externe) ; ce sont les mêmes
  paramètres.
- Par défaut, la langue suit celle du système (`LC_ALL`, `LC_MESSAGES`, `LANG`). Elle peut être
  choisie dans les Paramètres et change immédiatement. Votre propre traduction
  `~/.config/rolidscp/lang/<langue>.po` est utilisée à la place de celle intégrée.

## Jeux de couleurs <!-- schemes -->

- **Affichage → Jeu de couleurs** ou **Paramètres → Jeu de couleurs** choisit l'apparence de la fenêtre :
  **Selon le système**, **Clair**, **Sombre** ou **FAR**. Le choix s'applique tout de suite et est retenu.
- **Selon le système** suit la préférence du bureau (clair ou sombre, par le portail du bureau) et change
  avec elle pendant que le programme tourne. Sans préférence ou sans portail, le jeu est clair. Une
  nouvelle installation commence avec Selon le système ; les paramètres d'avant 0.9.4 restent en Clair.
- **FAR** a des panneaux bleu marine (#000080) avec des noms cyan, des fichiers marqués en jaune et un
  curseur cyan (un fichier marqué sous le curseur a un curseur bleu canard foncé avec le nom en jaune),
  des dialogues gris, des menus cyan et une barre noire en bas. Les dossiers sont blancs, les programmes
  verts, les archives magenta, les images et les médias orange. Les onglets sont bleu marine avec un
  texte cyan, l'actif cyan avec un texte noir, et la couleur d'un onglet n'apparaît que comme une fine
  bande en haut de l'onglet ; vos propres couleurs par type de fichier ne sont pas utilisées.
- Dans **Sombre**, la bande des onglets au-dessus d'un panneau est sombre avec une touche de la couleur
  de l'onglet ; l'onglet actif garde sa couleur, les autres sont plus sombres, et le panneau actif est
  entouré de la couleur de son onglet.
- Un serveur de production garde sa bande rouge dans chaque jeu ; dans FAR, sa ligne de chemin est rouge
  aussi.
- Les couleurs de chaque jeu ont un contraste vérifié : texte et aides des dialogues au moins 7 : 1,
  noms et texte en couleur 4,5 : 1, icônes et lignes 3 : 1, badges 3 : 1 par rapport à la ligne où ils
  se trouvent. La bande rouge d'un serveur de production est plus claire en Sombre (#FF5555) pour
  ressortir sur la liste sombre.

## Apparence festive <!-- holiday -->

- Du 20 décembre au 6 janvier (selon la date de cet ordinateur), l'icône du programme a une étoile de
  Bethléem dorée avec une queue : sur la fenêtre (barre de titre, barre des tâches, Alt+Tab), sur le
  bouton RolidSCP en bas à la place de ⓘ et dans À propos, qui montre toujours l'icône. La date est
  vérifiée une fois par minute : l'étoile arrive et repart à minuit sans redémarrage.
- **Affichage → Apparence festive** ou **Paramètres → Jeu de couleurs → Apparence festive** la désactive
  et l'active ; elle est activée par défaut.
- Là où le bureau prend l'icône du programme installé au lieu de celle de la fenêtre, elle ne change
  pas : sous Wayland, dans le menu des applications, sur les lanceurs et les docks, sur le fichier
  AppImage et, sous Cinnamon et GNOME, souvent aussi dans la barre des tâches et Alt+Tab.

## Fichiers et journal

- Configuration : `~/.config/rolidscp/` (lisible uniquement par vous).
- **Le programme lancé deux fois :** les deux fenêtres travaillent ensemble. Les serveurs, les
  paramètres et les mots de passe enregistrés par une fenêtre apparaissent dans l'autre en quelques
  secondes, et si les deux les modifient, rien n’est perdu (là où les deux ont modifié la même
  chose, la modification la plus récente l'emporte). Chaque fenêtre enregistre ses propres onglets ;
  la fenêtre fermée en dernier décide des onglets ouverts la prochaine fois. Les dossiers favoris
  ajoutés ou retirés dans une fenêtre le restent quand l'autre fenêtre enregistre.
- **Un fichier de paramètres endommagé** (modifié à la main, tronqué) ne coûte pas tout ce qu'il
  contient : ce qui peut être lu est utilisé, le reste est cité dans la ligne d'erreur, et le
  fichier tel qu'il était est conservé à côté sous `<nom>.damaged`. Revenir à une version antérieure
  puis revenir conserve les paramètres (testé jusqu'à la 0.8.13) ; à partir de la 0.8.20, les
  valeurs que la version antérieure ne connaît pas restent dans les fichiers.
- Journal : `~/.local/state/rolidscp/rolidscp.log` (menu Aide → Ouvrir le journal (diagnostic de
  connexion)). Il ne contient jamais de mots de passe. La dernière ligne dit pourquoi le programme s’est
  terminé ; si elle n’a pas pu être écrite (coupure de courant, programme tué), le démarrage suivant
  le note.
- **Le serveur ne répond pas, vérifiez le réseau ou un pare-feu** : le nom du serveur n’a pas pu être
  résolu, ou l’ordinateur du serveur n’a pas du tout répondu à la connexion (rien n’est revenu, pas
  même un refus). Le plus souvent le réseau est coupé, l’adresse est fausse ou un pare-feu jette la
  connexion, y compris un pare-feu de cet ordinateur (comme OpenSnitch). Chaque connexion que vous
  lancez est notée dans le journal avec l’adresse visée et l’étape où elle s’est arrêtée (résolution
  du nom, connexion TCP, proxy, échange de clés, connexion de l’utilisateur).
- L’AppImage peut être mise à jour avec AppImageUpdate (ou `appimageupdatetool
  RolidSCP-<version>-x86_64.AppImage`) : il trouve la version la plus récente sur GitHub et ne
  télécharge que les parties qui ont changé. La nouvelle AppImage est enregistrée à côté de
  l’ancienne sous le nom de la version ; l’ancienne reste.

## Ligne de commande

- `rolidscp --version` (ou `-V`) affiche la version et le commit à partir duquel elle a été
  construite, puis quitte.
- `rolidscp --help` (ou `-h`) affiche les options et quitte.
- Aucune des deux n'ouvre de fenêtre ni ne crée de fichier (ni journal, ni réglages). Toute autre
  option ou argument affiche une erreur et quitte avec le code 2 au lieu de lancer le programme.
