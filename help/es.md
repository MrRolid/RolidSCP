# Ayuda de RolidSCP

RolidSCP es un gestor de archivos de doble panel para discos locales y servidores SFTP. Cada panel
tiene pestañas; una pestaña es un lugar (una carpeta local o una carpeta de un servidor) con su
propio nombre y color. Todas las funciones están en los menús, y la mayoría también en la barra de
herramientas y en la barra de teclas de función de la parte inferior. La lista de todos los atajos
de teclado está en la segunda página de esta ventana.

**F10** abre la barra de menús sin ratón: **←** **→** pasan de un menú a otro, **↑** **↓** recorren los
elementos, **→** entra en un submenú, **Enter** elige un elemento, **Esc** cierra el menú.

Con un lector de pantalla (Orca), la lista lee el elemento bajo el cursor (su nombre, «carpeta» o el
tamaño, y si está seleccionado), y los botones y diálogos sus nombres.

## Paneles y pestañas

- **Tab** cambia entre el panel izquierdo y el derecho. El panel activo tiene un encabezado más
  marcado.
- **Enter** o un doble clic abre una carpeta, un archivo comprimido (como carpeta de solo lectura) o
  un archivo con su aplicación predeterminada. Los programas y scripts nunca se inician sin
  preguntar; los archivos de un servidor nunca se ejecutan. **Backspace** sube un nivel.
- **Ctrl+T** abre un menú para una pestaña nueva: carpeta personal, favoritos, servidores guardados y
  lugares recientes; escriba para filtrarlo. **Ctrl+W** cierra la pestaña, **Ctrl+Tab** cambia de
  pestaña. Con clic derecho en una pestaña: Duplicar, Renombrar, Color, Cerrar y Cerrar las demás
  pestañas; doble clic la renombra. La información sobre una pestaña muestra su servidor, dirección y
  ruta. **Ctrl+K** busca una pestaña o un servidor guardado por su nombre.
- Menús contextuales con el teclado: **Shift+F10** o la tecla **Menú** abre el menú del elemento bajo
  el cursor (en `..` o en una carpeta vacía, el menú de la carpeta), **Ctrl+Shift+F10** o
  **Ctrl+Menú** el menú de la pestaña activa. **↑ ↓** mueven, **→** abre un submenú (en Cambiar color,
  **↓** o **Tab** recorren los colores), **Enter** elige, **Esc** cierra. Ambos están también en la
  barra de menús: **Archivo → Menú contextual del elemento…** y **Configuración → Menú de la
  pestaña…**.
- **Ctrl+D** añade la carpeta a favoritos o la quita. Los favoritos y las carpetas recientes están en
  el menú del botón ★ de la barra (`*` cuando la barra está oculta); **Archivo → Carpetas favoritas…**
  permite nombrarlas y ordenarlas.
- En el menú **Ctrl+T** (y el botón **+** junto a las pestañas) los favoritos se muestran siempre:
  **＋ Añadir la carpeta actual** añade la carpeta del panel activo (también en un servidor), ✏ cambia el
  nombre de un favorito y 🗑 lo quita (haga clic otra vez para confirmar, **Esc** vuelve atrás).
- Empiece a escribir para filtrar la lista; **Esc** borra el filtro.
- **Ctrl+F1**, **Ctrl+F2** y **Ctrl+Shift+F1** cambian entre la lista breve, la lista detallada y
  las miniaturas. **Alt+←** y **Alt+→** van atrás y adelante en el historial de carpetas.
- Todos los diálogos funcionan igual: **Intro** pulsa el botón resaltado, **Esc** o ✕ cancela, **Tab**
  pasa de un campo a otro. Un diálogo se mueve arrastrando su barra de título; ⓘ muestra más ayuda.
- Las pestañas, los colores y las carpetas se guardan continuamente y se restauran en el siguiente
  inicio.
- Sobre cada panel hay una barra: una lista desplegable con las carpetas de la ruta desde la raíz
  (**Alt+↓**; flechas, **Intro**, **Esc**), en un panel local también con los discos de este ordenador
  y su tamaño; después Atrás, Adelante, Subir un nivel, Carpeta raíz (**`Ctrl+\`**), Carpeta personal
  (**Ctrl+H**), Actualizar y los favoritos (★). Dentro de un archivo comprimido la lista empieza por la
  carpeta en la que está; en los resultados de una búsqueda no está disponible. **Ver → Barra sobre los
  paneles** oculta la barra; los botones `/ .. ~ *` vuelven entonces a la fila de la ruta.
- Cada parte de la ruta es un botón: un clic abre esa carpeta (también en un servidor y dentro de un
  archivo comprimido; un clic en la carpeta en la que está la actualiza), el botón central la abre
  en una pestaña nueva junto a la actual y la parte bajo el ratón se resalta. Una ruta demasiado
  larga para la fila se acorta por la izquierda con «…» (un clic en ellos abre la lista desplegable
  de la ruta); la última parte siempre se ve entera. Para escribir una ruta, haga doble clic en la
  parte vacía de la fila, pulse el lápiz al final o pulse **Ctrl+G**.
- A la derecha, la fila de la ruta muestra el espacio libre del disco (una barra fina y «Libre: X de
  Y»), su sistema de archivos (ext4, btrfs, nfs4, fuse.sshfs…) y, en los discos de este ordenador,
  una insignia con el estado del disco; en un panel estrecho se omite primero «Libre:», luego el
  tamaño del disco y luego el sistema de archivos. Dentro de un archivo comprimido muestra el disco
  en el que está. Un clic abre los detalles.
- El espacio libre es el espacio del que usted dispone, el mismo número que muestra `df` («Avail»).
  Al pasar el ratón muestra el tamaño del disco, el porcentaje usado tal como lo calcula `df` y, si
  lo hay, el espacio reservado para el sistema, que solo el administrador puede usar. Por debajo del
  10 % del disco o de 25 GB (lo que sea menor) el texto es una insignia ámbar; por debajo del 5 %
  o de 10 GB, y siempre en 0, una roja. Donde ese color no destacaría sobre la fila de la ruta, la
  insignia se invierte: oscura con texto ámbar o blanca con texto rojo. El número se actualiza solo: en los discos de este ordenador
  cada 3 s (cada 10 s cuando la ventana no tiene el foco), en servidores y discos de red cada 30 s,
  y en cuanto termina una transferencia u otra operación del programa.
- Un clic derecho en el espacio vacío de la lista (o en `..`) ofrece **Archivo nuevo…**, **Nueva
  carpeta**, **Actualizar**, **Añadir carpeta a favoritos**, **Abrir terminal aquí** y **Propiedades
  del disco…** (espacio libre, sistema de archivos y estado del disco).
- En la lista detallada, unas líneas finas separan las columnas. Arrastre una línea entre los títulos de
  las columnas para cambiar el ancho de la columna de su derecha; un doble clic ajusta la columna a su
  contenido. Nombre ocupa el resto del panel, así que crece con una ventana más ancha; en un panel
  estrecho se ocultan Permisos y después Modificado. Los anchos se guardan por separado para el panel
  izquierdo y el derecho (también tras reiniciar); **Ver → Restablecer el ancho de las columnas** vuelve
  a los valores predeterminados. Un nombre o una extensión que no cabe termina en «…»; al pasar el ratón
  se ve completo.
- Las listas se mantienen al día solas. Una carpeta de este equipo muestra en un momento los cambios
  hechos por otros programas. Una carpeta en un servidor (o en un disco de red) se actualiza al volver a
  ella – otra pestaña, el otro panel o al volver a la ventana – si la lista tiene más de 5 segundos, y
  mientras la ventana está activa también cada 30 segundos (**Ver → Actualización automática**:
  desactivada, 10 s, 30 s, 1 min o 5 min; una carpeta con más de 20 000 elementos como mucho cada
  5 minutos). El cursor, las marcas, la posición de desplazamiento, el orden y los tamaños de carpeta
  calculados se mantienen. No se actualiza nada mientras cambia un nombre en la lista, arrastra o hay un
  diálogo abierto, y una conexión perdida no se reintenta. Tras sus propias operaciones se actualizan
  todas las pestañas que muestran la carpeta; **Ctrl+R** actualiza en el acto.

## Seleccionar archivos

- **Insert**, **Space** o **Ctrl+clic** marca un elemento; **Ctrl+A** marca todo o nada.
- **Shift+clic** marca los elementos desde el último pulsado o marcado hasta el que pulsa.
  **Shift** con **↑ ↓ PgUp PgDn Home End** marca desde allí hasta el cursor mientras se mueve;
  al volver atrás solo se desmarca lo que marcó este rango. **Herramientas → Seleccionar hasta el
  principio / Seleccionar hasta el final** hace lo mismo que **Shift+Home** y **Shift+End**. Un
  clic sin tecla mueve el cursor y conserva las marcas. El inicio del rango se vuelve a encontrar por
  su nombre tras una actualización, una ordenación o el filtro rápido; `..` nunca se marca. Arrastrar
  sigue copiando, y **Shift** pulsada al soltar los archivos los mueve (Shift+clic por sí solo nunca
  mueve nada).
- **Num+** marca un grupo según una máscara como `*.jpg;*.png`, **Alt+−** lo desmarca, **Alt+I**
  invierte la selección.
- Los diálogos de máscara de **Num+** y **Alt+−** recuerdan la última máscara y si
  **Incluir carpetas** está activado, cada uno por separado y también tras reiniciar. En un servidor
  marcado como de producción, **Incluir carpetas** siempre está desactivado al abrir el diálogo y lo
  que elija allí no se recuerda.
- La línea bajo la lista muestra cuántos elementos están marcados y su tamaño.
- **Alt+Space** (o **Shift+Space**) calcula el tamaño de la carpeta bajo el cursor o de las carpetas
  marcadas, **Alt+Shift+Enter** el de todas las carpetas del panel.

## Copiar, mover, renombrar

- **F5** copia los elementos marcados (o el que está bajo el cursor) a la carpeta del otro panel,
  **F6** los mueve. Ambos funcionan entre discos y servidores, también entre dos servidores.
- La carpeta de destino al copiar y mover se puede editar, elegir entre los destinos recientes o
  seleccionar con **Examinar…** (en el disco o en el servidor).
- Arrastre archivos con el ratón al otro panel, sobre una carpeta, sobre `..` o sobre una pestaña
  (manténgalos encima de una pestaña para cambiar a ella). Arrastrar copia, con **Shift** mueve, **Esc**
  cancela el arrastre. El diálogo Copiar o Mover siempre pregunta primero.
- Cuando un archivo ya existe en el destino, elija: omitir, sobrescribir solo los más antiguos,
  sobrescribir o reanudar una transferencia interrumpida. La opción predeterminada se puede
  establecer en el menú Configuración.
- Los archivos se escriben con un nombre temporal y se renombran cuando están completos, así que una
  transferencia interrumpida nunca deja un archivo a medias con el nombre real.
- Reanudar continúa solo un archivo parcial (`.filepart`) del mismo archivo de origen: su ruta,
  tamaño y fecha de modificación se guardan a su lado. Un archivo parcial de otro origen o de uno
  desconocido se deja intacto y se avisa; elija **Sobrescribir** para empezar de nuevo.
- Cuando el destino contiene el archivo parcial de un archivo que copia o mueve, el diálogo lo dice y
  **Reanudar** queda preseleccionado donde de otro modo lo estaría **Sobrescribir**, o donde el
  archivo mismo aún no está en el destino. Lo que usted elige no se cambia nunca.
- Un archivo de un disco local cuenta como modificado aunque su tamaño y su fecha de modificación sean
  iguales: el programa mira también su número en el disco (inodo) y la hora del último cambio de su
  estado, ambas horas en nanosegundos. Entonces no se reanuda y un movimiento no lo elimina. Los
  servidores solo indican el tamaño y segundos enteros.
- **Por qué a veces un archivo se envía de nuevo desde el principio:** tras una caída, un archivo
  interrumpido continúa desde su archivo parcial. Antes, la nueva conexión termina en el servidor la
  sesión de la conexión anterior, para que nada de lo que envió la conexión anterior pueda llegar
  tarde. Cuando eso no es posible (un servidor sin shell, por ejemplo una cuenta solo SFTP) y la
  conexión pasa por un proxy o un comando proxy, continuar no es seguro: el proxy aún puede entregar
  las últimas peticiones de la conexión anterior. El archivo se envía entonces de nuevo desde el
  principio con un nombre de archivo parcial propio (`nombre.r….filepart`); la cola y el registro lo
  indican. Los archivos parciales que quedan así se borran al final de la transferencia y en la
  siguiente conexión, pero solo los que el programa anotó y que siguen siendo como se anotaron. Una
  petición tardía aún puede dejar después un archivo parcial vacío; nunca se continúa. En esos
  servidores tampoco están protegidos contra peticiones tardías borrar, renombrar y crear carpetas
  justo después de una caída a través de un proxy.
- Cuando el disco de destino se llena o se agota la cuota de disco, la transferencia se detiene y lo
  indica; un archivo anterior con el mismo nombre queda como estaba y se conserva la parte escrita.
  Libere espacio y pulse **Reintentar** en la cola de transferencias: la transferencia continúa donde
  se detuvo. Un servidor a menudo solo informa "Failure"; el programa consulta entonces el espacio
  libre en el servidor.
- Antes de copiar, o de mover a otro disco o servidor, el programa cuenta el tamaño de los archivos
  (como máximo 3 s) y mira el espacio disponible en el destino. Si no caben, dice cuánto se necesita
  y cuánto hay disponible, y pregunta: **Cancelar** está preseleccionado y Enter cancela; **Copiar
  de todos modos** (**Mover de todos modos**) inicia la transferencia, por ejemplo cuando
  sobrescribe archivos y por eso necesita menos. Mover dentro del mismo disco es solo un cambio de
  nombre y no se comprueba.
- Mover entre discos o servidores elimina un archivo de origen solo si no cambió durante la
  transferencia (tamaño y fecha de modificación) y la copia tiene el mismo tamaño. Con **Verificar
  con suma de comprobación antes de eliminar el origen** (activado por defecto, también entre
  discos locales) la copia se escribe antes en el disco, se vuelve a leer desde allí y se compara; una
  diferencia se avisa y el origen se queda. La cola de transferencias nombra estos pasos
  (**Escribiendo la copia en el disco**, **Verificando antes de eliminar el original**, **Eliminando
  el original**) y el tiempo restante los incluye. Mientras tanto, el archivo está en los dos sitios.
  **Cancelar** antes de que empiece la eliminación conserva todos los originales; las copias
  terminadas también quedan en el destino. Para terminar, vuelva a mover los mismos elementos con
  **Reanudar una transferencia interrumpida**: no se copia nada de nuevo, solo se verifican las copias.
- **F2** o **Shift+F6** renombra directamente en la lista: se selecciona el nombre sin la extensión,
  **Enter** confirma, **Esc** cancela.
- **F7** crea una carpeta. **F8** mueve los archivos de los discos de este ordenador a la papelera
  del escritorio (con confirmación): los gestores de archivos la muestran y pueden restaurar los
  archivos; un archivo en otro disco va a la papelera propia de ese disco, y donde no la hay (un disco
  de solo lectura) no se elimina nada y el programa lo dice. **Shift+F8** elimina definitivamente; los
  archivos en un servidor siempre se eliminan definitivamente (la pregunta dice EN EL SERVIDOR). La
  papelera se puede desactivar en **Configuración → Copiar y mover**. La eliminación se ejecuta en la cola de
  transferencias con el número de elementos eliminados; **Cancelar** la detiene (lo ya eliminado sigue
  eliminado).
- Las tuberías (FIFO), sockets, dispositivos y enlaces simbólicos que no llevan a ninguna parte
  (falta el destino o es un bucle) no se copian: se omiten y se listan en el informe final, el resto
  de la copia continúa.
- Los nombres inusuales se copian con exactitud: saltos de línea, barra invertida, nombres de
  255 bytes y, en los discos de este equipo, también nombres que no son UTF-8 válido. La lista los
  muestra en una línea: caracteres de control como `\n` o `\t`, cada byte no válido como `\xFF`. Un
  nombre que no es UTF-8 válido no se puede enviar a un servidor (SFTP toma los nombres como texto);
  se informa.
- La cola de transferencias ejecuta hasta tres transferencias a la vez. El límite de velocidad está
  en el diálogo de copia. La velocidad de una transferencia aparece 2 s después de que se muevan los
  primeros bytes; el tiempo restante, cuando la velocidad es estable (tras 10 a 30 s).
- **Qué conserva una copia** además del contenido: los permisos (lectura, escritura, ejecución; setuid,
  setgid y sticky se omiten) y la hora de modificación. No conserva el propietario ni el grupo (la copia
  pertenece al usuario que la escribe), las ACL, los atributos extendidos (tampoco las etiquetas de
  SELinux ni las capabilities de archivo) ni los enlaces duros (cada enlace se convierte en un archivo
  propio). SFTP no puede transmitir ACL ni atributos extendidos. Un archivo sobrescrito se sustituye por
  uno nuevo, así que también desaparecen sus propias ACL y atributos; el archivo nuevo recibe lo que la
  carpeta da a los archivos nuevos (por ejemplo, una ACL predeterminada).
- **Las horas** se muestran en la zona horaria de este equipo, también las de los archivos de un
  servidor, sea cual sea la zona horaria del servidor. **Sobrescribir solo los más antiguos** compara
  las horas al segundo e independientemente de las zonas horarias. Una copia conserva la hora de su
  origen, así que un reloj del servidor mal puesto no afecta a los archivos copiados; sí afecta a los
  archivos modificados en el servidor, que reciben la hora del servidor: si su reloj va una hora
  adelantado, un archivo modificado allí parece una hora más reciente.
- **Arrastrar a otras aplicaciones** (X11): arrastre archivos o carpetas fuera de la ventana, por ejemplo
  a un gestor de archivos o a un editor. Los archivos locales se copian, con **Shift** se mueven. Los
  archivos de un servidor o de un archivo comprimido solo se copian: una aplicación que admite el guardado
  directo (XDS) los recibe descargados en su carpeta mediante la cola de transferencias; si no, primero se
  descargan en una carpeta temporal privada (por encima de 1 GiB se pregunta), que se borra cuando ya nada
  la usa y al salir. Algunas aplicaciones esperan los archivos solo unos 30 segundos, así que una descarga
  grande puede no llegar por esta vía. De vuelta sobre la ventana, el arrastre continúa dentro; **Esc** lo
  cancela. En Wayland, vea **Arrastrar y soltar en Wayland** más abajo.

## Arrastrar y soltar en Wayland <!-- wayland -->

- En Wayland todavía no se pueden arrastrar archivos a otros programas ni desde ellos (un gestor de
  archivos, un programa de correo, un chat), en ninguna dirección. La biblioteca de ventanas sobre la
  que está hecho el programa no tiene arrastrar y soltar en Wayland; su próxima versión lo tiene, y el
  programa la usará cuando esté lista. Arrastrar entre los paneles y las pestañas funciona.
- **La solución:** mostrar la ventana a través de XWayland, como una ventana X11. Arrastrar funciona
  entonces dondequiera que el escritorio pase el arrastre entre programas X11 y Wayland. GNOME lo hace
  en ambas direcciones (probado); en una prueba con KDE Plasma (KWin 6.3) se podían arrastrar archivos
  al programa, pero no fuera de él, igual que desde otros programas X11.
- Active **Configuración → Arrastrar y soltar → En Wayland, usar X11 (XWayland)** y vuelva a iniciar
  el programa. Está desactivado de forma predeterminada. O inícielo una vez así desde una terminal:
  `WAYLAND_DISPLAY= rolidscp` (deb y rpm), o `WAYLAND_DISPLAY= ./RolidSCP-0.9.1-x86_64.AppImage` con el
  nombre de su AppImage.
- **Lo que pierde:** el texto es menos nítido con escalado fraccionario (por ejemplo 125 % o 150 %):
  XWayland dibuja la ventana a escala 1 y el escritorio la estira; al 100 % y 200 % sigue nítido. Con
  monitores a escalas distintas la ventana tiene una sola escala para todos. **Otros programas X11
  pueden leer lo que escribe en la ventana, también la contraseña maestra**; una ventana Wayland
  mantiene los programas separados. El portapapeles y los métodos de entrada pasan por XWayland.
- La primera vez que arrastra archivos fuera de la ventana en Wayland, la línea de abajo de la ventana
  dice que no funciona; **Qué hacer…** abre esta parte de la ayuda. **Ayuda → Arrastrar y soltar en
  Wayland…** también la muestra, junto con lo que usa la ventana ahora.

## Servidores

- **Ctrl+O** abre el gestor de servidores. Introduzca el servidor como `host` o `user@host:port`,
  guárdelo con un nombre y un color de pestaña (**Guardar servidor**), y conéctese con **Enter**.
- **Duplicar…** bajo la lista de servidores guardados crea una copia con todos sus ajustes con un
  nombre nuevo («Web (copia)»). Si el servidor tiene una contraseña guardada, puede elegir si se copia
  también (para ello hace falta la contraseña maestra); por defecto no. Los cambios no guardados del
  formulario no se copian.
- Marque un servidor como **servidor de producción**: sus pestañas tienen un encabezado rojo y las
  acciones peligrosas piden confirmación una vez más (la eliminación no se puede confirmar con
  Enter).
- En un servidor de producción tampoco se pueden confirmar con Enter la copia, la subida, el
  movimiento ni la creación de una carpeta, y la copia nunca empieza con Sobrescribir (está
  preseleccionado Omitir existentes).
- **Conectar a través de** otro servidor guardado (un servidor de salto, ProxyJump en OpenSSH): el
  programa se conecta primero a ese servidor, con su propia clave o contraseña guardada, y desde allí
  al servidor de destino. La dirección del servidor de destino es entonces la que ve el servidor de
  salto, por ejemplo una dirección de su red local. Se comprueban las claves de ambos servidores, y
  una pregunta sobre una clave desconocida dice de cuál de ellos se trata. Un servidor de salto puede
  tener su propio servidor de salto (como máximo cuatro seguidos). Tras un corte, la conexión se
  restablece por el mismo camino, y el terminal (**Ctrl+P**) va por el mismo camino. Un servidor
  guardado por el que pasan otros no se puede borrar hasta que tengan otro camino.
- **Hosts de `~/.ssh/config`** (Configuración → Hosts de ~/.ssh/config…, o el grupo bajo los
  servidores guardados en el gestor de servidores): las entradas `Host` de su `~/.ssh/config` sin
  comodines, solo lectura. El archivo se vuelve a leer al abrir el gestor y en cada conexión, y nunca
  se modifica. Se usan `HostName`, `Port`, `User`, `IdentityFile`, `IdentitiesOnly`, `ProxyJump`,
  `ProxyCommand` (véase abajo), `HostKeyAlias`, `ConnectTimeout`, `UserKnownHostsFile` y `GlobalKnownHostsFile` (solo leídos), con
  `Host`, `Match` (`host`, `originalhost`, `user`, `localuser`, `all`) e `Include`, como en OpenSSH.
  Un bloque `Match exec` se omite (ejecutaría un comando), y los ajustes que debilitarían la
  comprobación de las claves del servidor (`StrictHostKeyChecking no`, `UserKnownHostsFile
  /dev/null`, algoritmos antiguos añadidos con `+`) se ignoran: el host muestra ⚠ y lo que se dejó
  fuera. Las demás palabras clave solo van al registro. **Guardar como servidor** convierte el host
  (y sus servidores de salto) en un servidor guardado normal; el archivo ya no lo cambia. Los
  servidores guardados nunca toman nada del archivo.
- **Comando de proxy** (ProxyCommand en OpenSSH): a un servidor guardado se puede llegar mediante un
  comando en lugar de una conexión directa, por ejemplo `nc -X connect -x proxy:3128 %h %p`. Se
  ejecuta con `sh -c` en este equipo (`%h`, `%p`, `%r` son la dirección, el puerto y el usuario,
  `%%` un signo de porcentaje), su salida de errores va al registro y explica una conexión fallida,
  y se termina cuando termina la conexión. Un comando que escriba en el gestor de servidores se
  ejecuta sin preguntar. Un `ProxyCommand` de `~/.ssh/config` se muestra con todo rellenado y solo
  se ejecuta después de que lo confirme; se recuerda exactamente ese texto y, si el archivo lo
  cambia, se le vuelve a preguntar (una reconexión nunca ejecuta por sí sola un comando cambiado).
  Un comando de proxy y **Conectar a través de** se excluyen, como en OpenSSH.
- **Varias vías a un servidor** (menú Configuración → Vías a este servidor…, o **Otras vías** en el
  gestor de servidores): a un servidor guardado se puede llegar por más de una vía, por ejemplo por
  su dirección en la red local y desde fuera a través de un servidor de salto o un proxy. Cada vía
  tiene su propia dirección y puerto y como mucho uno de: un servidor de salto, un proxy o un comando
  de proxy; el usuario, la clave y la contraseña son del servidor. Las vías se prueban en orden,
  primero la dirección de arriba; cada vía salvo la última tiene 3 segundos, y solo una vía que no se
  puede conectar pasa a la siguiente. La clave del servidor se comprueba en todas las vías con el
  nombre de la primera: una clave distinta en cualquier vía rechaza la conexión y no se prueba otra
  vía. La vía en uso se muestra en la barra sobre el panel y en la información de la pestaña; tras
  un corte la conexión empieza de nuevo por la primera vía. Los hosts de `~/.ssh/config` tienen la
  única vía que da el archivo.
- La terminal (Ctrl+P) de un servidor con varias vías va por la vía de la conexión del panel; sin
  conexión toma la primera vía que responde a una comprobación corta (3 segundos para cada una salvo
  la última), y ssh también comprueba la clave con el nombre de la primera vía.
- **Proxy** (SOCKS5 o HTTP CONNECT): en el gestor de servidores, un servidor guardado puede ir a
  través de un proxy: «el predeterminado de Configuración», «sin proxy» o uno propio (dirección, puerto y,
  opcionalmente, usuario y contraseña). El proxy predeterminado se configura en Configuración → **Proxy
  predeterminado…** (la sección Proxy predeterminado de la ventana de configuración, guardada con su Guardar, la contraseña solo en las contraseñas guardadas); las conexiones rápidas también lo usan. El proxy resuelve el nombre del
  servidor, así que también funcionan los nombres que solo conoce su red. Solo la primera conexión
  que sale de este equipo pasa por él: el propio servidor o el primer servidor de salto. No se usan
  las variables de entorno `ALL_PROXY` ni `https_proxy`. La contraseña del proxy se guarda solo en
  las contraseñas guardadas (tras la contraseña maestra); un proxy HTTP la recibe sin cifrar, por
  eso la contraseña de un proxy HTTP solo se guarda tras confirmar una advertencia. El terminal
  (Ctrl+P) sigue el mismo camino: ssh recibe este programa como su `ProxyCommand`, y la contraseña
  guardada del proxy se le pasa como una contraseña de ssh, nunca en una línea de comandos. Un proxy
  no se puede combinar con un comando proxy; los hosts de `~/.ssh/config` toman su camino del
  archivo.
- La clave del servidor se comprueba con dos listas: la lista propia de servidores conocidos del
  programa (`~/.config/rolidscp/known_hosts`) y `~/.ssh/known_hosts`, que el programa solo lee y nunca
  cambia. Una clave nueva solo se añade a la lista del programa después de que usted confirme su
  huella; una clave cambiada se rechaza, igual que una clave marcada con `@revoked`. Cuando las dos
  listas no coinciden sobre un servidor (una tiene la clave que envió el servidor, la otra una
  distinta), el programa no se conecta e indica ambas líneas: pregunte al administrador del servidor
  qué clave es la correcta y borre la línea equivocada. La lista de todo el sistema
  `/etc/ssh/ssh_known_hosts`, que mantiene el administrador, se lee como tercera lista (también
  desde el terminal) y nunca se cambia; si no se puede leer, se omite.
- El inicio de sesión prueba ssh-agent, sus claves y después la contraseña. Las contraseñas
  guardadas se conservan cifradas, protegidas por una contraseña maestra.
- Las contraseñas guardadas se vuelven a bloquear un tiempo ajustable después de su último uso
  (Configuración → Contraseña maestra (contraseñas guardadas) → Bloquear automáticamente, 60 segundos
  por defecto); la barra de estado muestra el tiempo restante. Al bloquear también se olvidan las
  contraseñas guardadas para reconectar.
- Si se pierde la conexión, RolidSCP vuelve a conectarse solo y las transferencias interrumpidas
  continúan. Una transferencia sigue mientras avance entre los cortes; tras cinco cortes seguidos
  sin avanzar se detiene y puede iniciarla de nuevo desde la cola.
- Justo después de conectar, el programa averigua qué proceso del servidor atiende la conexión (una
  orden corta, solo donde el servidor tiene shell). Tras una caída, la nueva conexión termina ese
  proceso y sus hijos en el servidor antes de volver a escribir nada, de modo que el servidor rechaza
  las peticiones de la conexión anterior que aún estén en camino. Solo se termina ese proceso,
  comprobado por su número y su hora de inicio; cuando el programa no está seguro, no termina nada. El
  registro indica qué se terminó o por qué no.
- Si no llega nada del servidor durante 15 segundos mientras el programa lo espera, la conexión se
  considera muerta y se vuelve a establecer enseguida (una breve comprobación a los 5 segundos
  distingue un servidor lento de una línea muerta). En los tres primeros minutos tras un corte se
  intenta cada pocos segundos, luego cada 10 segundos y, pasados diez minutos, cada 30 segundos. Una
  subida continúa desde la última parte que el servidor confirmó.
- También se vigila una conexión que nada espera (una ventana inactiva): si el servidor no responde
  durante 15 segundos, se da por perdida y se vuelve a establecer. Tras un cambio de red (otra Wi-Fi,
  un cable conectado o desconectado, una VPN) y cuando el equipo despierta de la suspensión, se
  pregunta a todos los servidores en el acto, y una conexión que no responde en 5 segundos se vuelve a
  establecer.
- Lo mismo vale cuando el cable de red está desconectado durante minutos o el servidor se suspende:
  el programa sigue intentándolo y la transferencia continúa en cuanto el servidor vuelve a estar
  accesible.
- En un servidor sin shell o sin algunas herramientas (`du`, `find`, `df`, `sha256sum`, por ejemplo
  BusyBox o una cuenta solo SFTP) todo se hace solo por SFTP: los tamaños de carpeta y la búsqueda
  recorriendo las carpetas, las sumas de comprobación leyendo los archivos.
- Un servidor defectuoso o malicioso no puede hacer que el programa escriba fuera de la carpeta de
  destino: los nombres con `/`, `..` o vacíos se rechazan y los caracteres de control de los nombres
  se muestran como `\xNN`. Un listado de carpeta de más de 5 millones de elementos se detiene, y un
  archivo que el servidor envía mucho más allá de su tamaño no se acepta.
- **Ctrl+P** abre el terminal del sistema (`$TERMINAL` o `x-terminal-emulator`) en la carpeta del
  panel. En un servidor ejecuta `ssh` a esa carpeta, con la misma comprobación de la clave del
  servidor que RolidSCP (una clave desconocida o cambiada termina la conexión). Una contraseña
  guardada la pasa un ayudante de un solo uso (`SSH_ASKPASS`) que solo responde a la pregunta por la
  contraseña de ese servidor, una vez; si las contraseñas están bloqueadas, primero se pide la
  contraseña maestra; si no, ssh la pide él mismo. En un servidor de producción se pide confirmación
  antes. La contraseña nunca pasa por una línea de comandos, un archivo ni el registro.
- El terminal va por el mismo camino que el panel. Para un servidor guardado `ssh` no lee
  `~/.ssh/config` (`-F /dev/null`) y recibe todos los ajustes del programa: dirección, puerto,
  usuario, clave, servidores de salto. Para un host de `~/.ssh/config` ejecuta `ssh` con el nombre de
  ese host y el archivo, pero la comprobación de claves del programa va primero en la línea de
  comandos y prevalece, también para los servidores de salto.
- Tras conectar, el programa pregunta al servidor su hora (`date -u +%s`, solo donde el servidor tiene
  shell, 5 segundos como máximo). Si el reloj del servidor se desvía más de un minuto, la línea
  inferior lo indica una vez, la información de la pestaña lo muestra y los diálogos de copiar y mover
  avisan bajo «Sobrescribir solo más antiguos»: los archivos modificados en ese servidor tienen fechas
  desfasadas lo mismo. El aviso se puede desactivar en **Configuración → Conexiones a servidores**.
- **Ctrl+L** devuelve el panel activo al disco local.

## Ver archivos (F3)

- **F3** abre el archivo en el visor, una ventana propia (se pueden abrir varias a la vez). También
  está en el menú contextual, en el menú Archivo y en la barra de teclas. El visor nunca ejecuta nada
  ni carga nada de fuera: HTML, XML y SVG se muestran como texto.
- Los archivos de cualquier tamaño se abren al instante: solo se lee la parte que está en pantalla. Un
  archivo de un servidor no se descarga entero; un archivo dentro de un comprimido se extrae primero a
  un archivo temporal. Los números de línea con **~** son estimados hasta que se cuentan las líneas.
- **1**, **2** y **3** cambian entre texto, hexadecimal e imagen; los archivos binarios se muestran en
  hexadecimal por sí solos.
- **W** ajusta las líneas, **N** muestra los números de línea, **Ctrl+G** va a una línea, un porcentaje
  o una posición, **Ctrl+Home** y **Ctrl+End** van al principio y al final. Los menús Codificación y
  Resaltado cambian la codificación y el lenguaje del resaltado de sintaxis (desactivado en archivos
  de más de 20 MB, véase **Configuración → Configuración… → Visor (F3)**).
- **F** sigue el final de un archivo que crece, también en un servidor; desplazarse hacia arriba lo
  pausa. Cuando el archivo cambia, una barra ofrece recargarlo. Una conexión perdida se indica con una
  barra y la vista continúa sola cuando vuelve.
- **Ctrl+F** o **F7** busca texto (mayúsculas, palabras completas, expresión regular); **F3** y
  **Shift+F3** van a la coincidencia siguiente y anterior. Se busca en todo el archivo en segundo
  plano; en un servidor busca allí `grep` cuando es posible y, si no, el archivo se lee por SFTP; la
  barra de búsqueda indica cuál.
- Se selecciona con el ratón o con Shift y las flechas; **Ctrl+C** copia la selección (32 MB como
  máximo).
- Imágenes (JPEG, PNG, GIF también animado, WebP, BMP): **F** ajusta la imagen a la ventana, **0** la
  muestra al 100 %, la rueda hace zoom, arrastrar la mueve, **R** y **L** giran la vista, las flechas
  y **PgUp**/**PgDn** muestran la imagen anterior y la siguiente de la carpeta. Una imagen de un
  servidor solo se descarga hasta 50 MB (ajustable).
- **F4** edita el archivo como en el panel; **Esc** o **Q** cierra el visor.

## Editar y abrir archivos

- **F4** abre el archivo en un editor externo. Un archivo de un servidor se vuelve a subir tras cada
  guardado; si mientras tanto ha cambiado en el servidor, se le pregunta qué hacer.
- La copia local se guarda en una carpeta privada en el disco (`~/.local/state/rolidscp/edit`, solo
  para usted) y se elimina al terminar la edición. Una subida que falla por otro motivo que una
  conexión perdida se reintenta dos veces y luego se avisa. La hora de la última subida se muestra
  con segundos.
- Un servidor sin cambio de nombre atómico recibe un archivo modificado por pasos (el original se
  aparta primero). Si la conexión o el programa se interrumpen entre medias, el paso se completa o
  se deshace en la siguiente conexión a ese servidor, y se le indica a qué archivos afectó.
- **Shift+F4** (también **Archivo → Archivo nuevo…** y el menú contextual) crea un archivo nuevo y lo
  abre en el editor externo. Se propone el nombre bajo el cursor. En este equipo el archivo vacío se crea
  enseguida; en un servidor se crea al guardarlo por primera vez, así que cerrar el editor sin guardar no
  crea nada. Un nombre existente abre ese archivo para editarlo.
- **Shift+Enter** o el menú contextual (clic derecho) ofrecen **Abrir con…**, los permisos
  (**Ctrl+Shift+A**) y copiar el nombre, la ruta o la dirección `sftp://` al portapapeles.
- Después de guardar en el editor (**F4**, **Shift+F4**), el tamaño y la fecha de un archivo de este
  equipo se actualizan en el panel.

## Archivos comprimidos

- **Alt+F5** comprime los elementos marcados en zip, 7z, tar, tar.gz o tar.zst, opcionalmente con
  contraseña (zip y 7z).
- **Alt+F9** extrae un archivo comprimido en el otro panel, con protección contra rutas peligrosas y
  bombas de compresión. **Alt+Shift+F9** prueba un archivo comprimido.
- Un empaquetado o una extracción interrumpidos por un fallo o por matar el programa dejan su
  archivo `.filepart` sin terminar solo hasta el siguiente inicio del programa, que lo borra.
- **Enter** sobre un archivo comprimido lo abre como carpeta de solo lectura; **F5** copia archivos
  fuera de él.
- Las horas en un zip se guardan al segundo y en UTC (como hace Info-ZIP), así que son correctas también
  en otra zona horaria. Un zip de un programa que solo escribe la antigua hora DOS (sin zona horaria,
  solo segundos pares) se lee en la zona horaria de este equipo.

## Búsqueda y sumas de comprobación

- **Ctrl+F7** (o **Ctrl+F**) busca por nombre (máscara, texto o expresión regular) y por contenido.
  En un servidor la búsqueda se ejecuta allí con `find` y `grep` cuando es posible.
- Las sumas de comprobación (MD5, SHA-1, SHA-256, SHA-512, BLAKE3, CRC32) están en el menú Archivo y
  en el menú contextual; se pueden guardar en el formato de `sha256sum -c`.

## Estado del disco (SMART)

- La insignia de la fila de la ruta muestra el estado del disco: **OK**, **aviso** (naranja) o
  **crítico** (rojo). Un clic muestra una explicación clara y una recomendación.
- Los detalles muestran el modelo y el número de serie, el tipo (HDD, SSD, NVMe), el desgaste y la
  vida restante estimada, la temperatura, el tiempo de funcionamiento, los encendidos, los apagados
  inesperados, los sectores defectuosos e inestables, los errores de transferencia (CRC; normalmente
  un cable o un conector) y los datos escritos. Todos los atributos están en la sección Avanzado.
- Los datos vienen de UDisks2 (sin permisos de administrador) o de `smartctl` cuando funciona sin
  ellos. Se leen en segundo plano, como mucho una vez al día por disco (guardados en
  `~/.cache/rolidscp/smart.json`); **Volver a cargar** lee el disco ahora.
- La lectura del estado nunca pide una contraseña: cada petición a UDisks2 indica que no pregunte y, sin
  el permiso, el dato simplemente no se muestra. Mientras otra sesión está en pantalla (por ejemplo tras
  Ctrl+Alt+F8), no se lee nada; la insignia conserva su última lectura y el disco se vuelve a leer
  cuando usted regresa.
- Aviso: desgaste de un SSD a partir del 60 %, cualquier sector defectuoso, inestable o ilegible, un
  disco duro a partir de 45 °C o un SSD a partir de 60 °C. Crítico: desgaste a partir del 95 %, más
  de 50 sectores defectuosos o un número creciente, un disco duro a partir de 55 °C o un SSD a partir
  de 75 °C, un aviso crítico de NVMe o poca reserva, una autoprueba fallida. La temperatura se
  comprueba cada 5 minutos.
- Los sistemas de archivos de red, los discos virtuales y los adaptadores USB sin SMART tienen una
  insignia gris; su descripción y los detalles dicen por qué.
- La insignia es un pequeño icono de pulso: gris cuando el estado no se conoce, verde cuando el disco
  está bien, naranja o rojo con el motivo más grave al lado (por ejemplo «Desgaste 87 %», «Sectores
  defectuosos» o «61 °C»). Al pasar el ratón muestra todos los motivos. La barra del espacio libre
  se vuelve naranja y roja en los mismos umbrales que el espacio libre de la fila de la ruta.

## Configuración

- **Configuración → Configuración…** (**Ctrl+,**) abre la configuración en su propia ventana. A la
  izquierda hay un árbol de secciones: Apariencia (idioma y fechas, fuente, paneles, esquema de colores, colores por tipo
  de archivo, miniaturas), Archivos (copiar y mover, archivos comprimidos, arrastrar y soltar), Herramientas (visor,
  editor externo) y Servidores y seguridad (conexiones a servidores, contraseñas guardadas).
- El campo de arriba (**Ctrl+F**) busca un ajuste en todas las secciones a la vez, en inglés o en el
  idioma de la ventana, con o sin tildes; **Esc** vacía el campo.
- **Guardar** guarda y cierra la ventana, **Aplicar** guarda y la deja abierta, **Cancelar** o cerrar
  la ventana descarta los cambios. Al guardar solo cambia lo que usted modificó en la ventana: lo que
  se cambió mientras tanto en los menús o en otra ventana del programa se conserva. Los menús
  mantienen sus elementos rápidos (límite de velocidad, opciones en conflictos, actualización
  automática, editor externo); son los mismos ajustes.
- De forma predeterminada el idioma sigue al sistema (`LC_ALL`, `LC_MESSAGES`, `LANG`). Se puede
  elegir en Configuración y cambia al instante. Su propia traducción
  `~/.config/rolidscp/lang/<language>.po` se usa en lugar de la integrada.

## Esquemas de colores <!-- schemes -->

- **Ver → Esquema de colores** o **Configuración → Esquema de colores** elige el aspecto de la ventana:
  **Según el sistema**, **Claro**, **Oscuro** o **FAR**. La elección se aplica al instante y se recuerda.
- **Según el sistema** sigue la preferencia del escritorio (claro u oscuro, a través del portal del
  escritorio) y cambia con ella mientras el programa está abierto. Sin preferencia o sin portal el
  esquema es claro. Una instalación nueva empieza con Según el sistema; la configuración anterior a 0.9.4
  se queda en Claro.
- **FAR** tiene paneles azul marino (#000080) con nombres en cian, archivos marcados en amarillo y un
  cursor cian (un archivo marcado bajo el cursor tiene un cursor verde azulado oscuro con el nombre en
  amarillo), diálogos grises, menús cian y una barra negra abajo. Las carpetas son blancas, los programas
  verdes, los archivos comprimidos magenta, las imágenes y los medios naranjas. Las pestañas son azul
  marino con texto cian, la activa cian con texto negro, y el color de una pestaña se ve solo como una
  franja estrecha en su parte superior; no se usan los colores propios por tipo de archivo.
- En **Oscuro** la tira de pestañas sobre un panel es oscura con un toque del color de la pestaña; la
  pestaña activa conserva su color, las demás son más oscuras y el panel activo tiene un borde de ese color.
- Un servidor de producción mantiene su franja roja en todos los esquemas; en FAR también su fila de ruta
  es roja.
- Los colores de cada esquema tienen el contraste comprobado: texto y ayudas de los diálogos al menos
  7 : 1, nombres y texto de color 4,5 : 1, iconos y líneas 3 : 1, insignias 3 : 1 frente a la fila en
  la que están. La franja roja de un servidor de producción es más clara en Oscuro (#FF5555) para que
  destaque sobre la lista oscura.

## Aspecto festivo <!-- holiday -->

- Del 20 de diciembre al 6 de enero (según la fecha de este ordenador) el icono del programa tiene una
  estrella de Belén dorada con cola: en la ventana (barra de título, barra de tareas, Alt+Tab), en el
  botón RolidSCP de abajo en lugar de ⓘ y en Acerca de, que siempre muestra el icono. La fecha se
  comprueba una vez por minuto, así que la estrella llega y se va a medianoche sin reiniciar.
- **Ver → Aspecto festivo** o **Configuración → Esquema de colores → Aspecto festivo** lo desactiva y
  activa; está activado por defecto.
- Donde el escritorio toma el icono del programa instalado en lugar del icono de la ventana, no cambia:
  en Wayland, en el menú de aplicaciones, en lanzadores y docks, en el archivo AppImage y en Cinnamon y
  GNOME a menudo también en la barra de tareas y en Alt+Tab.

## Archivos y registro

- Configuración: `~/.config/rolidscp/` (legible solo por usted).
- **El programa iniciado dos veces:** las dos ventanas trabajan juntas. Los servidores, los ajustes
  y las contraseñas guardadas que guarda una ventana aparecen en la otra en pocos segundos, y si
  ambas los cambian no se pierde nada (donde ambas cambiaron lo mismo, vale el cambio posterior).
  Cada ventana guarda sus propias pestañas; la ventana que se cierra en último lugar decide qué
  pestañas se abren la próxima vez. Las carpetas favoritas añadidas o quitadas en una ventana siguen
  así cuando la otra ventana guarda.
- **Un archivo de ajustes dañado** (editado a mano, cortado) no cuesta todo lo que contiene: se usa
  lo que se puede leer, el resto se nombra en la línea de error y el archivo tal como estaba se
  conserva al lado como `<nombre>.damaged`. Volver a una versión anterior y regresar conserva los
  ajustes (probado hasta la 0.8.13); desde la 0.8.20, los valores que la versión anterior no conoce
  permanecen en los archivos.
- Registro: `~/.local/state/rolidscp/rolidscp.log` (menú Ayuda → Abrir registro (diagnóstico de
  inicio de sesión)). Nunca contiene contraseñas. La última línea dice por qué terminó el programa; si no
  se pudo escribir (un corte de luz, un programa matado), lo anota el siguiente inicio.
- **El servidor no responde, compruebe la red o un cortafuegos**: no se pudo resolver el nombre del
  servidor, o el equipo del servidor no respondió en absoluto a la conexión (no volvió nada, ni
  siquiera un rechazo). Normalmente la red no funciona, la dirección es incorrecta o un cortafuegos
  descarta la conexión, también uno de este equipo (como OpenSnitch). Cada conexión que inicia queda
  en el registro con la dirección a la que fue y el paso en el que terminó (resolución del nombre,
  conexión TCP, proxy, intercambio de claves, inicio de sesión).
- El AppImage se puede actualizar con AppImageUpdate (o `appimageupdatetool
  RolidSCP-<versión>-x86_64.AppImage`): encuentra la versión más reciente en GitHub y descarga solo
  las partes que han cambiado. El nuevo AppImage se guarda junto al anterior con el nombre de la
  versión; el anterior se conserva.

## Línea de órdenes

- `rolidscp --version` (o `-V`) muestra la versión y el commit del que se compiló, y termina.
- `rolidscp --help` (o `-h`) muestra las opciones y termina.
- Ninguna de las dos abre una ventana ni crea ningún archivo (ni registro ni ajustes). Cualquier otra
  opción o argumento muestra un error y termina con el código 2 en lugar de iniciar el programa.
