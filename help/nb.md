# Hjelp til RolidSCP

RolidSCP er en filbehandler med to paneler for lokale disker og SFTP-servere. Hvert panel har faner; en fane er
ett sted (en lokal mappe eller en mappe på en server) med eget navn og egen farge. Alle funksjoner finnes i
menyene, de fleste også på verktøylinjen og funksjonstastlinjen nederst. Listen over alle
hurtigtaster står på den andre siden i dette vinduet.

**F10** åpner menylinjen uten mus: **←** **→** bytter mellom menyene, **↑** **↓** går gjennom elementene,
**→** inn i en undermeny, **Enter** velger et element, **Esc** lukker menyen.

Med en skjermleser (Orca) leser listen opp elementet under markøren (navn, «mappe» eller størrelsen, og
om det er merket), knappene og dialogene sine navn.

## Paneler og faner

- **Tab** bytter mellom venstre og høyre panel. Det aktive panelet har en tydeligere overskrift.
- **Enter** eller et dobbeltklikk åpner en mappe, et arkiv (som skrivebeskyttet mappe) eller en fil i
  standardprogrammet. Programmer og skript startes aldri uten å spørre; filer på en server
  kjøres aldri. **Backspace** går ett nivå opp.
- **Ctrl+T** åpner en meny for en ny fane: hjemmemappen, favoritter, lagrede servere og nylige steder;
  skriv for å filtrere. **Ctrl+W** lukker fanen, **Ctrl+Tab** bytter fane. Høyreklikk på en fane gir
  Dupliser, Gi nytt navn, Farge, Lukk og Lukk andre faner; dobbeltklikk gir den nytt navn. Verktøytipset
  til en fane viser server, adresse og sti. **Ctrl+K** finner en fane eller en lagret server etter navn.
- Hurtigmenyer med tastaturet: **Shift+F10** eller **Meny**-tasten åpner menyen for elementet under
  markøren (på `..` eller i en tom mappe menyen for mappen), **Ctrl+Shift+F10** eller **Ctrl+Meny**
  menyen for den aktive fanen. **↑ ↓** flytter, **→** åpner en undermeny (i Endre farge går **↓**
  eller **Tab** gjennom fargene), **Enter** velger, **Esc** lukker. Begge finnes også i menylinjen:
  **Fil → Hurtigmeny for elementet …** og **Innstillinger → Fanemeny …**.
- **Ctrl+D** legger mappen til i favorittene eller fjerner den. Favorittene og de nylige mappene ligger
  i menyen til linjens ★-knapp (`*` når linjen er skjult); **Fil → Favorittmapper…** gir dem navn og
  rekkefølge.
- I menyen **Ctrl+T** (og knappen **+** ved fanene) vises favorittene alltid: **＋ Legg til gjeldende
  mappe** legger til mappen i det aktive panelet (også på en server), ✏ gir en favoritt nytt navn og 🗑
  fjerner den (klikk én gang til for å bekrefte, **Esc** går tilbake).
- Begynn å skrive for å filtrere listen; **Esc** tømmer filteret.
- **Ctrl+F1**, **Ctrl+F2** og **Ctrl+Shift+F1** bytter mellom kort visning, detaljert visning og
  miniatyrbilder. **Alt+←** og **Alt+→** går tilbake og fremover i mappehistorikken.
- Alle dialoger fungerer likt: **Enter** trykker den uthevede knappen, **Esc** eller ✕ avbryter, **Tab**
  går mellom feltene. En dialog flyttes ved å dra i tittellinjen; ⓘ viser mer hjelp.
- Faner, farger og mapper lagres hele tiden og gjenopprettes ved neste oppstart.
- Over hvert panel er det en linje: en nedtrekksliste med mappene i stien fra roten (**Alt+↓**;
  piltaster, **Enter**, **Esc**), for et lokalt panel også med diskene i denne datamaskinen og
  størrelsen deres; deretter Tilbake, Fram, Ett nivå opp, Rotmappe (**`Ctrl+\`**), Hjemmemappe
  (**Ctrl+H**), Oppdater og favorittene (★). I et arkiv begynner listen med mappen arkivet ligger i; i
  søkeresultater er den ikke tilgjengelig. **Vis → Linje over panelene** skjuler linjen; knappene `/ ..
  ~ *` kommer da tilbake i stiraden.
- Hver del av stien er en knapp: et klikk åpner den mappen (også på en server og i et arkiv; et
  klikk på mappen du står i, oppdaterer den), midtknappen åpner den i en ny fane ved siden av den
  gjeldende, og delen under musen utheves. En sti som er for lang for raden, forkortes fra venstre
  med «…» (et klikk på den åpner nedtrekkslisten med stien); den siste delen vises alltid hel. For å
  skrive inn en sti dobbeltklikker du på den tomme delen av raden, klikker på blyanten i enden av
  den eller trykker **Ctrl+G**.
- Til høyre viser stiraden den ledige plassen på disken (en tynn stolpe og «Ledig: X av Y»),
  filsystemet (ext4, btrfs, nfs4, fuse.sshfs…) og, for disker i denne datamaskinen, et merke med
  diskens helse; i et smalt panel utelates først «Ledig:», så diskens størrelse og så filsystemet. I
  et arkiv viser den disken arkivet ligger på. Klikk for detaljer.
- Den ledige plassen er plassen du har tilgjengelig, samme tall som `df` viser («Avail»). Hold musen
  over den for å se diskens størrelse, brukt andel i prosent slik `df` regner den og, hvis det
  finnes, plassen reservert for systemet, som bare administratoren kan bruke. Under 10 % av disken
  eller 25 GB (det minste av de to) er teksten et ravgult merke, under 5 % eller 10 GB, og alltid
  ved 0, et rødt. Der den fargen ikke ville skille seg ut fra stilinjen, snus merket: mørkt med ravgul
  tekst eller hvitt med rød tekst. Tallet holder seg oppdatert selv: på diskene i denne datamaskinen hvert 3. s
  (hvert 10. s når vinduet ikke har fokus), på servere og nettverksdisker hvert 30. s, og straks når
  en overføring eller en annen handling i programmet er ferdig.
- Et høyreklikk på den tomme plassen i listen (eller på `..`) gir **Ny fil…**, **Ny mappe**,
  **Oppdater**, **Legg til mappen i favoritter**, **Åpne terminal her** og **Diskegenskaper…** (ledig
  plass, filsystem og diskens helse).
- I den detaljerte listen skiller tynne linjer kolonnene. Dra en linje mellom kolonnetitlene for å endre
  bredden på kolonnen til høyre for den; et dobbeltklikk tilpasser kolonnen til innholdet. Navn tar
  resten av panelet og blir derfor bredere med et bredere vindu; i et smalt panel skjules Rettigheter og
  deretter Endret. Breddene huskes hver for seg for venstre og høyre panel (også etter omstart); **Vis →
  Tilbakestill kolonnebredder** gir standardverdiene tilbake. Et navn eller en endelse som ikke får
  plass, slutter med «…»; hold musen over for å se hele.
- Listene holder seg oppdatert selv. En mappe på denne datamaskinen viser endringer fra andre programmer
  i løpet av et øyeblikk. En mappe på en server (eller på en nettverksdisk) oppdateres når du kommer
  tilbake til den – en annen fane, det andre panelet eller tilbake til vinduet – hvis listen er eldre
  enn 5 sekunder, og mens vinduet er aktivt også hvert 30. sekund (**Vis → Automatisk oppdatering**: av,
  10 s, 30 s, 1 min eller 5 min; en mappe med mer enn 20 000 elementer høyst hvert 5. minutt). Markøren,
  merkingene, rulleposisjonen, sorteringen og beregnede mappestørrelser blir stående. Ingenting
  oppdateres mens du gir nytt navn i listen, drar eller en dialog er åpen, og en tapt forbindelse
  forsøkes ikke. Etter dine egne operasjoner oppdateres alle faner som viser mappen; **Ctrl+R**
  oppdaterer med en gang.

## Merke filer

- **Insert**, **Space** eller **Ctrl+klikk** merker et element; **Ctrl+A** merker alt eller ingenting.
- **Shift+klikk** merker elementene fra det sist klikkede eller merkede til det du klikker på.
  **Shift** med **↑ ↓ PgUp PgDn Home End** merker derfra til markøren mens den flytter seg; går du
  tilbake, fjernes bare det dette området merket. **Verktøy → Merk til toppen / Merk til bunnen**
  gjør det samme som **Shift+Home** og **Shift+End**. Et klikk uten tast flytter markøren og beholder
  merkingen. Starten på området finnes igjen ved navn etter en oppdatering, en sortering eller
  hurtigfilteret; `..` merkes aldri. Dra kopierer fortsatt, og **Shift** holdt nede når filene
  slippes, flytter dem (Shift+klikk alene flytter aldri noe).
- **Num+** merker en gruppe etter en maske som `*.jpg;*.png`, **Alt+−** fjerner merkingen av en gruppe,
  **Alt+I** inverterer merkingen.
- Maskedialogene for **Num+** og **Alt+−** husker den siste masken og om **Ta med mapper** er på,
  hver for seg og også etter en omstart. På en server merket som produksjon er **Ta med mapper**
  alltid av når dialogen åpnes, og valget der blir ikke husket.
- Linjen under listen viser hvor mange elementer som er merket, og størrelsen deres.
- **Alt+Space** (eller **Shift+Space**) beregner størrelsen på mappen under markøren eller på de merkede
  mappene, **Alt+Shift+Enter** på alle mapper i panelet.

## Kopiere, flytte, gi nytt navn

- **F5** kopierer de merkede elementene (eller elementet under markøren) til mappen i det andre panelet,
  **F6** flytter dem. Begge virker mellom disker og servere, også mellom to servere.
- Målmappen for kopiering og flytting kan redigeres, velges blant nylige mål eller velges med **Bla
  gjennom…** (på disken eller på serveren).
- Dra filer med musen til det andre panelet, til en mappe, til `..` eller til en fane (hold dem over en
  fane for å bytte til den). Dra kopierer, med **Shift** flytter, **Esc** avbryter dragingen. Dialogen
  Kopier eller Flytt spør alltid først.
- Når en fil allerede finnes i målet, velger du: hopp over, overskriv bare eldre filer, overskriv eller
  gjenoppta en avbrutt overføring. Standardvalget kan angis i Innstillinger-menyen.
- Filer skrives under et midlertidig navn og får det riktige navnet når de er ferdige, slik at en avbrutt
  overføring aldri etterlater en halvskrevet fil under det virkelige navnet.
- Gjenopptak fortsetter bare en delfil (`.filepart`) fra den samme kildefilen: stien, størrelsen og
  endringstiden lagres ved siden av. En delfil fra en annen eller ukjent kilde blir ikke rørt og
  meldes; velg **Overskriv** for å starte forfra.
- Når målet inneholder delfilen til en fil du kopierer eller flytter, sier dialogen det, og
  **Gjenoppta** er forhåndsvalgt der **Overskriv** ellers ville vært det, eller der selve filen ikke
  er i målet ennå. Ditt eget valg endres aldri.
- En fil på en lokal disk regnes som endret også når størrelse og endringstid er de samme: programmet
  ser også på filens nummer på disken (inode) og på tidspunktet for siste endring av statusen, begge
  tider i nanosekunder. Da gjenopptas den ikke, og en flytting sletter den ikke. Servere oppgir bare
  størrelsen og hele sekunder.
- **Hvorfor en fil noen ganger sendes på nytt fra begynnelsen:** etter et utfall fortsetter en
  avbrutt fil fra delfilen sin. Før det avslutter den nye tilkoblingen den gamle tilkoblingens økt på
  serveren, slik at ingenting den gamle tilkoblingen sendte kan komme fram for sent. Når det ikke går
  (en server uten skall, for eksempel en konto bare for SFTP) og tilkoblingen går gjennom en proxy
  eller en proxykommando, er det ikke trygt å fortsette: proxyen kan fortsatt levere den gamle
  tilkoblingens siste forespørsler. Filen sendes da på nytt fra begynnelsen under et eget delfilnavn
  (`navn.r….filepart`); køen og loggen sier det. Delfiler som blir igjen på denne måten slettes på
  slutten av overføringen og ved neste tilkobling, men bare de programmet har notert og som fortsatt
  ser ut som notert. En sen forespørsel kan fortsatt etterlate en tom delfil etterpå; den fortsettes
  aldri. På slike servere er sletting, omdøping og oppretting av mapper rett etter et utfall gjennom
  en proxy heller ikke beskyttet mot sene forespørsler.
- Når måldisken blir full eller diskkvoten er brukt opp, stopper overføringen og sier fra; en eldre
  fil med samme navn forblir uendret, og den skrevne delen beholdes. Frigjør plass og trykk **Prøv
  igjen** i overføringskøen: overføringen fortsetter der den stoppet. En server melder ofte bare
  "Failure"; programmet ser da på den ledige plassen på serveren.
- Før en kopiering, eller en flytting til en annen disk eller server, teller programmet størrelsen
  på filene (høyst 3 s) og ser på den tilgjengelige plassen på målet. Når de ikke får plass, sier
  det hvor mye som trengs og hvor mye som er tilgjengelig, og spør: **Avbryt** er forhåndsvalgt og
  Enter avbryter; **Kopier likevel** (**Flytt likevel**) starter overføringen, for eksempel når den
  overskriver filer og derfor trenger mindre. En flytting på samme disk er bare en omdøping og
  kontrolleres ikke.
- Flytting mellom disker eller servere sletter en kildefil bare når den ikke ble endret under
  overføringen (størrelse og endringstid) og kopien har samme størrelse. Med **Kontroller med
  kontrollsum før kilden slettes** (slått på som standard, også mellom lokale disker) skrives
  kopien først til disken, leses tilbake derfra og sammenlignes; en forskjell meldes, og kilden blir.
  Overføringskøen navngir disse trinnene (**Skriver kopien til disken**, **Kontrollerer før originalen
  slettes**, **Sletter originalen**), og gjenstående tid regner dem med. Imens er filen begge steder.
  **Avbryt** før slettingen begynner, beholder alle originalene; de ferdige kopiene blir også værende
  i målet. En slik flytting fullføres ved å flytte de samme elementene på nytt med **Gjenoppta en
  avbrutt overføring**: ingenting kopieres på nytt, kopiene kontrolleres bare.
- **F2** eller **Shift+F6** gir nytt navn direkte i listen: navnet uten filendelse er merket,
  **Enter** bekrefter, **Esc** avbryter.
- **F7** oppretter en mappe. **F8** flytter filer på denne datamaskinens disker til skrivebordets
  papirkurv (med bekreftelse): filbehandlere viser den og kan legge filene tilbake; en fil på en annen
  disk havner i den diskens egen papirkurv, og der det ikke finnes noen (en skrivebeskyttet disk),
  slettes ingenting og programmet sier fra. **Shift+F8** sletter permanent; filer på en server slettes
  alltid permanent (spørsmålet sier PÅ SERVEREN). Papirkurven kan slås av under **Innstillinger →
  Kopiering og flytting**. Slettingen går i overføringskøen med antall slettede elementer; **Avbryt** stopper den
  (det som allerede er slettet, forblir slettet).
- Pipes (FIFO), sockets, enheter og symbolske lenker som ikke fører noe sted (målet mangler eller er
  en løkke), kopieres ikke: de hoppes over og vises i rapporten til slutt, resten av kopieringen
  fortsetter.
- Uvanlige navn kopieres nøyaktig: linjeskift, en omvendt skråstrek, navn på 255 byte og på denne
  datamaskinens disker også navn som ikke er gyldig UTF-8. Listen viser dem på én linje: kontrolltegn
  som `\n` eller `\t`, hver ugyldig byte som `\xFF`. Et navn som ikke er gyldig UTF-8, kan ikke
  sendes til en server (SFTP tar navn som tekst); det meldes.
- Overføringskøen kjører opptil tre overføringer samtidig. Hastighetsgrensen finnes i kopieringsdialogen.
  Hastigheten til en overføring vises 2 s etter at de første bytene flytter seg; gjenstående tid kommer
  når hastigheten er stabil (etter 10 til 30 s).
- **Hva en kopi beholder** i tillegg til innholdet: rettighetene (lese, skrive, kjøre; setuid, setgid
  og sticky utelates) og endringstidspunktet. Den beholder ikke eier og gruppe (kopien tilhører
  brukeren som skriver den), ACL-er, utvidede attributter (heller ikke SELinux-etiketter og
  fil-capabilities) eller harde lenker (hver lenke blir en egen fil). SFTP kan ikke overføre ACL-er
  eller utvidede attributter i det hele tatt. En overskrevet fil erstattes av en ny, så dens egne
  ACL-er og attributter forsvinner også; den nye filen får det mappen gir nye filer (for eksempel en
  standard-ACL).
- **Tidspunkter** vises i denne datamaskinens tidssone, også tidspunktene for filer på en server,
  uansett serverens egen tidssone. **Overskriv bare eldre** sammenligner tidspunktene på sekundet og
  uavhengig av tidssoner. En kopi beholder kildens tidspunkt, så en feil klokke på serveren betyr
  ingenting for kopierte filer; den betyr noe for filer endret på serveren, som får serverens tid:
  går serverens klokke en time for fort, ser en fil endret der en time nyere ut.
- **Dra ut til andre programmer** (X11): dra filer eller mapper ut av vinduet, for eksempel til en
  filbehandler eller et redigeringsprogram. Lokale filer kopieres, med **Shift** flyttes de. Filer fra en
  server eller et arkiv kopieres bare: et program som støtter direkte lagring (XDS), får dem lastet ned til
  sin mappe gjennom overføringskøen; ellers lastes de først ned til en privat midlertidig mappe (over
  1 GiB blir du spurt), som slettes når ingenting bruker den lenger, og ved avslutning. Noen programmer
  venter bare omtrent 30 sekunder på filene, så store nedlastinger kommer kanskje ikke fram den veien.
  Tilbake over vinduet fortsetter dragingen inne i det; **Esc** avbryter. På Wayland, se **Dra og slipp på Wayland** nedenfor.

## Dra og slipp på Wayland <!-- wayland -->

- På Wayland kan filer ennå ikke dras til eller fra andre programmer (en filbehandler, et
  e-postprogram, en chat), i noen retning. Vindusbiblioteket programmet bygger på, har ikke dra og
  slipp på Wayland; neste versjon har det, og programmet tar den i bruk når den er klar. Draging
  mellom panelene og fanene fungerer.
- **Løsningen:** vis vinduet gjennom XWayland, som et X11-vindu. Draging fungerer da overalt der
  skrivebordet sender den videre mellom X11- og Wayland-programmer. GNOME gjør det begge veier
  (testet); i en test med KDE Plasma (KWin 6.3) kunne filer dras inn i programmet, men ikke ut av det,
  akkurat som fra andre X11-programmer.
- Slå på **Innstillinger → Dra og slipp → Bruk X11 på Wayland (XWayland)** og start programmet på
  nytt. Det er av som standard. Eller start det én gang slik fra en terminal: `WAYLAND_DISPLAY= rolidscp`
  (deb og rpm), eller `WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage` med navnet på din AppImage.
- **Hva du mister:** teksten er mindre skarp med brøkskalering (for eksempel 125 % eller 150 %):
  XWayland tegner vinduet i skala 1, og skrivebordet strekker det; ved 100 % og 200 % forblir den
  skarp. Med skjermer med ulik skalering har vinduet én skala for alle. **Andre X11-programmer kan lese
  det du skriver i vinduet, også hovedpassordet**; et Wayland-vindu holder programmer adskilt.
  Utklippstavlen og inndatametoder går gjennom XWayland.
- Første gang du drar filer ut av vinduet på Wayland, sier linjen nederst i vinduet at det ikke
  fungerer; **Hva gjør jeg …** åpner denne delen av hjelpen. **Hjelp → Dra og slipp på Wayland …**
  viser den også, sammen med hva vinduet kjører på nå.

## Servere

- **Ctrl+O** åpner Serverbehandling. Skriv inn serveren som `host` eller `user@host:port`, lagre den med
  navn og fanefarge (**Lagre server**), og koble til med **Enter**.
- **Dupliser …** under listen over lagrede servere lager en kopi med alle innstillingene under et nytt
  navn («Web (kopi)»). Når serveren har et lagret passord, velger du om det også skal kopieres (det
  krever hovedpassordet); som standard gjør det ikke det. Endringer i skjemaet som ikke er lagret,
  kopieres ikke.
- Merk en server som **produksjonsserver**: fanene får rød overskrift, og farlige handlinger spør
  én gang til (sletting kan ikke bekreftes med Enter).
- På en produksjonsserver kan heller ikke kopiering, opplasting, flytting og oppretting av en mappe
  bekreftes med Enter, og kopiering starter aldri med Overskriv (Hopp over eksisterende er
  forhåndsvalgt).
- **Koble til via** en annen lagret server (en hoppserver, ProxyJump i OpenSSH): programmet kobler
  først til den serveren, med dens egen nøkkel eller lagrede passord, og derfra til målserveren.
  Adressen til målserveren er da den hoppserveren ser, for eksempel en adresse i dens lokale
  nettverk. Nøklene til begge serverne kontrolleres, og et spørsmål om en ukjent nøkkel sier hvilken
  av dem det gjelder. En hoppserver kan ha sin egen hoppserver (høyst fire etter hverandre). Etter et
  brudd gjenopprettes tilkoblingen samme vei, og terminalen (**Ctrl+P**) går samme vei. En lagret
  server som andre går gjennom, kan ikke slettes før de har fått en annen vei.
- **Verter fra `~/.ssh/config`** (Innstillinger → Verter fra ~/.ssh/config…, eller gruppen
  under de lagrede serverne i serverbehandleren): `Host`-oppføringene i din `~/.ssh/config` uten
  jokertegn, bare for lesing. Filen leses på nytt når behandleren åpnes og ved hver tilkobling, og
  den endres aldri. Brukt blir `HostName`, `Port`, `User`, `IdentityFile`, `IdentitiesOnly`,
  `ProxyJump`, `ProxyCommand` (se nedenfor), `HostKeyAlias`, `ConnectTimeout`, `UserKnownHostsFile` og `GlobalKnownHostsFile` (bare
  lest), med `Host`, `Match` (`host`, `originalhost`, `user`, `localuser`, `all`) og `Include`, som i
  OpenSSH. En `Match exec`-blokk hoppes over (den ville kjøre en kommando), og innstillinger som ville
  svekke kontrollen av servernøkler (`StrictHostKeyChecking no`, `UserKnownHostsFile /dev/null`, gamle
  algoritmer lagt til med `+`), ignoreres: verten viser ⚠ og hva som ble utelatt. Andre nøkkelord
  skrives bare i loggen. **Lagre som server** gjør verten (og hoppserverne dens) til en vanlig lagret
  server; filen endrer den ikke lenger. Lagrede servere tar aldri noe fra filen.
- **Proxykommando** (ProxyCommand i OpenSSH): en lagret server kan nås gjennom en kommando i stedet
  for en direkte tilkobling, for eksempel `nc -X connect -x proxy:3128 %h %p`. Den kjøres med
  `sh -c` på denne datamaskinen (`%h`, `%p`, `%r` er adresse, port og bruker, `%%` et
  prosenttegn), feilutdataene går i loggen og forklarer en mislykket tilkobling, og den avsluttes
  når tilkoblingen slutter. En kommando du skriver i serverbehandleren, kjøres uten spørsmål. En
  `ProxyCommand` fra `~/.ssh/config` vises med alt utfylt og kjøres først etter at du bekrefter
  den; nøyaktig den teksten huskes, og når filen endrer den, blir du spurt igjen (en ny tilkobling
  kjører aldri en endret kommando av seg selv). En proxykommando og **Koble til via** utelukker
  hverandre, som i OpenSSH.
- **Flere veier til én server** (menyen Innstillinger → Veier til denne serveren…, eller **Andre
  veier** i serverbehandleren): en lagret server kan nås på mer enn én vei, for eksempel med adressen
  i det lokale nettverket og utenfra gjennom en hoppserver eller en proxy. Hver vei har sin egen
  adresse og port og høyst én av en hoppserver, en proxy og en proxykommando; bruker, nøkkel og
  passord hører til serveren. Veiene prøves i rekkefølge, adressen over først; hver vei unntatt den
  siste får 3 sekunder, og bare en vei som ikke kan kobles til, går videre til den neste.
  Servernøkkelen kontrolleres under navnet på den første veien på alle veier: en annen nøkkel på
  hvilken som helst vei avviser tilkoblingen, og ingen annen vei prøves. Veien som brukes, vises i
  linjen over panelet og i fanens verktøytips; etter et brudd starter tilkoblingen igjen fra den
  første veien. Verter fra `~/.ssh/config` har den ene veien filen gir.
- Terminalen (Ctrl+P) til en server med flere veier går veien panelets tilkobling går; uten
  tilkobling tar den den første veien som svarer på en kort kontroll (3 sekunder for hver unntatt den
  siste), og ssh kontrollerer også nøkkelen under navnet på den første veien.
- **Proxy** (SOCKS5 eller HTTP CONNECT): i serverbehandleren kan en lagret server gå gjennom en
  proxy: «standarden fra Innstillinger», «ingen proxy» eller sin egen (adresse, port, valgfritt
  bruker og passord). Standardproxyen settes i Innstillinger → **Standardproxy…** (delen Standardproxy i innstillingsvinduet, lagret med Lagre der, passordet bare i de lagrede passordene);
  hurtigtilkoblinger bruker den også. Proxyen slår opp servernavnet, så navn som bare nettverket
  dens kjenner, virker også. Bare den første tilkoblingen som forlater denne datamaskinen, går
  gjennom den: serveren selv eller den første hoppserveren. Miljøvariablene `ALL_PROXY` og
  `https_proxy` brukes ikke. Proxypassordet lagres bare blant de lagrede passordene (bak
  hovedpassordet); en HTTP-proxy får det ukryptert, så et passord til en HTTP-proxy lagres først når
  du har bekreftet en advarsel. Terminalen (Ctrl+P) går samme vei: ssh får dette programmet som sin
  `ProxyCommand`, og det lagrede proxypassordet gis til den slik et ssh-passord gis, aldri på en
  kommandolinje. En proxy kan ikke kombineres med en proxykommando; verter fra `~/.ssh/config` tar
  veien sin fra filen.
- Servernøkkelen kontrolleres mot to lister: programmets egen liste over kjente servere
  (`~/.config/rolidscp/known_hosts`) og `~/.ssh/known_hosts`, som programmet bare leser og aldri
  endrer. En ny nøkkel legges i programmets egen liste først når du har bekreftet fingeravtrykket; en
  endret nøkkel avvises, og det samme gjør en nøkkel merket `@revoked`. Når de to listene er uenige
  om en server (den ene har nøkkelen serveren sendte, den andre en annen), kobler ikke programmet til
  og viser begge linjene: spør serverens administrator hvilken nøkkel som er riktig, og slett den
  gale linjen. Den systemfelles listen `/etc/ssh/ssh_known_hosts`, som administratoren
  vedlikeholder, leses som en tredje liste (også av terminalen) og endres aldri; kan den ikke leses,
  hoppes den over.
- Innloggingen prøver ssh-agent, nøklene dine og deretter passordet. Lagrede passord lagres kryptert,
  beskyttet av et hovedpassord.
- Lagrede passord låses igjen en valgt tid etter siste bruk (Innstillinger → Hovedpassord (lagrede
  passord) → Lås automatisk, 60 sekunder som standard); statuslinjen viser gjenværende tid. Låsing
  glemmer også passordene som holdes for gjentilkobling.
- Når tilkoblingen brytes, kobler RolidSCP til på nytt av seg selv, og avbrutte overføringer
  fortsetter. En overføring fortsetter så lenge den kommer videre mellom bruddene; etter fem brudd
  på rad uten fremgang stopper den, og du kan starte den igjen fra køen.
- Rett etter tilkoblingen finner programmet ut hvilken prosess på serveren som betjener
  tilkoblingen (én kort kommando, bare der serveren har et skall). Etter et utfall avslutter den nye
  tilkoblingen den prosessen og barna dens på serveren før noe skrives igjen, slik at forespørsler fra
  den gamle tilkoblingen som fortsatt er underveis, avvises av serveren. Bare den prosessen avsluttes,
  kontrollert etter nummer og starttid; når programmet ikke er sikkert, avslutter det ingenting. Loggen
  sier hva som ble avsluttet, eller hvorfor ikke.
- Når ingenting kommer fra serveren på 15 sekunder mens programmet venter på den, regnes
  forbindelsen som død og opprettes straks på nytt (en kort sjekk etter 5 sekunder skiller en treg
  server fra en død linje). De første tre minuttene etter et brudd prøves det med noen få sekunders
  mellomrom, deretter hvert 10. sekund, etter ti minutter hvert 30. sekund. En opplasting fortsetter
  fra den siste delen serveren bekreftet.
- En forbindelse som ingenting venter på (et vindu i ro), sjekkes også: svarer ikke serveren på
  15 sekunder, regnes den som tapt og opprettes på nytt. Etter en endring i nettverket (et annet
  Wi-Fi, en kabel satt i eller tatt ut, en VPN) og når datamaskinen våkner fra hvilemodus, spørres
  alle servere med en gang, og en forbindelse som ikke svarer innen 5 sekunder, opprettes på nytt.
- Det samme gjelder når nettverkskabelen er trukket ut i flere minutter eller serveren går i
  hvilemodus: programmet fortsetter å prøve, og overføringen fortsetter så snart serveren kan nås
  igjen.
- På en server uten skall eller uten enkelte verktøy (`du`, `find`, `df`, `sha256sum`, for eksempel
  BusyBox eller en konto bare for SFTP) gjøres alt bare over SFTP: mappestørrelser og søk ved å gå
  gjennom mappene, kontrollsummer ved å lese filene.
- En feilaktig eller ondsinnet server kan ikke få programmet til å skrive utenfor målmappen: navn
  med `/`, `..` eller tomme navn avvises, kontrolltegn i navn vises som `\xNN`. En mappeoppføring
  med mer enn 5 millioner elementer stoppes, og en fil som serveren sender langt forbi størrelsen
  sin, tas ikke imot.
- **Ctrl+P** åpner systemterminalen (`$TERMINAL` eller `x-terminal-emulator`) i panelets mappe. På en
  server kjører den `ssh` inn i mappen, med samme kontroll av vertsnøkkelen som RolidSCP (en ukjent
  eller endret nøkkel avslutter forbindelsen). Et lagret passord sendes av en engangshjelper
  (`SSH_ASKPASS`) som bare svarer på passordspørsmålet for den serveren, én gang; er passordene låst,
  blir du først spurt om hovedpassordet, ellers spør ssh selv. Produksjonsservere spør før terminalen
  åpnes. Passordet havner aldri på en kommandolinje, i en fil eller i loggen.
- Terminalen går samme vei som panelet. For en lagret server leser `ssh` ikke `~/.ssh/config`
  (`-F /dev/null`) og får alle innstillinger fra programmet: adresse, port, bruker, nøkkel,
  hoppservere. For en vert fra `~/.ssh/config` kjører den `ssh` med vertens navn og filen, men
  programmets nøkkelkontroll står først på kommandolinjen og gjelder, også for hoppserverne.
- Etter tilkobling spør programmet serveren om klokkeslettet (`date -u +%s`, bare der serveren har et
  skall, høyst 5 sekunder). Når klokken på serveren går feil med mer enn ett minutt, sier linjen
  nederst fra én gang, verktøytipset til fanen viser det, og dialogene for kopiering og flytting
  advarer under «Overskriv bare eldre»: filer som endres på den serveren, har tider som er like mye
  feil. Advarselen kan slås av i **Innstillinger → Servertilkoblinger**.
- **Ctrl+L** setter det aktive panelet tilbake til den lokale disken.

## Vise filer (F3)

- **F3** åpner filen i fremviseren, et eget vindu (flere kan være åpne samtidig). Den finnes også i
  hurtigmenyen, i Fil-menyen og på tastelinjen. Fremviseren kjører aldri noe og laster ingenting
  utenfra: HTML, XML og SVG vises som tekst.
- Filer av enhver størrelse åpnes straks: bare delen på skjermen leses. En fil på en server lastes
  ikke ned i sin helhet; en fil i et arkiv pakkes først ut til en midlertidig fil. Linjenumre med
  **~** er anslag til linjene er talt.
- **1**, **2** og **3** bytter mellom tekst, heksadesimalt og bilde; binærfiler vises heksadesimalt av
  seg selv.
- **W** bryter linjer, **N** viser linjenumre, **Ctrl+G** går til en linje, en prosent eller en
  posisjon, **Ctrl+Home** og **Ctrl+End** til begynnelsen og slutten. Menyene Tegnkoding og Utheving
  endrer tegnkodingen og språket for syntaksuthevingen (av for filer over 20 MB, se
  **Innstillinger → Innstillinger … → Fremviser (F3)**).
- **F** følger slutten av en fil som vokser, også på en server; å rulle opp setter det på pause. Når
  filen endres, tilbyr en linje å laste den på nytt. En tapt tilkobling vises i en linje, og visningen
  fortsetter av seg selv når den er tilbake.
- **Ctrl+F** eller **F7** søker etter tekst (store/små bokstaver, hele ord, regulært uttrykk); **F3**
  og **Shift+F3** går til neste og forrige treff. Hele filen søkes gjennom i bakgrunnen; på en server
  søker `grep` der når det går, ellers leses filen over SFTP, og søkelinjen sier hvilken.
- Merk med musen eller med Shift og pilene; **Ctrl+C** kopierer merkingen (høyst 32 MB).
- Bilder (JPEG, PNG, GIF også animert, WebP, BMP): **F** tilpasser bildet til vinduet, **0** viser
  100 %, hjulet zoomer, dra flytter, **R** og **L** roterer visningen, pilene og **PgUp**/**PgDn**
  viser forrige og neste bilde i mappen. Et bilde på en server lastes bare ned opptil 50 MB
  (kan endres).
- **F4** redigerer filen som i panelet; **Esc** eller **Q** lukker fremviseren.

## Redigere og åpne filer

- **F4** åpner filen i et eksternt redigeringsprogram. En fil fra en server lastes opp igjen etter hver
  lagring; hvis den er endret på serveren i mellomtiden, blir du spurt hva som skal skje.
- Den lokale kopien ligger i en privat mappe på disken (`~/.local/state/rolidscp/edit`, bare for
  deg) og slettes når redigeringen avsluttes. En opplasting som mislykkes av en annen grunn enn
  mistet forbindelse, prøves igjen to ganger og meldes deretter. Tidspunktet for siste opplasting
  vises med sekunder.
- En server uten atomisk navneendring får en endret fil i trinn (originalen flyttes først til side).
  Brytes forbindelsen eller programmet underveis, fullføres eller angres trinnet ved neste
  tilkobling til den serveren, og du får vite hvilke filer det gjaldt.
- **Shift+F4** (også **Fil → Ny fil…** og hurtigmenyen) oppretter en ny fil og åpner den i det eksterne
  redigeringsprogrammet. Navnet under markøren foreslås. På denne datamaskinen opprettes den tomme filen
  med en gang; på en server ved første lagring, så å lukke uten å lagre oppretter ingenting. Et
  eksisterende navn åpner den filen for redigering.
- **Shift+Enter** eller hurtigmenyen (høyreklikk) tilbyr **Åpne med …**, rettigheter
  (**Ctrl+Shift+A**) og kopiering av navn, sti eller `sftp://`-adresse til utklippstavlen.
- Etter lagring i redigeringsprogrammet (**F4**, **Shift+F4**) oppdateres størrelsen og datoen for en
  fil på denne datamaskinen i panelet.

## Arkiver

- **Alt+F5** pakker de merkede elementene i zip, 7z, tar, tar.gz eller tar.zst, eventuelt med passord
  (zip og 7z).
- **Alt+F9** pakker ut et arkiv i det andre panelet, med beskyttelse mot farlige stier og
  arkivbomber. **Alt+Shift+F9** tester et arkiv.
- Pakking eller utpakking som stoppes av et krasj eller av at programmet drepes, etterlater sin
  uferdige `.filepart`-fil bare til neste oppstart av programmet, som sletter den.
- **Enter** på et arkiv åpner det som en skrivebeskyttet mappe; **F5** kopierer filer ut av det.
- Tidspunkter i en zip lagres på sekundet og i UTC (slik Info-ZIP gjør), så de stemmer også i en annen
  tidssone. En zip fra et program som bare skriver den gamle DOS-tiden (uten tidssone, bare partalls
  sekunder), leses i denne datamaskinens tidssone.

## Søk og kontrollsummer

- **Ctrl+F7** (eller **Ctrl+F**) søker etter navn (maske, tekst eller regulært uttrykk) og etter innhold.
  På en server kjøres søket der med `find` og `grep` når det er mulig.
- Kontrollsummer (MD5, SHA-1, SHA-256, SHA-512, BLAKE3, CRC32) finnes i Fil-menyen og i
  hurtigmenyen; de kan lagres i formatet til `sha256sum -c`.

## Diskens helse (SMART)

- Merket i stiraden viser diskens tilstand: **OK**, **advarsel** (oransje) eller **kritisk** (rød).
  Klikk for en forklaring på vanlig språk og et råd.
- Detaljene viser modell og serienummer, type (HDD, SSD, NVMe), slitasje og anslått gjenværende
  levetid, temperatur, driftstid, antall oppstarter, uventede avslutninger, dårlige og ustabile
  sektorer, overføringsfeil (CRC; som regel en kabel eller kontakt) og skrevne data. Alle
  attributtene er under Avansert.
- Dataene kommer fra UDisks2 (uten administratorrettigheter), eller fra `smartctl` når det kjører uten
  dem. De leses i bakgrunnen, høyst én gang om dagen per disk (lagret i
  `~/.cache/rolidscp/smart.json`); **Last inn på nytt** leser disken nå.
- Lesing av tilstanden spør aldri om passord: hver forespørsel til UDisks2 sier at det ikke skal
  spørres, og uten rettigheten vises verdien rett og slett ikke. Mens en annen økt er på skjermen (for
  eksempel etter Ctrl+Alt+F8), leses ingenting; merket beholder den siste verdien, og disken leses igjen
  når du kommer tilbake.
- Advarsel: SSD-slitasje fra 60 %, dårlige, ustabile eller uleselige sektorer, en harddisk fra 45 °C
  eller en SSD fra 60 °C. Kritisk: slitasje fra 95 %, mer enn 50 dårlige sektorer eller et økende
  antall, en harddisk fra 55 °C eller en SSD fra 75 °C, en kritisk NVMe-advarsel eller lite reserve,
  en mislykket selvtest. Temperaturen kontrolleres hvert 5. minutt.
- Nettverksfilsystemer, virtuelle disker og USB-adaptere uten SMART har et grått merke; verktøytipset og
  detaljene sier hvorfor.
- Merket er et lite pulsikon: grått når tilstanden ikke er kjent, grønt når disken er i orden, oransje
  eller rødt med den alvorligste grunnen ved siden av (for eksempel «Slitasje 87 %», «Dårlige sektorer»
  eller «61 °C»). Hold musen over for å se alle grunnene. Linjen for ledig plass blir oransje og rød
  ved de samme grensene som den ledige plassen i stiraden.

## Innstillinger

- **Innstillinger → Innstillinger …** (**Ctrl+,**) åpner innstillingene i et eget vindu. Til venstre
  er et tre med deler: Utseende (språk og datoer, skrift, paneler, fargeskjema, farger etter filtype,
  miniatyrbilder), Filer (kopiering og flytting, arkiver, dra og slipp), Verktøy (fremviser, eksternt
  redigeringsprogram) og Servere og sikkerhet (servertilkoblinger, lagrede passord).
- Feltet øverst (**Ctrl+F**) finner en innstilling i alle delene på én gang, på engelsk eller på
  språket i vinduet, med eller uten aksenter; **Esc** tømmer feltet.
- **Lagre** lagrer og lukker vinduet, **Bruk** lagrer og lar det være åpent, **Avbryt** eller å lukke
  vinduet forkaster endringene. Lagringen endrer bare det du endret i vinduet: det som er endret i
  mellomtiden i menyene eller i et annet vindu av programmet, blir stående. Menyene beholder
  hurtigvalgene sine (hastighetsgrense, valg ved konflikt, automatisk oppdatering, eksternt
  redigeringsprogram); det er de samme innstillingene.
- Språket følger systemet som standard (`LC_ALL`, `LC_MESSAGES`, `LANG`). Det kan velges i
  Innstillinger og endres med en gang. Din egen oversettelse `~/.config/rolidscp/lang/<language>.po` brukes
  i stedet for den innebygde.

## Fargeskjemaer <!-- schemes -->

- **Vis → Fargeskjema** eller **Innstillinger → Fargeskjema** velger hvordan vinduet ser ut: **Etter
  systemet**, **Lyst**, **Mørkt** eller **FAR**. Valget gjelder med en gang og huskes.
- **Etter systemet** følger skrivebordets preferanse (lyst eller mørkt, gjennom skrivebordsportalen) og
  skifter med den mens programmet kjører. Uten preferanse eller uten portalen er skjemaet lyst. En ny
  installasjon starter med Etter systemet; innstillinger fra før 0.9.4 forblir Lyst.
- **FAR** har marineblå paneler (#000080) med cyan navn, gule merkede filer og en cyan markør (en merket
  fil under markøren får en mørk blågrønn markør med gult navn), grå dialoger, cyan menyer og en svart
  linje nederst. Mapper er hvite, programmer grønne, arkiver magenta, bilder og medier oransje. Fanene
  er marineblå med cyan tekst, den aktive cyan med svart tekst, og fargen til en fane vises bare som en
  smal stripe øverst på fanen; egne farger etter filtype brukes ikke.
- I **Mørkt** er fanelinjen over et panel mørk med et snev av fanefargen; den aktive fanen beholder
  fargen sin, de andre er mørkere, og det aktive panelet har en ramme i fanefargen.
- En produksjonsserver beholder den røde stripen i alle skjemaer; i FAR er også stilinjen rød.
- Fargene i hvert skjema er kontrollert for kontrast: tekst og tips i dialoger minst 7 : 1, navn og
  farget tekst 4,5 : 1, ikoner og linjer 3 : 1, merker 3 : 1 mot linjen de ligger på. Den røde stripen
  til en produksjonsserver er lysere i Mørkt (#FF5555), så den skiller seg ut på den mørke listen.

## Festlig utseende <!-- holiday -->

- Fra 20. desember til 6. januar (etter datoen på denne datamaskinen) har programikonet en gyllen
  Betlehemsstjerne med hale: på vinduet (tittellinje, oppgavelinje, Alt+Tab), på knappen RolidSCP nederst
  i stedet for ⓘ og i Om, som alltid viser ikonet. Datoen sjekkes en gang i minuttet, så stjernen kommer
  og går ved midnatt uten omstart.
- **Vis → Festlig utseende** eller **Innstillinger → Fargeskjema → Festlig utseende** slår det av og på;
  det er på som standard.
- Der skrivebordet bruker ikonet til det installerte programmet i stedet for vinduets ikon, endres det
  ikke: på Wayland, i programmenyen, på startere og dokker, på AppImage-filen og i Cinnamon og GNOME ofte
  også på oppgavelinjen og i Alt+Tab.

## Filer og logg

- Konfigurasjon: `~/.config/rolidscp/` (kan bare leses av deg).
- **Programmet startet to ganger:** de to vinduene samarbeider. Servere, innstillinger og lagrede
  passord som det ene vinduet lagrer, vises i det andre i løpet av noen sekunder, og når begge
  endrer dem, går ingenting tapt (der begge har endret det samme, gjelder den siste endringen).
  Hvert vindu lagrer sine egne faner; vinduet som lukkes sist, bestemmer hvilke faner som åpnes
  neste gang. Favorittmapper som legges til eller fjernes i det ene vinduet, forblir slik når det
  andre vinduet lagrer.
- **En skadet innstillingsfil** (redigert for hånd, avkortet) koster ikke alt i den: det som kan
  leses, brukes, resten nevnes i feillinjen, og filen slik den var, tas vare på ved siden av som
  `<navn>.damaged`. Å gå tilbake til en eldre versjon og tilbake igjen beholder innstillingene
  (testet tilbake til 0.8.13); fra 0.8.20 blir verdier som den eldre versjonen ikke kjenner, værende
  i filene.
- Logg: `~/.local/state/rolidscp/rolidscp.log` (Hjelp → Åpne logg (innloggingsdiagnostikk)). Den
  inneholder aldri passord. Den siste linjen sier hvorfor programmet ble avsluttet; kunne den ikke
  skrives (strømbrudd, et drept program), skriver neste start det.
- **Serveren svarer ikke, sjekk nettverket eller en brannmur**: navnet på serveren kunne ikke slås
  opp, eller serverens datamaskin svarte ikke på tilkoblingen i det hele tatt (ingenting kom tilbake,
  ikke engang en avvisning). Som regel er nettverket nede, adressen feil, eller en brannmur kaster
  tilkoblingen, også en på denne datamaskinen (for eksempel OpenSnitch). Hver tilkobling du starter,
  skrives i loggen med adressen den gikk til og trinnet den endte i (navneoppslag, TCP-tilkobling,
  proxy, nøkkelutveksling, pålogging).
- AppImage-filen kan oppdateres med AppImageUpdate (eller `appimageupdatetool
  RolidSCP-<versjon>-x86_64.AppImage`): den finner den nyeste utgivelsen på GitHub og laster ned
  bare delene som er endret. Den nye AppImage-filen lagres ved siden av den gamle under utgivelsens
  navn; den gamle blir værende.

## Kommandolinje

- `rolidscp --version` (eller `-V`) viser versjonen og commiten den er bygd fra, og avslutter.
- `rolidscp --help` (eller `-h`) viser valgene og avslutter.
- Ingen av dem åpner et vindu eller lager en fil (ingen logg, ingen innstillinger). Ethvert annet
  valg eller argument viser en feil og avslutter med kode 2 i stedet for å starte programmet.
