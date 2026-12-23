# Hjælp til RolidSCP

RolidSCP er en filhåndtering med to paneler til lokale diske og SFTP-servere. Hvert panel har faneblade;
et faneblad er ét sted (en lokal mappe eller en mappe på en server) med sit eget navn og sin egen farve.
Alle funktioner findes i menuerne, de fleste også på værktøjslinjen og på linjen med funktionstaster
nederst. Listen over alle tastaturgenveje står på den anden side i dette vindue.

**F10** åbner menulinjen uden mus: **←** **→** skifter mellem menuerne, **↑** **↓** går gennem punkterne,
**→** ind i en undermenu, **Enter** vælger et punkt, **Esc** lukker menuen.

Med en skærmlæser (Orca) læser listen punktet under markøren op (navn, „mappe“ eller størrelsen, og om
det er markeret), knapperne og dialogerne deres navne.

## Paneler og faneblade

- **Tab** skifter mellem venstre og højre panel. Det aktive panel har en tydeligere overskrift.
- **Enter** eller et dobbeltklik åbner en mappe, et arkiv (som skrivebeskyttet mappe) eller en fil i
  dens standardprogram. Programmer og scripts startes aldrig uden at spørge; filer på en server køres
  aldrig. **Backspace** går et niveau op.
- **Ctrl+T** åbner en menu til et nyt faneblad: hjemmemappen, favoritter, gemte servere og seneste
  steder; skriv for at filtrere. **Ctrl+W** lukker fanebladet, **Ctrl+Tab** skifter faneblad. Højreklik
  på et faneblad giver Dupliker, Omdøb, Farve, Luk og Luk andre faneblade; dobbeltklik omdøber det.
  Værktøjstippet for et faneblad viser server, adresse og sti. **Ctrl+K** finder et faneblad eller en
  gemt server efter navn.
- Genvejsmenuer med tastaturet: **Shift+F10** eller **Menu**-tasten åbner menuen for elementet under
  markøren (på `..` eller i en tom mappe menuen for mappen), **Ctrl+Shift+F10** eller **Ctrl+Menu**
  menuen for det aktive faneblad. **↑ ↓** flytter, **→** åbner en undermenu (i Skift farve går **↓**
  eller **Tab** gennem farverne), **Enter** vælger, **Esc** lukker. Begge findes også i menulinjen:
  **Filer → Genvejsmenu for elementet…** og **Indstillinger → Fanebladsmenu…**.
- **Ctrl+D** føjer mappen til favoritterne eller fjerner den. Favoritterne og de seneste mapper findes
  i menuen under bjælkens ★-knap (`*` når bjælken er skjult); **Filer → Favoritmapper…** navngiver og
  ordner dem.
- I menuen **Ctrl+T** (og knappen **+** ved fanerne) vises favoritterne altid: **＋ Tilføj den aktuelle
  mappe** tilføjer mappen i det aktive panel (også på en server), ✏ omdøber en favorit og 🗑 fjerner
  den (klik én gang til for at bekræfte, **Esc** går tilbage).
- Begynd at skrive for at filtrere listen; **Esc** rydder filteret.
- **Ctrl+F1**, **Ctrl+F2** og **Ctrl+Shift+F1** skifter mellem kort visning, detaljeret visning og
  miniaturer. **Alt+←** og **Alt+→** går tilbage og frem i mappehistorikken.
- Alle dialoger fungerer ens: **Enter** trykker på den fremhævede knap, **Esc** eller ✕ annullerer,
  **Tab** skifter mellem felterne. En dialog flyttes ved at trække i titellinjen; ⓘ viser mere hjælp.
- Faneblade, farver og mapper gemmes løbende og gendannes ved næste start.
- Over hvert panel er der en bjælke: en rulleliste med mapperne i stien fra roden (**Alt+↓**;
  piletaster, **Enter**, **Esc**), for et lokalt panel også med diskene i denne computer og deres
  størrelse; derefter Tilbage, Frem, Et niveau op, Rodmappe (**`Ctrl+\`**), Hjemmemappe (**Ctrl+H**),
  Opdatér og favoritterne (★). I et arkiv begynder listen med mappen, som arkivet ligger i; i
  søgeresultater er den ikke tilgængelig. **Vis → Bjælke over panelerne** skjuler bjælken; knapperne `/
  .. ~ *` vender så tilbage til stirækken.
- Hver del af stien er en knap: et klik åbner den mappe (også på en server og i et arkiv; et klik på
  den mappe, du står i, opdaterer den), den midterste knap åbner den i en ny fane ved siden af den
  aktuelle, og delen under musen fremhæves. En sti, der er for lang til rækken, forkortes fra
  venstre med »…« (et klik på den åbner rullelisten med stien); den sidste del vises altid hel. For
  at skrive en sti skal du dobbeltklikke på den tomme del af rækken, klikke på blyanten i enden af
  den eller trykke **Ctrl+G**.
- Til højre viser stirækken den ledige plads på disken (en tynd bjælke og »Ledig: X af Y«), dens
  filsystem (ext4, btrfs, nfs4, fuse.sshfs…) og, for diske i denne computer, et mærke med diskens
  tilstand; i et smalt panel udelades først »Ledig:«, så diskens størrelse og så filsystemet. I et
  arkiv viser den disken, som arkivet ligger på. Klik for detaljer.
- Den ledige plads er den plads, du har til rådighed, samme tal som `df` viser (»Avail«). Hold musen
  over den for at se diskens størrelse, den brugte procentdel som `df` regner den og, hvis der er
  noget, pladsen reserveret til systemet, som kun administratoren kan bruge. Under 10 % af disken
  eller 25 GB (det mindste af de to) er teksten et ravfarvet mærke, under 5 % eller 10 GB, og altid ved
  0, et rødt. Hvor den farve ikke ville skille sig ud fra stirækken, vendes mærket: mørkt med ravfarvet
  tekst eller hvidt med rød tekst. Tallet holder sig selv opdateret: på denne computers diske hvert 3. s (hvert 10. s,
  når vinduet ikke har fokus), på servere og netværksdiske hvert 30. s og straks, når en overførsel
  eller en anden handling i programmet slutter.
- Et højreklik på den tomme plads i listen (eller på `..`) giver **Ny fil…**, **Ny mappe**,
  **Opdatér**, **Føj mappen til favoritter**, **Åbn terminal her** og **Diskegenskaber…** (ledig plads,
  filsystem og diskens tilstand).
- I den detaljerede liste adskiller tynde linjer kolonnerne. Træk en linje mellem kolonnetitlerne for at
  ændre bredden på kolonnen til højre for den; et dobbeltklik tilpasser kolonnen til indholdet. Navn
  fylder resten af panelet og bliver derfor bredere med et bredere vindue; i et smalt panel skjules
  Rettigheder og derefter Ændret. Bredderne huskes hver for sig for venstre og højre panel (også efter
  genstart); **Vis → Nulstil kolonnebredder** giver standardværdierne tilbage. Et navn eller en endelse,
  der ikke kan være der, ender med »…«; hold musen over for at se det hele.
- Listerne holder sig selv opdateret. En mappe på denne computer viser ændringer fra andre programmer i
  løbet af et øjeblik. En mappe på en server (eller på et netværksdrev) opdateres, når du vender tilbage
  til den – et andet faneblad, det andet panel eller tilbage til vinduet – hvis listen er ældre end
  5 sekunder, og mens vinduet er aktivt også hvert 30. sekund (**Vis → Automatisk opdatering**: fra,
  10 s, 30 s, 1 min eller 5 min; en mappe med mere end 20 000 elementer højst hvert 5. minut). Markøren,
  markeringerne, rullepositionen, sorteringen og beregnede mappestørrelser bliver stående. Intet
  opdateres, mens du omdøber i listen, trækker eller en dialog er åben, og en tabt forbindelse forsøges
  ikke. Efter dine egne handlinger opdateres alle faneblade, der viser mappen; **Ctrl+R** opdaterer med
  det samme.

## Markering af filer

- **Insert**, **Space** eller **Ctrl+klik** markerer et element; **Ctrl+A** markerer alle eller ingen.
- **Shift+klik** markerer elementerne fra det sidst klikkede eller markerede til det, du klikker på.
  **Shift** med **↑ ↓ PgUp PgDn Home End** markerer derfra til markøren, mens den flytter sig; går du
  tilbage, fjernes kun det, dette område markerede. **Værktøjer → Markér til toppen / Markér til
  bunden** gør det samme som **Shift+Home** og **Shift+End**. Et klik uden tast flytter markøren og
  beholder markeringerne. Områdets start findes igen ved navn efter en opdatering, en sortering eller
  hurtigfilteret; `..` markeres aldrig. Træk kopierer stadig, og **Shift** holdt nede, når filerne
  slippes, flytter dem (Shift+klik alene flytter aldrig noget).
- **Num+** markerer en gruppe efter en maske som `*.jpg;*.png`, **Alt+−** fjerner markeringen af en
  gruppe, **Alt+I** inverterer markeringen.
- Maskedialogerne for **Num+** og **Alt+−** husker den sidste maske og om **Medtag mapper** er slået
  til, hver for sig og også efter en genstart. På en server markeret som produktion er
  **Medtag mapper** altid slået fra, når dialogen åbner, og valget der huskes ikke.
- Linjen under listen viser, hvor mange elementer der er markeret, og deres størrelse.
- **Alt+Space** (eller **Shift+Space**) beregner størrelsen af mappen under markøren eller af de
  markerede mapper, **Alt+Shift+Enter** af alle mapper i panelet.

## Kopiering, flytning, omdøbning

- **F5** kopierer de markerede elementer (eller elementet under markøren) til mappen i det andet panel,
  **F6** flytter dem. Begge virker mellem diske og servere, også mellem to servere.
- Målmappen for kopiering og flytning kan redigeres, vælges blandt de seneste mål eller vælges med
  **Gennemse…** (på disken eller på serveren).
- Træk filer med musen til det andet panel, til en mappe, til `..` eller til et faneblad (hold dem over
  et faneblad for at skifte til det). Træk kopierer, med **Shift** flyttes, **Esc** annullerer trækket.
  Dialogen Kopiér eller Flyt spørger altid først.
- Når en fil allerede findes i målet, vælger du: spring over, overskriv kun ældre filer, overskriv
  eller genoptag en afbrudt overførsel. Standardvalget kan angives i menuen Indstillinger.
- Filer skrives under et midlertidigt navn og omdøbes, når de er færdige, så en afbrudt overførsel
  aldrig efterlader en halvt skrevet fil under det rigtige navn.
- Genoptagelse fortsætter kun en delfil (`.filepart`) fra den samme kildefil: dens sti, størrelse og
  ændringstid gemmes ved siden af. En delfil fra en anden eller ukendt kilde bliver ikke rørt og
  meldes; vælg **Overskriv** for at starte forfra.
- Når målet indeholder delfilen til en fil, du kopierer eller flytter, siger dialogen det, og
  **Genoptag** er valgt på forhånd, hvor det ellers ville være **Overskriv**, eller hvor selve filen
  ikke findes i målet endnu. Dit eget valg ændres aldrig.
- En fil på en lokal disk regnes også som ændret, når størrelse og ændringstid er de samme: programmet
  ser også på filens nummer på disken (inode) og på tidspunktet for den seneste ændring af dens
  status, begge tider i nanosekunder. Så genoptages den ikke, og en flytning sletter den ikke. Servere
  oplyser kun størrelsen og hele sekunder.
- **Hvorfor en fil nogle gange sendes igen fra begyndelsen:** efter et udfald fortsætter en afbrudt
  fil fra sin delfil. Før det afslutter den nye forbindelse den gamle forbindelses session på
  serveren, så intet af det, den gamle forbindelse sendte, kan nå frem for sent. Når det ikke er muligt
  (en server uden shell, for eksempel en konto kun til SFTP) og forbindelsen går gennem en proxy eller
  en proxykommando, er det ikke sikkert at fortsætte: proxyen kan stadig levere den gamle forbindelses
  sidste forespørgsler. Filen sendes så igen fra begyndelsen under sit eget delfilnavn
  (`navn.r….filepart`); køen og loggen siger det. Delfiler, der bliver tilbage på den måde, slettes
  ved slutningen af overførslen og ved næste forbindelse, men kun dem, programmet har noteret, og som
  stadig ser ud som noteret. En sen forespørgsel kan stadig efterlade en tom delfil bagefter; den
  fortsættes aldrig. På sådanne servere er sletning, omdøbning og oprettelse af mapper lige efter et
  udfald gennem en proxy heller ikke beskyttet mod sene forespørgsler.
- Når destinationsdisken bliver fuld, eller diskkvoten er brugt op, stopper overførslen og siger det;
  en ældre fil med samme navn forbliver uændret, og den skrevne del beholdes. Frigør plads, og tryk
  på **Prøv igen** i overførselskøen: overførslen fortsætter, hvor den stoppede. En server melder
  ofte kun "Failure"; programmet ser så på den ledige plads på serveren.
- Før en kopiering eller en flytning til en anden disk eller server tæller programmet filernes
  størrelse (højst 3 s) og ser på den tilgængelige plads på målet. Når de ikke kan være der, siger
  det, hvor meget der kræves, og hvor meget der er tilgængeligt, og spørger: **Annullér** er valgt
  på forhånd, og Enter annullerer; **Kopiér alligevel** (**Flyt alligevel**) starter overførslen,
  for eksempel når den overskriver filer og derfor kræver mindre. En flytning på samme disk er kun
  en omdøbning og kontrolleres ikke.
- Flytning mellem diske eller servere sletter kun en kildefil, når den ikke ændrede sig under
  overførslen (størrelse og ændringstid), og kopien har samme størrelse. Med **Kontrollér med
  kontrolsum før kilden slettes** (slået til som standard, også mellem lokale diske) skrives
  kopien først til disken, læses tilbage derfra og sammenlignes; en forskel meldes, og kilden bliver.
  Overførselskøen navngiver disse trin (**Skriver kopien til disken**, **Kontrollerer, før originalen
  slettes**, **Sletter originalen**), og den resterende tid regner dem med. Imens er filen begge
  steder. **Annuller**, før sletningen begynder, beholder alle originaler; de færdige kopier bliver
  også i målet. En sådan flytning gøres færdig ved at flytte de samme elementer igen med **Genoptag
  en afbrudt overførsel**: intet kopieres igen, kopierne kontrolleres kun.
- **F2** eller **Shift+F6** omdøber direkte i listen: navnet uden filendelse er markeret, **Enter**
  bekræfter, **Esc** annullerer.
- **F7** opretter en mappe. **F8** flytter filer på denne computers diske til skrivebordets
  papirkurv (med bekræftelse): filhåndteringer viser den og kan lægge filerne tilbage; en fil på en
  anden disk havner i den disks egen papirkurv, og hvor der ingen er (en skrivebeskyttet disk),
  slettes intet, og programmet siger det. **Shift+F8** sletter permanent; filer på en server slettes
  altid permanent (spørgsmålet siger PÅ SERVEREN). Papirkurven kan slås fra under **Indstillinger →
  Kopiering og flytning**. Sletning kører i overførselskøen med antallet af slettede elementer; **Annullér**
  stopper den (det, der allerede er slettet, forbliver slettet).
- Pipes (FIFO), sockets, enheder og symbolske links, der ikke fører nogen steder hen (målet mangler
  eller er en løkke), kopieres ikke: de springes over og vises i rapporten til sidst, resten af
  kopieringen fortsætter.
- Usædvanlige navne kopieres nøjagtigt: linjeskift, en omvendt skråstreg, navne på 255 byte og på
  denne computers diske også navne, der ikke er gyldig UTF-8. Listen viser dem på én linje:
  kontroltegn som `\n` eller `\t`, hver ugyldig byte som `\xFF`. Et navn, der ikke er gyldig UTF-8,
  kan ikke sendes til en server (SFTP tager navne som tekst); det meldes.
- Overførselskøen kører op til tre overførsler ad gangen. Hastighedsgrænsen findes i kopieringsdialogen.
  En overførsels hastighed vises 2 s efter, at de første bytes flytter sig; den resterende tid kommer,
  når hastigheden er stabil (efter 10 til 30 s).
- **Hvad en kopi bevarer** ud over indholdet: rettighederne (læse, skrive, køre; setuid, setgid og
  sticky udelades) og ændringstidspunktet. Den bevarer ikke ejer og gruppe (kopien tilhører den
  bruger, der skriver den), ACL'er, udvidede attributter (heller ikke SELinux-etiketter og
  fil-capabilities) eller hårde links (hvert link bliver sin egen fil). SFTP kan slet ikke overføre
  ACL'er eller udvidede attributter. En overskrevet fil erstattes af en ny, så dens egne ACL'er og
  attributter forsvinder også; den nye fil får det, mappen giver nye filer (for eksempel en
  standard-ACL).
- **Tidspunkter** vises i denne computers tidszone, også tidspunkterne for filer på en server,
  uanset serverens egen tidszone. **Overskriv kun ældre** sammenligner tidspunkterne på sekundet og
  uafhængigt af tidszoner. En kopi beholder kildens tidspunkt, så et forkert ur på serveren betyder
  intet for kopierede filer; det betyder noget for filer ændret på serveren, som får serverens tid:
  går serverens ur en time for hurtigt, ser en fil ændret dér en time nyere ud.
- **Træk ud til andre programmer** (X11): træk filer eller mapper ud af vinduet, for eksempel til en
  filhåndtering eller en editor. Lokale filer kopieres, med **Shift** flyttes de. Filer fra en server eller
  et arkiv kopieres kun: et program, der understøtter direkte gemning (XDS), får dem downloadet til sin
  mappe gennem overførselskøen; ellers downloades de først til en privat midlertidig mappe (over 1 GiB
  bliver du spurgt), som slettes, når intet bruger den længere, og ved afslutning. Nogle programmer venter
  kun cirka 30 sekunder på filerne, så store downloads kommer måske ikke igennem den vej. Tilbage over
  vinduet fortsætter trækket indeni; **Esc** annullerer det. På Wayland, se **Træk og slip på Wayland** nedenfor.

## Træk og slip på Wayland <!-- wayland -->

- På Wayland kan filer endnu ikke trækkes til eller fra andre programmer (en filhåndtering, et
  mailprogram, en chat), i nogen retning. Vinduesbiblioteket, som programmet bygger på, har ikke træk
  og slip på Wayland; den næste version har det, og programmet tager den i brug, når den er klar.
  Træk mellem panelerne og fanerne virker.
- **Løsningen:** vis vinduet gennem XWayland, som et X11-vindue. Træk virker så overalt, hvor
  skrivebordet giver det videre mellem X11- og Wayland-programmer. GNOME gør det begge veje (testet);
  i en test med KDE Plasma (KWin 6.3) kunne filer trækkes ind i programmet, men ikke ud af det, ligesom
  fra andre X11-programmer.
- Slå **Indstillinger → Træk og slip → Brug X11 på Wayland (XWayland)** til, og start programmet igen.
  Det er slået fra som standard. Eller start det én gang sådan fra en terminal:
  `WAYLAND_DISPLAY= rolidscp` (deb og rpm), eller `WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage`
  med navnet på din AppImage.
- **Hvad du mister:** teksten er mindre skarp med brøkskalering (for eksempel 125 % eller 150 %):
  XWayland tegner vinduet i skala 1, og skrivebordet strækker det; ved 100 % og 200 % forbliver den
  skarp. Med skærme med forskellig skalering har vinduet én skala for dem alle. **Andre X11-programmer
  kan læse, hvad du skriver i vinduet, også hovedadgangskoden**; et Wayland-vindue holder programmer
  adskilt. Udklipsholderen og inputmetoder går gennem XWayland.
- Første gang du trækker filer ud af vinduet på Wayland, siger linjen nederst i vinduet, at det ikke
  virker; **Hvad gør jeg…** åbner denne del af hjælpen. **Hjælp → Træk og slip på Wayland…** viser den
  også, sammen med hvad vinduet kører på nu.

## Servere

- **Ctrl+O** åbner serverhåndteringen. Angiv serveren som `host` eller `user@host:port`, gem den med
  et navn og en fanebladsfarve (**Gem server**), og forbind med **Enter**.
- **Duplikér…** under listen over gemte servere laver en kopi med alle dens indstillinger under et nyt
  navn (»Web (kopi)«). Har serveren en gemt adgangskode, vælger du, om den også skal kopieres (det
  kræver hovedadgangskoden); som standard gør den ikke. Ændringer i formularen, der ikke er gemt,
  kopieres ikke.
- Markér en server som **produktionsserver**: dens faneblade får en rød overskrift, og farlige
  handlinger spørger en ekstra gang (sletning kan ikke bekræftes med Enter).
- På en produktionsserver kan kopiering, upload, flytning og oprettelse af en mappe heller ikke
  bekræftes med Enter, og kopiering starter aldrig med Overskriv (Spring eksisterende over er valgt
  på forhånd).
- **Forbind via** en anden gemt server (en springserver, ProxyJump i OpenSSH): programmet forbinder
  først til den server med dens egen nøgle eller gemte adgangskode og derfra til målserveren.
  Målserverens adresse er så den, springserveren ser, for eksempel en adresse i dens lokale netværk.
  Begge serveres nøgler kontrolleres, og et spørgsmål om en ukendt nøgle siger, hvilken af dem det
  gælder. En springserver kan have sin egen springserver (højst fire efter hinanden). Efter et
  udfald genoprettes forbindelsen ad samme vej, og terminalen (**Ctrl+P**) går samme vej. En gemt
  server, som andre går igennem, kan ikke slettes, før de har fået en anden vej.
- **Værter fra `~/.ssh/config`** (Indstillinger → Værter fra ~/.ssh/config…, eller gruppen
  under de gemte servere i serverhåndteringen): `Host`-posterne i din `~/.ssh/config` uden jokertegn,
  kun til læsning. Filen læses igen, når håndteringen åbnes, og ved hver forbindelse, og den ændres
  aldrig. Der bruges `HostName`, `Port`, `User`, `IdentityFile`, `IdentitiesOnly`, `ProxyJump`,
  `ProxyCommand` (se nedenfor), `HostKeyAlias`, `ConnectTimeout`, `UserKnownHostsFile` og `GlobalKnownHostsFile` (kun læst), med
  `Host`, `Match` (`host`, `originalhost`, `user`, `localuser`, `all`) og `Include`, som i OpenSSH.
  En `Match exec`-blok springes over (den ville køre en kommando), og indstillinger, der ville svække
  kontrollen af servernøgler (`StrictHostKeyChecking no`, `UserKnownHostsFile /dev/null`, gamle
  algoritmer tilføjet med `+`), ignoreres: værten viser ⚠ og hvad der blev udeladt. Andre nøgleord
  skrives kun i loggen. **Gem som server** gør værten (og dens springservere) til en almindelig gemt
  server; filen ændrer den derefter ikke. Gemte servere tager aldrig noget fra filen.
- **Proxykommando** (ProxyCommand i OpenSSH): en gemt server kan nås gennem en kommando i stedet
  for en direkte forbindelse, for eksempel `nc -X connect -x proxy:3128 %h %p`. Den køres med
  `sh -c` på denne computer (`%h`, `%p`, `%r` er adresse, port og bruger, `%%` et procenttegn),
  dens fejloutput går i loggen og forklarer en mislykket forbindelse, og den afsluttes, når
  forbindelsen slutter. En kommando, du skriver i serverhåndteringen, køres uden spørgsmål. En
  `ProxyCommand` fra `~/.ssh/config` vises med alt udfyldt og køres først, når du bekræfter den;
  præcis den tekst huskes, og når filen ændrer den, bliver du spurgt igen (en genforbindelse kører
  aldrig selv en ændret kommando). En proxykommando og **Forbind via** udelukker hinanden, som i
  OpenSSH.
- **Flere veje til én server** (menuen Indstillinger → Veje til denne server…, eller **Andre veje**
  i serverhåndteringen): en gemt server kan nås ad mere end én vej, fx med dens adresse i det lokale
  netværk og udefra gennem en springserver eller en proxy. Hver vej har sin egen adresse og port og
  højst én af en springserver, en proxy og en proxykommando; bruger, nøgle og adgangskode hører til
  serveren. Vejene prøves i rækkefølge, adressen ovenfor først; hver vej undtagen den sidste får 3
  sekunder, og kun en vej, der ikke kan forbindes, går videre til den næste. Servernøglen kontrolleres
  under navnet på den første vej på alle veje: en anden nøgle på en hvilken som helst vej afviser
  forbindelsen, og ingen anden vej prøves. Den brugte vej vises i linjen over panelet og i fanens
  værktøjstip; efter et udfald starter forbindelsen igen fra den første vej. Værter fra
  `~/.ssh/config` har den ene vej, filen giver.
- Terminalen (Ctrl+P) til en server med flere veje går den vej, panelets forbindelse går; uden
  forbindelse tager den den første vej, der svarer på en kort kontrol (3 sekunder for hver undtagen
  den sidste), og ssh kontrollerer også nøglen under navnet på den første vej.
- **Proxy** (SOCKS5 eller HTTP CONNECT): i serverhåndteringen kan en gemt server gå gennem en proxy:
  „standarden fra Indstillinger“, „ingen proxy“ eller sin egen (adresse, port, valgfrit bruger og
  adgangskode). Standardproxyen sættes i Indstillinger → **Standardproxy…** (afsnittet Standardproxy i indstillingsvinduet, gemt med dets Gem, adgangskoden kun i de gemte adgangskoder); hurtige forbindelser
  bruger den også. Proxyen slår serverens navn op, så navne, som kun dens netværk kender, virker
  også. Kun den første forbindelse, der forlader denne computer, går gennem den: serveren selv eller
  den første springserver. Miljøvariablerne `ALL_PROXY` og `https_proxy` bruges ikke. Proxyens
  adgangskode gemmes kun blandt de gemte adgangskoder (bag hovedadgangskoden); en HTTP-proxy får den
  ukrypteret, så en adgangskode til en HTTP-proxy gemmes først, når du har bekræftet en advarsel.
  Terminalen (Ctrl+P) går samme vej: ssh får dette program som sin `ProxyCommand`, og den gemte
  proxyadgangskode gives til den ligesom en ssh-adgangskode, aldrig på en kommandolinje. En proxy
  kan ikke kombineres med en proxykommando; værter fra `~/.ssh/config` tager deres vej fra filen.
- Serverens nøgle kontrolleres mod to lister: programmets egen liste over kendte servere
  (`~/.config/rolidscp/known_hosts`) og `~/.ssh/known_hosts`, som programmet kun læser og aldrig
  ændrer. En ny nøgle tilføjes først til programmets egen liste, når du har bekræftet dens
  fingeraftryk; en ændret nøgle afvises, og det samme gør en nøgle markeret `@revoked`. Når de to
  lister er uenige om en server (den ene har nøglen, serveren sendte, den anden en anden), forbinder
  programmet ikke og viser begge linjer: spørg serverens administrator, hvilken nøgle der er rigtig,
  og slet den forkerte linje. Den systemfælles liste `/etc/ssh/ssh_known_hosts`, som administratoren
  vedligeholder, læses som en tredje liste (også af terminalen) og ændres aldrig; kan den ikke
  læses, springes den over.
- Login prøver ssh-agent, dine nøgler og derefter adgangskoden. Gemte adgangskoder opbevares
  krypteret, beskyttet af en hovedadgangskode.
- Gemte adgangskoder låses igen en valgt tid efter sidste brug (Indstillinger → Hovedadgangskode (gemte
  adgangskoder) → Lås automatisk, 60 sekunder som standard); statuslinjen viser den resterende tid.
  Låsning glemmer også adgangskoderne, der holdes til genforbindelse.
- Når forbindelsen afbrydes, forbinder RolidSCP igen af sig selv, og afbrudte overførsler
  fortsætter. En overførsel fortsætter, så længe den kommer videre mellem afbrydelserne; efter fem
  afbrydelser i træk uden fremskridt stopper den, og du kan starte den igen fra køen.
- Lige efter forbindelsen finder programmet ud af, hvilken proces på serveren der betjener
  forbindelsen (én kort kommando, kun hvor serveren har en shell). Efter et udfald afslutter den nye
  forbindelse den proces og dens børn på serveren, før noget skrives igen, så forespørgsler fra den
  gamle forbindelse, der stadig er undervejs, afvises af serveren. Kun den proces afsluttes, kontrolleret
  ud fra nummer og starttidspunkt; når programmet ikke er sikkert, afslutter det intet. Loggen siger,
  hvad der blev afsluttet, eller hvorfor ikke.
- Når der intet kommer fra serveren i 15 sekunder, mens programmet venter på den, regnes
  forbindelsen for død og oprettes straks igen (et kort tjek efter 5 sekunder skelner en langsom
  server fra en død linje). I de første tre minutter efter et udfald forsøges det med få sekunders
  mellemrum, derefter hvert 10. sekund, efter ti minutter hvert 30. sekund. En upload fortsætter fra
  den sidste del, serveren bekræftede.
- En forbindelse, som intet venter på (et vindue i ro), kontrolleres også: svarer serveren ikke i
  15 sekunder, regnes den som tabt og oprettes igen. Efter en ændring af netværket (et andet Wi-Fi,
  et kabel sat i eller taget ud, en VPN) og når computeren vågner fra dvale, spørges alle servere med
  det samme, og en forbindelse, der ikke svarer inden for 5 sekunder, oprettes igen.
- Det samme gælder, når netværkskablet er trukket ud i flere minutter, eller serveren går i dvale:
  programmet bliver ved med at prøve, og overførslen fortsætter, så snart serveren kan nås igen.
- På en server uden shell eller uden visse værktøjer (`du`, `find`, `df`, `sha256sum`, for eksempel
  BusyBox eller en konto kun til SFTP) klares alt over SFTP alene: mappestørrelser og søgning ved at
  gennemgå mapperne, kontrolsummer ved at læse filerne.
- En fejlbehæftet eller ondsindet server kan ikke få programmet til at skrive uden for målmappen:
  navne med `/`, `..` eller tomme navne afvises, kontroltegn i navne vises som `\xNN`. En
  mappevisning med mere end 5 millioner elementer stoppes, og en fil, som serveren sender langt ud
  over dens størrelse, modtages ikke.
- **Ctrl+P** åbner systemets terminal (`$TERMINAL` eller `x-terminal-emulator`) i panelets mappe. På en
  server kører den `ssh` ind i mappen med samme kontrol af værtsnøglen som RolidSCP (en ukendt eller
  ændret nøgle afslutter forbindelsen). En gemt adgangskode overføres af en engangshjælper
  (`SSH_ASKPASS`), der kun svarer på spørgsmålet om adgangskoden til den server og kun én gang; er
  adgangskoderne låst, bliver du først spurgt om hovedadgangskoden, ellers spørger ssh selv.
  Produktionsservere spørger, før terminalen åbnes. Adgangskoden havner aldrig på en kommandolinje, i
  en fil eller i loggen.
- Terminalen går samme vej som panelet. For en gemt server læser `ssh` ikke `~/.ssh/config`
  (`-F /dev/null`) og får alle indstillinger fra programmet: adresse, port, bruger, nøgle,
  springservere. For en vært fra `~/.ssh/config` kører den `ssh` med værtens navn og filen, men
  programmets nøglekontrol står først på kommandolinjen og gælder, også for springserverne.
- Efter tilslutning spørger programmet serveren om dens klokkeslæt (`date -u +%s`, kun hvor serveren
  har en skal, højst 5 sekunder). Når uret på serveren går mere end et minut forkert, siger linjen
  nederst det én gang, faneblads-værktøjstippet viser det, og dialogerne til kopiering og flytning
  advarer under »Overskriv kun ældre«: filer, der ændres på den server, har tidspunkter, der er lige
  så meget forkerte. Advarslen kan slås fra i **Indstillinger → Serverforbindelser**.
- **Ctrl+L** skifter det aktive panel tilbage til den lokale disk.

## Visning af filer (F3)

- **F3** åbner filen i fremviseren, et vindue for sig (flere kan være åbne på én gang). Den findes også
  i genvejsmenuen, i menuen Filer og på tastelinjen. Fremviseren kører aldrig noget og indlæser intet
  udefra: HTML, XML og SVG vises som tekst.
- Filer af enhver størrelse åbnes straks: kun delen på skærmen læses. En fil på en server hentes ikke
  hel; en fil i et arkiv pakkes først ud til en midlertidig fil. Linjenumre med **~** er skøn, indtil
  linjerne er talt.
- **1**, **2** og **3** skifter mellem tekst, hexadecimal og billede; binære filer vises selv som hex.
- **W** ombryder linjer, **N** viser linjenumre, **Ctrl+G** går til en linje, en procentdel eller en
  position, **Ctrl+Home** og **Ctrl+End** til begyndelsen og slutningen. Menuerne Tegnkodning og
  Fremhævning ændrer tegnkodningen og sproget for syntaksfremhævningen (slået fra for filer over
  20 MB, se **Indstillinger → Indstillinger… → Fremviser (F3)**).
- **F** følger slutningen af en fil, der vokser, også på en server; at rulle op sætter det på pause.
  Når filen ændres, tilbyder en linje at genindlæse den. En mistet forbindelse vises i en linje, og
  visningen fortsætter af sig selv, når den er tilbage.
- **Ctrl+F** eller **F7** søger efter tekst (store/små bogstaver, hele ord, regulært udtryk); **F3**
  og **Shift+F3** går til næste og forrige forekomst. Hele filen gennemsøges i baggrunden; på en
  server søger `grep` dér, når det kan lade sig gøre, ellers læses filen over SFTP, og søgelinjen
  siger hvilken.
- Markér med musen eller med Shift og pilene; **Ctrl+C** kopierer markeringen (højst 32 MB).
- Billeder (JPEG, PNG, GIF også animeret, WebP, BMP): **F** tilpasser billedet til vinduet, **0** viser
  100 %, hjulet zoomer, træk flytter, **R** og **L** drejer visningen, pilene og **PgUp**/**PgDn** viser
  forrige og næste billede i mappen. Et billede på en server hentes kun op til 50 MB (kan ændres).
- **F4** redigerer filen som i panelet; **Esc** eller **Q** lukker fremviseren.

## Redigering og åbning af filer

- **F4** åbner filen i en ekstern editor. En fil fra en server uploades tilbage efter hver gemning;
  hvis den i mellemtiden er ændret på serveren, bliver du spurgt, hvad der skal ske.
- Den lokale kopi ligger i en privat mappe på disken (`~/.local/state/rolidscp/edit`, kun for dig)
  og slettes, når redigeringen slutter. En upload, der mislykkes af en anden grund end mistet
  forbindelse, prøves igen to gange og meldes derefter. Tidspunktet for den seneste upload vises med
  sekunder.
- En server uden atomisk omdøbning får en ændret fil i trin (originalen flyttes først til side).
  Hvis forbindelsen eller programmet afbrydes undervejs, gøres trinnet færdigt eller fortrydes ved
  næste forbindelse til den server, og du får at vide, hvilke filer det gjaldt.
- **Shift+F4** (også **Filer → Ny fil…** og genvejsmenuen) opretter en ny fil og åbner den i den eksterne
  editor. Navnet under markøren foreslås. På denne computer oprettes den tomme fil med det samme; på en
  server ved første gemning, så at lukke editoren uden at gemme opretter intet. Et eksisterende navn
  åbner den fil til redigering.
- **Shift+Enter** eller genvejsmenuen (højreklik) tilbyder **Åbn med…**, rettigheder
  (**Ctrl+Shift+A**) og kopiering af navn, sti eller `sftp://`-adresse til udklipsholderen.
- Efter en gemning i editoren (**F4**, **Shift+F4**) opdateres størrelsen og datoen for en fil på denne
  computer i panelet.

## Arkiver

- **Alt+F5** pakker de markerede elementer i zip, 7z, tar, tar.gz eller tar.zst, eventuelt med
  adgangskode (zip og 7z).
- **Alt+F9** udpakker et arkiv til det andet panel med beskyttelse mod farlige stier og arkivbomber.
  **Alt+Shift+F9** tester et arkiv.
- Pakning eller udpakning, der stoppes af et nedbrud eller en dræbt proces, efterlader kun sin
  ufærdige `.filepart`-fil indtil næste start af programmet, som sletter den.
- **Enter** på et arkiv åbner det som skrivebeskyttet mappe; **F5** kopierer filer ud af det.
- Tidspunkter i en zip gemmes på sekundet og i UTC (som Info-ZIP gør), så de passer også i en anden
  tidszone. En zip fra et program, der kun skriver den gamle DOS-tid (uden tidszone, kun lige
  sekunder), læses i denne computers tidszone.

## Søgning og kontrolsummer

- **Ctrl+F7** (eller **Ctrl+F**) søger efter navn (maske, tekst eller regulært udtryk) og efter
  indhold. På en server køres søgningen dér med `find` og `grep`, når det er muligt.
- Kontrolsummer (MD5, SHA-1, SHA-256, SHA-512, BLAKE3, CRC32) findes i menuen Filer og i
  genvejsmenuen; de kan gemmes i formatet fra `sha256sum -c`.

## Diskens tilstand (SMART)

- Mærket i stirækken viser diskens tilstand: **OK**, **advarsel** (orange) eller **kritisk** (rød).
  Klik for en forklaring i almindeligt sprog og et råd.
- Detaljerne viser model og serienummer, type (HDD, SSD, NVMe), slid og anslået resterende levetid,
  temperatur, driftstid, antal opstarter, uventede nedlukninger, dårlige og ustabile sektorer,
  overførselsfejl (CRC; som regel et kabel eller stik) og skrevne data. Alle attributter er under
  Avanceret.
- Data kommer fra UDisks2 (uden administratorrettigheder) eller fra `smartctl`, når det kører uden
  dem. De læses i baggrunden, højst én gang om dagen pr. disk (gemt i
  `~/.cache/rolidscp/smart.json`); **Indlæs igen** læser disken nu.
- Læsning af tilstanden beder aldrig om en adgangskode: hver forespørgsel til UDisks2 siger, at der ikke
  skal spørges, og uden rettigheden vises værdien simpelthen ikke. Mens en anden session er på skærmen
  (for eksempel efter Ctrl+Alt+F8), læses intet; mærket beholder den sidste værdi, og disken læses igen,
  når du kommer tilbage.
- Advarsel: SSD-slid fra 60 %, dårlige, ustabile eller ulæselige sektorer, en harddisk fra 45 °C
  eller en SSD fra 60 °C. Kritisk: slid fra 95 %, mere end 50 dårlige sektorer eller et stigende
  antal, en harddisk fra 55 °C eller en SSD fra 75 °C, en kritisk NVMe-advarsel eller lav reserve,
  en mislykket selvtest. Temperaturen kontrolleres hvert 5. minut.
- Netværksfilsystemer, virtuelle diske og USB-adaptere uden SMART har et gråt mærke; dets værktøjstip og
  detaljerne siger hvorfor.
- Mærket er et lille pulsikon: gråt, når tilstanden ikke er kendt, grønt, når disken er i orden, orange
  eller rødt med den alvorligste årsag ved siden af (for eksempel »Slid 87 %«, »Dårlige sektorer« eller
  »61 °C«). Hold musen over for at se alle årsager. Bjælken for ledig plads bliver orange og rød ved
  samme grænser som den ledige plads i stirækken.

## Indstillinger

- **Indstillinger → Indstillinger…** (**Ctrl+,**) åbner indstillingerne i et separat vindue. Til
  venstre er et træ med afsnit: Udseende (sprog og datoer, skrifttype, paneler, farveskema, farver efter filtype,
  miniaturer), Filer (kopiering og flytning, arkiver, træk og slip), Værktøjer (fremviser, ekstern editor) og
  Servere og sikkerhed (serverforbindelser, gemte adgangskoder).
- Feltet øverst (**Ctrl+F**) finder en indstilling i alle afsnit på én gang, på engelsk eller på
  vinduets sprog, med eller uden accenter; **Esc** rydder feltet.
- **Gem** gemmer og lukker vinduet, **Anvend** gemmer og lader det stå åbent, **Annuller** eller at
  lukke vinduet kasserer ændringerne. Der gemmes kun det, du har ændret i vinduet: det, der i
  mellemtiden er ændret i menuerne eller i et andet vindue af programmet, bevares. Menuerne beholder
  deres hurtige punkter (hastighedsgrænse, valg ved konflikt, automatisk opdatering, ekstern editor);
  det er de samme indstillinger.
- Sproget følger som standard systemet (`LC_ALL`, `LC_MESSAGES`, `LANG`). Det kan vælges i
  Indstillinger og skifter med det samme. Din egen oversættelse `~/.config/rolidscp/lang/<language>.po`
  bruges i stedet for den indbyggede.

## Farveskemaer <!-- schemes -->

- **Vis → Farveskema** eller **Indstillinger → Farveskema** vælger, hvordan vinduet ser ud: **Efter
  systemet**, **Lyst**, **Mørkt** eller **FAR**. Valget gælder straks og huskes.
- **Efter systemet** følger skrivebordets præference (lyst eller mørkt, gennem skrivebordsportalen) og
  skifter med den, mens programmet kører. Uden præference eller uden portalen er skemaet lyst. En ny
  installation starter med Efter systemet; indstillinger fra før 0.9.4 forbliver Lyst.
- **FAR** har marineblå paneler (#000080) med cyan navne, gule markerede filer og en cyan markør (en
  markeret fil under markøren får en mørk blågrøn markør med gult navn), grå dialoger, cyan menuer og
  en sort linje nederst. Mapper er hvide, programmer grønne, arkiver magenta, billeder og medier orange.
  Fanerne er marineblå med cyan tekst, den aktive cyan med sort tekst, og en fanes farve ses kun som
  en smal stribe øverst på fanen; dine egne farver efter filtype bruges ikke.
- I **Mørkt** er fanelinjen over et panel mørk med et strejf af fanens farve; den aktive fane beholder
  sin farve, de andre er mørkere, og det aktive panel har en ramme i fanens farve.
- En produktionsserver beholder sin røde stribe i alle skemaer; i FAR er dens stilinje også rød.
- Farverne i hvert skema er kontrolleret for kontrast: tekst og tips i dialoger mindst 7 : 1, navne og
  farvet tekst 4,5 : 1, ikoner og linjer 3 : 1, mærker 3 : 1 mod den række, de ligger på. En
  produktionsservers røde stribe er lysere i Mørkt (#FF5555), så den træder frem på den mørke liste.

## Festligt udseende <!-- holiday -->

- Fra 20. december til 6. januar (efter denne computers dato) har programmets ikon en gylden
  Betlehemsstjerne med hale: på vinduet (titellinje, opgavelinje, Alt+Tab), på knappen RolidSCP nederst
  i stedet for ⓘ og i Om, som altid viser ikonet. Datoen kontrolleres en gang i minuttet, så stjernen
  kommer og går ved midnat uden genstart.
- **Vis → Festligt udseende** eller **Indstillinger → Farveskema → Festligt udseende** slår det fra og
  til; som standard er det slået til.
- Hvor skrivebordet bruger ikonet for det installerede program i stedet for vinduets ikon, ændres det
  ikke: på Wayland, i programmenuen, på startere og docks, på AppImage-filen og i Cinnamon og GNOME ofte
  også på opgavelinjen og i Alt+Tab.

## Filer og log

- Konfiguration: `~/.config/rolidscp/` (kun læsbar for dig).
- **Programmet startet to gange:** de to vinduer arbejder sammen. Servere, indstillinger og gemte
  adgangskoder, som det ene vindue gemmer, vises i det andet inden for få sekunder, og når begge
  ændrer dem, går intet tabt (hvor begge har ændret det samme, gælder den seneste ændring). Hvert
  vindue gemmer sine egne faner; vinduet, der lukkes sidst, bestemmer, hvilke faner der åbnes næste
  gang. Favoritmapper, der tilføjes eller fjernes i det ene vindue, forbliver sådan, når det andet
  vindue gemmer.
- **En beskadiget indstillingsfil** (redigeret i hånden, afkortet) koster ikke alt i den: det, der
  kan læses, bruges, resten nævnes i fejllinjen, og filen, som den var, gemmes ved siden af som
  `<navn>.damaged`. At gå tilbage til en ældre version og vende tilbage bevarer indstillingerne
  (testet tilbage til 0.8.13); fra 0.8.20 bliver værdier, som den ældre version ikke kender, i
  filerne.
- Log: `~/.local/state/rolidscp/rolidscp.log` (menuen Hjælp → Åbn log (logindiagnostik)). Den
  indeholder aldrig adgangskoder. Den sidste linje siger, hvorfor programmet sluttede; kunne den ikke
  skrives (strømsvigt, et dræbt program), skriver den næste start det.
- **Serveren svarer ikke, kontrollér netværket eller en firewall**: serverens navn kunne ikke slås op,
  eller serverens computer svarede slet ikke på forbindelsen (intet kom tilbage, heller ikke en
  afvisning). Som regel er netværket nede, adressen forkert, eller en firewall smider forbindelsen
  væk, også en på denne computer (fx OpenSnitch). Hver forbindelse, du starter, skrives i loggen med
  adressen, den gik til, og det trin, den endte i (navneopslag, TCP-forbindelse, proxy,
  nøgleudveksling, login).
- AppImage-filen kan opdateres med AppImageUpdate (eller `appimageupdatetool
  RolidSCP-<version>-x86_64.AppImage`): den finder den nyeste udgivelse på GitHub og henter kun de
  dele, der er ændret. Den nye AppImage-fil gemmes ved siden af den gamle under udgivelsens navn;
  den gamle bliver.

## Kommandolinje

- `rolidscp --version` (eller `-V`) viser versionen og det commit, den er bygget fra, og afslutter.
- `rolidscp --help` (eller `-h`) viser tilvalgene og afslutter.
- Ingen af dem åbner et vindue eller opretter en fil (ingen log, ingen indstillinger). Ethvert andet
  tilvalg eller argument viser en fejl og afslutter med kode 2 i stedet for at starte programmet.
