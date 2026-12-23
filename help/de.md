# RolidSCP-Hilfe

RolidSCP ist ein Zwei-Panel-Dateimanager für lokale Datenträger und SFTP-Server. Jedes Panel hat Tabs;
ein Tab ist ein Ort (ein lokaler Ordner oder ein Ordner auf einem Server) mit eigenem Namen und eigener
Farbe. Jede Funktion ist in den Menüs zu finden, die meisten auch in der Werkzeugleiste und in der
Funktionstastenleiste unten. Die Liste aller Tastenkürzel steht auf der zweiten Seite dieses Fensters.

**F10** öffnet die Menüleiste ohne Maus: **←** **→** wechseln zwischen den Menüs, **↑** **↓** durch die
Einträge, **→** in ein Untermenü, **Enter** wählt einen Eintrag, **Esc** schließt das Menü.

Mit einem Bildschirmleser (Orca) sagt die Liste den Eintrag unter dem Cursor an (Name, „Ordner“ oder
die Größe und ob er markiert ist), Schaltflächen und Dialoge ihre Namen.

## Panels und Tabs

- **Tab** wechselt zwischen linkem und rechtem Panel. Das aktive Panel hat einen kräftigeren Kopf.
- **Enter** oder ein Doppelklick öffnet einen Ordner, ein Archiv (als schreibgeschützten Ordner) oder
  eine Datei in ihrer Standardanwendung. Programme und Skripte werden nie ohne Nachfrage gestartet;
  Dateien auf einem Server werden nie ausgeführt. **Backspace** geht eine Ebene höher.
- **Ctrl+T** öffnet ein Menü für einen neuen Tab: Home-Ordner, Favoriten, gespeicherte Server und
  zuletzt besuchte Orte; Tippen filtert es. **Ctrl+W** schließt den Tab, **Ctrl+Tab** wechselt die Tabs.
  Ein Rechtsklick auf einen Tab bietet Duplizieren, Umbenennen, Farbe, Schließen und Andere Tabs
  schließen; ein Doppelklick benennt ihn um. Der Tooltip eines Tabs zeigt Server, Adresse und Pfad.
  **Ctrl+K** sucht einen Tab oder gespeicherten Server nach Namen.
- Kontextmenüs per Tastatur: **Shift+F10** oder die **Menü**-Taste öffnet das Menü des Eintrags unter
  dem Cursor (auf `..` oder in einem leeren Ordner das Menü des Ordners), **Ctrl+Shift+F10** oder
  **Ctrl+Menü** das Menü des aktiven Tabs. **↑ ↓** bewegen, **→** öffnet ein Untermenü (in Farbe
  ändern gehen **↓** oder **Tab** durch die Farben), **Enter** wählt, **Esc** schließt. Beides steht
  auch in der Menüleiste: **Datei → Kontextmenü des Eintrags…** und **Einstellungen → Tab-Menü…**.
- **Ctrl+D** fügt den Ordner zu den Favoriten hinzu oder entfernt ihn. Favoriten und zuletzt besuchte
  Ordner stehen im Menü der Schaltfläche ★ der Leiste (`*`, wenn die Leiste ausgeblendet ist); **Datei
  → Favoritenordner…** benennt und ordnet sie.
- Im Menü **Ctrl+T** (und hinter der Schaltfläche **+** bei den Tabs) sind die Favoriten immer zu sehen:
  **＋ Aktuellen Ordner hinzufügen** fügt den Ordner des aktiven Panels hinzu (auch auf einem Server), ✏
  benennt einen Favoriten um und 🗑 entfernt ihn (mit einem weiteren Klick bestätigen, **Esc** geht zurück).
- Einfach lostippen, um die Liste zu filtern; **Esc** löscht den Filter.
- **Ctrl+F1**, **Ctrl+F2** und **Ctrl+Shift+F1** wechseln zwischen Kurzansicht, Detailansicht und
  Miniaturen. **Alt+←** und **Alt+→** gehen im Ordnerverlauf zurück und vorwärts.
- Alle Dialoge funktionieren gleich: **Enter** drückt die hervorgehobene Schaltfläche, **Esc** oder ✕
  bricht ab, **Tab** wechselt zwischen den Feldern. Ein Dialog lässt sich an der Titelleiste
  verschieben; ⓘ zeigt weitere Hilfe.
- Tabs, Farben und Ordner werden laufend gespeichert und beim nächsten Start wiederhergestellt.
- Über jedem Panel liegt eine Leiste: eine Aufklappliste mit den Ordnern im Pfad ab der Wurzel
  (**Alt+↓**; Pfeiltasten, **Enter**, **Esc**), bei einem lokalen Panel auch mit den Laufwerken dieses
  Computers und ihrer Größe; dann Zurück, Vorwärts, Eine Ebene höher, Stammordner (**`Ctrl+\`**),
  Home-Ordner (**Ctrl+H**), Aktualisieren und die Favoriten (★). In einem Archiv beginnt die Liste mit
  dem Ordner, in dem das Archiv liegt; in Suchergebnissen ist sie nicht verfügbar. **Ansicht → Leiste
  über den Feldern** blendet die Leiste aus; die Schaltflächen `/ .. ~ *` kehren dann in die Pfadzeile
  zurück.
- Jeder Teil des Pfads ist eine Schaltfläche: Ein Klick öffnet diesen Ordner (auch auf einem Server
  und in einem Archiv; ein Klick auf den Ordner, in dem Sie sind, aktualisiert ihn), die mittlere
  Maustaste öffnet ihn in einem neuen Tab neben dem aktuellen, und der Teil unter der Maus wird
  hervorgehoben. Ein Pfad, der zu lang für die Zeile ist, wird von links mit „…“ gekürzt (ein Klick
  darauf öffnet die Liste des Pfads); der letzte Teil bleibt immer ganz sichtbar. Um einen Pfad
  einzugeben, doppelklicken Sie auf den leeren Teil der Zeile, klicken auf den Stift an ihrem Ende
  oder drücken **Ctrl+G**.
- Rechts zeigt die Pfadzeile den freien Platz der Platte (ein schmaler Balken und „Frei: X von Y“),
  ihr Dateisystem (ext4, btrfs, nfs4, fuse.sshfs…) und bei Platten dieses Computers ein Abzeichen
  mit ihrem Zustand; in einem schmalen Panel entfallen zuerst „Frei:“, dann die Größe der Platte und
  dann das Dateisystem. In einem Archiv zeigt sie die Platte, auf der das Archiv liegt. Ein Klick
  öffnet die Details.
- Der freie Speicher ist der Platz, der Ihnen zur Verfügung steht, dieselbe Zahl wie bei `df`
  („Avail“). Mit der Maus darüber sehen Sie die Größe des Datenträgers, die Belegung in Prozent wie
  bei `df` und, wenn es welchen gibt, den für das System reservierten Platz, den nur der
  Administrator nutzen kann. Unter 10 % des Datenträgers oder 25 GB (je nachdem, was kleiner ist)
  steht der Text auf einem bernsteinfarbenen Abzeichen, unter 5 % oder 10 GB und immer bei 0 auf einem
  roten. Wo sich diese Farbe nicht von der Pfadzeile abheben würde, ist das Abzeichen umgekehrt: dunkel
  mit bernsteinfarbenem Text oder weiß mit rotem Text.
  Die Zahl bleibt von selbst aktuell: bei Platten dieses Computers alle 3 s (alle 10 s, wenn das
  Fenster nicht den Fokus hat), bei Servern und Netzlaufwerken alle 30 s und sofort, wenn eine
  Übertragung oder eine andere Aktion des Programms endet.
- Ein Rechtsklick auf die leere Fläche der Liste (oder auf `..`) bietet **Neue Datei…**, **Neuer
  Ordner**, **Aktualisieren**, **Ordner zu Favoriten hinzufügen**, **Terminal hier öffnen** und
  **Laufwerkseigenschaften…** (freier Platz, Dateisystem und Zustand der Platte).
- In der ausführlichen Liste trennen dünne Linien die Spalten. Ziehen Sie eine Linie zwischen den
  Spaltentiteln, um die Breite der Spalte rechts davon zu ändern; ein Doppelklick passt die Spalte an
  ihren Inhalt an. Name nimmt den Rest des Panels ein und wächst mit einem breiteren Fenster; in einem
  schmalen Panel werden Rechte und dann Geändert ausgeblendet. Die Breiten werden für das linke und das
  rechte Panel getrennt gespeichert (auch nach einem Neustart); **Ansicht → Spaltenbreiten
  zurücksetzen** stellt die Vorgaben wieder her. Ein Name oder eine Endung, die nicht passt, endet mit
  „…“; mit der Maus darüber sehen Sie sie vollständig.
- Die Listen halten sich selbst aktuell. Ein Ordner auf diesem Computer zeigt Änderungen anderer
  Programme nach einem Augenblick. Ein Ordner auf einem Server (oder auf einem Netzlaufwerk) wird
  aktualisiert, wenn Sie zu ihm zurückkehren – ein anderer Tab, das andere Panel oder zurück ins Fenster
  –, sofern die Liste älter als 5 Sekunden ist, und solange das Fenster aktiv ist, auch alle 30 Sekunden
  (**Ansicht → Automatisch aktualisieren**: aus, 10 s, 30 s, 1 min oder 5 min; ein Ordner mit mehr als
  20 000 Einträgen höchstens alle 5 Minuten). Cursor, Markierungen, Bildlaufposition, Sortierung und
  berechnete Ordnergrößen bleiben erhalten. Während Sie in der Liste umbenennen, ziehen oder ein Dialog
  offen ist, wird nichts aktualisiert, und eine verlorene Verbindung wird nicht versucht. Nach Ihren
  eigenen Vorgängen werden alle Tabs mit diesem Ordner aktualisiert; **Ctrl+R** aktualisiert sofort.

## Dateien auswählen

- **Insert**, **Space** oder **Ctrl+Klick** wählt ein Element aus; **Ctrl+A** wählt alle oder keine aus.
- **Shift+Klick** wählt die Elemente vom zuletzt angeklickten oder ausgewählten bis zum angeklickten
  aus. **Shift** mit **↑ ↓ PgUp PgDn Home End** wählt von dort bis zum Cursor aus, während er sich
  bewegt; zurück wird nur abgewählt, was dieser Bereich ausgewählt hat. **Werkzeuge → Bis zum Anfang
  auswählen / Bis zum Ende auswählen** tut dasselbe wie **Shift+Home** und **Shift+End**. Ein Klick
  ohne Taste bewegt den Cursor und behält die Auswahl. Der Anfang des Bereichs wird nach einer
  Aktualisierung, einer Sortierung oder dem Schnellfilter über seinen Namen wiedergefunden; `..` wird
  nie ausgewählt. Ziehen kopiert weiterhin, und **Shift** beim Loslassen der Dateien verschiebt sie
  (Shift+Klick allein verschiebt nie etwas).
- **Num+** wählt eine Gruppe per Maske wie `*.jpg;*.png` aus, **Alt+−** wählt eine ab, **Alt+I**
  kehrt die Auswahl um.
- Die Maskendialoge von **Num+** und **Alt+−** merken sich die letzte Maske und ob
  **Ordner einbeziehen** an ist, jeder für sich und auch nach einem Neustart. Auf einem als
  Produktion markierten Server ist **Ordner einbeziehen** beim Öffnen des Dialogs immer aus, und die
  Wahl dort wird nicht gemerkt.
- Die Zeile unter der Liste zeigt, wie viele Elemente ausgewählt sind und wie groß sie sind.
- **Alt+Space** (oder **Shift+Space**) berechnet die Größe des Ordners unter dem Cursor oder der
  ausgewählten Ordner, **Alt+Shift+Enter** die aller Ordner im Panel.

## Kopieren, Verschieben, Umbenennen

- **F5** kopiert die ausgewählten Elemente (oder das Element unter dem Cursor) in den Ordner des
  anderen Panels, **F6** verschiebt sie. Beides funktioniert zwischen Datenträgern und Servern, auch
  zwischen zwei Servern.
- Der Zielordner beim Kopieren und Verschieben kann bearbeitet, aus den letzten Zielen gewählt oder mit
  **Durchsuchen…** ausgesucht werden (auf der Festplatte und auf dem Server).
- Dateien lassen sich mit der Maus in das andere Panel, auf einen Ordner, auf `..` oder auf einen Tab
  ziehen (über einem Tab halten wechselt zu ihm). Ziehen kopiert, mit **Shift** wird verschoben, **Esc**
  bricht das Ziehen ab. Der Dialog Kopieren oder Verschieben fragt immer zuerst.
- Existiert eine Datei im Ziel bereits, stehen zur Wahl: überspringen, nur ältere Dateien
  überschreiben, überschreiben oder eine unterbrochene Übertragung fortsetzen. Die Standardwahl lässt
  sich im Menü Einstellungen festlegen.
- Dateien werden unter einem temporären Namen geschrieben und erst nach Abschluss umbenannt, sodass
  eine abgebrochene Übertragung nie eine halb geschriebene Datei unter dem echten Namen hinterlässt.
- Fortgesetzt wird nur eine Teildatei (`.filepart`) derselben Quelldatei: Ihr Pfad, ihre Größe und
  Änderungszeit werden daneben gespeichert. Eine Teildatei einer anderen oder unbekannten Quelle
  bleibt unangetastet und wird gemeldet; wählen Sie **Überschreiben**, um neu zu beginnen.
- Liegt im Ziel die Teildatei einer Datei, die Sie kopieren oder verschieben, sagt der Dialog das und
  wählt **Fortsetzen** vor, wo sonst **Überschreiben** vorgewählt wäre oder wo die Datei selbst noch
  nicht im Ziel ist. Ihre eigene Wahl wird nie geändert.
- Eine Datei auf einer lokalen Festplatte gilt auch dann als geändert, wenn Größe und Änderungszeit
  gleich sind: Das Programm betrachtet auch ihre Nummer auf dem Datenträger (Inode) und die Zeit der
  letzten Statusänderung, beide Zeiten in Nanosekunden. Dann wird sie nicht fortgesetzt, und ein
  Verschieben löscht sie nicht. Server nennen nur die Größe und ganze Sekunden.
- **Warum eine Datei manchmal noch einmal von vorn gesendet wird:** nach einem Ausfall wird eine
  unterbrochene Datei aus ihrer Teildatei fortgesetzt. Vorher beendet die neue Verbindung die Sitzung
  der alten Verbindung auf dem Server, damit nichts, was die alte Verbindung gesendet hat, dort
  verspätet ankommen kann. Geht das nicht (ein Server ohne Shell, zum Beispiel ein reines SFTP-Konto)
  und läuft die Verbindung über einen Proxy oder einen Proxy-Befehl, ist das Fortsetzen nicht sicher:
  der Proxy kann die letzten Anfragen der alten Verbindung noch zustellen. Die Datei wird dann noch
  einmal von vorn unter einem eigenen Teildateinamen gesendet (`name.r….filepart`); die Warteschlange
  und das Protokoll sagen es. So übrig gebliebene Teildateien werden am Ende der Übertragung und bei
  der nächsten Verbindung gelöscht, aber nur die, die das Programm vermerkt hat und die noch so
  aussehen wie vermerkt. Eine verspätete Anfrage kann danach noch eine leere Teildatei hinterlassen;
  sie wird nie fortgesetzt. Auf solchen Servern sind auch Löschen, Umbenennen und Anlegen von Ordnern
  direkt nach einem Ausfall über einen Proxy nicht gegen verspätete Anfragen geschützt.
- Wenn der Zieldatenträger voll wird oder das Speicherkontingent aufgebraucht ist, hält die
  Übertragung an und sagt das; eine ältere Datei gleichen Namens bleibt unverändert, und der
  geschriebene Teil bleibt erhalten. Schaffen Sie Platz und drücken Sie in der
  Übertragungswarteschlange **Erneut versuchen**: Die Übertragung setzt dort fort, wo sie aufgehört
  hat. Ein Server meldet oft nur „Failure“; das Programm prüft dann den freien Platz auf dem Server.
- Vor dem Kopieren oder Verschieben auf einen anderen Datenträger oder Server zählt das Programm die
  Größe der Dateien (höchstens 3 s) und prüft den verfügbaren Platz am Ziel. Passen sie nicht, nennt
  es den benötigten und den verfügbaren Platz und fragt: **Abbrechen** ist vorgewählt, Enter bricht
  ab; **Trotzdem kopieren** (**Trotzdem verschieben**) startet die Übertragung, etwa wenn sie
  Dateien überschreibt und daher weniger braucht. Ein Verschieben auf demselben Datenträger ist nur
  ein Umbenennen und wird nicht geprüft.
- Verschieben zwischen Datenträgern oder Servern löscht eine Quelldatei nur, wenn sie sich während
  der Übertragung nicht geändert hat (Größe und Änderungszeit) und die Kopie dieselbe Größe hat. Mit
  **Vor dem Löschen der Quelle per Prüfsumme prüfen** (standardmäßig an, auch zwischen
  lokalen Laufwerken) wird die Kopie zuvor auf das Laufwerk geschrieben, von dort zurückgelesen und
  verglichen; ein Unterschied wird gemeldet und die Quelle bleibt. Die Übertragungsliste nennt diese
  Schritte (**Kopie wird auf das Laufwerk geschrieben**, **Prüfung vor dem Löschen des Originals**,
  **Original wird gelöscht**), und die Restzeit rechnet sie mit. Währenddessen ist die Datei an
  beiden Orten. **Abbrechen** vor Beginn des Löschens behält alle Originale; die fertigen Kopien
  bleiben ebenfalls im Ziel. Um ein solches Verschieben abzuschließen, verschieben Sie dieselben
  Einträge erneut mit **Unterbrochene Übertragung fortsetzen**: Nichts wird erneut kopiert, die
  Kopien werden nur geprüft.
- **F2** oder **Shift+F6** benennt direkt in der Liste um: Der Name ohne Erweiterung ist markiert,
  **Enter** bestätigt, **Esc** bricht ab.
- **F7** erstellt einen Ordner. **F8** verschiebt Dateien auf den Laufwerken dieses Computers in den
  Papierkorb der Arbeitsumgebung (mit Bestätigung): Dateimanager zeigen ihn und können die Dateien
  wiederherstellen; eine Datei auf einem anderen Laufwerk kommt in dessen eigenen Papierkorb, und wo
  es keinen gibt (ein schreibgeschütztes Laufwerk), wird nichts gelöscht und das Programm sagt es.
  **Shift+F8** löscht endgültig; Dateien auf einem Server werden immer endgültig gelöscht (die Frage
  sagt AUF DEM SERVER). Der Papierkorb lässt sich unter **Einstellungen → Kopieren und Verschieben** abschalten. Das
  Löschen läuft in der Übertragungswarteschlange mit der Zahl der gelöschten Einträge; **Abbrechen**
  hält es an (was bis dahin gelöscht ist, bleibt gelöscht).
- Pipes (FIFO), Sockets, Geräte und symbolische Links, die ins Leere führen (Ziel fehlt oder
  Schleife), werden nicht kopiert: Sie werden übersprungen und im Bericht am Ende aufgeführt, der
  Rest der Kopie läuft weiter.
- Ungewöhnliche Namen werden exakt kopiert: Zeilenumbrüche, ein Backslash, Namen mit 255 Bytes und
  auf den Laufwerken dieses Computers auch Namen, die kein gültiges UTF-8 sind. Die Liste zeigt sie
  in einer Zeile: Steuerzeichen als `\n` oder `\t`, jedes ungültige Byte als `\xFF`. Ein Name, der
  kein gültiges UTF-8 ist, kann nicht auf einen Server übertragen werden (SFTP nimmt Namen als
  Text); das wird gemeldet.
- Die Übertragungswarteschlange führt bis zu drei Übertragungen gleichzeitig aus. Das
  Geschwindigkeitslimit befindet sich im Kopierdialog. Die Geschwindigkeit einer Übertragung erscheint
  2 s, nachdem sich die ersten Bytes bewegen; die Restzeit, sobald die Geschwindigkeit stabil ist
  (nach 10 bis 30 s).
- **Was eine Kopie behält** außer dem Inhalt: die Rechte (Lesen, Schreiben, Ausführen; setuid, setgid
  und sticky werden weggelassen) und die Änderungszeit. Nicht behalten werden Besitzer und Gruppe (die
  Kopie gehört dem Benutzer, der sie schreibt), ACLs, erweiterte Attribute (auch SELinux-Labels und
  Datei-Capabilities) und harte Links (aus jedem Link wird eine eigene Datei). SFTP kann ACLs und
  erweiterte Attribute gar nicht übertragen. Eine überschriebene Datei wird durch eine neue ersetzt,
  daher sind auch ihre eigenen ACLs und Attribute weg; die neue Datei bekommt, was der Ordner neuen
  Dateien gibt (zum Beispiel eine Standard-ACL).
- **Zeiten** werden in der Zeitzone dieses Computers angezeigt, auch die Zeiten von Dateien auf einem
  Server, egal welche Zeitzone der Server hat. **Nur ältere überschreiben** vergleicht die Zeiten auf
  die Sekunde und unabhängig von Zeitzonen. Eine Kopie behält die Zeit ihrer Quelle, daher spielt eine
  falsch gehende Uhr des Servers bei kopierten Dateien keine Rolle; bei auf dem Server geänderten
  Dateien schon, denn sie bekommen die Zeit des Servers: geht seine Uhr eine Stunde vor, wirkt eine
  dort geänderte Datei eine Stunde neuer.
- **Ziehen in andere Anwendungen** (X11): Ziehen Sie Dateien oder Ordner aus dem Fenster, etwa auf einen
  Dateimanager oder einen Editor. Lokale Dateien werden kopiert, mit **Shift** verschoben. Dateien von
  einem Server oder aus einem Archiv werden nur kopiert: Eine Anwendung, die direktes Speichern (XDS)
  unterstützt, bekommt sie über die Übertragungswarteschlange in ihren Ordner heruntergeladen; sonst
  werden sie zuerst in einen privaten temporären Ordner geladen (ab 1 GiB mit Rückfrage), der gelöscht
  wird, sobald ihn nichts mehr nutzt, und beim Beenden. Manche Anwendungen warten nur etwa 30 Sekunden
  auf die Dateien, große Downloads kommen auf diesem Weg daher eventuell nicht an. Zurück über dem
  Fenster geht das Ziehen darin weiter; **Esc** bricht es ab. Unter Wayland siehe **Ziehen und Ablegen unter Wayland** weiter unten.

## Ziehen und Ablegen unter Wayland <!-- wayland -->

- Unter Wayland lassen sich Dateien noch nicht in andere Programme ziehen oder aus ihnen holen (einen
  Dateimanager, ein E-Mail-Programm, einen Chat), in keine Richtung. Die Fensterbibliothek, auf der das
  Programm aufbaut, kann unter Wayland kein Ziehen und Ablegen; ihre nächste Version kann es, und das
  Programm nutzt sie, sobald sie fertig ist. Ziehen zwischen den Panels und Tabs funktioniert.
- **Abhilfe:** das Fenster über XWayland als X11-Fenster zeigen. Dann funktioniert das Ziehen überall,
  wo die Arbeitsumgebung es zwischen X11- und Wayland-Programmen weitergibt. GNOME tut das in beide
  Richtungen (getestet); in einem Test mit KDE Plasma (KWin 6.3) ließen sich Dateien in das Programm
  ziehen, aber nicht heraus, genau wie bei anderen X11-Programmen.
- Schalten Sie **Einstellungen → Ziehen und Ablegen → Unter Wayland X11 verwenden (XWayland)** ein und
  starten Sie das Programm neu. Standardmäßig ist es aus. Oder starten Sie es einmal so im Terminal:
  `WAYLAND_DISPLAY= rolidscp` (deb und rpm) oder `WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage` mit
  dem Namen Ihres AppImage.
- **Was Sie verlieren:** Text ist bei gebrochener Skalierung (zum Beispiel 125 % oder 150 %) weniger
  scharf: XWayland zeichnet das Fenster im Maßstab 1, und die Arbeitsumgebung streckt es; bei 100 % und
  200 % bleibt er scharf. Bei Monitoren mit unterschiedlicher Skalierung hat das Fenster einen Maßstab
  für alle. **Andere X11-Programme können mitlesen, was Sie in das Fenster tippen, auch das
  Master-Passwort**; ein Wayland-Fenster hält Programme voneinander getrennt. Zwischenablage und
  Eingabemethoden laufen über XWayland.
- Wenn Sie unter Wayland zum ersten Mal Dateien aus dem Fenster ziehen, sagt die Zeile unten im
  Fenster, dass es nicht geht; **Was tun…** öffnet diesen Teil der Hilfe. Auch **Hilfe → Ziehen und
  Ablegen unter Wayland…** zeigt ihn, zusammen damit, worauf das Fenster gerade läuft.

## Server

- **Ctrl+O** öffnet die Serververwaltung. Den Server als `host` oder `user@host:port` eingeben, mit
  Namen und Tabfarbe speichern (**Server speichern**) und mit **Enter** verbinden.
- **Duplizieren…** unter der Liste der gespeicherten Server legt eine Kopie mit allen Einstellungen
  unter neuem Namen an („Web (Kopie)“). Hat der Server ein gespeichertes Passwort, lässt sich wählen,
  ob es mitkopiert wird (dafür ist das Master-Passwort nötig); standardmäßig nicht. Nicht gespeicherte
  Änderungen im Formular werden nicht kopiert.
- Einen Server als **Produktionsserver** kennzeichnen: Seine Tabs erhalten einen roten Kopf, und
  gefährliche Aktionen fragen noch einmal nach (Löschen lässt sich nicht mit Enter bestätigen).
- Auf einem Produktionsserver lassen sich auch Kopieren, Hochladen, Verschieben und das Anlegen
  eines Ordners nicht mit Enter bestätigen, und Kopieren beginnt nie mit Überschreiben (vorgewählt
  ist Vorhandene überspringen).
- **Verbinden über** einen anderen gespeicherten Server (ein Sprungserver, ProxyJump in OpenSSH):
  Das Programm verbindet sich zuerst mit diesem Server, mit dessen eigenem Schlüssel oder
  gespeichertem Passwort, und von dort mit dem Zielserver. Die Adresse des Zielservers ist dann die,
  die der Sprungserver sieht, zum Beispiel eine Adresse in seinem lokalen Netz. Die Schlüssel beider
  Server werden geprüft, und eine Frage zu einem unbekannten Schlüssel sagt, zu welchem der beiden er
  gehört. Ein Sprungserver kann selbst einen Sprungserver haben (höchstens vier hintereinander). Nach
  einem Ausfall wird die Verbindung auf demselben Weg wiederhergestellt, und das Terminal
  (**Ctrl+P**) geht denselben Weg. Ein gespeicherter Server, über den andere gehen, lässt sich erst
  löschen, wenn diese einen anderen Weg haben.
- **Hosts aus `~/.ssh/config`** (Einstellungen → Hosts aus ~/.ssh/config…, oder die Gruppe unter
  den gespeicherten Servern in der Serververwaltung): die `Host`-Einträge Ihrer `~/.ssh/config` ohne
  Platzhalter, nur lesend. Die Datei wird beim Öffnen der Verwaltung und bei jeder Verbindung neu
  gelesen und nie geändert. Übernommen werden `HostName`, `Port`, `User`, `IdentityFile`,
  `IdentitiesOnly`, `ProxyJump`, `ProxyCommand` (siehe unten), `HostKeyAlias`, `ConnectTimeout`, `UserKnownHostsFile` und
  `GlobalKnownHostsFile` (nur gelesen), mit `Host`, `Match` (`host`, `originalhost`, `user`,
  `localuser`, `all`) und `Include`, wie in OpenSSH. Ein `Match exec`-Block wird übersprungen (er
  würde einen Befehl ausführen), und Einstellungen, die die Prüfung der Serverschlüssel schwächen
  würden (`StrictHostKeyChecking no`, `UserKnownHostsFile /dev/null`, mit `+` hinzugefügte alte
  Algorithmen), werden ignoriert: der Host zeigt ⚠ und was weggelassen wurde. Andere Schlüsselwörter
  kommen nur ins Protokoll. **Als Server speichern** macht aus dem Host (und seinen Sprungservern)
  einen gewöhnlichen gespeicherten Server; die Datei ändert ihn danach nicht mehr. Gespeicherte
  Server übernehmen nie etwas aus der Datei.
- **Proxy-Befehl** (ProxyCommand in OpenSSH): Ein gespeicherter Server kann statt direkt über einen
  Befehl erreicht werden, zum Beispiel `nc -X connect -x proxy:3128 %h %p`. Er wird mit `sh -c`
  auf diesem Computer ausgeführt (`%h`, `%p`, `%r` sind Adresse, Port und Benutzer, `%%` ein
  Prozentzeichen), seine Fehlerausgabe kommt ins Protokoll und erklärt eine fehlgeschlagene
  Verbindung, und er wird beendet, wenn die Verbindung endet. Ein Befehl, den Sie in der
  Serververwaltung eingeben, läuft ohne Rückfrage. Ein `ProxyCommand` aus `~/.ssh/config` wird
  vollständig ausgefüllt angezeigt und läuft erst nach Ihrer Bestätigung; genau dieser Text wird
  gemerkt, und ändert ihn die Datei, werden Sie erneut gefragt (eine Wiederverbindung führt einen
  geänderten Befehl nie von selbst aus). Ein Proxy-Befehl und **Verbinden über** schließen sich aus,
  wie in OpenSSH.
- **Mehrere Wege zu einem Server** (Menü Einstellungen → Wege zu diesem Server…, oder **Weitere
  Wege** in der Serververwaltung): Ein gespeicherter Server kann auf mehr als einem Weg erreicht
  werden, etwa über seine Adresse im lokalen Netz und von außen über einen Sprungserver oder einen
  Proxy. Jeder Weg hat eigene Adresse und eigenen Port und höchstens eines von Sprungserver, Proxy
  und Proxy-Befehl; Benutzer, Schlüssel und Passwort gehören zum Server. Die Wege werden der Reihe
  nach versucht, zuerst die Adresse oben; jeder Weg außer dem letzten hat 3 Sekunden, und nur ein Weg,
  der sich nicht verbinden lässt, führt zum nächsten. Der Serverschlüssel wird auf jedem Weg unter dem
  Namen des ersten Wegs geprüft: Ein anderer Schlüssel auf irgendeinem Weg lehnt die Verbindung ab,
  und kein weiterer Weg wird versucht. Der benutzte Weg steht in der Leiste über dem Panel und im
  Tooltip des Tabs; nach einem Ausfall beginnt die Verbindung wieder beim ersten Weg. Hosts aus
  `~/.ssh/config` haben den einen Weg, den die Datei angibt.
- Das Terminal (Ctrl+P) eines Servers mit mehreren Wegen nimmt den Weg der Verbindung des Panels;
  ohne Verbindung nimmt es den ersten Weg, der auf eine kurze Prüfung antwortet (3 Sekunden für jeden
  außer dem letzten), und ssh prüft den Schlüssel ebenfalls unter dem Namen des ersten Wegs.
- **Proxy** (SOCKS5 oder HTTP CONNECT): In der Serververwaltung kann ein gespeicherter Server über
  einen Proxy gehen: „der Standard aus den Einstellungen“, „kein Proxy“ oder ein eigener (Adresse,
  Port, optional Benutzer und Passwort). Den Standard-Proxy legen Sie unter Einstellungen →
  **Standard-Proxy…** (der Abschnitt Standard-Proxy des Einstellungsfensters, gespeichert mit dessen Speichern, das Passwort nur in den gespeicherten Passwörtern) fest; Schnellverbindungen verwenden ihn auch. Der Proxy löst den Namen des
  Servers auf, daher funktionieren auch Namen, die nur sein Netz kennt. Nur die erste Verbindung,
  die diesen Rechner verlässt, geht über ihn: der Server selbst oder der erste Sprungserver. Die
  Umgebungsvariablen `ALL_PROXY` und `https_proxy` werden nicht verwendet. Das Proxy-Passwort liegt
  nur bei den gespeicherten Passwörtern (hinter dem Master-Passwort); ein HTTP-Proxy erhält es
  unverschlüsselt, daher wird ein Passwort für einen HTTP-Proxy erst nach Bestätigung einer Warnung
  gespeichert. Das Terminal (Strg+P) geht denselben Weg: ssh erhält dieses Programm als
  `ProxyCommand`, und das gespeicherte Proxy-Passwort wird ihm wie ein ssh-Passwort übergeben, nie
  auf einer Befehlszeile. Ein Proxy lässt sich nicht mit einem Proxy-Befehl kombinieren; Hosts aus
  `~/.ssh/config` nehmen ihren Weg aus der Datei.
- Der Serverschlüssel wird mit zwei Listen abgeglichen: der eigenen Liste bekannter Server des
  Programms (`~/.config/rolidscp/known_hosts`) und `~/.ssh/known_hosts`, die das Programm nur liest
  und nie ändert. Ein neuer Schlüssel kommt erst in die eigene Liste, nachdem sein Fingerabdruck
  bestätigt wurde; ein geänderter Schlüssel wird abgelehnt, ebenso ein mit `@revoked` markierter.
  Sind sich beide Listen bei einem Server uneinig (eine hat den Schlüssel, den der Server schickt,
  die andere einen anderen), verbindet das Programm nicht und nennt beide Zeilen: Fragen Sie den
  Administrator des Servers, welcher Schlüssel richtig ist, und löschen Sie die falsche Zeile. Die
  systemweite Liste `/etc/ssh/ssh_known_hosts`, die der Administrator pflegt, wird als dritte Liste
  gelesen (auch vom Terminal) und nie geändert; lässt sie sich nicht lesen, wird sie übersprungen.
- Die Anmeldung versucht ssh-agent, dann die eigenen Schlüssel, dann das Passwort. Gespeicherte
  Passwörter werden verschlüsselt aufbewahrt, geschützt durch ein Master-Passwort.
- Gespeicherte Passwörter werden eine einstellbare Zeit nach ihrer letzten Verwendung wieder gesperrt
  (Einstellungen → Master-Passwort (gespeicherte Passwörter) → Automatisch sperren, standardmäßig 60
  Sekunden); die Statusleiste zeigt die verbleibende Zeit. Beim Sperren werden auch die für die
  Wiederverbindung gehaltenen Passwörter vergessen.
- Bricht die Verbindung ab, verbindet sich RolidSCP von selbst neu, und unterbrochene Übertragungen
  laufen weiter. Eine Übertragung läuft weiter, solange sie zwischen den Abbrüchen vorankommt; nach
  fünf Abbrüchen in Folge ohne Fortschritt hält sie an, und Sie können sie in der Warteschlange
  erneut starten.
- Gleich nach dem Verbinden ermittelt das Programm, welcher Prozess des Servers die Verbindung
  bedient (ein kurzer Befehl, nur wo der Server eine Shell hat). Nach einem Ausfall beendet die neue
  Verbindung diesen Prozess und seine Kinder auf dem Server, bevor wieder etwas geschrieben wird, so
  dass Anfragen der alten Verbindung, die noch unterwegs sind, vom Server abgewiesen werden. Nur dieser
  Prozess wird beendet, geprüft anhand seiner Nummer und Startzeit; ist das Programm nicht sicher,
  beendet es nichts. Das Protokoll sagt, was beendet wurde oder warum nicht.
- Kommt 15 Sekunden lang nichts vom Server, während das Programm auf ihn wartet, gilt die Verbindung
  als tot und wird sofort neu aufgebaut (eine kurze Prüfung nach 5 Sekunden unterscheidet einen
  langsamen Server von einer toten Leitung). In den ersten drei Minuten nach einem Ausfall wird es
  alle paar Sekunden versucht, dann alle 10 Sekunden, nach zehn Minuten alle 30 Sekunden. Ein
  Hochladen setzt beim letzten Teil fort, den der Server bestätigt hat.
- Auch eine Verbindung, auf die nichts wartet (ein ruhendes Fenster), wird geprüft: Antwortet der
  Server 15 Sekunden lang nicht, gilt sie als verloren und wird neu aufgebaut. Nach einer Änderung des
  Netzwerks (anderes WLAN, Kabel ein- oder ausgesteckt, VPN) und wenn der Rechner aus dem
  Ruhezustand erwacht, werden alle Server sofort gefragt; eine Verbindung, die nicht innerhalb von
  5 Sekunden antwortet, wird neu aufgebaut.
- Das gilt auch, wenn das Netzwerkkabel für Minuten gezogen ist oder der Server in den Ruhezustand
  geht: Das Programm versucht es weiter, und die Übertragung geht weiter, sobald der Server wieder
  erreichbar ist.
- Auf einem Server ohne Shell oder ohne manche Werkzeuge (`du`, `find`, `df`, `sha256sum`, etwa
  BusyBox oder ein reines SFTP-Konto) geschieht alles nur über SFTP: Ordnergrößen und Suche durch
  Durchlaufen der Ordner, Prüfsummen durch Lesen der Dateien.
- Ein fehlerhafter oder bösartiger Server kann das Programm nicht dazu bringen, außerhalb des
  Zielordners zu schreiben: Namen mit `/`, `..` oder leere Namen werden abgelehnt, Steuerzeichen in
  Namen werden als `\xNN` angezeigt. Eine Ordnerauflistung mit mehr als 5 Millionen Einträgen wird
  angehalten, und eine Datei, die der Server weit über ihre Größe hinaus sendet, wird nicht
  übernommen.
- **Ctrl+P** öffnet das Systemterminal (`$TERMINAL` oder `x-terminal-emulator`) im Ordner des Felds.
  Auf einem Server startet es `ssh` in diesen Ordner, mit derselben Prüfung des Serverschlüssels wie
  RolidSCP (ein unbekannter oder geänderter Schlüssel beendet die Verbindung). Ein gespeichertes
  Passwort übergibt ein einmaliger Helfer (`SSH_ASKPASS`), der nur die Passwortfrage dieses Servers
  beantwortet, und zwar einmal; sind die Passwörter gesperrt, wird zuerst das Hauptpasswort
  abgefragt, sonst fragt ssh selbst. Bei Produktionsservern wird vorher nachgefragt. Das Passwort
  gelangt nie in eine Befehlszeile, eine Datei oder das Protokoll.
- Das Terminal geht denselben Weg wie das Panel. Für einen gespeicherten Server liest `ssh`
  `~/.ssh/config` nicht (`-F /dev/null`) und bekommt alle Einstellungen vom Programm: Adresse, Port,
  Benutzer, Schlüssel, Sprungserver. Für einen Host aus `~/.ssh/config` startet es `ssh` mit dem
  Namen dieses Hosts und der Datei, aber die Schlüsselprüfung des Programms steht zuerst in der
  Befehlszeile und gilt, auch für die Sprungserver.
- Nach dem Verbinden fragt das Programm den Server nach seiner Zeit (`date -u +%s`, nur wenn der
  Server eine Shell hat, höchstens 5 Sekunden). Weicht die Uhr des Servers um mehr als eine Minute ab,
  meldet das die Zeile unten einmal, der Tooltip des Tabs zeigt es, und die Dialoge zum Kopieren und
  Verschieben warnen unter „Nur ältere überschreiben“: Auf diesem Server geänderte Dateien haben
  ebenso verschobene Zeiten. Die Warnung lässt sich unter **Einstellungen → Serververbindungen**
  abschalten.
- **Ctrl+L** schaltet das aktive Panel zurück auf den lokalen Datenträger.

## Dateien anzeigen (F3)

- **F3** öffnet die Datei im Betrachter, einem eigenen Fenster (mehrere können gleichzeitig offen
  sein). Er steht auch im Kontextmenü, im Menü Datei und in der Tastenleiste. Der Betrachter führt
  nie etwas aus und lädt nichts von außen: HTML, XML und SVG werden als Text gezeigt.
- Dateien jeder Größe öffnen sich sofort: Gelesen wird nur der Teil auf dem Bildschirm. Eine Datei
  auf einem Server wird nicht ganz heruntergeladen, eine Datei in einem Archiv wird zuerst in eine
  temporäre Datei entpackt. Zeilennummern mit **~** sind geschätzt, bis die Zeilen gezählt sind.
- **1**, **2** und **3** wechseln zwischen Text, Hexadezimal und Bild; Binärdateien werden von selbst
  hexadezimal gezeigt.
- **W** bricht Zeilen um, **N** zeigt Zeilennummern, **Ctrl+G** springt zu einer Zeile, einem
  Prozentsatz oder einer Position, **Ctrl+Home** und **Ctrl+End** an den Anfang und das Ende. Die
  Menüs Kodierung und Hervorhebung ändern die Kodierung und die Sprache der Syntaxhervorhebung (bei
  Dateien über 20 MB aus, siehe **Einstellungen → Einstellungen… → Betrachter (F3)**).
- **F** folgt dem Ende einer wachsenden Datei, auch auf einem Server; Zurückscrollen hält das an.
  Ändert sich die Datei, bietet eine Leiste das Neuladen an. Eine verlorene Verbindung zeigt eine
  Leiste, und die Ansicht läuft von selbst weiter, sobald sie wieder da ist.
- **Ctrl+F** oder **F7** sucht Text (Groß-/Kleinschreibung, ganze Wörter, regulärer Ausdruck);
  **F3** und **Shift+F3** gehen zum nächsten und vorigen Treffer. Die ganze Datei wird im
  Hintergrund durchsucht; auf einem Server sucht dort `grep`, wenn möglich, sonst wird die Datei über
  SFTP gelesen, und die Suchleiste sagt, was davon.
- Auswählen mit der Maus oder mit Shift und den Pfeilen; **Ctrl+C** kopiert die Auswahl
  (höchstens 32 MB).
- Bilder (JPEG, PNG, GIF auch animiert, WebP, BMP): **F** passt das Bild an das Fenster an, **0**
  zeigt es in 100 %, das Mausrad zoomt, Ziehen verschiebt, **R** und **L** drehen die Ansicht, die
  Pfeile und **PgUp**/**PgDn** zeigen das vorige und das nächste Bild des Ordners. Ein Bild auf
  einem Server wird nur bis 50 MB heruntergeladen (einstellbar).
- **F4** bearbeitet die Datei wie im Panel; **Esc** oder **Q** schließt den Betrachter.

## Dateien bearbeiten und öffnen

- **F4** öffnet die Datei in einem externen Editor. Eine Datei von einem Server wird nach jedem
  Speichern zurück hochgeladen; wurde sie inzwischen auf dem Server geändert, wird nachgefragt.
- Die lokale Kopie liegt in einem privaten Ordner auf der Festplatte
  (`~/.local/state/rolidscp/edit`, nur für Sie) und wird nach dem Ende der Bearbeitung gelöscht. Ein
  Hochladen, das aus einem anderen Grund als einem Verbindungsverlust fehlschlägt, wird zweimal
  wiederholt und dann gemeldet. Die Zeit des letzten Hochladens wird mit Sekunden angezeigt.
- Ein Server ohne atomares Umbenennen erhält eine geänderte Datei in Schritten (das Original wird
  zuerst beiseitegelegt). Bricht dazwischen die Verbindung oder das Programm ab, wird der Schritt
  bei der nächsten Verbindung zu diesem Server abgeschlossen oder rückgängig gemacht, und Sie
  erfahren, welche Dateien es betraf.
- **Shift+F4** (auch **Datei → Neue Datei…** und das Kontextmenü) legt eine neue Datei an und öffnet
  sie im externen Editor. Vorgeschlagen wird der Name unter dem Cursor. Auf diesem Computer entsteht die
  leere Datei sofort, auf einem Server erst beim ersten Speichern – Schließen ohne Speichern legt nichts
  an. Ein vorhandener Name öffnet diese Datei zum Bearbeiten.
- **Shift+Enter** oder das Kontextmenü (Rechtsklick) bietet **Öffnen mit…**, Rechte
  (**Ctrl+Shift+A**) und das Kopieren von Name, Pfad oder `sftp://`-Adresse in die Zwischenablage.
- Nach dem Speichern im Editor (**F4**, **Shift+F4**) werden Größe und Datum einer Datei auf diesem
  Computer im Panel aktualisiert.

## Archive

- **Alt+F5** packt die ausgewählten Elemente als zip, 7z, tar, tar.gz oder tar.zst, wahlweise mit
  Passwort (zip und 7z).
- **Alt+F9** entpackt ein Archiv ins andere Panel, mit Schutz vor gefährlichen Pfaden und
  Archivbomben. **Alt+Shift+F9** testet ein Archiv.
- Ein Packen oder Entpacken, das durch einen Absturz oder ein Beenden des Programms abbricht, lässt
  seine unfertige `.filepart`-Datei nur bis zum nächsten Start des Programms zurück, der sie löscht.
- **Enter** auf einem Archiv öffnet es als schreibgeschützten Ordner; **F5** kopiert Dateien heraus.
- Zeiten in einem Zip werden sekundengenau und in UTC gespeichert (wie bei Info-ZIP), sie stimmen also
  auch in einer anderen Zeitzone. Ein Zip aus einem Programm, das nur die alte DOS-Zeit schreibt (ohne
  Zeitzone, nur gerade Sekunden), wird in der Zeitzone dieses Computers gelesen.

## Suche und Prüfsummen

- **Ctrl+F7** (oder **Ctrl+F**) sucht nach Name (Maske, Text oder regulärer Ausdruck) und nach
  Inhalt. Auf einem Server läuft die Suche nach Möglichkeit dort mit `find` und `grep`.
- Prüfsummen (MD5, SHA-1, SHA-256, SHA-512, BLAKE3, CRC32) finden sich im Menü Datei und im
  Kontextmenü; sie lassen sich im Format von `sha256sum -c` speichern.

## Zustand der Platte (SMART)

- Das Abzeichen in der Pfadzeile zeigt den Zustand der Platte: **OK**, **Warnung** (orange) oder
  **kritisch** (rot). Ein Klick zeigt eine verständliche Erklärung und eine Empfehlung.
- Die Details zeigen Modell und Seriennummer, Typ (HDD, SSD, NVMe), Abnutzung und geschätzte
  Restlebensdauer, Temperatur, Betriebszeit, Einschaltvorgänge, unerwartete Abschaltungen, defekte und
  instabile Sektoren, Übertragungsfehler (CRC; meist ein Kabel oder Stecker) und die geschriebenen
  Daten. Alle Attribute stehen im Abschnitt Erweitert.
- Die Daten kommen von UDisks2 (ohne Administratorrechte) oder von `smartctl`, wenn es ohne sie
  läuft. Sie werden im Hintergrund gelesen, höchstens einmal am Tag pro Platte (gespeichert in
  `~/.cache/rolidscp/smart.json`); **Neu laden** liest die Platte sofort.
- Das Lesen des Zustands fragt nie nach einem Passwort: Jede Anfrage an UDisks2 sagt, dass nicht gefragt
  werden soll, und ohne die Berechtigung wird der Wert einfach nicht angezeigt. Solange eine andere
  Sitzung auf dem Bildschirm ist (zum Beispiel nach Strg+Alt+F8), wird nichts gelesen; das Abzeichen
  behält den letzten Wert, und die Platte wird nach Ihrer Rückkehr erneut gelesen.
- Warnung: SSD-Abnutzung ab 60 %, beliebige defekte, instabile oder unlesbare Sektoren, eine
  Festplatte ab 45 °C oder eine SSD ab 60 °C. Kritisch: Abnutzung ab 95 %, mehr als 50 defekte
  Sektoren oder eine wachsende Zahl, eine Festplatte ab 55 °C oder eine SSD ab 75 °C, eine kritische
  NVMe-Warnung oder wenig Reserve, ein fehlgeschlagener Selbsttest. Die Temperatur wird alle
  5 Minuten geprüft.
- Netzwerk-Dateisysteme, virtuelle Platten und USB-Adapter ohne SMART haben ein graues Abzeichen; sein
  Hinweis und die Details sagen, warum.
- Das Abzeichen ist ein kleines Herzschlag-Symbol: grau, wenn der Zustand unbekannt ist, grün, wenn die
  Platte in Ordnung ist, orange oder rot mit dem ernstesten Grund daneben (z. B. „Abnutzung 87 %“,
  „Defekte Sektoren“ oder „61 °C“). Mit der Maus darüber sehen Sie alle Gründe. Der Balken des
  freien Speichers wird bei denselben Schwellen wie der freie Speicher in der Pfadzeile orange und
  rot.

## Einstellungen

- **Einstellungen → Einstellungen…** (**Ctrl+,**) öffnet die Einstellungen in einem eigenen Fenster.
  Links steht ein Baum der Abschnitte: Darstellung (Sprache und Datum, Schrift, Panels, Farbschema, Farben nach
  Dateityp, Miniaturen), Dateien (Kopieren und Verschieben, Archive, Ziehen und Ablegen), Werkzeuge (Betrachter, externer
  Editor) und Server und Sicherheit (Serververbindungen, gespeicherte Passwörter).
- Das Feld oben (**Ctrl+F**) findet eine Einstellung in allen Abschnitten zugleich, auf Englisch oder
  in der Sprache des Fensters, mit oder ohne Akzente; **Esc** leert das Feld.
- **Speichern** speichert und schließt das Fenster, **Übernehmen** speichert und lässt es offen,
  **Abbrechen** oder das Schließen des Fensters verwirft die Änderungen. Gespeichert wird nur, was im
  Fenster geändert wurde: Was inzwischen über die Menüs oder in einem anderen Fenster des Programms
  geändert wurde, bleibt. Die Menüs behalten ihre schnellen Einträge (Übertragungslimit, Wahl bei
  Konflikten, automatische Aktualisierung, externer Editor); es sind dieselben Einstellungen.
- Die Sprache richtet sich standardmäßig nach dem System (`LC_ALL`, `LC_MESSAGES`, `LANG`). Sie lässt
  sich in den Einstellungen wählen und wechselt sofort. Eine eigene Übersetzung
  `~/.config/rolidscp/lang/<Sprache>.po` wird anstelle der integrierten verwendet.

## Farbschemata <!-- schemes -->

- **Ansicht → Farbschema** oder **Einstellungen → Farbschema** wählt das Aussehen des Fensters: **Wie das
  System**, **Hell**, **Dunkel** oder **FAR**. Die Wahl gilt sofort und bleibt gespeichert.
- **Wie das System** folgt der Vorliebe der Arbeitsumgebung (hell oder dunkel, über das Desktop-Portal)
  und wechselt mit ihr, während das Programm läuft. Ohne Vorliebe oder ohne Portal ist das Schema hell.
  Eine neue Installation beginnt mit Wie das System; Einstellungen von vor 0.9.4 bleiben Hell.
- **FAR** hat marineblaue Bereiche (#000080) mit cyanfarbenen Namen, gelb markierte Dateien und einen
  cyanfarbenen Cursor (eine markierte Datei unter dem Cursor bekommt einen dunkel petrolfarbenen Cursor
  mit gelbem Namen), graue Dialoge, cyanfarbene Menüs und eine schwarze Leiste unten. Ordner sind weiß,
  Programme grün, Archive magenta, Bilder und Medien orange. Die Tabs sind marineblau mit cyanfarbenem
  Text, der aktive cyan mit schwarzem Text, und die Farbe eines Tabs zeigt sich nur als schmaler Streifen
  oben am Tab; eigene Farben nach Dateityp werden nicht verwendet.
- In **Dunkel** ist die Tableiste über einem Bereich dunkel mit einem Hauch der Tabfarbe; der aktive Tab
  behält seine Farbe, die anderen sind dunkler, und der aktive Bereich ist in seiner Tabfarbe umrandet.
- Ein Produktionsserver behält seinen roten Streifen in jedem Schema; in FAR ist auch seine Pfadzeile rot.
- Die Farben jedes Schemas sind auf Kontrast geprüft: Text und Hinweise der Dialoge mindestens 7 : 1,
  Namen und farbiger Text 4,5 : 1, Symbole und Linien 3 : 1, Abzeichen 3 : 1 gegen die Zeile, auf der
  sie liegen. Der rote Streifen eines Produktionsservers ist in Dunkel heller (#FF5555), damit er sich
  auf der dunklen Liste abhebt.

## Festliches Aussehen <!-- holiday -->

- Vom 20. Dezember bis 6. Januar (nach dem Datum dieses Computers) hat das Symbol des Programms einen
  goldenen Stern von Betlehem mit Schweif: am Fenster (Titelleiste, Taskleiste, Alt+Tab), auf der
  Schaltfläche RolidSCP unten statt ⓘ und in „Über“, das das Symbol immer zeigt. Das Datum wird einmal
  pro Minute geprüft, der Stern kommt und geht also um Mitternacht ohne Neustart.
- **Ansicht → Festliches Aussehen** oder **Einstellungen → Farbschema → Festliches Aussehen** schaltet
  es aus und ein; es ist standardmäßig eingeschaltet.
- Wo die Arbeitsumgebung das Symbol des installierten Programms statt des Fenstersymbols nimmt, ändert
  es sich nicht: unter Wayland, im Anwendungsmenü, auf Startern und Docks, an der AppImage-Datei und
  unter Cinnamon und GNOME oft auch in der Taskleiste und bei Alt+Tab.

## Dateien und Protokoll

- Konfiguration: `~/.config/rolidscp/` (nur für den eigenen Benutzer lesbar).
- **Das Programm zweimal gestartet:** Die beiden Fenster arbeiten zusammen. Server, Einstellungen
  und gespeicherte Passwörter, die ein Fenster speichert, erscheinen innerhalb weniger Sekunden auch
  im anderen, und wenn beide sie ändern, geht nichts verloren (wo beide dasselbe geändert haben,
  gilt die spätere Änderung). Jedes Fenster speichert seine eigenen Tabs; das zuletzt geschlossene
  Fenster bestimmt, welche Tabs beim nächsten Mal geöffnet werden. Favoritenordner, die in einem
  Fenster hinzugefügt oder entfernt werden, bleiben es, wenn das andere Fenster speichert.
- **Eine beschädigte Einstellungsdatei** (von Hand bearbeitet, abgeschnitten) kostet nicht alles
  darin: Was gelesen werden kann, wird verwendet, der Rest wird in der Fehlerzeile genannt, und die
  Datei bleibt im alten Zustand daneben als `<Name>.damaged` erhalten. Der Wechsel zu einer älteren
  Version und zurück behält die Einstellungen (getestet bis 0.8.13); ab 0.8.20 bleiben auch Werte,
  die die ältere Version nicht kennt, in den Dateien.
- Protokoll: `~/.local/state/rolidscp/rolidscp.log` (Menü Hilfe → Protokoll öffnen
  (Anmeldediagnose)). Es enthält nie Passwörter. Die letzte Zeile sagt, warum das
  Programm endete; konnte sie nicht geschrieben werden (Stromausfall, abgeschossenes Programm),
  vermerkt es der nächste Start.
- **Server antwortet nicht, prüfen Sie das Netzwerk oder eine Firewall**: Der Name des Servers konnte
  nicht aufgelöst werden, oder der Rechner des Servers hat auf die Verbindung gar nicht geantwortet
  (nichts kam zurück, nicht einmal eine Ablehnung). Meist ist das Netzwerk weg, die Adresse falsch,
  oder eine Firewall verwirft die Verbindung, auch eine auf diesem Rechner (etwa OpenSnitch). Jede
  Verbindung, die Sie starten, kommt ins Protokoll, mit der Adresse, zu der sie ging, und dem Schritt,
  in dem sie endete (Namensauflösung, TCP-Verbindung, Proxy, Schlüsselaustausch, Anmeldung).
- Das AppImage lässt sich mit AppImageUpdate aktualisieren (oder `appimageupdatetool
  RolidSCP-<Version>-x86_64.AppImage`): Es findet die neueste Version auf GitHub und lädt nur die
  geänderten Teile herunter. Das neue AppImage wird neben dem alten unter dem Namen der Version
  gespeichert; das alte bleibt.

## Befehlszeile

- `rolidscp --version` (oder `-V`) gibt die Version und den Commit aus, aus dem sie gebaut wurde,
  und beendet sich.
- `rolidscp --help` (oder `-h`) gibt die Optionen aus und beendet sich.
- Keine von beiden öffnet ein Fenster oder legt eine Datei an (kein Protokoll, keine Einstellungen).
  Jede andere Option oder jedes andere Argument gibt einen Fehler aus und endet mit dem Code 2,
  statt das Programm zu starten.
