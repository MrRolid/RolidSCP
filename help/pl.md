# Pomoc RolidSCP

RolidSCP to dwupanelowy menedżer plików dla dysków lokalnych i serwerów SFTP. Każdy panel ma karty;
karta to jedno miejsce (folder lokalny lub folder na serwerze) z własną nazwą i kolorem. Każda funkcja
jest w menu, większość także na pasku narzędzi i na pasku klawiszy funkcyjnych na dole. Listę
wszystkich skrótów klawiszowych znajdziesz na drugiej stronie tego okna.

**F10** otwiera pasek menu bez myszy: **←** **→** przechodzą między menu, **↑** **↓** po pozycjach,
**→** do podmenu, **Enter** wybiera pozycję, **Esc** zamyka menu.

Z czytnikiem ekranu (Orca) lista odczytuje element pod kursorem (nazwę, „folder” lub rozmiar oraz czy
jest zaznaczony), a przyciski i okna dialogowe swoje nazwy.

## Panele i karty

- **Tab** przełącza między lewym i prawym panelem. Aktywny panel ma wyraźniejszy nagłówek.
- **Enter** lub dwuklik otwiera folder, archiwum (jako folder tylko do odczytu) albo plik w jego
  domyślnej aplikacji. Programy i skrypty nigdy nie są uruchamiane bez pytania; pliki na serwerze
  nigdy nie są uruchamiane. **Backspace** przechodzi poziom wyżej.
- **Ctrl+T** otwiera menu nowej karty: folder domowy, ulubione, zapisane serwery i ostatnie miejsca;
  pisanie filtruje listę. **Ctrl+W** zamyka kartę, **Ctrl+Tab** przełącza karty. Prawy przycisk na
  karcie oferuje Duplikuj, Zmień nazwę, Kolor, Zamknij i Zamknij pozostałe karty; dwuklik zmienia nazwę.
  Dymek nad kartą pokazuje serwer, adres i ścieżkę. **Ctrl+K** znajduje kartę lub zapisany serwer po
  nazwie.
- Menu kontekstowe z klawiatury: **Shift+F10** lub klawisz **Menu** otwiera menu elementu pod kursorem
  (na `..` lub w pustym folderze menu folderu), **Ctrl+Shift+F10** lub **Ctrl+Menu** menu aktywnej
  karty. **↑ ↓** przechodzą, **→** otwiera podmenu (w Zmień kolor kolory przechodzi się **↓** lub
  **Tab**), **Enter** wybiera, **Esc** zamyka. Oba są też na pasku menu: **Plik → Menu kontekstowe
  elementu…** i **Ustawienia → Menu karty…**.
- **Ctrl+D** dodaje folder do ulubionych albo go z nich usuwa. Ulubione i ostatnie foldery są w menu
  przycisku ★ paska (`*`, gdy pasek jest ukryty); **Plik → Ulubione foldery…** pozwala je nazwać i
  uporządkować.
- W menu **Ctrl+T** (i przycisku **+** przy kartach) ulubione są zawsze widoczne: **＋ Dodaj bieżący
  folder** dodaje folder aktywnego panelu (także na serwerze), ✏ zmienia nazwę ulubionego, a 🗑 go
  usuwa (potwierdź jeszcze jednym kliknięciem, **Esc** wraca).
- Zacznij pisać, aby filtrować listę; **Esc** czyści filtr.
- **Ctrl+F1**, **Ctrl+F2** i **Ctrl+Shift+F1** przełączają między widokiem skróconym, szczegółowym
  i miniaturami. **Alt+←** i **Alt+→** przechodzą wstecz i dalej w historii folderów.
- Wszystkie okna dialogowe działają tak samo: **Enter** naciska wyróżniony przycisk, **Esc** lub ✕
  anuluje, **Tab** przechodzi między polami. Okno można przesunąć, ciągnąc za pasek tytułu; ⓘ pokazuje
  więcej pomocy.
- Karty, kolory i foldery są zapisywane na bieżąco i przywracane przy następnym uruchomieniu.
- Nad każdym panelem jest pasek: lista rozwijana z folderami na ścieżce od korzenia (**Alt+↓**;
  strzałki, **Enter**, **Esc**), w panelu lokalnym także z dyskami tego komputera i ich rozmiarem;
  dalej Wstecz, Dalej, Poziom wyżej, Folder główny (**`Ctrl+\`**), Folder domowy (**Ctrl+H**), Odśwież i
  ulubione (★). W archiwum lista zaczyna się od folderu, w którym leży archiwum; w wynikach
  wyszukiwania jest niedostępna. **Widok → Pasek nad panelami** ukrywa pasek; przyciski `/ .. ~ *`
  wracają wtedy do wiersza ze ścieżką.
- Każda część ścieżki jest przyciskiem: kliknięcie otwiera ten folder (także na serwerze i w
  archiwum; kliknięcie folderu, w którym jesteś, odświeża go), środkowy przycisk otwiera go w nowej
  karcie obok bieżącej, a część pod myszą jest podświetlona. Ścieżka za długa na wiersz jest
  skracana od lewej wielokropkiem „…” (kliknięcie go otwiera listę rozwijaną ścieżki); ostatnia
  część zawsze jest widoczna w całości. Aby wpisać ścieżkę, kliknij dwukrotnie pustą część wiersza,
  kliknij ołówek na jego końcu albo naciśnij **Ctrl+G**.
- Po prawej wiersz ze ścieżką pokazuje wolne miejsce na dysku (cienki pasek i „Wolne: X z Y”), jego
  system plików (ext4, btrfs, nfs4, fuse.sshfs…) oraz, dla dysków tego komputera, plakietkę ze
  stanem dysku; w wąskim panelu znika najpierw „Wolne:”, potem rozmiar dysku, a potem system plików.
  W archiwum pokazuje dysk, na którym leży archiwum. Kliknięcie otwiera szczegóły.
- Wolne miejsce to miejsce dostępne dla Ciebie, ta sama liczba, którą pokazuje `df` („Avail”). Po
  najechaniu myszą pokazuje rozmiar dysku, zajętość w procentach liczoną jak w `df` oraz, jeśli
  jest, miejsce zarezerwowane dla systemu, którego może użyć tylko administrator. Poniżej 10 % dysku
  lub 25 GB (mniejsza z tych wartości) tekst jest na bursztynowej plakietce, poniżej 5 % lub 10 GB,
  i zawsze przy 0, na czerwonej. Tam, gdzie ten kolor nie wyróżniałby się na wierszu ze ścieżką,
  plakietka jest odwrócona: ciemna z bursztynowym tekstem albo biała z czerwonym tekstem. Liczba odświeża się sama: dla dysków tego komputera co 3 s (co 10
  s, gdy okno nie ma fokusu), dla serwerów i dysków sieciowych co 30 s, a od razu po zakończeniu
  transferu lub innej operacji programu.
- Prawy przycisk na pustym miejscu listy (lub na `..`) oferuje **Nowy plik…**, **Nowy folder**,
  **Odśwież**, **Dodaj folder do ulubionych**, **Otwórz terminal tutaj** i **Właściwości dysku…**
  (wolne miejsce, system plików i stan dysku).
- W szczegółowej liście kolumny oddzielają cienkie linie. Przeciągnij linię między nagłówkami kolumn,
  aby zmienić szerokość kolumny po jej prawej stronie; dwuklik dopasuje kolumnę do zawartości. Nazwa
  zajmuje resztę panelu, więc rośnie wraz z szerszym oknem; w wąskim panelu znikają Uprawnienia, a potem
  Zmieniono. Szerokości są zapamiętywane osobno dla lewego i prawego panelu (także po ponownym
  uruchomieniu); **Widok → Przywróć domyślne szerokości kolumn** przywraca wartości domyślne. Nazwa
  lub rozszerzenie, które się nie mieści, kończy się „…”; po najechaniu myszą widać całość.
- Listy aktualizują się same. Folder na tym komputerze pokazuje zmiany wprowadzone przez inne programy w
  ciągu chwili. Folder na serwerze (lub na dysku sieciowym) odświeża się, gdy do niego wracasz – inna
  karta, drugi panel lub powrót do okna – jeśli lista jest starsza niż 5 sekund, a dopóki okno jest
  aktywne, także co 30 sekund (**Widok → Automatyczne odświeżanie**: wyłączone, 10 s, 30 s, 1 min lub
  5 min; folder z ponad 20 000 elementów najwyżej co 5 minut). Kursor, zaznaczenia, położenie
  przewinięcia, sortowanie i obliczone rozmiary folderów pozostają. Podczas zmiany nazwy na liście,
  przeciągania lub otwartego okna dialogowego nic się nie odświeża, a utracone połączenie nie jest
  ponawiane. Po Twoich własnych operacjach odświeżają się wszystkie karty z tym folderem; **Ctrl+R**
  odświeża od razu.

## Zaznaczanie plików

- **Insert**, **Space** lub **Ctrl+klik** zaznacza element; **Ctrl+A** zaznacza wszystko lub nic.
- **Shift+klik** zaznacza elementy od ostatnio klikniętego lub zaznaczonego do klikniętego.
  **Shift** ze **↑ ↓ PgUp PgDn Home End** zaznacza stamtąd do kursora, gdy się przesuwa; powrót
  odznacza tylko to, co zaznaczył ten zakres. **Narzędzia → Zaznacz do początku / Zaznacz do końca**
  działa jak **Shift+Home** i **Shift+End**. Kliknięcie bez klawisza przesuwa kursor i zachowuje
  zaznaczenie. Początek zakresu jest odnajdywany po nazwie po odświeżeniu, sortowaniu lub szybkim
  filtrze; `..` nigdy nie jest zaznaczane. Przeciąganie nadal kopiuje, a **Shift** przytrzymany przy
  upuszczaniu plików je przenosi (sam Shift+klik nigdy niczego nie przenosi).
- **Num+** zaznacza grupę wg maski, np. `*.jpg;*.png`, **Alt+−** odznacza grupę, **Alt+I**
  odwraca zaznaczenie.
- Okna maski **Num+** i **Alt+−** pamiętają ostatnią maskę i to, czy opcja **Uwzględnij foldery**
  jest włączona, każde osobno, także po ponownym uruchomieniu. Na serwerze oznaczonym jako
  produkcyjny opcja **Uwzględnij foldery** jest zawsze wyłączona przy otwarciu okna, a wybór
  dokonany w nim nie jest zapamiętywany.
- Wiersz pod listą pokazuje, ile elementów jest zaznaczonych i jaki mają rozmiar.
- **Alt+Space** (lub **Shift+Space**) oblicza rozmiar folderu pod kursorem lub zaznaczonych
  folderów, **Alt+Shift+Enter** wszystkich folderów w panelu.

## Kopiowanie, przenoszenie, zmiana nazwy

- **F5** kopiuje zaznaczone elementy (lub element pod kursorem) do folderu drugiego panelu,
  **F6** je przenosi. Oba działają między dyskami i serwerami, także między dwoma serwerami.
- Folder docelowy kopiowania i przenoszenia można edytować, wybrać z ostatnich celów albo wskazać
  przyciskiem **Przeglądaj…** (na dysku i na serwerze).
- Pliki można przeciągać myszą do drugiego panelu, na folder, na `..` albo na kartę (przytrzymanie nad
  kartą przełącza na nią). Przeciąganie kopiuje, z **Shift** przenosi, **Esc** anuluje przeciąganie.
  Okno Kopiuj lub Przenieś zawsze najpierw pyta.
- Gdy plik już istnieje w miejscu docelowym, wybierz: pomiń, nadpisz tylko starsze, nadpisz lub
  wznów przerwany transfer. Domyślny wybór można ustawić w menu Ustawienia.
- Pliki są zapisywane pod nazwą tymczasową i dopiero po ukończeniu otrzymują właściwą nazwę, więc
  przerwany transfer nigdy nie zostawia częściowo zapisanego pliku pod prawdziwą nazwą.
- Wznawiany jest tylko plik częściowy (`.filepart`) tego samego pliku źródłowego: obok niego
  zapisywane są jego ścieżka, rozmiar i czas modyfikacji. Plik częściowy z innego lub nieznanego
  źródła zostaje nietknięty i jest zgłaszany; aby zacząć od nowa, wybierz **Nadpisz**.
- Gdy w miejscu docelowym leży plik częściowy pliku, który kopiujesz lub przenosisz, okno o tym mówi
  i wstępnie wybiera **Wznów** tam, gdzie inaczej wybrane byłoby **Nadpisz**, albo gdy samego pliku
  jeszcze tam nie ma. Twój własny wybór nigdy nie jest zmieniany.
- Plik na dysku lokalnym jest uznawany za zmieniony także wtedy, gdy ma ten sam rozmiar i czas
  modyfikacji: program sprawdza również jego numer na dysku (i-węzeł) i czas ostatniej zmiany stanu,
  oba czasy w nanosekundach. Taki plik nie jest wznawiany, a przenoszenie go nie usuwa. Serwery podają
  tylko rozmiar i pełne sekundy.
- **Dlaczego plik bywa wysyłany ponownie od początku:** po awarii połączenia przerwany plik jest
  kontynuowany z pliku częściowego. Wcześniej nowe połączenie kończy na serwerze sesję starego
  połączenia, aby nic, co wysłało stare połączenie, nie mogło tam dotrzeć z opóźnieniem. Gdy to nie
  jest możliwe (serwer bez powłoki, na przykład konto tylko do SFTP), a połączenie biegnie przez proxy
  lub polecenie proxy, kontynuowanie nie jest bezpieczne: proxy może jeszcze dostarczyć ostatnie
  żądania starego połączenia. Plik jest wtedy wysyłany ponownie od początku pod własną nazwą pliku
  częściowego (`nazwa.r….filepart`); kolejka i dziennik o tym informują. Tak pozostawione pliki
  częściowe są usuwane na końcu transferu i przy następnym połączeniu, ale tylko te, które program
  zapisał i które nadal wyglądają tak, jak je zapisał. Spóźnione żądanie może potem jeszcze zostawić
  pusty plik częściowy; nigdy nie jest on kontynuowany. Na takich serwerach także usuwanie, zmiana
  nazwy i tworzenie folderów tuż po awarii przez proxy nie są chronione przed spóźnionymi żądaniami.
- Gdy dysk docelowy się zapełni lub skończy się limit dyskowy, transfer zatrzymuje się i to mówi;
  starszy plik o tej samej nazwie zostaje bez zmian, a zapisana część jest zachowana. Zwolnij
  miejsce i naciśnij **Spróbuj ponownie** w kolejce transferów: transfer będzie kontynuowany tam,
  gdzie się zatrzymał. Serwer często zgłasza tylko „Failure”; program sprawdza wtedy wolne miejsce
  na serwerze.
- Przed kopiowaniem albo przeniesieniem na inny dysk lub serwer program liczy rozmiar plików
  (najwyżej 3 s) i sprawdza miejsce dostępne w celu. Gdy się nie mieszczą, podaje, ile potrzeba i
  ile jest dostępne, i pyta: domyślnie wybrane jest **Anuluj**, a Enter anuluje; **Kopiuj mimo to**
  (**Przenieś mimo to**) uruchamia transfer, na przykład gdy nadpisuje pliki i dlatego potrzebuje
  mniej. Przeniesienie na tym samym dysku to tylko zmiana nazwy i nie jest sprawdzane.
- Przenoszenie między dyskami lub serwerami usuwa plik źródłowy tylko wtedy, gdy nie zmienił się
  podczas transferu (rozmiar i czas modyfikacji), a kopia ma ten sam rozmiar. Z opcją **Sprawdź sumą
  kontrolną przed usunięciem źródła** (domyślnie włączona, także między dyskami lokalnymi) kopia jest
  najpierw zapisywana na dysku, ponownie z niego odczytywana i porównywana; różnica jest zgłaszana, a
  źródło zostaje. Kolejka transferów nazywa te kroki (**Zapisywanie kopii na dysk**, **Sprawdzanie
  przed usunięciem oryginału**, **Usuwanie oryginału**), a pozostały czas je uwzględnia. Plik jest
  wtedy w obu miejscach. **Anuluj** przed rozpoczęciem usuwania zachowuje wszystkie oryginały; gotowe
  kopie też zostają w miejscu docelowym. Aby dokończyć takie przenoszenie, przenieś te same elementy
  ponownie z opcją **Wznów przerwany transfer**: nic nie jest kopiowane ponownie, kopie są tylko
  sprawdzane.
- **F2** lub **Shift+F6** zmienia nazwę bezpośrednio na liście: nazwa bez rozszerzenia jest
  zaznaczona, **Enter** potwierdza, **Esc** anuluje.
- **F7** tworzy folder. **F8** przenosi pliki z dysków tego komputera do kosza środowiska
  (z potwierdzeniem): menedżery plików go pokazują i mogą przywrócić pliki; plik na innym dysku trafia
  do własnego kosza tego dysku, a gdzie go nie ma (dysk tylko do odczytu), nic nie jest usuwane
  i program to mówi. **Shift+F8** usuwa trwale; pliki na serwerze są zawsze usuwane trwale (pytanie
  mówi NA SERWERZE). Kosz można wyłączyć w **Ustawienia → Kopiowanie i przenoszenie**. Usuwanie działa w kolejce
  transferów z liczbą usuniętych elementów; **Anuluj** je zatrzymuje (to, co już usunięto, pozostaje
  usunięte).
- Potoki (FIFO), gniazda, urządzenia i dowiązania symboliczne, które nigdzie nie prowadzą (brak celu
  lub pętla), nie są kopiowane: są pomijane i wymienione w raporcie na końcu, reszta kopii trwa dalej.
- Nietypowe nazwy są kopiowane dokładnie: znaki nowego wiersza, ukośnik wsteczny, nazwy o długości
  255 bajtów, a na dyskach tego komputera także nazwy, które nie są poprawnym UTF-8. Lista pokazuje
  je w jednym wierszu: znaki sterujące jako `\n` lub `\t`, każdy niepoprawny bajt jako `\xFF`.
  Nazwy, która nie jest poprawnym UTF-8, nie można wysłać na serwer (SFTP przyjmuje nazwy jako
  tekst); program to zgłasza.
- Kolejka transferów wykonuje do trzech transferów naraz. Limit prędkości jest w oknie kopiowania.
  Prędkość transferu pojawia się 2 s po tym, jak ruszą pierwsze bajty; pozostały czas, gdy prędkość
  jest stała (po 10 do 30 s).
- **Co zachowuje kopia** oprócz zawartości: uprawnienia (odczyt, zapis, wykonywanie; setuid, setgid i
  sticky są pomijane) oraz czas modyfikacji. Nie zachowuje właściciela i grupy (kopia należy do
  użytkownika, który ją zapisuje), list ACL, atrybutów rozszerzonych (także etykiet SELinux i
  capabilities plików) ani twardych dowiązań (każde dowiązanie staje się osobnym plikiem). SFTP w ogóle
  nie potrafi przenieść list ACL ani atrybutów rozszerzonych. Nadpisany plik jest zastępowany nowym,
  więc znikają też jego własne listy ACL i atrybuty; nowy plik dostaje to, co folder nadaje nowym
  plikom (na przykład domyślną listę ACL).
- **Czasy** są pokazywane w strefie czasowej tego komputera, także czasy plików na serwerze, niezależnie
  od strefy serwera. **Nadpisz tylko starsze** porównuje czasy z dokładnością do sekundy i niezależnie
  od stref czasowych. Kopia zachowuje czas źródła, więc źle ustawiony zegar serwera nie ma znaczenia dla
  skopiowanych plików; ma znaczenie dla plików zmienionych na serwerze, które dostają czas serwera: gdy
  jego zegar spieszy się o godzinę, plik zmieniony na nim wygląda na godzinę nowszy.
- **Przeciąganie do innych aplikacji** (X11): przeciągnij pliki lub foldery poza okno, np. do menedżera
  plików albo edytora. Pliki lokalne są kopiowane, z **Shift** przenoszone. Pliki z serwera lub archiwum
  są tylko kopiowane: aplikacja obsługująca bezpośredni zapis (XDS) dostaje je pobrane do swojego
  folderu przez kolejkę transferów; w przeciwnym razie najpierw są pobierane do prywatnego folderu
  tymczasowego (powyżej 1 GiB z pytaniem), który jest usuwany, gdy nic go już nie używa, oraz przy
  zamknięciu. Niektóre aplikacje czekają na pliki tylko około 30 sekund, więc duże pobieranie może tą
  drogą nie przejść. Po powrocie nad okno przeciąganie trwa dalej wewnątrz; **Esc** je anuluje. W Waylandzie
  zobacz **Przeciąganie w Waylandzie** niżej.

## Przeciąganie w Waylandzie <!-- wayland -->

- W Waylandzie nie można jeszcze przeciągać plików do innych programów ani z nich (do menedżera plików,
  programu pocztowego, komunikatora), w żadną stronę. Biblioteka okien, na której zbudowany jest
  program, nie ma w Waylandzie przeciągania; ma je jej następna wersja i program jej użyje, gdy będzie
  gotowa. Przeciąganie między panelami i kartami działa.
- **Rozwiązanie:** wyświetlać okno przez XWayland, jako okno X11. Przeciąganie działa wtedy wszędzie,
  gdzie środowisko przekazuje je między programami X11 i Wayland. GNOME robi to w obie strony
  (sprawdzone); w teście z KDE Plasma (KWin 6.3) pliki dało się przeciągnąć do programu, ale nie
  z niego, tak samo jak z innych programów X11.
- Włącz **Ustawienia → Przeciąganie i upuszczanie → W Waylandzie używaj X11 (XWayland)** i uruchom
  program ponownie. Domyślnie jest wyłączone. Albo uruchom go raz tak z terminala:
  `WAYLAND_DISPLAY= rolidscp` (deb i rpm) lub `WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage`
  z nazwą twojego AppImage.
- **Co tracisz:** tekst jest mniej ostry przy skalowaniu ułamkowym (na przykład 125 % lub 150 %):
  XWayland rysuje okno w skali 1, a środowisko je rozciąga; przy 100 % i 200 % pozostaje ostry. Przy
  monitorach o różnym skalowaniu okno ma jedną skalę dla wszystkich. **Inne programy X11 mogą odczytać,
  co wpisujesz w oknie, także hasło główne**; okno Wayland oddziela programy od siebie. Schowek i metody
  wprowadzania działają przez XWayland.
- Gdy pierwszy raz w Waylandzie przeciągniesz pliki poza okno, wiersz na dole okna poinformuje, że to
  nie działa; **Co zrobić…** otwiera tę część pomocy. Pokazuje ją też **Pomoc → Przeciąganie
  w Waylandzie…**, razem z tym, na czym okno teraz działa.

## Serwery

- **Ctrl+O** otwiera menedżer serwerów. Wpisz serwer jako `host` lub `user@host:port`, zapisz go
  z nazwą i kolorem karty (**Zapisz serwer**) i połącz się klawiszem **Enter**.
- **Duplikuj…** pod listą zapisanych serwerów tworzy kopię ze wszystkimi ustawieniami pod nową nazwą
  („Web (kopia)”). Gdy serwer ma zapisane hasło, wybierasz, czy też ma zostać skopiowane (potrzebne
  jest do tego hasło główne); domyślnie nie. Niezapisane zmiany w formularzu nie są kopiowane.
- Oznacz serwer jako **serwer produkcyjny**: jego karty mają czerwony nagłówek, a niebezpieczne
  działania wymagają dodatkowego potwierdzenia (usuwania nie można potwierdzić klawiszem Enter).
- Na serwerze produkcyjnym również kopiowania, wysyłania, przenoszenia i tworzenia folderu nie da
  się potwierdzić klawiszem Enter, a kopiowanie nigdy nie zaczyna się od opcji Nadpisz (wstępnie
  wybrane jest Pomiń istniejące).
- **Połącz przez** inny zapisany serwer (serwer pośredniczący, ProxyJump w OpenSSH): program
  najpierw łączy się z tym serwerem, jego własnym kluczem lub zapisanym hasłem, a stamtąd z serwerem
  docelowym. Adres serwera docelowego to wtedy adres widziany przez serwer pośredniczący, na przykład
  adres w jego sieci lokalnej. Sprawdzane są klucze obu serwerów, a pytanie o nieznany klucz mówi,
  którego z nich dotyczy. Serwer pośredniczący może mieć własny serwer pośredniczący (najwyżej
  cztery po kolei). Po zerwaniu połączenie jest odtwarzane tą samą drogą i tak samo prowadzi terminal
  (**Ctrl+P**). Zapisanego serwera, przez który prowadzą inne, nie można usunąć, dopóki nie dostaną
  innej drogi.
- **Hosty z `~/.ssh/config`** (Ustawienia → Hosty z ~/.ssh/config… lub grupa pod zapisanymi
  serwerami w menedżerze serwerów): wpisy `Host` z Twojego `~/.ssh/config` bez symboli
  wieloznacznych, tylko do odczytu. Plik jest czytany ponownie przy otwarciu menedżera i przy każdym
  połączeniu i nigdy nie jest zmieniany. Używane są `HostName`, `Port`, `User`, `IdentityFile`,
  `IdentitiesOnly`, `ProxyJump`, `ProxyCommand` (zob. niżej), `HostKeyAlias`, `ConnectTimeout`, `UserKnownHostsFile`
  i `GlobalKnownHostsFile` (tylko czytane), z `Host`, `Match` (`host`, `originalhost`, `user`,
  `localuser`, `all`) i `Include`, jak w OpenSSH. Blok `Match exec` jest pomijany (uruchomiłby
  polecenie), a ustawienia, które osłabiłyby sprawdzanie kluczy serwerów (`StrictHostKeyChecking no`,
  `UserKnownHostsFile /dev/null`, stare algorytmy dodane przez `+`), są ignorowane: host pokazuje ⚠
  i co pominięto. Pozostałe słowa kluczowe trafiają tylko do logu. **Zapisz jako serwer** robi
  z hosta (i jego serwerów pośredniczących) zwykły zapisany serwer; plik już go nie zmienia. Zapisane
  serwery nigdy nic nie biorą z pliku.
- **Polecenie proxy** (ProxyCommand w OpenSSH): z zapisanym serwerem można się łączyć przez
  polecenie zamiast bezpośrednio, na przykład `nc -X connect -x proxy:3128 %h %p`. Jest
  uruchamiane przez `sh -c` na tym komputerze (`%h`, `%p`, `%r` to adres, port i użytkownik, `%%`
  znak procentu), jego wyjście błędów trafia do logu i wyjaśnia nieudane połączenie, a samo
  polecenie kończy się wraz z połączeniem. Polecenie wpisane w menedżerze serwerów uruchamia się bez
  pytania. `ProxyCommand` z `~/.ssh/config` jest pokazywany w pełni uzupełniony i uruchamia się
  dopiero po Twoim potwierdzeniu; zapamiętywany jest dokładnie ten tekst, a gdy plik go zmieni,
  pytanie pojawi się ponownie (ponowne połączenie nigdy samo nie uruchomi zmienionego polecenia).
  Polecenie proxy i **Połącz przez** wykluczają się, jak w OpenSSH.
- **Kilka dróg do serwera** (menu Ustawienia → Drogi do tego serwera…, albo **Inne drogi**
  w menedżerze serwerów): do zapisanego serwera może prowadzić więcej dróg, np. jego adres w sieci
  lokalnej, a z zewnątrz przez serwer pośredniczący lub proxy. Każda droga ma własny adres i port
  i najwyżej jedno z: serwer pośredniczący, proxy, polecenie proxy; użytkownik, klucz i hasło należą
  do serwera. Drogi są próbowane po kolei, najpierw adres powyżej; każda droga oprócz ostatniej ma
  3 sekundy, a do następnej przechodzi się tylko wtedy, gdy drogi nie da się połączyć. Klucz serwera
  jest na wszystkich drogach sprawdzany pod nazwą pierwszej drogi: inny klucz na którejkolwiek
  drodze odrzuca połączenie i żadna inna droga nie jest próbowana. Używana droga jest widoczna na
  pasku nad panelem i w podpowiedzi karty; po przerwie połączenie zaczyna znowu od pierwszej drogi.
  Hosty z `~/.ssh/config` mają jedną drogę, którą daje plik.
- Terminal (Ctrl+P) serwera z kilkoma drogami idzie drogą połączenia panelu; bez połączenia bierze
  pierwszą drogę, która odpowie na krótkie sprawdzenie (3 sekundy na każdą oprócz ostatniej), a ssh
  również sprawdza klucz pod nazwą pierwszej drogi.
- **Proxy** (SOCKS5 lub HTTP CONNECT): w menedżerze serwerów zapisany serwer może łączyć się przez
  proxy: „domyślne z Ustawień”, „bez proxy” albo własne (adres, port, opcjonalnie użytkownik i
  hasło). Domyślne proxy ustawia się w Ustawienia → **Domyślne proxy…** (sekcja Domyślne proxy okna ustawień, zapisywana jego przyciskiem Zapisz, hasło tylko w zapisanych hasłach); używają go też szybkie
  połączenia. Nazwę serwera rozwiązuje proxy, więc działają też nazwy znane tylko w jego sieci.
  Przez proxy idzie tylko pierwsze połączenie wychodzące z tego komputera: sam serwer albo pierwszy
  serwer pośredni. Zmienne środowiskowe `ALL_PROXY` i `https_proxy` nie są używane. Hasło do proxy
  jest przechowywane tylko w zapisanych hasłach (za hasłem głównym); proxy HTTP dostaje je
  niezaszyfrowane, dlatego hasło do proxy HTTP zapisuje się dopiero po potwierdzeniu ostrzeżenia.
  Terminal (Ctrl+P) idzie tą samą drogą: ssh dostaje ten program jako swój `ProxyCommand`, a
  zapisane hasło do proxy jest mu przekazywane tak jak hasło ssh, nigdy w wierszu poleceń. Proxy nie
  można łączyć z poleceniem proxy; hosty z `~/.ssh/config` biorą drogę z pliku.
- Klucz serwera jest sprawdzany na dwóch listach: własnej liście znanych serwerów programu
  (`~/.config/rolidscp/known_hosts`) i w `~/.ssh/known_hosts`, który program tylko czyta i nigdy nie
  zmienia. Nowy klucz trafia na listę programu dopiero po potwierdzeniu jego odcisku; zmieniony klucz
  jest odrzucany, podobnie jak klucz oznaczony `@revoked`. Gdy obie listy nie zgadzają się co do
  serwera (jedna ma klucz wysłany przez serwer, druga inny), program się nie łączy i podaje oba
  wiersze: zapytaj administratora serwera, który klucz jest właściwy, i usuń błędny wiersz.
  Ogólnosystemowa lista `/etc/ssh/ssh_known_hosts`, prowadzona przez administratora, jest czytana
  jako trzecia (także przez terminal) i nigdy nie jest zmieniana; jeśli nie da się jej odczytać,
  jest pomijana.
- Logowanie próbuje kolejno ssh-agent, Twoje klucze, a potem hasło. Zapisane hasła są przechowywane
  w postaci zaszyfrowanej, chronione hasłem głównym.
- Zapisane hasła blokują się ponownie po ustawionym czasie od ostatniego użycia (Ustawienia → Hasło
  główne (zapisane hasła) → Blokuj automatycznie, domyślnie 60 sekund); pasek stanu pokazuje pozostały
  czas. Zablokowanie usuwa też hasła przechowywane do ponownego łączenia.
- Gdy połączenie zostanie zerwane, RolidSCP sam łączy się ponownie, a przerwane transfery są
  kontynuowane. Transfer trwa, dopóki posuwa się naprzód między przerwami; po pięciu przerwach z
  rzędu bez postępu zatrzymuje się i można go uruchomić ponownie z kolejki.
- Zaraz po połączeniu program ustala, który proces serwera obsługuje połączenie (jedno krótkie
  polecenie, tylko tam, gdzie serwer ma powłokę). Po awarii połączenia nowe połączenie kończy ten
  proces i jego procesy potomne na serwerze, zanim cokolwiek zostanie znowu zapisane, więc serwer
  odrzuca żądania starego połączenia, które są jeszcze w drodze. Kończony jest tylko ten proces,
  sprawdzony po numerze i czasie uruchomienia; gdy program nie ma pewności, nie kończy niczego.
  Dziennik podaje, co zostało zakończone albo dlaczego nie.
- Gdy z serwera przez 15 sekund nic nie przychodzi, choć program na niego czeka, połączenie uznaje
  się za martwe i od razu nawiązuje na nowo (krótkie sprawdzenie po 5 sekundach odróżnia wolny
  serwer od martwej linii). W pierwszych trzech minutach po zerwaniu próby są co kilka sekund, potem
  co 10 sekund, a po dziesięciu minutach co 30 sekund. Wysyłanie wznawia się od ostatniej części
  potwierdzonej przez serwer.
- Sprawdzane jest też połączenie, na które nic nie czeka (bezczynne okno): gdy serwer przez
  15 sekund nie odpowiada, uznaje się je za utracone i nawiązuje ponownie. Po zmianie sieci (inna
  sieć Wi-Fi, podłączony lub odłączony kabel, VPN) i po wybudzeniu komputera wszystkie serwery są
  pytane od razu, a połączenie, które nie odpowie w ciągu 5 sekund, jest nawiązywane ponownie.
- To samo dotyczy sytuacji, gdy kabel sieciowy jest wyjęty na kilka minut albo serwer przechodzi w
  stan uśpienia: program próbuje dalej, a transfer jest kontynuowany, gdy tylko serwer znów jest
  osiągalny.
- Na serwerze bez powłoki lub bez niektórych narzędzi (`du`, `find`, `df`, `sha256sum`, np. BusyBox
  lub konto tylko do SFTP) wszystko odbywa się wyłącznie przez SFTP: rozmiary folderów i
  wyszukiwanie przez przechodzenie folderów, sumy kontrolne przez czytanie plików.
- Wadliwy lub złośliwy serwer nie zmusi programu do zapisu poza folderem docelowym: nazwy z `/`,
  `..` lub puste są odrzucane, znaki sterujące w nazwach są wyświetlane jako `\xNN`. Lista folderu z
  ponad 5 milionami elementów jest zatrzymywana, a plik, który serwer wysyła daleko ponad jego
  rozmiar, nie jest przyjmowany.
- **Ctrl+P** otwiera terminal systemowy (`$TERMINAL` lub `x-terminal-emulator`) w folderze panelu. Na
  serwerze uruchamia `ssh` do tego folderu z tym samym sprawdzaniem klucza serwera co RolidSCP
  (nieznany lub zmieniony klucz kończy połączenie). Zapisane hasło przekazuje jednorazowy pomocnik
  (`SSH_ASKPASS`), który odpowiada tylko na pytanie o hasło do tego serwera i tylko raz; gdy hasła
  są zablokowane, najpierw pyta o hasło główne, w przeciwnym razie ssh pyta samo. Przy serwerze
  produkcyjnym najpierw pyta o potwierdzenie. Hasło nigdy nie trafia do wiersza poleceń, pliku ani
  dziennika.
- Terminal idzie tą samą drogą co panel. Dla zapisanego serwera `ssh` nie czyta `~/.ssh/config`
  (`-F /dev/null`) i dostaje wszystkie ustawienia od programu: adres, port, użytkownika, klucz,
  serwery pośredniczące. Dla hosta z `~/.ssh/config` uruchamia `ssh` z nazwą tego hosta i plikiem,
  ale sprawdzanie kluczy przez program jest wcześniej w wierszu poleceń i wygrywa, także dla serwerów
  pośredniczących.
- Po połączeniu program pyta serwer o jego czas (`date -u +%s`, tylko tam, gdzie serwer ma powłokę,
  najwyżej 5 sekund). Gdy zegar serwera różni się o więcej niż minutę, wiersz na dole mówi o tym raz,
  pokazuje to dymek karty, a okna kopiowania i przenoszenia ostrzegają pod „Nadpisz tylko starsze”:
  pliki zmienione na tym serwerze mają czasy przesunięte o tyle samo. Ostrzeżenie można wyłączyć w
  **Ustawienia → Połączenia z serwerami**.
- **Ctrl+L** przełącza aktywny panel z powrotem na dysk lokalny.

## Podgląd plików (F3)

- **F3** otwiera plik w podglądzie, we własnym oknie (można otworzyć kilka naraz). Jest też w menu
  kontekstowym, w menu Plik i na pasku klawiszy. Podgląd nigdy niczego nie uruchamia i niczego nie
  wczytuje z zewnątrz: HTML, XML i SVG pokazuje jako tekst.
- Pliki dowolnej wielkości otwierają się od razu: czytana jest tylko część na ekranie. Plik na
  serwerze nie jest pobierany w całości, plik w archiwum jest najpierw rozpakowywany do pliku
  tymczasowego. Numery wierszy z **~** są przybliżone, dopóki wiersze nie zostaną policzone.
- **1**, **2** i **3** przełączają tekst, widok szesnastkowy i obraz; pliki binarne same pokazują się
  szesnastkowo.
- **W** zawija wiersze, **N** pokazuje numery wierszy, **Ctrl+G** przechodzi do wiersza, procentu lub
  pozycji, **Ctrl+Home** i **Ctrl+End** na początek i koniec. Menu Kodowanie i Podświetlanie zmieniają
  kodowanie i język podświetlania składni (wyłączone dla plików ponad 20 MB, zob.
  **Ustawienia → Ustawienia… → Podgląd (F3)**).
- **F** śledzi koniec rosnącego pliku, także na serwerze; przewinięcie w górę wstrzymuje śledzenie.
  Gdy plik się zmieni, pasek proponuje ponowne wczytanie. Utracone połączenie pokazuje pasek, a widok
  sam wraca do działania po jego przywróceniu.
- **Ctrl+F** lub **F7** szuka tekstu (wielkość liter, całe słowa, wyrażenie regularne); **F3** i
  **Shift+F3** przechodzą do następnego i poprzedniego wystąpienia. Cały plik jest przeszukiwany w
  tle; na serwerze szuka tam `grep`, jeśli się da, w przeciwnym razie plik jest czytany przez SFTP, a
  pasek wyszukiwania mówi, który sposób użyto.
- Zaznacza się myszą lub Shiftem i strzałkami; **Ctrl+C** kopiuje zaznaczenie (najwyżej 32 MB).
- Obrazy (JPEG, PNG, GIF także animowany, WebP, BMP): **F** dopasowuje obraz do okna, **0** pokazuje
  100 %, kółko przybliża, przeciąganie przesuwa, **R** i **L** obracają widok, strzałki i
  **PgUp**/**PgDn** pokazują poprzedni i następny obraz w folderze. Obraz z serwera jest pobierany
  tylko do 50 MB (można zmienić).
- **F4** edytuje plik jak w panelu; **Esc** lub **Q** zamyka podgląd.

## Edycja i otwieranie plików

- **F4** otwiera plik w edytorze zewnętrznym. Plik z serwera jest wysyłany z powrotem po każdym
  zapisie; jeśli w międzyczasie zmienił się na serwerze, zostaniesz zapytany, co zrobić.
- Lokalna kopia jest w prywatnym folderze na dysku (`~/.local/state/rolidscp/edit`, tylko dla
  ciebie) i jest usuwana po zakończeniu edycji. Wysyłanie, które nie powiedzie się z innego powodu
  niż utrata połączenia, jest powtarzane dwa razy, a potem zgłaszane. Czas ostatniego wysłania jest
  pokazywany z sekundami.
- Serwer bez atomowej zmiany nazwy dostaje zmieniony plik w krokach (oryginał jest najpierw
  odkładany na bok). Jeśli w międzyczasie przerwie się połączenie lub program, krok zostanie
  dokończony lub cofnięty przy następnym połączeniu z tym serwerem, a program poinformuje, których
  plików to dotyczyło.
- **Shift+F4** (także **Plik → Nowy plik…** i menu kontekstowe) tworzy nowy plik i otwiera go
  w zewnętrznym edytorze. Proponowana jest nazwa pod kursorem. Na tym komputerze pusty plik powstaje od
  razu, na serwerze dopiero przy pierwszym zapisie, więc zamknięcie edytora bez zapisu niczego nie
  tworzy. Istniejąca nazwa otwiera ten plik do edycji.
- **Shift+Enter** lub menu kontekstowe (prawy klik) oferuje **Otwórz za pomocą…**, uprawnienia
  (**Ctrl+Shift+A**) oraz kopiowanie nazwy, ścieżki lub adresu `sftp://` do schowka.
- Po zapisaniu w edytorze (**F4**, **Shift+F4**) rozmiar i data pliku na tym komputerze są aktualizowane
  w panelu.

## Archiwa

- **Alt+F5** pakuje zaznaczone elementy do zip, 7z, tar, tar.gz lub tar.zst, opcjonalnie z hasłem
  (zip i 7z).
- **Alt+F9** rozpakowuje archiwum do drugiego panelu, z ochroną przed niebezpiecznymi ścieżkami
  i bombami archiwalnymi. **Alt+Shift+F9** testuje archiwum.
- Pakowanie lub rozpakowywanie przerwane awarią albo zabiciem programu zostawia swój niedokończony
  plik `.filepart` tylko do następnego uruchomienia programu, które go usuwa.
- **Enter** na archiwum otwiera je jako folder tylko do odczytu; **F5** kopiuje z niego pliki.
- Czasy w zipie są zapisywane z dokładnością do sekundy i w UTC (jak robi to Info-ZIP), więc zgadzają
  się także w innej strefie czasowej. Zip z programu, który zapisuje tylko stary czas DOS (bez strefy
  czasowej, tylko parzyste sekundy), jest odczytywany w strefie czasowej tego komputera.

## Wyszukiwanie i sumy kontrolne

- **Ctrl+F7** (lub **Ctrl+F**) wyszukuje po nazwie (maska, tekst lub wyrażenie regularne) i po
  zawartości. Na serwerze wyszukiwanie w miarę możliwości odbywa się na nim za pomocą `find`
  i `grep`.
- Sumy kontrolne (MD5, SHA-1, SHA-256, SHA-512, BLAKE3, CRC32) są w menu Plik i w menu
  kontekstowym; można je zapisać w formacie `sha256sum -c`.

## Stan dysku (SMART)

- Plakietka w wierszu ze ścieżką pokazuje stan dysku: **OK**, **ostrzeżenie** (pomarańczowo) lub **stan
  krytyczny** (czerwono). Kliknięcie pokazuje zrozumiałe wyjaśnienie i zalecenie.
- Szczegóły pokazują model i numer seryjny, typ (HDD, SSD, NVMe), zużycie i szacowany pozostały czas
  życia, temperaturę, czas pracy, liczbę włączeń, nieoczekiwane wyłączenia, uszkodzone i niestabilne
  sektory, błędy transmisji (CRC; zwykle kabel lub złącze) i zapisane dane. Wszystkie atrybuty są w
  części Zaawansowane.
- Dane pochodzą z UDisks2 (bez uprawnień administratora) lub ze `smartctl`, jeśli działa bez nich.
  Są odczytywane w tle, najwyżej raz dziennie dla każdego dysku (zapisane w
  `~/.cache/rolidscp/smart.json`); **Wczytaj ponownie** odczytuje dysk od razu.
- Odczyt stanu nigdy nie pyta o hasło: każde zapytanie do UDisks2 mówi, by nie pytać, a bez uprawnień
  dane po prostu się nie wyświetlają. Gdy na ekranie jest inna sesja (na przykład po Ctrl+Alt+F8), nic
  nie jest odczytywane; plakietka zachowuje ostatni odczyt, a dysk zostanie odczytany ponownie po Twoim
  powrocie.
- Ostrzeżenie: zużycie SSD od 60 %, jakiekolwiek uszkodzone, niestabilne lub nieczytelne sektory,
  dysk twardy od 45 °C lub SSD od 60 °C. Stan krytyczny: zużycie od 95 %, ponad 50 uszkodzonych
  sektorów lub ich rosnąca liczba, dysk twardy od 55 °C lub SSD od 75 °C, krytyczne ostrzeżenie NVMe
  lub mała rezerwa, nieudany autotest. Temperatura jest sprawdzana co 5 minut.
- Sieciowe systemy plików, dyski wirtualne i adaptery USB bez SMART mają szary znaczek; jego podpowiedź
  i szczegóły mówią dlaczego.
- Znaczek to mała ikona pulsu: szara, gdy stan nie jest znany, zielona, gdy dysk jest w porządku,
  pomarańczowa lub czerwona z najpoważniejszym powodem obok (np. „Zużycie 87 %”, „Uszkodzone sektory”
  lub „61 °C”). Po najechaniu myszą pokazuje wszystkie powody. Pasek wolnego miejsca robi się
  pomarańczowy i czerwony przy tych samych progach co wolne miejsce w wierszu ze ścieżką.

## Ustawienia

- **Ustawienia → Ustawienia…** (**Ctrl+,**) otwiera ustawienia we własnym oknie. Po lewej jest drzewo
  sekcji: Wygląd (język i daty, czcionka, panele, schemat kolorów, kolory wg typu pliku, miniatury), Pliki (kopiowanie
  i przenoszenie, archiwa, przeciąganie i upuszczanie), Narzędzia (podgląd, edytor zewnętrzny) oraz Serwery i bezpieczeństwo
  (połączenia z serwerami, zapisane hasła).
- Pole na górze (**Ctrl+F**) znajduje ustawienie we wszystkich sekcjach naraz, po angielsku lub w
  języku okna, ze znakami diakrytycznymi lub bez; **Esc** czyści pole.
- **Zapisz** zapisuje i zamyka okno, **Zastosuj** zapisuje i zostawia je otwarte, **Anuluj** lub
  zamknięcie okna odrzuca zmiany. Zapis zmienia tylko to, co zmieniłeś w oknie: to, co w międzyczasie
  zmieniło się w menu lub w innym oknie programu, zostaje. Menu zachowują szybkie pozycje (limit
  prędkości, wybór przy konflikcie, automatyczne odświeżanie, edytor zewnętrzny); to te same
  ustawienia.
- Język domyślnie jest zgodny z systemem (`LC_ALL`, `LC_MESSAGES`, `LANG`). Można go wybrać
  w Ustawieniach i zmienia się od razu. Własne tłumaczenie `~/.config/rolidscp/lang/<language>.po`
  jest używane zamiast wbudowanego.

## Schematy kolorów <!-- schemes -->

- **Widok → Schemat kolorów** lub **Ustawienia → Schemat kolorów** wybiera wygląd okna: **Według
  systemu**, **Jasny**, **Ciemny** lub **FAR**. Wybór działa od razu i jest zapamiętywany.
- **Według systemu** podąża za preferencją środowiska pulpitu (jasny lub ciemny, przez portal pulpitu) i
  zmienia się razem z nią w trakcie działania programu. Bez preferencji lub bez portalu schemat jest
  jasny. Nowa instalacja zaczyna od Według systemu; ustawienia sprzed 0.9.4 pozostają przy Jasnym.
- **FAR** ma granatowe panele (#000080) z błękitnymi nazwami, żółte zaznaczone pliki i błękitny kursor
  (zaznaczony plik pod kursorem ma ciemnomorski kursor z żółtą nazwą), szare okna dialogowe, błękitne menu
  i czarny pasek na dole. Foldery są białe, programy zielone, archiwa purpurowe, obrazy i multimedia
  pomarańczowe. Karty są granatowe z błękitnym tekstem, aktywna błękitna z czarnym tekstem, a kolor
  karty widać tylko jako wąski pasek u góry karty; własne kolory według typu pliku nie są używane.
- W **Ciemnym** pasek kart nad panelem jest ciemny z lekkim odcieniem koloru karty; aktywna karta
  zachowuje swój kolor, pozostałe są ciemniejsze, a aktywny panel ma obramowanie w kolorze swojej karty.
- Serwer produkcyjny zachowuje czerwony pasek w każdym schemacie; w FAR czerwony jest też jego wiersz
  ścieżki.
- Kolory każdego schematu mają sprawdzony kontrast: tekst i podpowiedzi okien dialogowych co najmniej
  7 : 1, nazwy i kolorowy tekst 4,5 : 1, ikony i linie 3 : 1, plakietki 3 : 1 względem wiersza, na
  którym leżą. Czerwony pasek serwera produkcyjnego jest w Ciemnym jaśniejszy (#FF5555), aby wyróżniał
  się na ciemnej liście.

## Świąteczny wygląd <!-- holiday -->

- Od 20 grudnia do 6 stycznia (według daty tego komputera) ikona programu ma złotą Gwiazdę
  Betlejemską z ogonem: na oknie (pasek tytułu, pasek zadań, Alt+Tab), na przycisku RolidSCP na dole
  zamiast ⓘ i w oknie O programie, które zawsze pokazuje ikonę. Data jest sprawdzana raz na minutę,
  więc gwiazda pojawia się i znika o północy bez ponownego uruchomienia.
- **Widok → Świąteczny wygląd** lub **Ustawienia → Schemat kolorów → Świąteczny wygląd** wyłącza go
  i włącza; domyślnie jest włączony.
- Tam, gdzie środowisko pulpitu bierze ikonę zainstalowanego programu zamiast ikony okna, nie zmienia
  się: pod Waylandem, w menu aplikacji, na programach uruchamiających i dokach, na pliku AppImage, a w
  Cinnamonie i GNOME często także na pasku zadań i w Alt+Tab.

## Pliki i log

- Konfiguracja: `~/.config/rolidscp/` (czytelna tylko dla Ciebie).
- **Program uruchomiony dwa razy:** oba okna współpracują. Serwery, ustawienia i zapisane hasła
  zapisane w jednym oknie pojawiają się w drugim w ciągu kilku sekund, a gdy oba je zmieniają, nic
  nie ginie (tam, gdzie oba zmieniły to samo, obowiązuje późniejsza zmiana). Każde okno zapisuje
  własne karty; o tym, które karty otworzą się następnym razem, decyduje okno zamknięte jako
  ostatnie. Ulubione foldery dodane lub usunięte w jednym oknie pozostają takie, gdy drugie okno
  zapisuje.
- **Uszkodzony plik ustawień** (edytowany ręcznie, ucięty) nie kosztuje wszystkiego, co zawiera:
  używane jest to, co da się odczytać, resztę wymienia wiersz błędu, a plik w pierwotnym stanie
  zostaje obok jako `<nazwa>.damaged`. Powrót do starszej wersji i z powrotem zachowuje ustawienia
  (sprawdzone aż do 0.8.13); od 0.8.20 w plikach zostają też wartości, których starsza wersja nie
  zna.
- Log: `~/.local/state/rolidscp/rolidscp.log` (Pomoc → Otwórz log (diagnostyka logowania)). Nigdy nie
  zawiera haseł. Ostatni wiersz mówi, dlaczego program się zakończył; gdy nie dało się go zapisać
  (brak prądu, program zabity), zapisze to następne uruchomienie.
- **Serwer nie odpowiada, sprawdź sieć lub zaporę**: nazwy serwera nie udało się przetłumaczyć albo
  komputer serwera w ogóle nie odpowiedział na połączenie (nic nie wróciło, nawet odmowa). Zwykle nie
  działa sieć, adres jest błędny albo połączenie odrzuca zapora, także na tym komputerze (np.
  OpenSnitch). Każde połączenie, które uruchomisz, trafia do logu z adresem, pod który poszło, i
  krokiem, na którym się skończyło (tłumaczenie nazwy, połączenie TCP, proxy, wymiana kluczy,
  logowanie).
- AppImage można zaktualizować programem AppImageUpdate (lub `appimageupdatetool
  RolidSCP-<wersja>-x86_64.AppImage`): znajduje on najnowsze wydanie na GitHubie i pobiera tylko te
  części, które się zmieniły. Nowy AppImage zapisuje się obok starego pod nazwą wydania; stary
  zostaje.

## Wiersz poleceń

- `rolidscp --version` (lub `-V`) wypisuje wersję i commit, z którego ją zbudowano, i kończy.
- `rolidscp --help` (lub `-h`) wypisuje opcje i kończy.
- Żadna z nich nie otwiera okna ani nie tworzy żadnego pliku (ani logu, ani ustawień). Każda inna
  opcja lub argument wypisuje błąd i kończy z kodem 2 zamiast uruchamiać program.
