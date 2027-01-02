# Ayuda

Cómo usar Scriibe y para qué sirve cada cosa. Los botones **→** abren el ajuste correspondiente; el **?** de cada tarjeta abre la explicación que le corresponde.

## Primeros pasos {#start}

Scriibe escribe por ti en cualquier aplicación: mantienes una tecla, hablas, sueltas, y el texto, limpio y puntuado, se pega donde está tu cursor.

**¿Primera vez?** Sigue mejor «Instalar Scriibe paso a paso», más abajo: ahí se explica cada palabra.

1. **Instala Scriibe y deja que lo ponga todo en su sitio.** En el primer arranque, Inicio mide tu ordenador y propone lo que le conviene: el programa de transcripción, el de la puesta en limpio y sus modelos, cada uno con su tamaño y su origen. Un solo botón, «Instalar todo», es tu acuerdo para toda la lista: sin él no se descarga nada, y cada archivo se comprueba al recibirlo.
2. **Permite y prueba.** Mientras se descarga, Inicio te guía por los permisos del sistema{{if mac}} (micrófono, monitorización de entrada, accesibilidad){{/if}}{{if windows}} (el micrófono){{/if}}{{if linux}} (las ventanas de GNOME){{/if}}, y luego te hace dictar una primera frase en su propia ventana.
3. **Dicta.** Haz clic en un documento, mantén **{{dictate}}**, di una frase, suelta: se escribe.

[→ Inicio](tab:dashboard) [→ Motores y modelos](tab:engines) [→ La tecla y el micrófono](tab:dictate#dictee)

La ventana tiene once páginas, ordenadas en cuatro grupos en el menú de la izquierda: **Usar** (Inicio, Historial), **Mi dictado** (Dictar, Estilo de escritura, Diccionario, Comandos de voz), **Configurar** (Motores y modelos, Perfil, Apariencia, Datos y sistema) y **Avanzado** (Pruebas de rendimiento); la **Ayuda** está abajo. Al principio, el menú muestra solo una parte (la vista «Esencial»): «Mostrar todo (vista avanzada)», encima de «Ayuda», muestra el resto. Cada tarjeta se pliega con un clic en su título (el pliegue se recuerda) y su botón «?» abre la sección de la Ayuda que le corresponde. Apariencia: tema claro, oscuro o automático (el del sistema), idioma de la interfaz, y las casillas «Logotipo animado» y «Onda animada de Inicio» (tarjeta «Animaciones»: el cursor del logotipo parpadea despacio, la onda de Inicio ondula; sin marcar, o si el sistema reduce las animaciones, se quedan fijos). Inicio te saluda por tu nombre: por defecto el de la cuenta del ordenador (en Windows, el nombre de inicio de sesión), modificable en Perfil, tarjeta «Nombre y género» (déjalo vacío para usar el de la cuenta).

> Para comprobar el micrófono y ver lo que oye Whisper, lee una frase del banco de dictado (Pruebas de rendimiento): muestra el nivel del micrófono antes de ir a dictar en una aplicación de verdad.

[→ Volver a abrir el asistente de primer inicio](action:assistant)

### Instalar Scriibe paso a paso

Este recorrido está escrito para alguien que nunca ha instalado este tipo de programa: no hace falta saber de informática. Haz los pasos en orden, uno a uno. Cada paso termina con «**Lo has logrado cuando…**»: si no es así, no pases al siguiente y mira el apartado «Problemas frecuentes». **Si lees esto dentro de Scriibe, los pasos 1 a 3 ya están hechos**: empieza por el paso 4.

{{if windows}}**Lo que necesitas**: un PC con Windows 10 u 11, una conexión a Internet y un micrófono. Cuenta un cuarto de hora, sobre todo de espera durante las descargas. No hace falta ninguna cuenta ni derechos de administrador. El mismo recorrido, con más detalles, está en la guía «Install Scriibe on Windows» (en inglés), en https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_WINDOWS.en.md{{/if}}{{if mac}}**Lo que necesitas**: un Mac con chip Apple (M1 o posterior, mira menú Apple → «Acerca de este Mac») con macOS 14 o posterior, una conexión a Internet y un micrófono (el del Mac basta). Cuenta un cuarto de hora, sobre todo de espera durante las descargas. El mismo recorrido, con más detalles, está en la guía «Install Scriibe on a Mac» (en inglés), en https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_MACOS.en.md{{/if}}{{if linux}}**Lo que necesitas**: un PC con Ubuntu 25.04 o posterior, con su escritorio de origen (GNOME), una conexión a Internet y un micrófono. Cuenta un cuarto de hora, sobre todo de espera durante las descargas. El mismo recorrido, con más detalles y los mensajes de error conocidos, está en la guía «Install Scriibe on Linux» (en inglés), en https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_LINUX.en.md{{/if}}

**Paso 1 — Descargar el instalador.** Scriibe se descarga desde una sola dirección, la de su autor: https://github.com/scarou/Scriibe. No lo cojas en ningún otro sitio.

{{if windows}}1. Abre tu navegador (Edge, Chrome…) y escribe esta dirección: https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-windows-setup.exe
2. Si el navegador pide confirmar la descarga («Conservar», a veces detrás de los tres puntos «…»), acepta.

**Lo has logrado cuando** el archivo «Scriibe-windows-setup» está en tu carpeta Descargas. Windows suele ocultar el final de los nombres: el archivo puede llamarse solo «Scriibe-windows-setup» (tipo «Aplicación»).{{/if}}{{if mac}}1. Abre tu navegador (Safari, por ejemplo) y escribe esta dirección: https://github.com/scarou/Scriibe/releases/latest/download/Scriibe-macos.dmg (una página pública, sin cuenta).
2. El archivo llega a tu carpeta Descargas.

**Lo has logrado cuando** el archivo «Scriibe-macos.dmg» está en tu carpeta Descargas. Un archivo «.dmg» es una imagen de disco: una especie de memoria USB virtual que contiene la aplicación.{{/if}}{{if linux}}1. Abre tu navegador y escribe esta dirección: https://github.com/scarou/Scriibe/releases/latest/download/installer-scriibe-linux.sh
2. Si el navegador pregunta qué hacer con el archivo, elige guardarlo.

**Lo has logrado cuando** el archivo «installer-scriibe-linux.sh» está en tu carpeta Descargas. Es un pequeño script: una lista de órdenes que puedes leer antes de ejecutarla.{{/if}}

**Paso 2 — Instalar Scriibe.**

{{if windows}}1. Abre el Explorador de archivos (el icono de carpeta amarilla en la barra de tareas), haz clic en «Descargas» a la izquierda y luego doble clic en «Scriibe-windows-setup».
2. Si aparece una ventana azul «Windows protegió su PC», haz clic en «Más información» y luego en «Ejecutar de todas formas». Windows avisa porque Scriibe no tiene una firma de pago; solo ocurre una vez.
3. Haz clic en «Siguiente» (no hay botón «Instalar»): no se pide contraseña ni derechos de administrador.
4. Deja marcada la casilla «Ejecutar Scriibe» y haz clic en «Finalizar».

**Lo has logrado cuando** se cierra la última ventana del instalador y se abre Scriibe.{{/if}}{{if mac}}1. Abre el Finder (el icono con forma de cara azul y blanca, abajo en la pantalla) y haz clic en «Descargas» a la izquierda.
2. Haz doble clic en el archivo «Scriibe-macos.dmg»: se abre una ventana con Scriibe y la carpeta «Aplicaciones».
3. Arrastra Scriibe sobre «Aplicaciones» (mantén el clic, mueve, suelta).

**Lo has logrado cuando** ves «Scriibe» al abrir la carpeta «Aplicaciones».{{/if}}{{if linux}}En Linux, la instalación pasa por el **terminal**: una ventana donde se escriben órdenes. No tienes nada que entender, solo copiar la orden y pegarla. El script no pide ningún derecho de administrador.

1. Recomendado: haz clic derecho en el archivo, «Abrir con Editor de texto», y léelo. Tiene menos de 150 líneas, comentadas en francés.
2. Abre un terminal con las teclas Ctrl + Alt + T.
3. Copia esta orden, pégala en el terminal con Ctrl + Mayús + V (no Ctrl + V) y pulsa Intro: `bash ~/Descargas/installer-scriibe-linux.sh`. Si el terminal dice que la carpeta no existe, cambia «Descargas» por «Downloads» (o «Téléchargements»).
4. Responde «o» cuando el script pregunte si quieres continuar. Si muestra una orden `sudo apt install …` (faltan programas del sistema), se detiene: cópiala, ejecútala tú mismo y empieza de nuevo.

**Lo has logrado cuando** el script dice que Scriibe está instalado.{{/if}}

**Paso 3 — Abrir Scriibe por primera vez.**

{{if windows}}1. El instalador ha abierto Scriibe. Más adelante: tecla Windows, escribe «Scriibe», Intro.
2. No aparece ninguna ventana negra: es intencionado.

**Lo has logrado cuando** se abre la ventana de Scriibe y aparece un pequeño icono redondo junto al reloj, abajo a la derecha (si está oculto, haz clic en la flechita ^ a la izquierda del reloj). Cerrar la ventana no cierra Scriibe: para volver a abrirla, clic derecho en el icono y luego «Abrir Scriibe».{{/if}}{{if mac}}1. En «Aplicaciones», haz doble clic en «Scriibe». macOS dice que no puede verificar el desarrollador: haz clic en «Aceptar». Scriibe no se abre, es lo esperado: Scriibe no está firmado por una cuenta de pago de Apple, y macOS avisa para todo programa en ese caso. Si el archivo viene de la dirección del paso 1, puedes seguir.
2. Menú Apple → «Ajustes del Sistema» → «Privacidad y seguridad». Baja hasta la parte «Seguridad»: una línea dice que Scriibe se ha bloqueado. Haz clic en «Abrir igualmente».
3. Si el Mac pide tu contraseña (la de tu sesión), escríbela y confirma con «Abrir».

**Lo has logrado cuando** se abre la ventana de Scriibe y aparece un pequeño icono arriba a la derecha de la pantalla, junto al reloj (es la barra de menús). No hay icono en el Dock: es intencionado. Este aviso solo aparece una vez.{{/if}}{{if linux}}1. Al final, el script abre Scriibe. Más adelante: botón «Actividades» arriba a la izquierda, escribe «Scriibe», Intro.
2. Ya no necesitas el terminal: Scriibe tiene su lanzador en la lista de aplicaciones.

**Lo has logrado cuando** se abre la ventana de Scriibe; también aparece un pequeño icono en la barra superior, salvo en algunos escritorios donde basta la ventana.{{/if}}

**Paso 4 — Instalarlo todo.** La primera vez, Scriibe se abre en Inicio. Los motores (los programas que hacen el trabajo) y los modelos (los archivos grandes que aprendieron a oír y a escribir) aún no están: Scriibe los pone por ti, con tu acuerdo.

1. Lee la lista: para cada elemento, su nombre, su tamaño y su origen. Comprueba el idioma de la interfaz y el idioma de dictado.
2. Haz clic en «Instalar todo» (el tamaño total está en el botón, una vez mostrada la lista; depende de la cadena elegida para tu ordenador: unos 270 MB sin tarjeta gráfica, 3,8 GB en un Mac): es tu acuerdo para toda la lista. Para otra configuración, el enlace «Elegir otra opción» abre las cadenas del asistente.
3. Las barras avanzan, una por elemento. Puedes seguir con el paso siguiente mientras tanto. Si un elemento falla, la línea dice por qué: haz clic en «Reintentar».

**Lo has logrado cuando** todas las barras están llenas y cada línea muestra «✔ instalado».

**Paso 5 — Permitir y probar.**

{{if windows}}1. Si Windows pide acceso al micrófono, haz clic en «Sí». Si no, nada que hacer: si el micrófono está bloqueado, aparece una línea «Permisos» bajo las barras con un botón «Abrir Privacidad → Micrófono»: haz clic y activa el acceso al micrófono, también para las aplicaciones de escritorio.
2. Cuando todo esté instalado, haz clic en «Pasar a la prueba». Haz clic en la zona de texto, mantén **{{dictate}}**, di «Hola, estoy probando Scriibe.», suelta.
3. Cuando el texto llegue a la zona, haz clic en «Terminar».

**Lo has logrado cuando** aparece «¡Ha funcionado!» en la ventana. Windows no pide ningún otro permiso.{{/if}}{{if mac}}1. Bajo las barras, el bloque «Permisos» enumera tres cosas: **Micrófono** (oír tu voz), **Monitorización de entrada** (saber cuándo mantienes la tecla de dictado) y **Accesibilidad** (pegar el texto donde escribes). Para cada una, haz clic en «Abrir el ajuste» y activa el interruptor de Scriibe en la lista: el ✔ se enciende solo al lado. Si macOS muestra él mismo una petición, haz clic en «Permitir».
2. Si aparece el botón «Reiniciar Scriibe», haz clic: macOS solo tiene en cuenta algunos permisos al arrancar.
3. Cuando todo esté instalado, haz clic en «Pasar a la prueba». Haz clic en la zona de texto, mantén **{{dictate}}**, di «Hola, estoy probando Scriibe.», suelta. Cuando llegue el texto, haz clic en «Terminar».

**Lo has logrado cuando** los tres ✔ están encendidos y aparece «¡Ha funcionado!» en la ventana.{{/if}}{{if linux}}1. Inicio te explica las ventanas que GNOME va a abrir, una sola vez: una para elegir los **atajos de teclado** (uno para dictar, otro para dictar y traducir, otro para dictar una orden), otra para permitir el **control del teclado**, que deja a Scriibe escribir en tus aplicaciones. GNOME rechaza una tecla sola: elige una combinación, por ejemplo Ctrl + ← para dictar, Ctrl + → para traducir, Ctrl + ↓ para una orden, haz clic en «Add» (Añadir) y acepta el control del teclado.
2. Comprueba el micrófono: Configuración → Sonido → Entrada, la barra debe moverse cuando hablas. En el primer dictado, GNOME pide acceso al micrófono (ventana «Compartir»): haz clic en «Compartir»; Scriibe espera tu respuesta antes de transcribir.
3. Cuando todo esté instalado, haz clic en «Pasar a la prueba». Haz clic en la zona de texto, mantén el atajo de dictado elegido, di «Hola, estoy probando Scriibe.», suelta. Cuando llegue el texto, haz clic en «Terminar».

**Lo has logrado cuando** aparece «¡Ha funcionado!» en la ventana.{{/if}}

> Si un paso se atasca: el apartado «Problemas frecuentes» responde a los casos conocidos. Si no, Pruebas de rendimiento → tarjeta «Informe para pegármelo» → «Copiar el informe», y pégalo en una incidencia en la página de GitHub de Scriibe (https://github.com/scarou/Scriibe/issues, se necesita una cuenta gratuita). La incidencia es pública; el informe no contiene el texto de tus dictados.

[→ Volver a abrir el asistente de primer inicio](action:assistant) [→ Estado de la instalación](tab:engines#install-etat-de-linstallation)

### Para expertos

¿Te manejas con las órdenes? Puedes instalar los motores tú mismo{{if mac}} (Homebrew: «brew install whisper-cpp» y luego «brew install llama.cpp», en la Terminal){{/if}}{{if linux}} (gestor de paquetes o compilación de whisper.cpp y llama.cpp){{/if}}{{if windows}} (whisper.cpp y llama.cpp compilados o descargados a mano){{/if}}, y luego marcar «Usar primero los motores del sistema» en la tarjeta «Los programas» (se aplica en el próximo arranque). Los motores en línea (Deepgram, OpenRouter) piden una clave, guardada en Perfil. La instalación a mano (archivo zip), la compilación de Scriibe, la actualización a mano y los casos particulares{{if linux}} (escritorio KDE, sesión X11){{/if}} están en la guía para expertos (en inglés): https://github.com/scarou/Scriibe/blob/main/docs/INSTALLATION_{{if windows}}WINDOWS{{/if}}{{if mac}}MACOS{{/if}}{{if linux}}LINUX{{/if}}_EXPERT.en.md

## Dictar {#dictate}

Mantén **{{dictate}}** todo el tiempo que hables; al soltar, Scriibe transcribe, corrige y pega. Habla con naturalidad: las muletillas («eh», «este»…), los titubeos y las repeticiones se quitan por ti (salvo en modo Literal, o si el motor de corrección es «Ninguno»).

::: example
Tú dices :: *« eh, la reunión es a las diez, no, perdón, a las once »*
Scriibe pega :: **La reunión es a las 11 h.**
Una rectificación («no, perdón», «mejor dicho») conserva solo la versión corregida.
:::

::: example
Tú dices :: *« puedes enviarme el presupuesto antes del viernes a mediodía »*
Scriibe pega :: **¿Puedes enviarme el presupuesto antes del viernes a mediodía?**
Una pregunta o una petición sigue siendo una pregunta: Scriibe la escribe, no la responde (mira «Problemas frecuentes» si ocurre).
:::

### Traducir al dictar

{{if translate}}Añade **{{translate}}** durante el dictado{{/if}}{{if !translate}}En este sistema no hay ninguna tecla de traducción configurada de origen: elígela en Dictar («Tecla mantenida además para traducir») y mantenla durante el dictado{{/if}}: hablas en español, el texto se pega en **{{language}}**. El idioma se elige en Dictar («Traducir a»), la tecla también («Tecla mantenida además para traducir»).

::: example
Tú dices :: *« puedes llamarme mañana por la mañana »*
Scriibe pega :: **Can you call me back tomorrow morning?**
Aquí en inglés.
:::

La traducción siempre pasa por el motor de corrección, incluso en Literal: con OpenRouter, el texto sale entonces en línea. Sin motor («Ninguno»), {{if translate}}{{translate}} no traduce{{/if}}{{if !translate}}la traducción no funciona{{/if}}: el texto se queda en el idioma en que lo dijiste. *Por qué:* es el modelo quien traduce, en una sola llamada junto con la corrección; sin modelo, nada puede hacerlo.

> Idioma de la interfaz e idioma dictado son dos ajustes distintos. El primero cambia los textos de Scriibe; el segundo (Dictar → «Idioma del dictado») dice en qué idioma hablas: es el que escucha Whisper, y el de las frases del banco de pruebas y de la prueba de un modo. Si dictas en español, elige «Español»: Whisper escucha el español y la corrección sigue una consigna en español («¿» y «¡» incluidos); «Varios idiomas» mantiene la consigna en francés. Para probar el banco en otro idioma, elígelo y luego vuelve a poner «Español», o Whisper transcribirá tu voz en ese otro idioma. Las frases del banco se quedan en francés.

### Manos libres

{{if gnome}}En GNOME (Wayland), el modo manos libres no existe: el dictado sigue el atajo definido en GNOME.{{/if}}{{if !gnome}}Para dictar sin mantener la tecla: Dictar → «Manos libres» (marcado, viene desactivado). Una **pulsación corta** de **{{dictate}}** (menos de 0,4 s) inicia la escucha y puedes soltar; una **segunda pulsación** la detiene, y Scriibe transcribe, corrige y pega como de costumbre. **Esc** cancela la escucha en curso: no se transcribe ni se pega nada. La pulsación mantenida funciona como antes, esté el modo marcado o no.

Durante la escucha en manos libres puedes escribir o cambiar de ventana: el dictado se pega donde estés en la segunda pulsación. Para traducir, mantén la tecla de traducción durante la primera pulsación (la corta). El modo no se aplica a una combinación de solo teclas modificadoras (Mayús izquierda, Ctrl + Alt…), que ya espera un instante antes de escuchar para no estorbar los atajos. *Por qué 0,4 s:* una pulsación mantenida de menos de 0,3 s ya se ignora como un roce, así que una pulsación corta no cuesta ningún dictado mantenido.

> Un dictado en manos libres no termina solo: acuérdate de la segunda pulsación (o de Esc) antes de alejarte del micrófono.{{/if}}

### Elegir tus teclas

{{if gnome}}En GNOME (Wayland), las teclas son **atajos definidos en GNOME**, no teclas mantenidas: **{{dictate}}** para dictar{{if translate}}, **{{translate}}** para dictar y traducir{{/if}}{{if command}}, **{{command}}** para dictar una orden{{/if}}. Para cambiarlos: Configuración de GNOME → Aplicaciones → Scriibe → Atajos de teclado, y vuelve a abrir Scriibe. GNOME rechaza una tecla sola: usa una combinación con una tecla ordinaria (una letra, una flecha, Espacio).{{/if}}{{if !gnome}}Por defecto: **{{if mac}}Opción derecha{{/if}}{{if linux,windows}}Ctrl derecho{{/if}}** para dictar, **{{if mac}}⌘{{/if}}{{if linux,windows}}Mayús{{/if}}** además para traducir. Para cambiarlas: Dictar → «Cambiar…», y luego **pulsa directamente** la tecla o la combinación que quieras (por ejemplo {{if mac}}Opción izquierda + F9{{/if}}{{if linux,windows}}Ctrl izquierdo + F9, o la tecla Windows{{/if}}) y suelta todo: Scriibe la recuerda, y «Probar mi tecla» comprueba que se reconoce bien.

- {{if mac}}Posibles: Opción, Comando (⌘), Fn, Ctrl, Mayús, las teclas de función (F1 a F20), Inicio, Fin, Re Pág y Av Pág. No posibles: las letras, los números, Espacio, Intro y las flechas. En la mayoría de los Mac, F1 a F12 piden Fn además, salvo que estén activadas las «teclas de función estándar».{{/if}}{{if linux,windows}}Posibles: Ctrl, Alt izquierdo, Mayús, la tecla Windows, las teclas de función, «< >» (a la izquierda de la W), Pausa, Insert… No posibles: las letras, los números, Espacio e Intro. Las flechas (solo en Windows: en otros sistemas deshacen la selección a la que apunta el comando) y AltGr (sirve para escribir «@» o «€» en un teclado AZERTY) son posibles para traducir y para dar comandos, no para iniciar el dictado: no se escribe nada durante un dictado. La tecla de comando también puede ser una combinación de tres teclas como máximo (por ejemplo Ctrl derecho + AltGr: la tecla de dictado ya está mantenida, así que equivale a AltGr).{{/if}}
- {{if keys}}**La lista completa en este ordenador:** {{keys}}. En «Cambiar…», una tecla que no esté en esta lista se rechaza; una tecla ya ocupada (el dictado, la traducción) también, con el motivo.{{/if}}
- {{if mac}}**Teclas modificadoras solas**: Ctrl y Mayús piden mantenerlas una fracción de segundo (0,3 s) antes de que empiece la escucha; Opción, ⌘ y Fn escuchan enseguida. *Por qué:* los atajos de teclado (⌘C, Mayús+letra) también pulsan Ctrl y Mayús, y no deben abrir el micrófono.{{/if}}{{if linux,windows}}**Teclas modificadoras solas** (Mayús izquierda, Windows, Ctrl + Alt…): hay que mantenerlas una fracción de segundo (0,3 s) antes de que empiece la escucha. *Por qué:* los atajos de teclado (Ctrl+C, Mayús+letra, Windows+E) también las pulsan, y no deben abrir el micrófono.{{/if}}
- {{if linux,windows}}**Alt izquierdo y Windows** abrirían normalmente el menú de la aplicación o el menú Inicio al soltarlos, y el pegado perdería el foco: Scriibe cuela una tecla sin efecto durante la pulsación para evitarlo.{{/if}}
- Una tecla normal de la combinación (F9, «< >») no escribe nada en la aplicación durante el dictado.
- {{if mac}}**La tecla Fn** se ofrece en Mac, pero todavía no se ha probado como tecla de dictado: si «Cambiar…» no recibe nada al pulsarla, elige otra tecla.{{/if}}{{if linux,windows}}**La tecla Fn** no la ve {{if linux}}Linux{{/if}}{{if windows}}Windows{{/if}} en la mayoría de los portátiles: la gestiona el propio teclado. Si «Cambiar…» no recibe nada al pulsarla, es ese caso; elige otra tecla.{{/if}}{{/if}}

### Conviene saber

- Otra **tecla** durante la pulsación (por ejemplo {{dictate}} + una letra) cancela el dictado: es un atajo, no un dictado. *Por qué:* {{if mac}}⌘C{{/if}}{{if linux,windows}}Ctrl+C{{/if}} no debe abrir el micrófono para nada.
- Un dictado de **tres palabras o menos** se pega sin pasar por el modelo, en modo Simple (salvo traducción): es más rápido, pero una muletilla se queda.
- Lo que tenías copiado **vuelve al portapapeles** después de pegar (ajustable). *Por qué:* Scriibe usa el portapapeles para pegar y no debe quitártelo. Solo se devuelve el texto: una imagen o unos archivos copiados antes del dictado se pierden.
- **«Pausar la música o el vídeo»** (Dictar, desactivado de origen): un vídeo o una música que suena se detiene cuando mantienes la tecla y se reanuda cuando la sueltas. Scriibe mira qué aplicaciones emiten sonido. Un reproductor con ventana (VLC, Spotify…) recibe directamente la orden Reproducir/Pausa; los navegadores la reciben por la tecla Reproducir/Pausa del teclado. {{if mac}}**Con Chrome**, Chrome mantiene el sonido «abierto» una decena de segundos después de pausar un vídeo: para no relanzar un vídeo ya detenido, Scriibe pregunta a Chrome si una página está reproduciendo algo de verdad, y después detiene y relanza él mismo el vídeo desde la página (la tecla del teclado no siempre detiene YouTube). Para ello, una vez: en Chrome, menú Ver → Desarrollador → «Permitir JavaScript desde Apple Events», y luego aceptar la petición de macOS «Scriibe quiere controlar Google Chrome». Sin esto, un vídeo pausado hace menos de diez segundos puede volver a sonar durante el dictado. {{/if}}Si esa tecla lanza otra aplicación distinta de la que sonaba, Scriibe lo cancela. Durante una llamada (Teams, Meet, Zoom…), Scriibe no toca nada, y si lanzas otra cosa durante el dictado, no relanza el medio anterior. *Por qué:* interrumpir una llamada o relanzar el reproductor equivocado sería peor que dejar que siga sonando.
- El **menú del icono**, {{if mac}}en la barra de menús{{/if}}{{if windows}}junto al reloj{{/if}}{{if linux}}en la barra superior{{/if}}, abre la ventana, la carpeta de datos y el registro, o sale de Scriibe.{{if linux}} Algunos escritorios no muestran el icono: basta la ventana, con «Salir de Scriibe» en la página.{{/if}}
- **Una selección** se sustituye por el dictado: si hay una palabra o un grupo de palabras seleccionado cuando sueltas la tecla, el texto dictado ocupa su lugar **sin mayúscula al principio ni punto, coma o punto y coma al final**, ya que se inserta en medio de una frase (el «?», el «!» y los puntos suspensivos se mantienen; los nombres de tu diccionario y las siglas conservan su mayúscula). *Por qué:* Whisper pone una mayúscula y un punto en cada dictado, y eso no encaja en medio de una frase. {{if mac}}Scriibe envía un ⌘C para saber si hay texto seleccionado y restaura enseguida tu portapapeles.{{/if}}{{if linux,windows}}Scriibe envía un Ctrl+C para saber si hay texto seleccionado y restaura enseguida tu portapapeles.{{/if}}
- **Una pregunta sin palabra interrogativa** («Vienes mañana») solo se distingue por la entonación, que Whisper no oye: puede poner un punto en lugar del «?», o al revés. Di «signo de interrogación» al final para asegurarte del «?».

[→ Dictar](tab:dictate#dictee)

## Estilo de escritura {#modes}

El modo decide en qué se convierte tu texto. Todos conservan tu información y tus preguntas, y nunca deben responder a lo que dictas (una protección lo vigila); los modos que reformulan cambian el tono, y Correo usa el trato formal con el destinatario.

::: example
Tú dices :: *« bueno pues he mirado el presupuesto que me enviaste y la verdad me va bien salvo el precio del envío »*
Scriibe pega :: **He mirado el presupuesto que me enviaste y la verdad, me va bien, salvo el precio del envío.**
Simple: quita las muletillas, puntúa, conserva tus palabras.
:::

::: example
Tú dices :: *« bueno pues he mirado el presupuesto que me enviaste y la verdad me va bien salvo el precio del envío »*
Scriibe pega :: **He examinado el presupuesto que me enviaste y, sinceramente, me parece adecuado, salvo el coste del envío.**
Formal: reformula en un idioma cuidado.
:::

::: example
Tú dices :: *« has pensado en reservar el restaurante para el cumpleaños de mamá »*
Scriibe pega :: **¿Has pensado en reservar el resto para el cumple de mamá?**
Un modo personal «SMS», con tres ejemplos.
:::

- **Literal**: ningún modelo, solo los signos dictados, el diccionario y la tipografía.
- **Simple** (por defecto), **Formal**, y cuatro modos profesionales: sofrología, informática e IA, correo administrativo, comercial.
- **Conciliador (CNV)**: para los intercambios tensos (WhatsApp, redes sociales). Reescribe en comunicación no violenta: los hechos sin juicio, tu sentimiento y tu necesidad en primera persona, y luego una petición clara planteada como pregunta. Reescribe con libertad: relee el texto antes de enviarlo y comprueba que no inventa nada que tú no hayas dicho.

### La fidelidad a tu dictado

Después de la respuesta del modelo, una protección comprueba que ha sido fiel a tus palabras; si no, se pega tu texto en bruto y aparece el mensaje «Reformulación descartada». Cada modo tiene un nivel de fidelidad, y puedes elegirlo para Simple (Estilo de escritura) y para tus modos personales:

- **Literal**: al menos el 90 % de tus palabras conservadas. Solo pasan la puntuación y pequeñas correcciones.
- **Ligero** (Simple por defecto): al menos el 75 % de tus palabras conservadas en un dictado de ocho palabras o más. Las palabras de comando dictadas («paréntesis», «dos puntos», «salto de línea») no cuentan.
- **Reformulado**: el texto debe quedar cerca de tu dictado, pero las palabras pueden cambiar (modos Formal y profesionales). Para Simple, este nivel solo relaja el control: la consigna sigue siendo «conserva mis palabras».
- **Libre**: ya no se controla la parte de palabras conservadas (modo Conciliador). Se siguen controlando la longitud, la pregunta que sigue siendo pregunta, los signos dictados y la ausencia de «Sí,» o «Aquí tienes» al principio.

Para que los modos que reescriben concuerden lo que te concierne («me siento abandonado» o «abandonada»), indica tu género en Dictar: «Masculino» o «Femenino». Por defecto («Sin especificar»), no se le pide nada al modelo, que adivina. Simple y Literal conservan tus palabras y no lo tienen en cuenta.

### Crear tu modo

1. Estilo de escritura → «Mis modos»: un nombre, una consigna («Escribe como un SMS corto y amistoso»).
2. Elige la fidelidad a tu dictado: Literal y Ligero conservan tus palabras con la consigna añadida; Reformulado y Libre reescriben en el estilo, como los modos profesionales.
3. Añade dos o tres **ejemplos**: un dictado tal como lo dirías, y el texto que esperas. Son ellos los que dan de verdad el estilo.
4. Elígelo en la lista y dicta un texto para comprobar que las preguntas siguen siendo preguntas y que las rectificaciones se corrigen.

> Con un modelo pequeño en un ordenador corriente, una consigna sola cambia poco el texto: medido en Mac, un modo «SMS» sin ejemplos escribía como Simple, y con tres ejemplos escribía «resto» y «anniv». Los ejemplos cuentan más que la consigna.

### Exportar un modo

Para guardar un modo personal o dárselo a alguien: Estilo de escritura → «Mis modos» → «Exportar» en la fila del modo. Scriibe muestra lo que va a salir (el modo, su consigna, su nivel de fidelidad, sus ejemplos), te deja quitar los ejemplos desmarcando «Incluir los ejemplos», y luego abre el cuadro «Guardar como» del sistema para que elijas la carpeta y el nombre. {{if linux}}En Linux, es el cuadro del escritorio. Si tu escritorio no ofrece ninguno, el archivo se coloca en la carpeta Documentos (o, si no, en tu carpeta personal), se muestra dónde está y un archivo que ya existe nunca se sobrescribe.{{/if}}

El archivo tiene la extensión **.scriibe.json**. Es texto legible, que puedes abrir en un editor. **No está cifrado** y la consigna o los ejemplos pueden contener texto personal (nombres, direcciones, frases dictadas de verdad): relee el archivo antes de enviarlo. Nunca contiene tus claves de acceso, tu historial ni tus otros ajustes. El nombre del archivo solo recoge el nombre del modo y el día, sin la hora.

### Importar un modo

Para recuperar un modo exportado (el tuyo o el de otra persona): Estilo de escritura → «Mis modos» → «Importar un modo…», y elige el archivo **.scriibe.json** en el cuadro que se abre. En Linux, donde ese cuadro todavía no existe, Scriibe te pide que escribas la ruta del archivo.

Scriibe comprueba el archivo antes que nada: tamaño (1 MB como máximo), formato, versión, número de modos (50 como máximo), longitud de los textos, nivel de fidelidad válido. Un archivo rechazado se explica con un mensaje claro y **no cambia nada**. Si no, una vista previa lista los modos del archivo, con su nivel y su número de ejemplos; puedes desmarcar alguno. **No se modifica nada hasta que hagas clic en «Importar».**

Una importación **añade**: nunca sobrescribe uno de tus modos sin que lo pidas. Si un modo ya tiene el mismo nombre, la vista previa te deja elegir, modo por modo: «añadirlo con el nombre…» (por defecto, con un número: «SMS 2», luego «SMS 3»…) o «reemplazar el modo existente» (la consigna, el nivel y los ejemplos actuales se reemplazan entonces; el modo conserva su sitio y sigue elegido si lo estaba). Los modos importados no cambian ningún otro ajuste y nunca pasan a ser el modo en curso por sí solos.

> La consigna de un modo importado es solo un texto dado al modelo: no ejecuta nada. Pero si el archivo viene de otra persona, relee la consigna y los ejemplos antes de usarlo.

### Elegir los modos del menú del icono

En Estilo de escritura, cada modo tiene una casilla «Mostrar en el menú del icono». Al principio, todos están marcados. Desmarca un modo para quitarlo del menú del icono, incluso si está en curso: sigue siendo entonces el modo en uso, sin marca en el menú, hasta que elijas otro. El modo no se elimina ni se oculta en otro sitio: lo encuentras en esta página y puedes elegirlo aquí. Siempre queda al menos un modo visible (la última casilla no se desmarca). Esta elección se conserva cuando sales de Scriibe.

### Dictados largos

Cuanto más tiempo hablas, más se alarga la espera tras soltar la tecla: la transcripción y luego la corrección por el modelo. En un ordenador sin tarjeta gráfica, con un modelo pequeño, un dictado de medio minuto puede tardar más de diez segundos en limpiarse.

Tres palancas. El **modo Literal** pega lo que Whisper ha oído, sin llamar al modelo (el diccionario, los signos dictados y la tipografía se aplican igualmente). El ajuste **«Omitir la corrección a partir de»** (Estilo de escritura, bajo «Omitir la corrección cuando Whisper ya devuelve un texto limpio») hace lo mismo, pero solo para las tomas más largas de 20, 30, 45 o 60 segundos, y nunca para una traducción; «Nunca» es la opción de partida. Por último, los motores (Motores y modelos): llama.cpp con Vulkan acelera la corrección, whisper.cpp con CUDA (beta) la transcripción, cuando la tarjeta gráfica lo permite.

> Cuando una corrección dura 8 segundos o más, el indicador flotante te lo dice una vez por arranque e indica dónde ajustarlo.

[→ Los modos](tab:style#modes-groupe-0)

## Diccionario {#dictionary}

El diccionario enseña a Scriibe tus propias palabras, y los signos se dictan en voz alta.

### Signos dictados

::: example
Tú dices :: *« el paquete abre paréntesis el grande cierra paréntesis ha llegado punto y aparte gracias de nuevo »*
Scriibe pega :: **El paquete (el grande) ha llegado.\nGracias de nuevo.**
Se reconocen las variantes «abra» o «abrir», «cierre» o «cerrar», «nueva línea», «nuevo párrafo»…
:::

«Punto y aparte» escribe un punto y salta de línea; «punto y seguido» escribe solo el punto; «nueva línea» solo salta de línea. *Por qué:* son expresiones de dos palabras, así que no se confunden con una frase corriente.

> Los signos dependen de lo que oiga Whisper. Un modelo más pequeño o un micrófono débil oye a veces otra palabra en lugar de «abre» o «cierra»: la conversión no se activa entonces. Di los signos con claridad, o añade una corrección automática para la variante oída.

::: example
Tú dices :: *« El precio abre paréntesis sin IVA cierra paréntesis es bajo punto y aparte gracias »*
Scriibe pega :: **El precio (sin IVA) es bajo.\nGracias**
En español (idioma dictado «Español» o «Varios idiomas»), los signos se dicen en español; se reconocen las variantes «abre», «abra» o «abrir» y «cierra», «cierre» o «cerrar»: «abre» y «cierra» paréntesis, comillas, corchete, llave, interrogación, exclamación; «punto y aparte», «punto y seguido», «punto y coma», «dos puntos», «puntos suspensivos»; «nueva línea», «nuevo párrafo»; «arroba», «punto com», «barra diagonal», «guion bajo».
:::

Los signos españoles solo funcionan en dictado «Español» o «Varios idiomas»; la lista está en Diccionario, tarjeta «Signos dictados». «guion» al principio de una línea pone una viñeta; entre dos palabras, es un guion de unión («franco guion alemán» → franco-alemán); «el guion de la película» se queda como texto. *Por qué:* «punto», «coma» o «barra» solos nunca son signos, porque Whisper pone la puntuación él mismo.

### Listas

::: example
Tú dices :: *« la compra nueva línea guion leche nueva línea guion pan »*
Scriibe pega :: **La compra\n- leche\n- pan**
«guion» al principio de una línea da una viñeta.
:::

«guion» solo cuenta al principio de una línea, es decir, al principio del dictado o después de un salto de línea («nueva línea», «punto y aparte», «nuevo párrafo»): «el guion de la película» sigue siendo una frase normal. No hay listas numeradas dictadas en español. No en dictado inglés ni tras una traducción.

### Mis palabras

Nombres, marcas, jerga («Claude Code», el nombre de un cliente): añadidos aquí, se dan como **pistas** a la transcripción y al modelo, y así se reconocen mejor. Para una escritura segura, añade también una corrección automática: una pista ayuda, no garantiza nada. Whisper a veces copia la propia lista en una toma corta o hecha de soplido: un texto hecho **solo** de palabras de tu lista (al menos dos distintas, en cualquier orden, separadas por comas) se toma por ese eco y no se pega; una palabra suelta de tu lista siempre se conserva.

### Correcciones automáticas

Una palabra oída se sustituye por la que elijas: útil para una palabra que siempre se oye mal («cloud code» → «Claude Code»), o para un signo tuyo («trois points d’exclamation» → !!!). La corrección se aplica siempre, en cada dictado.

### Añadir una lista de golpe

Tarjeta «Palabras para escribir exactamente» → «Añadir una lista de nombres o de términos…»: pega tu lista, un nombre o un término por línea (o separados por puntos y comas; en una sola línea, bastan las comas). Se quitan las viñetas y los números del principio. Scriibe cuenta lo que va a añadirse e **ignora** los duplicados (los de tu lista y los que ya están en tu diccionario, sin tener en cuenta mayúsculas ni espacios), las entradas de más de 100 caracteres y lo que superaría las 1 000 palabras. No se añade nada antes de que hagas clic en «Añadir la lista». *Por qué:* las palabras se dan al modelo de corrección en cada dictado, y una lista demasiado larga lo haría más pesado.

### Corregir también la palabra de origen

Selecciona una palabra en cualquier aplicación y di «añadir al diccionario»: se abre la tarjeta «Correcciones» con esa palabra en «Entendido». La casilla «Corregir también la palabra en el texto original» (marcada de origen) sustituye también la palabra donde la habías seleccionado, en cuanto validas «Escrito». Scriibe vuelve a esa aplicación, relee la selección y solo pega si sigue siendo **el mismo texto**: si has hecho clic en otro sitio, has escrito, has cambiado la selección o has cerrado la aplicación, no se pega nada y se muestra el motivo (el indicador también lo dice). La sustitución es un pegado: un solo {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} lo deshace. La palabra queda en el diccionario en todos los casos, y la petición caduca a los 10 minutos.
### Exportar e importar el diccionario

Para guardar tu vocabulario, recuperarlo en otro ordenador o dárselo a alguien: página Diccionario → tarjeta «Exportar e importar el diccionario» → «Exportar…». Scriibe muestra lo que va a salir (tus palabras y tus correcciones, que puedes releer y desmarcar por categoría), y luego abre el cuadro «Guardar como» del sistema. {{if linux}}En Linux, es el cuadro del escritorio. Si tu escritorio no ofrece ninguno, el archivo se coloca en la carpeta Documentos (o, si no, en tu carpeta personal), sin sobrescribir nunca un archivo que ya existe.{{/if}} El archivo **.scriibe.json** no está cifrado: relee antes de compartirlo.

Para recuperar un archivo: «Importar…», y elígelo en el cuadro que se abre (en Linux, escribe su ruta). Scriibe rechaza lo que no es un diccionario de Scriibe o es demasiado grande, y luego muestra una vista previa: lo que es nuevo (marcado), lo que ya está en tu diccionario, y las correcciones cuyo «entendido» ya existe con otro «escrito». **Una importación añade y nunca reemplaza**: tus palabras y tus correcciones actuales se quedan como están, y no se modifica nada antes de que hagas clic en «Importar». Relee las correcciones de un archivo que venga de otra persona: una corrección sustituye una palabra por otra en todos tus dictados.

### Corregir o limpiar el diccionario

Cada palabra y cada corrección se modifica en el sitio (haz clic en la fila, cambia el texto, un campo vaciado quita la entrada); la × quita la fila. Los campos «Filtrar» buscan en la lista y los botones de orden la ordenan de la A a la Z. Para trabajar muchas entradas de golpe (filtros, órdenes, agrupaciones), tarjeta «Editar en una hoja de cálculo»: «Exportar en CSV…» da un archivo para abrir en Excel, Numbers o LibreOffice (columnas Categoría, Entendido, Escrito); una vez modificado y guardado como CSV, «Cargar el CSV modificado…» muestra lo que cambia (quitado, modificado, añadido) y **reemplaza** tu diccionario solo después de tu conformidad.

### Direcciones de correo: ajusta tu diccionario

Whisper oye mal las direcciones: a menudo borra «arroba» y «gmail», o escribe tu nombre de otra manera («jean punto dupont punto com»). Los signos no pueden adivinarlo. Dicta separando bien cada palabra («jean arroba gmail punto com»), y para **tu propia dirección**, añade una corrección: «Entendido» lo que Whisper escribe (relee en el historial), «Escrito» tu dirección completa. Añade de la misma manera varios «Entendido» para «@» («arroba», «a roba», «a rova»…) y, si Whisper escribe tu nombre de otra manera, una corrección para tu nombre: el diccionario se ajusta poco a poco, con tus propios errores de escucha.

[→ Abrir el diccionario](tab:dictionary)

## Comandos de voz {#commands}

Cuando hay texto seleccionado, una frase dicha sola (nada más en el dictado) actúa sobre él en lugar de pegarse. Sin selección, o con otras palabras alrededor, la frase sigue siendo texto normal. Cada comando reconocido deja una entrada en el Historial, marcada «Comando de voz»: el comando reconocido, correcto o fallo. Nunca el texto seleccionado ni el resultado del comando. **La frase oída solo se guarda si marcas «Guardar el texto de los comandos de voz»** (tarjeta «Privacidad del historial», desmarcado por defecto); marcado, también se guarda en una búsqueda o un correo nuevo con asunto, es decir, con lo buscado o el asunto. Marcado, los comandos rechazados o no reconocidos («Comando desconocido», «Comando no reconocido»…) dejan también una entrada con lo que Whisper oyó, para entender por qué un comando no funcionó; desmarcado, no dejan nada. La entrada sigue el periodo de conservación y no cuenta en ninguna estadística.

**La tecla de comando.** Mantén **{{if command}}{{command}}{{/if}}{{if !command}}una tecla de comando (no hay ninguna configurada: elígela en Dictar){{/if}}** además de la tecla de dictado: lo que dices es entonces un comando, **nunca texto pegado**. Funciona aunque el interruptor de los comandos esté apagado, y los comandos de abajo también funcionan bajo esa tecla. Si lo que dices no es un comando, Scriibe lo dice en el indicador y **no pega nada**: «Comando desconocido», «Comando no reconocido» (la frase se parece a un comando: prueba a repetirla), «Comando demasiado largo» (más de 25 palabras) o «Ninguna selección». Un dictado hecho por descuido con esta tecla nunca se pega, pues, y no se guarda nada de él, salvo si has marcado «Guardar el texto de los comandos de voz» (tarjeta «Privacidad del historial»). Si mantienes también la tecla de traducción, solo una búsqueda («nueva búsqueda Google receta de pan») se beneficia: las palabras buscadas se traducen al idioma de traducción elegido (inglés por defecto), nunca el nombre del sitio; si la traducción falla o se rechaza, no se abre nada y el indicador lo dice. Cualquier otro comando se ejecuta sin traducción, pero el indicador mantiene «A→» mientras mantengas la tecla de traducción. Para cambiar la tecla: Comandos de voz, «Tecla mantenida además para dictar un comando».{{if gnome}} En GNOME (Wayland), es un tercer atajo de GNOME, en el mismo sitio que los otros dos.{{/if}} *Por qué:* una tecla aparte evita que una frase dictada con normalidad dispare una acción por error.

- **Añadir al diccionario**: «añadir al diccionario» abre la página Diccionario con el texto seleccionado (una palabra o una expresión, en una línea, 80 caracteres como máximo) en «Entendido»; la casilla «Corregir también la palabra en el texto original» también la sustituye en la aplicación donde la habías seleccionado (mira «Corregir también la palabra de origen» en Diccionario). En español: «añadir al diccionario», «añade al diccionario», «agregar al diccionario», «agrega al diccionario».
- **Caracteres alrededor**: «entre paréntesis», «entre comillas» («» en francés y español, " " en inglés), «entre corchetes» o «entre llaves» rodean la selección; un solo ⌘Z lo deshace (en Mac, en Chrome y sus derivados, donde el texto se teclea, hacen falta varios). Sin selección legible (la aplicación no la devuelve, o ha desaparecido tras un ⌘Z), el comando se aplica al **último dictado pegado** si tiene menos de 2 minutos y estás en la misma aplicación: Scriibe lo deshace con un ⌘Z y luego pega el texto rodeado. Por tanto, no deshagas tú antes, y selecciona a mano si has escrito entretanto. También se dice «poner entre paréntesis», «pon entre comillas», «ponlo entre corchetes»…
- **Negrita, cursiva, subrayado**: «poner en negrita», «poner en cursiva», «subrayar el texto» (o «pon en negrita», «ponlo en cursiva», «subraya el texto») pulsan el atajo de la aplicación (⌘B, ⌘I, ⌘U en Mac, modificables). Scriibe no escribe Markdown: usa la aplicación.
- **Mis comandos**: en la página «Comandos de voz», da un título, una frase y un atajo de la aplicación (por ejemplo ⌘⇧X): decir la frase pulsa ese atajo, con o sin texto seleccionado según elijas. «Exportar mis comandos…» los guarda en un archivo **.scriibe.json** (sin cifrar); «Importar comandos…» muestra primero una vista previa y **añade sin reemplazar nunca**: un título ya ocupado recibe un número, una frase ya usada por otro comando se descarta, y un comando con un atajo ilegible no se importa. Relee un archivo que venga de otra persona: un comando pulsa un atajo de la aplicación.
- **Búsquedas en internet**: **solo bajo la tecla de comando**, «nueva búsqueda Google», «… YouTube», «… Wikipedia» o «… DuckDuckGo» seguido de lo que buscas abre la búsqueda en tu navegador (Wikipedia se abre en francés, en inglés o en español según el idioma de la frase dicha; en español: «nueva búsqueda en Google»…). Dicha sin la tecla, la frase sigue siendo texto pegado. **Búsqueda traducida**: mantén juntas la tecla de dictado, la tecla de traducción («Tecla mantenida además para traducir») y la tecla de comando («Tecla mantenida además para dictar un comando»), y di por ejemplo «nueva búsqueda Google receta de pan»: Google se abre con «bread recipe» si el idioma de traducción es el inglés. Solo se traducen las palabras buscadas, nunca el nombre del sitio. Se envían al motor de limpieza que has elegido, aunque sea en línea. Wikipedia se abre en el idioma de la traducción (inglés o español; inglés también para alemán, italiano y portugués). Sin motor de limpieza, o si la traducción falla, no se abre nada y el indicador lo dice; para elegir un motor: Motores y modelos. En la página «Comandos de voz», tarjeta «Comandos integrados», puedes cambiar las frases y añadir tus propios sitios: una dirección en **https://** con **{q}** en el lugar donde va el texto buscado; el nombre del sitio debe ser fijo (sin **{q}** antes de la primera /). Scriibe no envía nada por sí mismo: la dirección se abre en tu navegador predeterminado, y lo que se dice entra en ella solo codificado. Ni el texto buscado ni el nombre del sitio se guardan en el historial ni en el registro. Si no se entiende la frase, el indicador dice «Sitio de búsqueda desconocido» o «Nada que buscar». Tus sitios salen con el usuario (casilla «Sitios de búsqueda por voz») pero están **desmarcados al importar**: relee el host de cada uno, porque un sitio importado se abre cuando dices su frase. {{if gnome}}Para la búsqueda traducida en GNOME Wayland: mantén el atajo de orden y, sin soltar nada, añade la tecla propia del atajo de traducción (por ejemplo Ctrl + ↓ y luego →).{{/if}}
- **Fragmentos**: **solo bajo la tecla de comando**, una frase que hayas elegido (por ejemplo «insertar mi dirección de correo») pega un texto que has escrito (varias líneas permitidas, 5 000 caracteres como máximo). En la página «Comandos de voz», tarjeta «Mis fragmentos»: un nombre, una o varias frases, el texto. La frase debe ser **todo** lo que dices (una palabra sola basta). El fragmento se pega **tal cual**: ni modelo, ni diccionario, ni tipografía; **nunca** entra en el historial ni en las estadísticas, y el registro solo guarda el número y la longitud. Tu portapapeles anterior **siempre se restaura** (aunque «Restaurar el portapapeles anterior después de pegar» esté desmarcado) y el fragmento se marca «no guardar» para el historial del portapapeles de Windows (Win+V) y los gestores de portapapeles del Mac. Si el pegado falla (por ejemplo, falta el permiso de Accesibilidad), el fragmento se queda en el portapapeles y el indicador te lo dice. Dicha sin la tecla, la frase sigue siendo texto pegado. Tus fragmentos salen con el usuario (casilla «Fragmentos de voz»), pero están **desmarcados tanto al exportar como al importar**: un fragmento puede contener una dirección o un IBAN, y el archivo lo contendría en claro; al importar, la página muestra el texto de cada uno antes de que lo marques.
- **Aplicaciones**: **solo bajo la tecla de comando**, una frase que hayas elegido (por ejemplo «abre el navegador») abre una aplicación instalada en este ordenador. En la página «Comandos de voz», tarjeta «Mis aplicaciones»: eliges la aplicación en la lista de las instaladas, y ya está: Scriibe **calcula** las frases combinando **palabras de apertura comunes** («abre», «lanza», «carga»…, editables) con los **nombres para decir** de la aplicación (por defecto su nombre; puedes añadir otros: «el procesador de textos»). «abre» + «Safari» da «abre Safari», y cambiar la lista de palabras de apertura vale para todas las aplicaciones. Arriba de la tarjeta, «Palabras de apertura comunes»: «Añadir» una palabra, «×» para quitar una, «Restablecer las palabras propuestas» para volver a la lista inicial. En «Nueva aplicación», elige la aplicación y luego «Añadir la aplicación»: su nombre se propone solo, con ejemplos de frases. En la tarjeta de cada aplicación, «Nombres para decir» lista sus nombres (uno al menos), «Frases obtenidas» muestra lo que puedes decir y «Frases» guarda las tuyas. Una aplicación que ya está en la lista, o un nombre ya usado por otra, se rechaza: el mensaje dice por qué. También puedes escribir tus propias frases (una palabra sola basta; debe ser **todo** lo que dices). Una frase ya ocupada (otra aplicación, un comando, un signo dictado) se descarta y la tarjeta dice por qué. **Solo se pueden abrir las aplicaciones de esa lista**, y nada más: ningún comando, ningún script, ninguna opción. Cada vez, Scriibe relee la lista de aplicaciones instaladas y abre solo esa; una aplicación desinstalada después de la elección da «Aplicación no encontrada». El indicador dice «Abriendo la aplicación»; el registro solo guarda el número (nunca el nombre). Esa lista **se queda en este ordenador**: no se exporta con el usuario ni se restaura desde una copia de seguridad de otro sistema. En Windows, son los accesos directos del menú Inicio (las aplicaciones de la Store sin acceso directo no están). Dicha sin la tecla, la frase sigue siendo texto pegado.
- **Correo nuevo**: **solo bajo la tecla de comando**, «nuevo correo» (o «nuevo email», «nuevo e-mail», «nuevo mail») abre un mensaje en blanco en tu programa de correo predeterminado; «nuevo correo reunión del lunes» rellena de antemano el **asunto** (un «asunto» al principio se quita). No se envía nada, y **no hay destinatario**: Scriibe no lee tus contactos, así que «nuevo correo para María» pone «para María» como asunto. El asunto tiene 200 caracteres como máximo, en una sola línea; nunca entra en el historial ni en el registro. Dicha sin la tecla, la frase sigue siendo texto pegado.
- **Reformular**: **solo bajo la tecla de comando**, selecciona un texto y di «reformular» (o «reformula»): las ideas se ponen en orden, en frases completas y claras, sin dudas ni repeticiones, y **sin cambiar el tuteo ni el trato formal, la persona (yo, nosotros) ni el tono**. La frase debe ser **todo** el dictado: «reformula más corto» sigue siendo una instrucción libre (véase el punto siguiente). Mismo canal, mismos límites y mismo consentimiento que la instrucción libre (motor en este ordenador o consentimiento dado, 3000 caracteres como máximo, un solo {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} devuelve el original). Un control posterior al modelo compara, antes y después, los pronombres de persona («yo», «nosotros», «tú», «vosotros» y el trato formal, con sus formas: «mi», «tu», «vuestro»…): si uno aparece o desaparece, no se reemplaza nada y el indicador dice «Reformulación no hecha: el tuteo, el trato formal o la persona cambiaban». El control es deliberadamente estricto: puede rechazar una buena reformulación, nunca dejar pasar una que cuele el trato formal en un mensaje de tuteo. *Límites:* el imperativo sin pronombre («ven» → «venga») no se ve, y el programa no comprueba el tono (solo se le pide al modelo). Puedes cambiar la frase en «Comandos de voz». Ni la selección ni el texto producido entran en el historial ni en el registro.
- **Reformular la selección**: **solo bajo la tecla de comando**, selecciona un texto y di en pocas palabras (25 como máximo) lo que quieres hacer con él: «busca las faltas», «hazlo más amistoso», «acórtalo», «tradúcelo al inglés». Una frase que no es un comando ni se parece a un comando se convierte en la **consigna**: el texto reformulado sustituye la selección, y un solo {{if mac}}⌘Z{{/if}}{{if linux,windows}}Ctrl+Z{{/if}} devuelve el original (se pega, nunca se teclea). La selección **solo sale hacia un motor de corrección de este ordenador**: llama.cpp, o LM Studio y Ollama en la dirección 127.0.0.1, localhost o [::1]. Para un motor en línea (OpenRouter) o en otra máquina (un LM Studio de casa), marca «Permitir el envío de la selección a este motor» en Comandos de voz, tarjeta «Reformulación de la selección»: esa conformidad vale para ese motor, ese modelo y esa dirección, y **caduca en cuanto cambia uno de los tres**. Sin conformidad, no se envía ni se sustituye nada, y el indicador te remite al ajuste. Si cambias de aplicación antes de que Scriibe haya leído la selección, no se lee ni se envía nada. Si cambias mientras el modelo trabaja, el texto no se pega en la nueva: solo se copia (sin entrar en el historial del portapapeles), y el indicador lo dice. Quédate en la misma ventana hasta el pegado: Scriibe comprueba la aplicación, no la pestaña ni el documento. Si el modelo responde en lugar de reescribir («Aquí tienes…», «Ninguna falta», o una dirección web, un correo o un número ausentes de tu selección), no se sustituye nada: «Reformulación imposible». «Nada que cambiar»: el modelo ha devuelto el texto tal cual. La selección tiene 3 000 caracteres como máximo. Ni la selección, ni la consigna, ni el texto reformulado entran en el historial o el registro (solo las longitudes, el motor y la duración), y tu portapapeles anterior se restaura, como con un fragmento. Sin selección, la consigna da «Comando desconocido». *Límite:* en un editor de código, la copia sin selección toma la línea entera; Scriibe la cree entonces seleccionada y la sustituye.- **Desactivar un comando**: en la página «Comandos de voz», cada comando tiene su interruptor «Activo». Desmarcado, ya no se reconoce: **sin la tecla de comando**, su frase vuelve a ser texto pegado; **bajo la tecla**, el indicador dice «Comando desactivado» y no se hace nada. Las frases, los atajos y el propio comando siguen ahí (siempre puedes modificarlos o eliminarlo): basta con volver a marcarlo para recuperarlo. El interruptor de todos los comandos sigue encima y conserva su función; los interruptores de cada comando se conservan cuando está apagado. Siguen al usuario (cambiar de usuario cambia el conjunto de comandos) y salen con él al exportar en el caso de los comandos integrados; un usuario antiguo sin este ajuste tiene todos sus comandos activos.

> Las frases se cambian en la página «Comandos de voz»: dos palabras como mínimo, y una frase no puede servir para dos comandos. Un interruptor apaga todos los comandos. En Mac, Windows y Linux actúan sobre el texto seleccionado; si una aplicación no deja leer su selección, el indicador dice «Selección ilegible» y no se cambia nada.

[→ Abrir los comandos de voz](tab:commands)

## Motores y modelos {#engines}

### Lo que pasa entre tu voz y el texto

Cuando sueltas la tecla, tu frase pasa por varias etapas, cada una a cargo de alguien (o algo) distinto:

1. **El micrófono** graba lo que dices mientras mantienes la tecla. Nada más: es un simple archivo de sonido.
2. **La transcripción** (Whisper, o Deepgram en línea) escucha ese sonido y escribe las palabras. Es como un subtitulador: oye, no interpreta. Escribe lo que cree oír, con una puntuación aproximada, y puede equivocarse con un nombre propio o una palabra rara.
3. **Las correcciones de texto** aplican reglas fijas, sin modelo y sin espera: los signos dictados («punto y aparte», «abre paréntesis»), las listas y tu diccionario («cloud code» → «Claude Code»).
4. **La corrección** la hace un **modelo de lenguaje** (llama.cpp en este ordenador, u OpenRouter en línea). Este sí entiende el sentido: quita las muletillas y las repeticiones, corrige la puntuación, reformula si el modo lo pide, y traduce si mantienes la tecla de traducción. Sigue la consigna del modo elegido, y una protección comprueba que no ha respondido por ti ni inventado texto.
5. **La tipografía** pone los espacios y los signos como corresponde (¿ ?, ¡ !, las comillas « » y los apóstrofos), y luego Scriibe **pega** el resultado donde está tu cursor.

> Dos modelos distintos trabajan, pues, uno tras otro: el que escucha (Whisper) y el que redacta (el modelo de corrección). No sirven para lo mismo, y se puede elegir uno en local y el otro en línea.

> Dos palabras que no hay que confundir: la «corrección» es la depuración automática que sigue a cada dictado (la etapa de arriba, con el modo elegido); la «reformulación» es el comando de voz sobre una selección, bajo la tecla de comando («reformula más corto»). Son dos funciones diferentes.

### Un programa, un modelo: ¿para qué sirve elegir?

Cada etapa tiene dos piezas. El **programa** (*whisper-server*, *llama-server*) es el motor: pequeño, sabe hacer funcionar un modelo. El **modelo** es un archivo grande que contiene todo lo que la inteligencia artificial ha aprendido: es él quien da la calidad. Un mismo programa puede hacer funcionar modelos muy distintos, de ahí la elección.

Elegir un modelo es elegir un compromiso entre cuatro cosas:

- **La calidad.** Un modelo grande oye mejor (Whisper «small» más que «base») o redacta mejor (un modelo de 3 000 millones de parámetros más que uno de 0,5 mil millones). Un modelo pequeño se equivoca más: una palabra mal oída, una frase mal reformulada, una rectificación «non pardon» sin corregir.
- **La velocidad.** Un modelo grande hace más cálculos, así que tarda más. En un portátil de 4 núcleos sin una tarjeta gráfica de verdad, Whisper «small» cuantizado tarda unos 9 s en transcribir un dictado de 10 a 25 s (medido), frente a unos 3 s de «base»; un dictado de 10 s o menos va más rápido (unos 3 s medidos con «small» sin cuantizar, aún no medidos con la versión cuantizada). Un modelo de redacción de 3 000 millones de parámetros añade una decena de segundos por frase. Un servicio en línea responde en unos dos segundos, porque funciona en máquinas potentes.
- **El espacio y la memoria.** Un modelo ocupa de unos cientos de MB a varios GB en el disco, y otro tanto en memoria cuando trabaja. Una tarjeta gráfica de 2 GB no aguanta un modelo de 2 GB: Scriibe pasa entonces solo al procesador.
- **La privacidad y el coste.** En local, tu voz y tu texto se quedan en el ordenador, y es gratis. En línea (Deepgram, OpenRouter) es rápido, pero tu voz o tu texto salen hacia el servicio, y hace falta una clave (a menudo de pago).

Si no tienes una idea precisa, deja que elija el asistente: mide tu ordenador y propone la combinación que conviene, con los tiempos medidos de verdad. Puedes **volver a lanzarlo cuando quieras** (botón de arriba, o Motores y modelos) si cambias de ordenador, de tarjeta gráfica o de opinión. El asistente no termina mientras no haya instalados un motor y un modelo de transcripción (salvo motor en línea con su clave): te dice lo que falta. Si tu sistema está en español, el idioma de dictado se ajusta a «Español»; si no está ni en francés, ni en inglés, ni en español, a «multi»; en una máquina potente (tarjeta gráfica, 12 GB de memoria), propone el modelo Whisper «turbo».

### Elegir la transcripción: en este equipo o en línea

La tarjeta «Transcripción y corrección» (Motores y modelos) tiene un campo «Transcripción:». Lista los motores de transcripción que Scriibe conoce. Cada uno dice adónde va tu voz:

- **«Whisper (en este equipo)»** («Local»): tu voz se queda en el equipo, sin Internet y sin clave. Hacen falta el programa y un modelo instalados, y es más lento en un equipo poco potente.
- **«Deepgram (nube)»** («Nube»): el sonido de cada dictado va a Deepgram, un servicio en línea. Es rápido, pero necesitas una clave (Perfil) e Internet, y suele ser de pago. La pantalla lo recuerda: «Tu voz va a Deepgram, un servicio en línea.»

Un motor que no puede funcionar aparece en gris con «— no disponible», y el motivo se muestra debajo (una clave que falta, por ejemplo). El que ya elegiste sigue seleccionable para que lo veas. Con «Sin conexión estricta», el motor en línea aparece en gris: el dictado se rechazaría. Cambiar de motor no borra nada y no toca la corrección, que se ajusta aparte: puedes transcribir en local y corregir en línea, o al revés. La elección vale desde el siguiente dictado.

### ¿Para qué sirve el campo «Tarjeta gráfica»?

Solo concierne a la **corrección con llama.cpp** (no aparece con los demás motores, y no cambia nada en la transcripción de Whisper). Le dice a *llama-server* en qué hardware hacer funcionar el modelo. **Automático** deja decidir a llama.cpp, y Scriibe vuelve solo al procesador si el modelo no cabe en la memoria de la tarjeta. **Solo procesador** fuerza el procesador. «Listar las tarjetas» muestra las que *llama-server* sabe usar. Es útil en un portátil con dos tarjetas (una integrada, una dedicada) cuando la elección automática sale mal, o cuando el modelo es demasiado grande para la tarjeta.{{if mac}} En Mac, llama.cpp usa por sí mismo la tarjeta del Mac (Metal): el ajuste Automático casi siempre basta.{{/if}}{{if linux}} En Linux, el programa que propone Scriibe es la versión de procesador: el campo solo tiene efecto con un *llama-server* compilado para una tarjeta.{{/if}}

### ¿Qué versión de los programas?

Los programas que Scriibe instala él mismo están **gestionados**: cada versión de Scriibe fija la versión de *whisper-server* y de *llama-server* que ha probado, verificada con la firma del autor. La tarjeta «Estado de la instalación» (Motores y modelos) muestra esa versión («b8123 (vulkan), gestionado por Scriibe»). Un programa instalado de otra manera (Homebrew, gestor de paquetes) es un **motor del sistema**: Scriibe solo lo toma si no tiene un motor gestionado, salvo que marques «Usar primero los motores del sistema» en la tarjeta «Los programas» (ajuste avanzado, para quien compila llama.cpp él mismo; se aplica en el próximo arranque).

**Volver a la versión anterior de un programa.** Scriibe guarda la versión que se usaba antes de la última instalación de un programa (la de la actualización, de un botón o del primer arranque). Si la nueva te da problemas, la tarjeta «Estado de la instalación» ofrece «Volver a la versión anterior» junto al programa afectado. Antes de cambiar nada, Scriibe *prueba* la versión anterior con tus modelos, como hizo con la nueva: si ya no los lee (un modelo reciente puede exigir un programa reciente), no se restablece, la página dice por qué y no cambia nada. Si pasa la prueba, se usa desde el siguiente dictado, nunca a mitad de uno, y la versión que se deja pasa a ser la «anterior»: puedes volver a ella de la misma manera. Este regreso solo concierne a un programa gestionado por Scriibe; el regreso del propio Scriibe (tarjeta «Versión de Scriibe» de Datos y sistema) es otro botón.

**Versiones de los motores (Instalación).** La tarjeta «Versiones de los motores» lista las versiones de whisper.cpp y de llama.cpp que esta versión de Scriibe ha probado. «Instalar» coloca una junto a la que está en uso, nunca encima (antes se te muestran el tamaño y el origen). «Probar» compara la versión instalada con la que está en uso en tu ordenador: para llama.cpp, las frases tipo de la prueba de los modos; para whisper.cpp, tres frases que lees al micrófono (la grabación se queda en memoria y nunca se escribe ni se envía). Ves el tiempo, el texto y la memoria que usa cada versión, sin veredicto: te toca juzgar a ti. «Poner en uso» prueba la versión con tus modelos antes de usarla; «Volver a la versión por defecto» restablece la de Scriibe. Un motor del sistema (Homebrew, PATH) no aparece aquí: Scriibe no lo verifica. Al final de la tarjeta, «Buscar versiones nuevas» consulta GitHub cuando haces clic (nunca solo, y nada en modo sin conexión estricto) para decir qué ha salido en llama.cpp, whisper.cpp y Unsloth; no se descarga nada. «Instalar» en una fila toma la versión directamente de su autor, sin esperar una versión de Scriibe: no está en el manifiesto firmado, solo se controla la suma SHA-256 publicada por GitHub y queda marcada como «no comprobada por Scriibe». Su fila desaparece de la lista cuando ya no está en el ordenador. Se instala al lado de la que está en servicio; pruébala antes de ponerla en servicio. whisper.cpp no publica nada para Mac. Tras una actualización de Scriibe, vuelve la versión predeterminada. Entre las versiones de llama.cpp hay una compilación de Unsloth («b13171 (Unsloth)»): Scriibe ha comprobado su suma SHA-256 y su origen (GitHub, `unslothai/llama.cpp`), pero contiene código que el equipo de llama.cpp no ha revisado; nunca es la versión por defecto, la eliges tú. El whisper.cpp de Unsloth no se ofrece: se publica sin sus bibliotecas y depende de una compilación concreta de su llama.cpp, así que Scriibe no podría verificar un archivo completo.

**Desinstalar una versión.** En una fila «instalada» o «anterior, guardada», el botón «Desinstalar» elimina esa versión. Antes, Scriibe te dice la versión y el espacio que se libera, y que la eliminación es **definitiva**: sin papelera ni archivo, habrá que volver a descargarla para recuperarla. Dos versiones están **protegidas**: la que está «en uso» (no tiene botón) y la que una actualización de Scriibe apartó para su propio «Volver» (el botón aparece en gris, con el motivo). El botón también se niega durante un dictado, una prueba o una instalación; vuelve a intentarlo cuando termine. Si un archivo está abierto, la versión no se elimina y la página lo dice. Si desinstalas la versión «anterior», «Volver» y el regreso automático en caso de fallo ya no serán posibles: si el motor en uso falla, Scriibe ya no volverá solo a la versión antigua.

**No dictar durante una prueba.** Mientras una prueba o un ensayo de versión está en marcha, aparece un aviso arriba de todas las páginas: «No dictes durante la prueba: la interrumpe.» (o, para el ensayo antes de poner una versión en uso: «No dictes durante el ensayo de la versión: lo perturba.»). Un dictado detiene la prueba después de la frase en curso (el resultado queda entonces parcial); durante el ensayo, carga un segundo motor y puede hacerlo fallar. El dictado no se bloquea: te toca esperar. El aviso desaparece solo al terminar, y vuelve si recargas la página mientras sigue en marcha. Con whisper.cpp, no aparece mientras lees las tres frases con «Grabar mi voz»: solo una vez pulsado «Lanzar la prueba».

**Un programa rechazado.** Si Scriibe dice que un programa «se ha modificado desde su instalación», no lo ejecuta, por seguridad. El botón «Reinstalar», en el aviso de error y en la tarjeta «Estado de la instalación», vuelve a descargar la versión verificada y la pone en servicio; no se descarga nada sin ese clic. Con «Sin conexión estricto», desmarca la casilla mientras reinstalas.

### Tarjetas bloqueadas

Una tarjeta cuyo paso anterior falta conserva su título pero solo muestra una frase, «Primero hace falta…», y **un** botón que lleva a ese paso: por ejemplo «Primero hay que instalar los programas» para las versiones de los motores, «Todavía no hay ningún modelo» para los modelos instalados, «Primero hace falta una limpieza del texto en servicio» para el banco de pruebas de la limpieza, «Primero hay que poder dictar» para el banco de dictado, o «Reformular necesita un modelo de limpieza del texto» para la reformulación. El bloqueo nunca se recuerda: se levanta solo en cuanto el paso está hecho.

### Tarjeta «Los programas»

**Para qué sirve.** Instala los dos programas que hacen funcionar los modelos en este ordenador: *whisper-server* para la transcripción, *llama-server* para la corrección. Un modelo solo no hace nada: necesita su programa.

**Cuándo usarla.** Cuando la tarjeta «Estado de la instalación», justo encima, muestra una ✘ delante de *whisper-server* o *llama-server* (normalmente el asistente de inicio los instala por ti). Si solo dictas en línea (Deepgram y OpenRouter), no los necesitas.

1. Haz clic en «Ver el tamaño y el origen» debajo del programa que falta.
2. Lee el nombre del archivo, su tamaño y la dirección de donde viene, y haz clic en «Descargar».
3. Confirma en la ventana que se abre: no se descarga nada antes de tu permiso.
4. Espera a que la barra llegue al final: aparece «✔ instalado», y la ✘ de «Estado de la instalación» pasa a ✔.

{{if mac}}En Mac, estos programas son los de Scriibe, verificados con la firma del autor, y cada actualización de Scriibe los renueva; Homebrew es otra manera de instalarlos. {{/if}}{{if windows}}Con una tarjeta gráfica se proponen dos versiones más rápidas: «llama-server (tarjeta gráfica Vulkan)» para la corrección y «whisper-server (tarjeta NVIDIA, CUDA — beta)» para la transcripción. Cada una sustituye a la versión de procesador; para volver atrás, vuelve a descargar la versión de procesador. {{/if}}Deja sin marcar «Usar primero los motores del sistema» si no instalas estos programas tú mismo.

La tarjeta solo muestra los programas de tu sistema ({{if mac}}Mac{{/if}}{{if windows}}Windows{{/if}}{{if linux}}Linux{{/if}}): los que Scriibe ejecuta, nada más. ¿Ya tienes LM Studio? No hace falta otro programa: elige su carpeta en la tarjeta «Carpeta de modelos» para que llama-server lea sus modelos, o elige el motor LM Studio para la corrección (Motores, arriba de la página).

### Tarjeta «Carpeta de modelos»

**Para qué sirve.** Scriibe guarda sus modelos en su propia carpeta, y sus descargas van siempre allí. Esta tarjeta le indica una carpeta **más**, la de LM Studio por ejemplo: sus modelos se leen en su sitio, sin copiarlos, y aparecen en «Modelos instalados» y en la elección del modelo. Scriibe nunca escribe, mueve ni elimina nada en ella, y nunca cierra un programa que la use.

**Cuándo usarla.** Cuando ya tienes modelos en otro sitio (LM Studio, un disco externo): evitas guardar dos copias de varios GB.

1. Haz clic en «Carpeta de LM Studio» (el botón solo aparece si se encuentra LM Studio), o en «Elegir una carpeta…» y señala la carpeta que contiene los modelos.
2. Lee la línea bajo la ruta: cuántos modelos se encuentran y cuántos son adecuados para Scriibe, o por qué no se puede leer la carpeta.
3. Elige el modelo en la parte Motores, arriba de la página: los modelos probados, y luego los adecuados, aparecen primero.
4. Para volver solo a la carpeta de Scriibe, haz clic en «Ninguna (solo la carpeta de Scriibe)».

La elección se conserva tras reiniciar. Si la carpeta desaparece (disco desconectado, carpeta renombrada), Scriibe sigue con sus propios modelos y conserva el ajuste: todo vuelve cuando vuelve la carpeta. Un modelo de corrección de más de 6 GB es «no adecuado»: demasiado lento para un dictado. Solo se leen los modelos GGUF y Whisper (ggml); los demás formatos (MLX, ONNX) se ignoran. {{if mac}}Si macOS deniega el acceso (Documentos, Escritorio, iCloud Drive, disco externo), autoriza a Scriibe en Ajustes del Sistema → Privacidad y seguridad → Archivos y carpetas.{{/if}}

### Tarjeta «Modelos instalados»

**Para qué sirve.** Lista los modelos guardados en la carpeta de Scriibe: su nombre, su función (transcripción o corrección), su tamaño, y «en uso» para los que sirven ahora mismo. Una «descarga interrumpida» es un archivo incompleto: puedes eliminarlo.

**Cuándo usarla.** Para ver lo que ya tienes antes de descargar otro, o para liberar espacio: un modelo pesa desde unos cientos de MB hasta varios GB.

1. Busca el modelo que ya no necesitas (el tamaño está junto al nombre).
2. Haz clic en «Eliminar», lee el nombre y la ubicación, y confirma.
3. Si era el modelo «en uso», elige otro en la parte Motores, arriba de la página, o instala uno.

Los modelos de la carpeta elegida (tarjeta «Carpeta de modelos») también aparecen, marcados «en la carpeta elegida (solo lectura)»: sin botón «Eliminar», Scriibe nunca los elimina.

### Tarjeta «Modelos recomendados»

**Para qué sirve.** Modelos probados con Scriibe, para empezar sin buscar: tres modelos Whisper para la transcripción («large-v3-turbo» recomendado) y un solo modelo de corrección, Gemma 4 E4B, el único que pasó por el banco con buen resultado. Cuanto más grande es un modelo, mejor oye o redacta, y más lento es; por encima de 6 GB, un modelo de corrección es demasiado lento para un dictado.

**Cuándo usarla.** En el primer arranque si el asistente no lo ha hecho, o cuando quieres un modelo más preciso o más rápido que el tuyo. Si no lo tienes claro, el asistente del Inicio elige por ti.

1. Lee la línea debajo de cada modelo: lo que vale y su tamaño aproximado.
2. Haz clic en «Ver el tamaño y el origen», léelo, luego «Descargar» y confirma.
3. Una vez «✔ instalado», comprueba en la parte Motores, arriba de la página, que es el elegido.
4. Para juzgar el cambio, haz una pasada del banco de dictado (Pruebas de rendimiento) antes y después.

¿Ya tienes este modelo en LM Studio? No lo descargues otra vez: elige la carpeta de LM Studio en la tarjeta «Carpeta de modelos».

### Tarjeta «Añadir un modelo desde Hugging Face»

**Para qué sirve.** Hugging Face es el gran sitio donde se publican los modelos. La tarjeta busca allí un modelo que no está en la lista recomendada, por ejemplo uno publicado hace poco.

**Cuándo usarla.** Cuando sabes qué modelo quieres probar. Para un primer ajuste, mejor los modelos recomendados: esos se han probado con Scriibe.

1. Elige el tipo de modelo: «Corrección (GGUF)» o «Transcripción (Whisper)».
2. Escribe palabras para buscar («qwen3 instruct», «gemma»), el nombre de un repositorio («propietario/nombre») o su dirección, y haz clic en «Buscar». Los resultados se ordenan por «más descargados», «tendencia» o «más recientes».
3. Haz clic en un repositorio: aparecen sus archivos con su tamaño real.
4. Para la corrección, toma un archivo cuyo nombre contenga «Q4_K_M»: un buen equilibrio entre tamaño y calidad. Cuanto más grande es el archivo, más lento es.
5. Haz clic en «Descargar», lee el nombre, el tamaño y el origen, y confirma.
6. Una vez «✔ instalado», elige el modelo en la parte Motores, arriba de la página.

> Un modelo encontrado así no se ha probado con Scriibe: puede ser lento, demasiado grande para tu memoria o seguir mal las instrucciones. Compáralo primero con el banco de pruebas de la corrección (Pruebas de rendimiento). La búsqueda va a Internet, solo cuando haces clic.

[→ Elegir los motores](tab:engines#moteurs) [→ Instalar un modelo](tab:engines#install-modeles-recommandes) [→ Comparar con el banco de dictado](tab:measures#bench-banc-de-dictee-les-17-phrases-de-scribe)

## En este ordenador o en línea {#privacy}

{{if settings}}Con tus ajustes actuales, {{if whisper}}tu voz se queda en este ordenador{{/if}}{{if deepgram}}la grabación de cada dictado sale hacia Deepgram{{/if}}, y {{if cleanup-none}}ningún modelo limpia el texto (la traducción no está disponible entonces){{/if}}{{if cleanup-local}}el texto se limpia en este ordenador{{/if}}{{if cleanup-online}}el texto sale hacia OpenRouter para limpiarse{{/if}}.{{if all-local}} Tu voz y tu texto se quedan en este ordenador.{{/if}}{{/if}}

- **Whisper** (transcripción) y **llama.cpp** (corrección) funcionan en este ordenador: tu voz y tu texto se quedan en el ordenador.
- **Deepgram** recibe la grabación de cada dictado, una vez soltada la tecla (nada fuera de tus dictados); **OpenRouter** recibe el texto transcrito para corregirlo.
- **Memoria**: Whisper se detiene tras 10 minutos sin dictado y vuelve al pulsar la tecla, mientras hablas; el modelo de corrección de llama.cpp se libera tras 30 minutos por defecto (ajustable, para uno y otro: de 1 minuto a 1 hora, o «Nunca»). *Por qué:* ocupan varios GB de memoria. Tras una liberación, el primer dictado es más lento: en un ordenador sin tarjeta gráfica, cuenta de 15 a 45 s para el modelo local; la precarga al arrancar lo evita para el primero.
- Las palabras de «Palabras» acompañan al dictado: hacia Deepgram y OpenRouter si los usas.
- La traducción siempre pasa por el motor de corrección, incluso en Literal.
- Elige «Ninguno» como corrección para no cargar ningún modelo: el texto se transcribe tal cual (signos dictados, diccionario, tipografía). Los modos y la traducción no están disponibles entonces.
- El historial, el diccionario, los ajustes y las pasadas del banco se quedan en este ordenador, en la carpeta de datos (Datos y sistema).
- Historial, tarjeta «Privacidad del historial»: desmarca «Guardar el texto de los dictados» para conservar solo las estadísticas (fecha, aplicación, palabras, duración, tiempos); «Guardar el texto de los comandos de voz» (desmarcado por defecto) regula aparte la frase oída de los comandos; o «Conservar solo los últimos días»: los dictados más antiguos se eliminan, solo quedan totales por día, sin texto, para el Inicio. Antes de cualquier eliminación se muestra una vista previa del número de dictados afectados. Esto no cambia lo que reciben Deepgram u OpenRouter durante el dictado.
- Las claves de Deepgram y de OpenRouter nunca se muestran ni se escriben en el registro; {{if mac}}se guardan en el llavero del Mac.{{/if}}{{if linux}}en Linux, se guardan en el llavero del escritorio (Secret Service, paquete libsecret-tools); sin llavero, no se guarda nada y las das mediante variables de entorno, antes de iniciar Scriibe.{{/if}}{{if windows}}se guardan en el Administrador de credenciales de Windows.{{/if}}
- **Motores avanzados**: pasan por otra app (LM Studio, Unsloth Desktop, Ollama) que instalas y configuras tú; llama.cpp, integrado en Scriibe, basta para empezar. En el selector «Corrección» aparecen en el grupo «Avanzado · apps de modelos».
- **Unsloth Desktop** (motor de limpieza en este equipo): Scriibe solo le habla en la dirección de este equipo (`localhost`, `127.0.0.1` o `::1`), incluso fuera del modo sin conexión estricta, porque su clave nunca va a otro sitio. La clave se crea en Unsloth Desktop y se pega en Motores y modelos; se guarda en el almacén seguro del sistema, nunca en un archivo ni en el registro. Cargas el modelo que prefieras en Unsloth Desktop, o eliges uno en «Modelos propuestos por Scriibe» (Motores y modelos, bloque Unsloth Desktop): Unsloth Desktop lo descarga de Hugging Face (repositorio `unsloth`) y luego lo carga, con el avance a la vista. La lista es cerrada y viene con Scriibe: archivos de 6 GB como máximo, de una familia ya probada en el banco de la corrección, en francés, inglés y español. Hoy: Gemma 4 E4B (QAT), el recomendado (el mejor en el banco para títulos citados y concordancias); Gemma 4 E2B (QAT), para un equipo de 8 GB; Qwen3.5 2B, el más ligero, que corrige menos (títulos citados, concordancias). Si ya hay un modelo cargado, Scriibe te avisa de que Unsloth Desktop lo descargará antes de continuar; para cancelar, usa Unsloth Desktop. Scriibe nunca descarga ni borra nada por su cuenta, y el botón aparece desactivado sin conexión estricta (Unsloth puede ir a Internet). Si Unsloth está cerrado, el dictado se pega sin limpieza, con un mensaje.

### Sin conexión estricta

La casilla «Sin conexión estricta» (Motores y modelos) garantiza que **nada sale de este ordenador**, ni siquiera con un clic.

- **Rechazado**: Deepgram y OpenRouter (el dictado se rechaza con un mensaje, nunca con un cambio silencioso a otro motor), LM Studio u Ollama en una dirección que no sea `localhost`, `127.0.0.1` ni `::1`, la comprobación automática de versión y la puesta en marcha automática de los motores al arrancar.
- **También rechazado, incluso con un clic**: descargar un modelo o un programa (pestaña Instalación), buscar en Hugging Face, buscar o instalar una actualización de Scriibe (pestaña Actualización). Los botones aparecen desactivados, con una frase que dice qué desmarcar. Una descarga en curso se detiene al marcar la casilla (el archivo parcial se conserva).
- **Para instalar o actualizar**: desmarca «Sin conexión estricta», haz la instalación y vuelve a marcarla.
- **No afecta**: los comandos de voz que abren una búsqueda (Google, Amazon, YouTube, Wikipedia) o un correo nuevo. Scriibe no envía nada: abre tu navegador o tu correo, a petición tuya.
- Si Deepgram es tu motor de transcripción, elige primero Whisper: la casilla no cambia de motor por sí sola.

[→ Los motores](tab:engines#moteurs) [→ Privacidad del historial](tab:history#conservation)

## Perfil {#profile}

### Varios usuarios

Si varias personas dictan en el mismo ordenador (o si quieres separar dos usos), cada una tiene su **usuario**: su diccionario, sus modos personales, sus comandos, su historial y sus estadísticas, y sus ajustes de persona (nombre, género, idiomas, modo elegido, conservación del historial). Las teclas, el micrófono, los sonidos, los motores, la apariencia y las claves de API siguen siendo los del ordenador, comunes a todos. Todo se guarda en la carpeta de datos, bajo «utilisateurs». Una persona sola tiene un solo usuario («Principal») y casi no ve nada de este capítulo.

- **Gestionar los usuarios.** Perfil, tarjeta «Usuarios»: «Crear un usuario» (vacío, o copiado del usuario activo: sus ajustes de persona y su diccionario, nunca el historial ni las estadísticas), «Renombrar», «Usar» para pasar a otro, «Apartar».
- **Pasar de uno a otro.** Por la tarjeta «Usuarios» o, en cuanto hay dos usuarios, por el submenú «Usuario» del icono {{if mac}}en la barra de menús{{/if}}{{if linux,windows}}junto al reloj{{/if}}, que marca al usuario activo. No hay atajo de teclado, para no cambiar sin verlo. El cambio se rechaza durante un dictado. La página se recarga; el Inicio te saluda por el nombre del usuario activo (si tu nombre está vacío) y muestra sus estadísticas. El comienzo de la consigna del modelo cambia (palabras, modo, género): el modelo se precarga de nuevo y el primer dictado siguiente puede ser un poco más lento.
- **Apartar.** (El botón sustituye a «Eliminar»: no se borra nada.) Tras la confirmación, la carpeta del usuario se mueve a «utilisateurs-supprimes», dentro de la carpeta de datos: Scriibe nunca la borra. Para recuperarlo, devuelve su carpeta a «utilisateurs» a mano y vuelve a abrir Scriibe. El usuario activo no se aparta: pasa antes a otro.
- **Dos ventanas, o el icono mientras la página está abierta.** Si el usuario cambia mientras la página está abierta, se da cuenta en unos segundos y se recarga. Si guardas justo antes, Scriibe se niega a escribir en el otro usuario, recarga la página y te lo dice: no se mezcla nada, pero lo que acababas de hacer hay que repetirlo.

La copia de seguridad completa (Datos y sistema) contiene al usuario activo y los ajustes del ordenador: para guardar a todo el mundo, hazla para cada usuario, pasando de uno a otro.

[→ Gestionar los usuarios](tab:profile#utilisateurs)

### Exportar e importar un usuario

Para recuperar su configuración en otro ordenador, guardarla o dársela a alguien: Perfil, tarjeta «Usuarios», «Exportar…» en la fila del usuario (el activo u otro: así se puede exportar antes de apartar a un usuario). Scriibe muestra lo que va a salir, por categoría, con una casilla cada una y la lista a un clic, y luego abre el cuadro «Guardar como» del sistema{{if linux}} (en Linux, si el escritorio no ofrece ninguno, el archivo se coloca en la carpeta Documentos, sin sobrescribir nunca un archivo que ya existe){{/if}}. El archivo **.scriibe.json** no está cifrado: relee antes de compartirlo.

- **Lo que sale.** Los ajustes de persona (idiomas, género, modo elegido, fidelidad de Simple, modos ocultos del menú, viñeta de las listas, comandos de voz y sus frases), las palabras, las correcciones, los modos personales (con o sin sus ejemplos), las consignas modificadas de los modos incluidos, los comandos personales y sus frases. El **nombre y el nombre visible** están desmarcados por defecto.
- **Lo que nunca sale.** Las claves de API, el historial, las estadísticas (y los ajustes que regulan su conservación), el banco de pruebas y los ajustes del ordenador (teclas, micrófono, sonidos, motores, apariencia). Para guardarlo todo, está la copia de seguridad completa.
- **Importar.** «Importar un usuario…», y elige el archivo (en Linux, escribe su ruta). Scriibe rechaza lo que no es un archivo de usuario o es demasiado grande, y luego muestra una vista previa: un nombre que dar y una casilla por categoría. **Una importación siempre crea un usuario nuevo**, que no pasa a ser activo de entrada, y no toca ninguno de los existentes; un nombre ya ocupado recibe un número. Mismos límites y mismas reglas que las importaciones del diccionario y de los comandos: identificadores nuevos, títulos numerados, atajos ilegibles descartados. Relee un archivo que venga de otra persona: una corrección sustituye una palabra en todos tus dictados, una consigna se da al modelo, un comando pulsa un atajo de la aplicación.

### Los usuarios y las versiones anteriores de Scriibe

En el primer arranque que ordena los datos por usuario, Scriibe hace primero una **copia de seguridad** de tus archivos en «sauvegarde-avant-utilisateurs-*fecha*» (dentro de la carpeta de datos), y luego crea el usuario «Principal» con tu nombre, tu diccionario, tu historial y tus estadísticas. Scriibe nunca borra esa carpeta: elimínala tú cuando estés seguro de que no vas a volver atrás. Conserva tu historial tal como estaba, textos dictados incluidos, aunque ajustes después «Guardar el texto» en no; la desinstalación la manda a la Papelera junto con lo demás.

- **Volver a una versión anterior de Scriibe.** No conoce los usuarios: lee la carpeta de datos sin error, pero tu diccionario, tus modos y tu historial aparecerán vacíos. Para recuperarlos, sal de Scriibe y devuelve a mano, en la raíz de la carpeta de datos, los archivos de la carpeta de copia de seguridad (settings.json, dictionary.json, history.json, history-totals.json). Si más tarde vuelves a abrir la nueva versión, retoma el usuario existente en lugar de crear otro.
- **Copiar encima la carpeta de Scribe.** Si copias la carpeta de datos de Scribe en una carpeta ya ordenada por usuario, Scriibe deja a tu usuario tal cual y no fusiona nada: los archivos copiados se apartan en una nueva copia de seguridad. Para recuperar los datos de Scribe, copia su carpeta antes del primer arranque de esta versión de Scriibe.
- **Si falla el ordenamiento.** Scriibe mantiene la organización antigua durante ese arranque y reintenta en el siguiente; el registro dice el motivo, y la tarjeta «Usuarios» avisa de que los usuarios no están disponibles.

## Apariencia {#indicator}

Durante el dictado, un pequeño indicador flotante en la parte inferior de la pantalla muestra cómo va Scriibe, sin que tengas que mirar a otro sitio. Nunca toma el foco: lo que escribes sigue yendo a tu aplicación. *Por qué:* sin ella, no sabrías si Scriibe te oye hasta haber hablado en el vacío.

::: samples
Escuchando
Poniendo en limpio
Pegado
:::

- **Escuchando**: «Escuchando…», o un punto o una curva que sigue tu voz según el estilo. «No oigo nada…» o «Apenas te oigo…» si el micrófono está demasiado débil.
- **Poniendo en limpio**: un arco que gira (con «Poniendo en limpio…» en el indicador), el tiempo de transcribir y corregir. En una traducción, se anuncia el idioma.
- **Pegado**: una ✓ confirma que el texto ha llegado.
- **{{if mac}}El icono de la barra de menús{{/if}}{{if windows}}El icono junto al reloj{{/if}}{{if linux}}El icono de la barra superior{{/if}}** siempre cambia de color: **gris** en reposo, **rojo** durante la escucha, **naranja** durante el procesamiento, **verde** una vez pegado el texto, **azul** para un mensaje. Sirve cuando el indicador está apagada.{{if linux}} Si tu escritorio no muestra el icono, el estado se lee en la barra lateral de la página.{{/if}}
- {{if mac,linux}}**El modo junto al icono**: en Apariencia, tarjeta «Aspecto del indicador», la casilla «Escribir el modo activo junto al icono de la {{if mac}}barra de menús{{/if}}{{if linux}}barra superior{{/if}}» (desmarcada al principio) escribe el nombre corto del modo (Simple, Formal, Literal…) junto al icono, y lo cambia en cuanto cambias de modo. El nombre de un modo personal demasiado largo se corta con «…». Es un ajuste del ordenador, como el resto de la apariencia. *Por qué:* ves el modo sin abrir el menú.{{/if}}{{if windows}}**El modo en la información emergente**: pasa el ratón por el icono junto al reloj; la información emergente indica el estado y el modo activo («… · Mode: Simple»). Windows no muestra texto junto al icono: no hay casilla que marcar.{{/if}}
- **Error**: cuando un comando no se reconoce o no se ejecuta, o cuando el dictado falla (micrófono, transcripción), el indicador se queda visible con lo ocurrido, hasta un clic en su cruz ✕ o hasta tu siguiente dictado. Para un comando, un sonido grave corto lo acompaña (salvo que hayas apagado los sonidos). Hacer clic en la cruz está pensado para no tomar el foco (tu aplicación lo conserva); si, en tu sistema, lo que tecleas deja de ir a tu aplicación tras un clic, haz clic de nuevo en tu aplicación.
- **Mensaje**: un texto copiado sin pegar, un consejo o un rechazo se muestra en el indicador 10 segundos por defecto; la duración se ajusta en Apariencia, tarjeta «Aspecto del indicador», «Duración de los mensajes» (de 3 a 30 segundos). Las confirmaciones breves («No se oyó nada», «Abriendo la aplicación») conservan su corta duración. *Por qué:* 4 segundos no bastaban para leer una frase que cita una ruta de menús. Cuando un mensaje (o un error) cita una tarjeta, **haz clic en el indicador**: la ventana de Scriibe se abre en esa tarjeta, desplegada. Hacer clic no toma el foco de tu aplicación, igual que la cruz ✕.
- **Comando y traducción**: durante un dictado de comando, el indicador toma un color propio (rosa por defecto) y muestra una marca «›_»; durante una traducción, se vuelve naranja por defecto con «A→». Así ves de un vistazo qué modo has lanzado, sin depender solo del color. Los dos colores se eligen en Apariencia («Color en comando», «Color en traducción»). El estilo «punto», demasiado pequeño para una marca, solo cambia de color. Con las dos teclas pulsadas (búsqueda traducida), el indicador conserva el color del comando y muestra «›_ A→».
- Tres estilos (indicador, punto sobrio, vúmetro), tres posiciones, doce colores y una transparencia ajustable. El indicador está activo por defecto; se apaga en los ajustes. La apariencia de la ventana (clara, oscura o la del sistema) se ajusta en el mismo sitio, en Apariencia.

### Vista: Esencial o Avanzada

Al principio, Scriibe solo muestra lo **Esencial**: lo que sirve para dictar, ajustar tu texto e instalar. Todo lo marcado «Avanzado» (las versiones de los motores, las direcciones de LM Studio, Ollama y Unsloth, la importación de modos, varios usuarios, Pruebas de rendimiento…) está oculto, pero no se borra nada. Un botón al final del menú, encima de «Ayuda», cambia de vista: «Mostrar todo (vista avanzada)» o «Volver a lo esencial»; la tarjeta «Vista» de Apariencia hace lo mismo. Un enlace que apunta a una tarjeta oculta (en la Ayuda, un mensaje, un bloqueo) la muestra con un aviso «Ajuste avanzado» y un botón «Mostrar todo». Un ajuste que ya usas (un motor LM Studio en servicio, un modo tuyo, un segundo usuario…) sigue visible. Si ya usabas Scriibe antes de esta versión, lo ves todo, como antes.

### Añadir un idioma

Scriibe habla tres idiomas (francés, inglés, español), pero puedes añadir otros sin instalar nada: un idioma es una carpeta de archivos que dejas en la carpeta de Scriibe. *Por qué:* un idioma más no necesita actualización ni compilación, solo una carpeta que Scriibe comprueba antes de aceptarla.

- En Apariencia, tarjeta «Idiomas»: «Abrir la carpeta de idiomas» abre la carpeta correcta. Crea ahí una subcarpeta con el código del idioma como nombre (`it`, `pt`, `de`…) con al menos `langue.json` e `interface.json` (basta un `{}`); `dictee.json` (signos dictados y comandos de voz), `consignes.json` (la consigna de corrección) y `aide.md` son opcionales.
- **Reinicia Scriibe**: los idiomas añadidos solo se leen al arrancar. La tarjeta te dice entonces si el paquete se ha aceptado o descartado, y por qué.
- Sin `dictee.json` o sin comandos, **no hay ningún comando de voz** en ese idioma; sin `consignes.json`, la corrección recibe la consigna **francesa** y el modelo escribe en francés; un texto sin traducir se muestra en inglés.
- Si la carpeta desaparece o deja de ser válida, las frases de comando que habías personalizado para ese idioma se pierden y el idioma del dictado vuelve al francés.

::: example
Tú dices :: *« ciao virgola come stai punto interrogativo »*
Scriibe pega :: **Ciao, come stai?**
Con un paquete italiano que define «virgola» y «punto interrogativo», los signos dictados se escriben como en español.
:::

La guía completa (archivos, comprobación con `scriibe langue verifier`, trampas) está en `docs/LANGUES.md` del repositorio.

[→ Ajustar el indicador](tab:appearance#indicateur)

## Datos y sistema {#data}

### Iniciar Scriibe al abrir sesión

Datos y sistema, tarjeta «Iniciar al arrancar»: marca la casilla y Scriibe se inicia solo cuando abres tu sesión, **sin ventana**: el icono {{if mac}}en la barra de menús{{/if}}{{if linux,windows}}junto al reloj{{/if}} está ahí y la tecla de dictado está lista. Viene desmarcada; desmarcar quita la entrada. {{if mac}}La entrada se ve en Ajustes del Sistema → General → Ítems de inicio (macOS puede mostrar una notificación «elemento en segundo plano añadido», es normal). Si mueves Scriibe.app, ábrela una vez a mano: la entrada se actualiza. Si la has desactivado en los Ajustes del Sistema, la casilla queda desmarcada; volver a marcarla la reactiva.{{/if}}{{if linux}}La entrada es un archivo en ~/.config/autostart, visible en «Aplicaciones al inicio» de tu entorno de escritorio. Si mueves Scriibe, ábrelo una vez a mano: la entrada se actualiza.{{/if}}{{if windows}}La entrada se ve en el Administrador de tareas, pestaña «Aplicaciones de inicio»; si la desactivas allí, la casilla queda desmarcada, y volver a marcarla la reactiva. Si mueves scriibe.exe, ábrelo una vez a mano: la entrada se actualiza. Al arrancar, no se abre ninguna ventana negra.{{/if}}

### Guardar y restaurar tus datos

Datos y sistema, tarjeta «Copia de seguridad y traslado», arriba (copia de seguridad completa): «Guardar una copia de seguridad» escribe un solo archivo (.scriibe.json) con tus ajustes y tus modos, tu diccionario, tu historial y tus estadísticas. Scriibe lo relee antes de decir «hecho». El archivo está en claro y el historial contiene tus textos dictados: guárdalo donde quieras, pero no en la carpeta de Scriibe. Las claves de API, los modelos descargados, los bancos de pruebas y los registros no forman parte de él. «Restaurar una copia de seguridad» muestra primero lo que se reemplazará, pide tu conformidad, guarda una copia del estado actual en la carpeta de datos (avant-import-…) y luego reinicia Scriibe. Si la copia viene de otro sistema, se conservan las teclas, el micrófono, los sonidos y las rutas de modelos de este ordenador. Más abajo, la misma tarjeta tiene una fila por exportación e importación de una parte (usuario, diccionario, modos, comandos de voz): cada botón abre, en su página, la tarjeta de exportación o de importación que también encuentras allí; la conservación del historial es allí un enlace a su tarjeta.

### Desinstalar Scriibe

Datos y sistema, tarjeta «Desinstalar Scriibe» (o, para solucionar problemas, el comando «scriibe desinstaller», que muestra la lista exacta con «--liste» sin tocar nada). Scriibe muestra primero **la lista exacta** de lo que se va, con los tamaños, y de lo que se queda; propone una **copia de seguridad** (marcada); y luego pide una última confirmación. Si la copia falla o se cancela, no se elimina nada. Todo va **a la Papelera** ({{if mac}}la del Mac{{/if}}{{if linux}}la de tu escritorio{{/if}}{{if windows}}la de Windows{{/if}}), así que es recuperable mientras no la vacíes: tus ajustes, tu diccionario, tu historial, los motores descargados, las cachés de la ventana y el propio programa. La casilla «Conservar mis modelos descargados» deja la carpeta de los modelos en su sitio para una reinstalación. Los modelos guardados en otro sitio (LM Studio, por ejemplo) nunca se tocan; un enlace a un modelo se quita sin tocar el modelo. Las claves de API se borran {{if mac}}del llavero (macOS puede volver a pedir acceso, hasta una vez por clave; si no: Acceso a Llaveros, busca «Scriibe»){{/if}}{{if linux}}del llavero del escritorio («secret-tool clear service Scriibe account openrouter» si hace falta); quita también DEEPGRAM_API_KEY y OPENROUTER_API_KEY de tu perfil de shell si las tenías allí{{/if}}{{if windows}}del Administrador de credenciales (Credenciales de Windows, «Scriibe»){{/if}}, y se quita la entrada de inicio. {{if mac}}Los permisos de Scriibe también se quitan (si hace falta: Ajustes del Sistema → Privacidad y seguridad): tras una reinstalación, macOS los vuelve a pedir, Supervisión de entrada (la tecla), Accesibilidad (el pegado) y Micrófono, y Scriibe debe reiniciarse tras cada uno. Si quitas Scriibe de una de esas listas con el «−», el «+» la encuentra con ⌘ + Mayús + G, escribiendo ~/Applications. {{/if}}Para terminar, Scriibe se cierra, un asistente hace el trabajo y un último mensaje dice lo que se ha ido y lo que queda. El botón está atenuado si la variable SCRIIBE_DATA está definida (pruebas), y un programa compilado o compartido no se elimina.{{if windows}} Si instalaste Scriibe con el instalador, también puedes usar Configuración → Aplicaciones → Aplicaciones instaladas → Scriibe → Desinstalar: pregunta si hay que borrar también tus datos («No» por defecto).{{/if}}{{if linux}} Si instalaste Scriibe con el script, «bash installer-scriibe-linux.sh --desinstaller» también lo quita (lee el script antes de ejecutarlo): pregunta si hay que borrar también tus datos («no» por defecto).{{/if}}

## Pruebas de rendimiento {#measures}

Estas herramientas no sirven para el día a día: responden a una pregunta concreta. Elígelas según lo que quieras saber.

#### ¿Funciona bien Scriibe en mi ordenador, de verdad?

El Banco de pruebas (Pruebas de rendimiento): lees 17 frases trampa (titubeos, rectificaciones, preguntas, signos dictados), y cada una se comprueba automáticamente. Muestra lo que ha oído Whisper, lo que se pegaría, los tiempos de cada etapa y el nivel del micrófono.

#### Las frases del banco no están en el idioma correcto.

Siguen el idioma del dictado (Dictar → «Idioma del dictado»), no el idioma de la interfaz: Whisper transcribe en el idioma elegido, así que se leen frases de ese idioma. Para leer las 17 frases en otro idioma, elígelo y vuelve a poner «Español» cuando termines. La prueba de tecleo, en cambio, sigue el idioma de la interfaz.

#### ¿Qué ha cambiado un cambio?

Cada pasada del banco se guarda con sus ajustes (versión, motores, modelos, micrófono). Haz otra pasada después de cambiar un ajuste o instalar una actualización, y luego «Comparar dos pasadas»: las palabras cambiadas, y los controles ganados o perdidos. Así se juzga Whisper «small» frente a «base», o la nube frente a lo local.

#### ¿Qué motor elegir en mi ordenador?

El asistente del Inicio propone una cadena según los núcleos, la memoria y la tarjeta gráfica, con los tiempos medidos en un portátil corriente. Una pasada del banco dice después si te conviene. Ojo: una sola pasada de 17 frases da una tendencia, no una medida firme; releer las frases también cambia lo que oye Whisper.

#### ¿Qué modelo de corrección elegir?

Pruebas de rendimiento, tarjeta «Banco de pruebas de la corrección». No hace falta hablar: solo se prueba la corrección, con una frase escrita.

1. Escribe una frase como la dirías, con sus «eh» y sus rectificaciones («Restablecer el ejemplo» vuelve a poner la de partida).
2. Con «+ Añadir un modelo», elige cada modelo que quieras comparar: el motor y luego el modelo.
3. Haz clic en «Lanzar las pruebas»: cada modelo da su texto y su tiempo, uno junto a otro, con el modo actual.
4. «Usar este modelo» lo elige para tus dictados.

Un modelo en línea (OpenRouter) envía la frase al servicio, como en un dictado.

#### ¿Cómo encontrar los dictados que el modelo ha retocado?

En el Historial, marca «Dictados reformulados»: solo quedan los dictados cuya corrección ha cambiado el texto (la etiqueta «Reformulado» también los marca), sea cual sea el modo, Simple incluido. El filtro se combina con el periodo, la aplicación y las palabras buscadas. No cuentan: un dictado que la protección ha descartado (se ha pegado tu texto en bruto), un dictado omitido o demasiado corto para el modelo, o cuyo texto no se ha movido. Si el texto de los dictados no se guarda, no se puede comparar: el dictado cuenta en cuanto el modelo ha respondido. De la misma manera, la casilla «Comandos de voz» solo deja los comandos (su etiqueta «Comando de voz» toma el color de «Color en comando», en Apariencia del indicador).

#### ¿Cuánto tiempo espero?

El Historial da, para cada dictado, el tiempo de transcripción, de corrección y el total desde que sueltas la tecla. El Registro guarda una línea por etapa (nunca el texto).

Para una vista de conjunto: Pruebas de rendimiento, tarjeta «Tiempos de los dictados». Arriba, las medias de tus últimos dictados, etapa por etapa: transcripción, corrección, total con modelo y total cuando se omitió la corrección (texto ya limpio o dictado largo). Debajo, una línea por dictado: número de palabras, tiempo hablando, tiempo de cada etapa y decisión tomada. Tras cambiar de modelo o de ajuste, haz unos cuantos dictados normales y compara las medias.

#### ¿Qué muestran las tarjetas del Inicio?

Arriba, cuatro cifras: las palabras dictadas desde el principio, las de hoy (comparadas con ayer a la misma hora), tu velocidad media y el tiempo ahorrado. Debajo, «Palabras dictadas por día» muestra los últimos 14 días en barras, con 🔥 el número de días seguidos que has dictado; «Dónde dicto» da la parte de tus palabras en cada aplicación; «Últimos dictados» recuerda los cinco últimos, y «Ver todo» abre el Historial.

El asa entre «Palabras dictadas por día» y «Dónde dicto» ajusta su ancho: arrástrala, o usa las flechas izquierda y derecha; un doble clic devuelve el ancho original. Scriibe lo recuerda de un arranque a otro, como el de las dos tarjetas del Diccionario. Cuando la ventana es estrecha, las dos tarjetas se colocan una debajo de otra.

#### ¿Qué modelo ha servido para corregir mi dictado?

El Historial lo indica bajo cada dictado en el que ha trabajado el modelo: «Modelo utilizado: …» (corrección, traducción, o respuesta descartada por la protección, y también un fallo del modelo). No se escribe nada para un dictado corto, omitido o sin corrección, ya que no se ha llamado a ningún modelo. Los dictados hechos antes de esta función no tienen esta información.

#### ¿Cuánto tiempo he ganado cada día?

El título de cada tarjeta del Historial da, a continuación del número de dictados y de palabras, el tiempo ganado ese día (por ejemplo «12 dictados · 340 palabras · 14 min ganados»). El cálculo es el del Inicio, dictado por dictado, a tu velocidad con el teclado.

#### ¿Cómo se calcula el tiempo ganado del Inicio?

Para cada dictado, Scriibe compara el tiempo que has pasado hablando con el que te habría llevado teclear el mismo texto, a tu velocidad con el teclado (fijada en {{typingWPM}} palabras por minuto en «Mi velocidad con el teclado», para todo el historial, días purgados incluidos: solo quedan los totales del día).

#### ¿Cuál es mi velocidad real de tecleo?

En Pruebas de rendimiento, «Mi velocidad con el teclado»: copias un texto de unas líneas, el cronómetro arranca con tu primera letra, los fallos salen en rojo, y la prueba termina cuando el texto es idéntico (o con «Terminar»). El resultado es neto (palabras del texto × proporción de letras correctas ÷ minutos). No se cuentan: una prueba con menos del 90 % de letras correctas, de menos de 12 s, de más de 10 min o por encima de 200 palabras/min. «Usar» pasa la media de las pruebas válidas a tu velocidad con el teclado; el tiempo ganado se recalcula entonces para todo el historial.

#### ¿Para qué sirve el informe?

Pruebas de rendimiento → «Informe para pegármelo» → «Copiar el informe» pone en el portapapeles el estado de la instalación, la última pasada del banco y las últimas líneas del registro: es lo que hay que pegar para que te ayuden a entender un problema.

[→ Pruebas de rendimiento](tab:measures#bench-banc-de-dictee-les-17-phrases-de-scribe) [→ Informe y registro](tab:measures#journal-rapport-a-me-coller)

## Problemas frecuentes {#problems}

#### Scriibe no oye nada.

El nivel del micrófono se ve en el banco de pruebas (Pruebas de rendimiento). {{if mac}}En Mac, comprueba «Micrófono» en Ajustes del Sistema → Privacidad y seguridad: el interruptor de Scriibe debe estar activado; después sal de Scriibe y vuelve a abrirlo.{{/if}}{{if linux}}Comprueba el volumen de entrada en los ajustes de sonido del sistema.{{/if}}{{if windows}}En Windows, comprueba Configuración → Privacidad → Micrófono: el acceso al micrófono debe estar permitido. Tu antivirus también puede pedir tu permiso antes de abrir el micrófono: autoriza Scriibe en su ventana y vuelve a intentarlo.{{/if}} Comprueba también el micrófono elegido (Dictar → Micrófono).

#### No se pega nada, o falta una frase.

Mira el registro (Pruebas de rendimiento, al final de la página): cada dictado deja allí una línea «collage: … signes envoyés à …». Si la línea dice «copié seulement», el texto está en el portapapeles: {{if mac}}⌘V{{/if}}{{if linux,windows}}Ctrl+V{{/if}} lo pega. {{if mac}}Lo más habitual es que falte el permiso «Control del dispositivo y acceso a los datos» («Accesibilidad» según la versión de macOS), en Ajustes del Sistema → Privacidad y seguridad: activa el interruptor de Scriibe, y luego sal de Scriibe y vuelve a abrirlo.{{/if}}{{if linux}}En una terminal, lo que pega es Ctrl+Mayús+V.{{/if}}{{if windows}}Windows bloquea el pegado en una ventana lanzada como administrador.{{/if}} Si la línea dice que el texto se ha enviado pero no aparece nada, la aplicación no ha leído el portapapeles: prueba en {{if mac}}TextEdit{{/if}}{{if linux}}un editor de texto{{/if}}{{if windows}}el Bloc de notas{{/if}} para ver si el problema viene de la aplicación, y copia el informe.

#### Mi tecla no hace nada.

Dictar → «Probar mi tecla», y mantén la tecla: si Scriibe no pasa a escuchar, quizá otro programa la capta (herramienta de macros, software del teclado). Elige otra tecla o una combinación. {{if mac}}En Mac, comprueba sobre todo que Scriibe tiene el permiso «Supervisión de entrada» (Ajustes del Sistema → Privacidad y seguridad), y luego sal de Scriibe y vuelve a abrirlo: sin él, el registro dice que macOS rechaza la tecla global.{{/if}}{{if windows}}Si el registro habla de un gancho de teclado rechazado, reinicia Scriibe.{{/if}}

#### El indicador se queda bloqueado en espera aunque he soltado la tecla.

Lo más habitual es que baste con pulsar de nuevo la tecla de dictado y soltarla: el indicador se desbloquea. Si sigue bloqueado pese a ello, abre el registro (Pruebas de rendimiento, al final de la página) para ver la última etapa anotada, o sal de Scriibe y vuelve a abrirlo.

#### Se pierde el principio de mi frase.

Con unos auriculares Bluetooth, el sistema cambia al modo «manos libres» al abrir el micrófono (de 1 a 3 s): espera a que el indicador muestre «Escuchando…» antes de hablar, o mejor, elige un micrófono con cable o USB en Dictar → Micrófono. El micrófono de un portátil suele ser débil: el Banco de pruebas muestra su nivel.

#### La primera frase tras una pausa larga es lenta.

Para devolver memoria, Whisper se detiene tras 10 minutos sin dictado y el modelo de corrección de llama.cpp tras la duración ajustada («Mantener el modelo cargado»). Vuelven al pulsar la tecla: Whisper en un segundo aproximadamente, el modelo local en 15 a 45 s sin tarjeta gráfica. Elige «mientras Scriibe esté en marcha» para mantenerlo cargado.

#### Falta un programa o un modelo.

Motores y modelos (tarjetas de instalación): whisper-server, un modelo Whisper (para empezar, ggml-small-q8_0.bin en un PC sin tarjeta gráfica, ggml-base.bin más ligero y rápido pero con más errores; un modelo ya instalado se conserva, no se reemplaza nada), y para una corrección local llama-server y un modelo GGUF. Cada descarga muestra su tamaño y su origen antes de pedir tu permiso; una conexión cortada se reanuda donde se había detenido. Lo más sencillo: el botón «Instalar todo» de Inicio, que pone todo lo que falta tras un solo acuerdo («Volver a abrir el asistente de primer inicio», en Primeros pasos, lo reabre).

#### Un mensaje habla de Visual C++.

En Windows, los motores usan un componente gratuito de Microsoft, Visual C++, que puede faltar o ser demasiado antiguo: el dictado falla entonces al arrancar el motor. Motores y modelos → «Estado de la instalación» lo indica y da el enlace de Microsoft: descarga el archivo, ábrelo (Windows pide permisos de administrador), reinicia el PC y vuelve a abrir Scriibe.

#### Con llama.cpp, la corrección no arranca.

Hacen falta llama-server y un archivo de modelo .gguf (Motores y modelos, tarjetas de instalación, que dicen lo que falta). Si el registro del motor habla de memoria, prueba «Solo procesador» en Motores y modelos → Tarjeta gráfica: en una tarjeta de 2 GB, el modelo no siempre cabe.

#### Mi pregunta ha recibido una respuesta en lugar de escribirse.

La protección descarta la mayoría de esas salidas: un modo que reformula reintenta en Simple, y si no, el texto se pega sin corrección. Si deja pasar alguna con un modo personal, añade a ese modo un ejemplo de pregunta.

#### Whisper escribe «Martes» o «Viernes» con mayúscula.

En español los días se escriben con minúscula, pero Whisper a veces los escribe a la inglesa. Es solo una cuestión de presentación: el sentido no cambia. Cuando hay un modelo de corrección activo, corrige este defecto; sin él (modo Literal, corrección «Ninguna»), la mayúscula se queda. Para evitarlo, añade en el Diccionario una corrección automática «martes» → «martes» (una por día): sustituye cualquier escritura por la tuya, mayúscula incluida. Ojo, también pone el día en minúscula al principio de una frase.

#### Una palabra se escribe siempre mal.

Añádela en «Palabras», o una corrección automática (lo que Whisper oye → lo que debe escribir). Un modelo Whisper más grande oye mejor pero tarda más: el Banco de pruebas permite medirlo con tus frases.

#### La música o el vídeo no se detiene.

Comprueba que «Pausar la música o el vídeo» está marcada (Dictar). El registro dice lo que ve Scriibe: «rien ne joue» lista las aplicaciones de audio y su nivel, «pause demandée» dice a quién ha ido la orden. Durante una llamada, no se pausa nada, a propósito.

#### La ventana está vacía o no se abre.

{{if mac}}Haz clic en el icono de la barra de menús → «Abrir Scriibe». Cerrar la ventana no cierra Scriibe: para detenerlo, «Salir de Scriibe».{{/if}}{{if linux}}Busca «Scriibe» en la lista de aplicaciones, o haz clic en su icono arriba a la derecha → «Abrir Scriibe». Cerrar la ventana no cierra Scriibe: para detenerlo, «Salir de Scriibe».{{/if}}{{if windows}}Clic derecho en el icono junto al reloj → «Abrir Scriibe». Si falta WebView2, la misma interfaz se abre en tu navegador. Cerrar la ventana no cierra Scriibe: para detenerlo, «Salir de Scriibe».{{/if}}

#### ¿Cómo actualizar?

Datos y sistema: «Buscar una versión nueva» dice si hay publicada una versión más reciente que la tuya (versión, fecha, origen); no hace falta ninguna cuenta ni ficha. {{if mac}}«Instalar y reiniciar» pide confirmación, descarga la nueva versión, reemplaza la aplicación Scriibe.app y la reinicia, conservando la antigua al lado.{{/if}}{{if linux}}«Instalar y reiniciar» pide confirmación, descarga la nueva versión, reemplaza el programa scriibe y reinicia Scriibe, conservando el antiguo al lado (scriibe.old).{{/if}}{{if windows}}«Instalar y reiniciar» pide confirmación, descarga la nueva versión, reemplaza scriibe.exe y reinicia Scriibe, conservando el antiguo al lado (scriibe.exe.old).{{/if}} La búsqueda automática (cada 6 horas) viene desmarcada. Su parte «¿Cómo funciona?» explica paso a paso la actualización y lo que sale hacia Internet, es decir, nada personal.

#### ¿Cómo elegir otra versión, o volver a poner una anterior a la 0.14.0?

En Datos y sistema → Versión de Scriibe, «Elegir una versión» lista las versiones publicadas que Scriibe puede verificar (firmadas por el autor, desde la 0.14.0): más recientes, la misma o más antiguas. Para una más antigua, Scriibe pregunta qué quieres hacer con tus ajustes: conservar los actuales, o recuperar los que tenías al dejar esa versión (propuesto de entrada cuando esa versión no sabe leer tus ajustes actuales). Tus ajustes actuales se guardan antes; el historial, el diccionario y los usuarios nunca se tocan; la versión que se deja ya no se propone sola. Una versión anterior a la 0.14.0 no tiene firma: Scriibe no la instala. Para volver a poner una de todos modos: guarda tus datos, descarga el archivo de tu sistema en https://github.com/scarou/Scriibe/releases ({{if mac}}Scriibe-…-macos.zip{{/if}}{{if linux}}scriibe-linux-x64.zip{{/if}}{{if windows}}scriibe-windows-x64.zip{{/if}}), cierra Scriibe, {{if mac}}reemplaza Scriibe.app por la del zip, allí donde esté instalada (la carpeta Aplicaciones, o la de tu carpeta personal, ~/Applications){{/if}}{{if linux}}reemplaza scriibe por el del zip (chmod +x scriibe), conservando el antiguo al lado{{/if}}{{if windows}}reemplaza scriibe.exe por el del zip, conservando el antiguo al lado{{/if}}, y vuelve a abrir Scriibe. Esas versiones antiguas no tienen ni «Volver», ni la vigilancia del arranque, ni la verificación de archivos, y muestran, sin poder cambiarlos, los ajustes recientes; lo que una versión más reciente añadió al historial puede perderse si lo reescriben: la copia de seguridad lo conserva.

#### ¿Cómo volver a la versión anterior, o reparar a mano?

Tras una actualización, la versión antigua se conserva al lado de la nueva. En Datos y sistema → Versión de Scriibe, «Volver a la versión anterior» la pone de nuevo en su sitio (no se descarga nada) y reinicia Scriibe. Si Scriibe ya no arranca, ciérralo y escribe en una terminal {{if mac}}/Applications/Scriibe.app/Contents/MacOS/Scriibe revenir (Scriibe.app debe estar en Aplicaciones; si está en otro sitio, sustituye el principio por su ruta; el reinicio se hace con «open», como un doble clic){{/if}}{{if linux}}~/scriibe/scriibe revenir (o la ruta donde hayas puesto scriibe){{/if}}{{if windows}}C:\scriibe\scriibe.exe revenir (o la ruta de la carpeta donde hayas puesto scriibe.exe; scriibe no está en el PATH){{/if}}. Si el programa ha desaparecido (corte de corriente durante una actualización) pero el antiguo sigue al lado: {{if mac}}en Aplicaciones, renombra Scriibe.app.old como Scriibe.app (quita «.old»), y luego abre Scriibe. Scriibe.app.old es la aplicación antigua, conservada tal cual; su nombre termina en .old, así que macOS no la toma por una aplicación y no hace de ella un segundo Scriibe. No la abras ni la elimines.{{/if}}{{if linux}}en la carpeta de Scriibe, mv scriibe.old scriibe, chmod +x scriibe, y luego ejecútalo.{{/if}}{{if windows}}en la carpeta de Scriibe, renombra scriibe.exe.old como scriibe.exe, y luego ejecútalo.{{/if}}

[→ Instalación](tab:engines#install-etat-de-linstallation) [→ Informe y registro](tab:measures#journal-rapport-a-me-coller) [→ Actualización](tab:data#update-version) [→ ¿Cómo funciona?](tab:data#update-guide)

## Acerca de {#about}

::: about
:::
