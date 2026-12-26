> La versión de referencia es la inglesa ([quick-guide.md](quick-guide.md)); esta traducción la sigue.

# Guía rápida

RV Report compone un único dictamen pericial (estructurado para Colombia) o un *rapport d'expertise* (estructurado
para Francia) a partir de las ejecuciones de las demás herramientas Rakvor en una carpeta de caso. Nunca abre la
evidencia: primero verifica el caso y cada ejecución de herramienta (cadena de auditoría íntegra, ejecución terminada
y anclada en el registro del caso, sellos de tiempo, y cada salida que lee conserva el hash registrado en el propio
log de auditoría de la ejecución), y después cita **textualmente** los hallazgos y las limitaciones de cada ejecución
verificada, con el archivo de origen y su SHA-256, y completa la identificación, la evidencia, la custodia, el método,
la línea de tiempo, las limitaciones y los anexos. Una ejecución que no supera la verificación se excluye con su
motivo y nunca se cita. Las herramientas reportan **señales, no veredictos**: cada hallazgo citado dice lo que muestra
y lo que no prueba, y un elemento sin hallazgos no queda probado como auténtico. RV Report no escribe ninguna
conclusión: el dictamen es un borrador para la revisión del perito hasta `--final`, y cada referencia legal que
contiene está marcada "to be verified" (por verificar). Esta página cubre las seis tareas habituales. La guía completa
es [usage.es.md](usage.es.md), y cada opción está en [usage-cli.md](usage-cli.md).

```mermaid
flowchart LR
    C[("Case folder<br/>runs of the other tools")] --> A["1 · assemble (draft)"]
    C --> N["2 · assemble --include-tool / --exclude-tool"]
    A --> F["3 · assemble --final --sign-cert"]
    A --> R[("runs/rv-report/RUN-ID<br/>logs + reports")]
    N --> R
    F --> R
    R --> VL["4 · verify-log"]
    C --> VC["5 · verify-case"]
    R -. "offline run" .-> TS["6 · timestamp"]
    TS --> VL
```

## Dos formas de usarlo

| Modo | Programa | Cuándo usarlo |
| --- | --- | --- |
| Aplicación de escritorio (GUI) | `rv-report-gui.exe` (menú Inicio: *RV Report*) | Windows 10/11. Elige la carpeta del caso y los ajustes, pulse **Vista previa** para leer cada sección sin escribir nada y luego **Generar dictamen**. |
| Línea de comandos (CLI) | `rv-report.exe` | Scripts, lotes y los comandos de verificación (`verify-log`, `verify-case`, `timestamp`). |

Ambos usan el mismo motor. Con el mismo caso y los mismos ajustes citan los mismos hallazgos y levantan las mismas
señales.

## Aplicación de escritorio: qué hace cada botón

No se escribe nada en disco hasta que pulsa **Generar dictamen**. Cada cambio que hace antes se guarda en memoria y se
escribe en el log de auditoría de la ejecución como una entrada `ui_*` cuando la ejecución empieza.

| Botón o casilla | Qué hace | Qué escribe |
| --- | --- | --- |
| **Examinar…** junto al campo de la carpeta del caso (sección *1. Carpeta del caso*, o arrastre la carpeta a la ventana) | Elige la carpeta del caso. Se abre y se verifica en el acto; la línea de abajo muestra el id del caso, los elementos registrados, la jurisdicción del caso y la carpeta de salida `<case>\runs\rv-report\<RUN-ID>`. | `ui_case_dir_changed` |
| **Estructura** (sección *2. Dictamen*) | Según el caso (`case.json`), Colombia (dictamen pericial) o Francia (*rapport d'expertise*). Los formularios de custodia siempre siguen la jurisdicción del caso. | `ui_jurisdiction_changed` |
| **Idioma de los informes** | English, Español, Français, o los tres. RV Report nunca traduce el texto de una herramienta. | `ui_language_changed` |
| **Perito** e **Identificación del perito** (campos de texto) | El nombre del perito (por defecto: su usuario de Windows) y la identificación que se imprime en el dictamen (datos personales). | `ui_examiner_changed` |
| **Examinar…** junto a **Mandato / solicitud (archivo de texto)** | Elige el mandato: texto UTF-8, como máximo 64 KiB, citado textualmente. Se comprueba en el acto. | `ui_mandate_changed` (ruta y SHA-256, nunca el texto) |
| **Solo estas herramientas** y **Excluir estas herramientas** (campos de texto) | Nombres de herramientas separados por comas (`rv-pdfauth, rv-imgauth`). Las demás ejecuciones se omiten y se listan en los anexos. | `ui_tool_filter_changed` |
| Casillas de algoritmos de hash (**Algoritmos de hash (1 o 2)**) | Uno o dos de md5, sha1, sha256, sha512, sha3-256, blake3 para los archivos que la ejecución lee y escribe (por defecto sha256). | `ui_hash_selection_changed` |
| **Versión final (aprobación del perito, auditada); sin marcar = borrador** | Marca el dictamen como su versión final. No firma: use el certificado de abajo. | `ui_final_changed`; la ejecución registra entonces `report_marked_final` |
| **Sello de tiempo confiable** (casilla y dirección, sección *3. Confianza*) | Activado por defecto. Pide a la autoridad RFC 3161 de esa dirección que selle el log de auditoría. | `ui_timestamp_changed` |
| **Examinar…** junto a **Certificado de firma (.p12/.pfx)** | Elige su certificado. Cada PDF (incluido el dictamen) se firma con él. Escriba la **Contraseña del certificado** en el campo de abajo. La contraseña solo se guarda en memoria y nunca se registra. | `ui_signing_certificate_changed` (solo la ruta) |
| **Vista previa** (sección *4. Vista previa por secciones*) | Verifica el caso y cada ejecución y muestra los conteos (ejecuciones verificadas, excluidas, hallazgos citados, elementos no examinados) y cada sección del dictamen, en solo lectura. No se escribe nada. | `ui_preview_built` (los conteos), escrito con la siguiente ejecución |
| **Generar dictamen** | Inicia la ejecución con los ajustes mostrados. | `ui_start_clicked`, y luego toda la ejecución (vea [Dónde van las salidas](#dónde-van-las-salidas)) |
| **Cancelar** | Detiene la ejecución; la cancelación se escribe en el log de auditoría. | `run_cancelled` |
| **Abrir dictamen** | Abre el dictamen (`expert-report.<LANG>.html`) de la ejecución terminada. | Nada |
| **Abrir carpeta de logs** | Abre la carpeta de logs de la ejecución. | Nada |

El selector **Idioma de la interfaz** (arriba a la derecha) se registra como `ui_interface_language_changed`. Cuando
RV Hub abre la aplicación sobre una carpeta de caso, el log empieza con `ui_case_dir_from_launcher`.

## Ayuda en la aplicación

En la barra superior, pulse **Cómo usar**. Pase el ratón sobre los controles del formulario para leer sus descripciones. Pulse **Cerrar** o presione Escape para cerrar el panel. **Abrir la guía** abre la copia instalada de esta guía cuando está disponible.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV Report

Componga un dictamen pericial a partir de un caso Rakvor existente. RV Report verifica el caso y las ejecuciones aptas antes de citar sus hallazgos como señales técnicas. El perito revisa el dictamen y es responsable de sus conclusiones.

1. Elija la carpeta del caso y revise Estructura, Idioma de los informes y los datos del perito.
2. Si lo desea, añada el mandato y los filtros de herramientas. Mantenga uno o dos algoritmos de hash seleccionados y revise las opciones de sello de tiempo y firma.
3. Use Vista previa para revisar las secciones, las exclusiones y las lagunas. Mantenga la versión como borrador hasta que esté lista para la aprobación del perito.
4. Pulse Generar dictamen. Use Abrir dictamen o Abrir carpeta de logs cuando aparezca el resultado. Revise las advertencias y los recuentos de señales.

| Campo (como se ve) | Qué significa | Obligatorio | Qué escribir | No es válido si |
| --- | --- | --- | --- | --- |
| **Idioma de la interfaz** | Cambia el idioma de la ventana y de su ayuda. El idioma de los informes se ajusta por separado. | Opcional (por defecto: English) | English, Español o Français. | - |
| **1. Carpeta del caso** | El caso existente del que se compondrá el dictamen. | Obligatorio | Introduzca la ruta y salga del campo, use el selector de carpetas o suelte la carpeta en la ventana. | La vista previa y la generación requieren una carpeta con case.json que supere la verificación. |
| **Examinar…** | Abre el selector de carpeta del caso. | Botón | Seleccione la carpeta que contiene case.json. | Solo en Windows. |
| **Estructura** | Selecciona la estructura del dictamen. Los formatos de custodia siguen la jurisdicción del caso. | Opcional (por defecto: Según el caso (case.json)) | Según el caso (case.json), Colombia o Francia. | - |
| **Idioma de los informes** | Define los idiomas de los informes. La vista previa usa el primer idioma de la selección. | Opcional (por defecto: English) | English, Español, Français o EN + ES + FR. | - |
| **Perito** | Identifica al perito en el dictamen y en el log de auditoría. | Opcional (por defecto: Usuario del sistema) | Introduzca un nombre. Si se deja vacío, se usa el usuario del sistema. | - |
| **Identificación del perito** | Añade la identificación del perito al dictamen. | Opcional (por defecto: Vacío) | Introduzca el identificador del perito. | - |
| **Mandato / solicitud (archivo de texto)** | Cita el mandato en el dictamen y registra su SHA-256 en el log de auditoría. Al elegir otro caso, se borra. | Opcional (por defecto: Vacío) | Introduzca la ruta de un archivo de texto UTF-8 o use el selector de archivos. | El archivo debe ser texto UTF-8 legible, no estar en blanco y respetar el límite de tamaño (65536 bytes). |
| **Examinar…** | Abre el selector de archivo del mandato. | Botón | Seleccione un archivo .txt. | Solo en Windows. |
| **Solo estas herramientas** | Restringe la composición a las ejecuciones de estas herramientas. | Opcional (por defecto: Todas las herramientas aptas para la composición) | Nombres separados por comas, p. ej., rv-pdfauth, rv-imgauth. | Use rv- seguido de una o más letras ASCII minúsculas, cifras o guiones. |
| **Excluir estas herramientas** | Omite estas herramientas aunque figuren en Solo estas herramientas. | Opcional (por defecto: Vacío) | Nombres separados por comas, p. ej., rv-pdfauth, rv-imgauth. | Use rv- seguido de una o más letras ASCII minúsculas, cifras o guiones. |
| **Algoritmos de hash (1 o 2)** | Algoritmos para el registro de hashes y las huellas de las salidas generadas. | Obligatorio | Seleccione uno o dos algoritmos. | Debe quedar al menos uno seleccionado. Una tercera opción queda desactivada. |
| **md5** | Incluye md5 en la selección de hashes. | Opcional (por defecto: Desactivado) | Marque o desmarque la casilla. | Se bloquean la única casilla marcada y cualquier tercera opción. |
| **sha1** | Incluye sha1 en la selección de hashes. | Opcional (por defecto: Desactivado) | Marque o desmarque la casilla. | Se bloquean la única casilla marcada y cualquier tercera opción. |
| **sha256** | Incluye sha256 en la selección de hashes. | Opcional (por defecto: Activado) | Marque o desmarque la casilla. | Se bloquean la única casilla marcada y cualquier tercera opción. |
| **sha512** | Incluye sha512 en la selección de hashes. | Opcional (por defecto: Desactivado) | Marque o desmarque la casilla. | Se bloquean la única casilla marcada y cualquier tercera opción. |
| **sha3-256** | Incluye sha3-256 en la selección de hashes. | Opcional (por defecto: Desactivado) | Marque o desmarque la casilla. | Se bloquean la única casilla marcada y cualquier tercera opción. |
| **blake3** | Incluye blake3 en la selección de hashes. | Opcional (por defecto: Desactivado) | Marque o desmarque la casilla. | Se bloquean la única casilla marcada y cualquier tercera opción. |
| **Versión final (aprobación del perito, auditada); sin marcar = borrador** | Registra la aprobación del perito y marca el dictamen como final. La firma de PDF usa el certificado configurado. Al elegir otro caso, se desmarca. | Opcional (por defecto: Sin marcar (borrador)) | Marque después de revisar el borrador. | - |
| **Sello de tiempo confiable** | Envía el hash de la cabecera de la cadena de auditoría de la ejecución a la autoridad configurada para obtener un sello de tiempo RFC 3161. | Opcional (por defecto: Activado) | Marque para solicitar un sello de tiempo en la URL configurada. | Si la solicitud falla, queda pendiente y la generación continúa. |
| **URL de la autoridad de sellado** | La dirección para la solicitud de sello de tiempo. | Opcional (por defecto: http://timestamp.digicert.com) | Introduzca la URL HTTP o HTTPS de la autoridad de sellado de tiempo. | No está disponible con Sello de tiempo confiable desactivado. Una URL vacía o no válida hace fallar la solicitud y esta queda pendiente. |
| **Certificado de firma (.p12/.pfx)** | Firma los PDF generados con el certificado y la clave privada seleccionados. El archivo debe contener una clave privada RSA. | Opcional (por defecto: Vacío) | Introduzca la ruta de un archivo PKCS#12 (.p12/.pfx) o use el selector de archivos. | Se rechaza un archivo inexistente antes de la vista previa o la generación. La generación falla si no se puede cargar el certificado o la clave privada. |
| **Examinar…** | Abre el selector de certificado de firma. | Botón | Seleccione un archivo .p12 o .pfx. | Solo en Windows. |
| **Contraseña del certificado** | Desbloquea el certificado de firma. La contraseña queda en memoria y se omite de los logs. | Opcional (por defecto: Vacío) | Introduzca la contraseña de PKCS#12. Deje el campo vacío si la contraseña está vacía. | La ejecución falla si la contraseña no permite abrir el archivo seleccionado. |
| **Vista previa** | Verifica y compone una vista previa de las ejecuciones aptas sin escribir archivos ni añadir entradas al log del caso. | Botón | Pulse. | Disponible sin una ejecución en curso y con un caso verificado. Al pulsar se vuelven a comprobar los ajustes. |
| **Secciones de la vista previa** | Muestra una sección con la estructura del dictamen de la vista previa y en el primer idioma de los informes seleccionado. | Opcional (por defecto: Primera sección) | Seleccione un título de sección en la lista. | Disponible después de una vista previa correcta. |
| **Generar dictamen** | Inicia una nueva ejecución del dictamen dentro de la carpeta del caso. | Botón | Pulse. | Disponible sin una ejecución en curso y con un caso verificado. Al pulsar se vuelven a comprobar los ajustes. |
| **Cancelar** | Solicita la cancelación. La ejecución comprueba la solicitud una vez tras componer el dictamen y escribe las salidas aunque registre la cancelación. | Botón | Pulse. | Disponible durante una ejecución. Una solicitud posterior a la comprobación puede llegar demasiado tarde. |
| **Abrir dictamen** | Abre el HTML del dictamen en el idioma de los informes (inglés para EN + ES + FR). | Botón | Pulse. | Disponible cuando una ejecución terminada o cancelada tiene un resultado. |
| **Abrir carpeta de logs** | Abre la carpeta de logs de la ejecución. | Botón | Pulse. | Disponible cuando una ejecución terminada o cancelada tiene un resultado. |
| **Advertencias** | Despliega o contrae las advertencias y su recuento. | Botón | Pulse el encabezado. Al principio está desplegado. | Visible cuando hay advertencias. |

Qué escribe y muestra:

- La vista previa muestra secciones y recuentos sin escribir archivos. Su evento de auditoría se incluye la próxima vez que genere un dictamen.
- En la carpeta del caso, runs/rv-report/RUN-ID/logs/ contiene audit.jsonl, audit.log, hashes.csv de los archivos leídos y environment.json. Un sello de tiempo obtenido añade timestamp-SEQ.tsr y timestamp-SEQ.json. La generación también añade eventos a case-log.jsonl.
- En la misma ejecución, reports/ contiene expert-report.json, statistics.json y archivos expert-report.LANG y statistics.LANG en HTML y PDF para cada idioma seleccionado. Cada elemento registrado tiene technical.json, summary.json y archivos técnicos y de resumen en HTML y PDF por idioma en reports/items/.
- La ventana muestra el estado de la ejecución y los recuentos de señales. Revise las advertencias sobre ejecuciones excluidas y solicitudes de sello de tiempo.
- Una verificación correcta de la cadena de auditoría no encontró entradas editadas, borradas ni reordenadas. Para detectar un truncamiento o una reescritura completa se necesita un anclaje externo.

La evidencia nunca se modifica: las herramientas Rakvor solo la leen. Cada resultado es una señal, no un veredicto: dice lo que se observó, no lo que prueba.
<!-- help:end -->

## Tarea 1: Componer el borrador del dictamen de un caso

1. Compruebe la compilación una vez en este PC: `rv-report self-test` debe imprimir `PASS` para cada algoritmo
   (código de salida 0).
2. Asegúrese de que el caso está completo: rv-hashinv registró la evidencia, cada herramienta de análisis terminó su
   ejecución en la carpeta del caso en el idioma del dictamen (`--lang es` para un dictamen en Colombia, `fr` para uno
   en Francia) y RV Timeline construyó la línea de tiempo. Una ejecución que no terminó se excluye.
3. Componga el borrador. Quite `--no-timestamp` cuando el PC pueda alcanzar la TSA: la ejecución obtiene también el
   sello de tiempo (`timestamp: ok …`).

   ```powershell
   rv-report assemble --case-dir case --lang es --actor "Ana Ruiz" --examiner-id "TP 12345" `
       --mandate case\mandato.txt --no-timestamp
   ```

4. Lea el resumen. Sobre una copia del caso de muestra (`examples\sample\case`, escrito por las herramientas Rakvor
   publicadas sobre evidencia sintética) en `case`, con un mandato de una línea en `case\mandato.txt`, sin conexión
   (`--no-timestamp`), el comando anterior imprime:

   ```text
   DONE  run 20261130T224359Z-e2a088
     case:      RV-REPORT-SAMPLE
     report:    case\runs\rv-report\20261130T224359Z-e2a088\reports\expert-report.es.html (draft for the examiner's review)
     runs:      verified 4, excluded 0, skipped 1
     quoted:    14 findings  items: 4  elapsed: 0.7 s
     signals:   high 0, medium 0, low 1, info 3
     timestamp: off
     logs:      case\runs\rv-report\20261130T224359Z-e2a088\logs
   ```

5. Abra el archivo `report:` y léalo sección por sección: identificación, mandato, evidencia y custodia, método por
   herramienta, resultados por elemento, línea de tiempo, limitaciones, lo no examinado, anexos.

**Qué escribe:** solo dentro de la carpeta del caso: `runs/rv-report/<RUN-ID>/logs/` (log de auditoría, `hashes.csv`
de cada archivo cuyo contenido entró en el dictamen, `environment.json`), `runs/rv-report/<RUN-ID>/reports/`
(`expert-report.json`, `expert-report.<LANG>.html` y `.pdf`, el informe estadístico y, por elemento, una revisión
técnica, un resumen y un formulario de custodia), y las entradas `run_started` y `run_finished` de la ejecución en
`case-log.jsonl`. La evidencia y las ejecuciones de las demás herramientas solo se leen.

**Cómo leer el resultado:** `DONE` con código de salida 0 significa que cada ejecución usada se verificó y que no se
levantó ninguna señal de severidad media o alta. `skipped 1` es la propia composición. En la muestra, `low 1` es
`ITEM_NOT_EXAMINED` (E0003, un archivo de texto que ninguna herramienta de análisis examinó) e `info 3` son
`TRANSLATION_UNAVAILABLE`: tres ejecuciones escribieron solo en inglés, así que su texto aparece marcado `[EN]` en el
dictamen en español. `DONE (to review: …)` con código de salida 3 es un resultado normal, no un error: se excluyó una
ejecución (una línea `excluded:` da su motivo) o una señal requiere revisión; [usage.es.md](usage.es.md#4-interpretar-cada-hallazgo)
dice qué comprobar primero. El código de salida 3 antes de escribir nada significa que la carpeta del caso no superó
la verificación. El código de salida 2 significa un error de uso: una carpeta que no es una carpeta de caso, un archivo
de mandato que no es UTF-8 o supera 64 KiB, `--case` de otro caso.

Opciones de assemble:

| Opción | Qué fija |
| --- | --- |
| `--case-dir` | La carpeta del caso (la que contiene `case.json`). Obligatoria. |
| `--jurisdiction` (`-j`) | La estructura del dictamen: co (dictamen pericial) o fr (*rapport d'expertise*). Por defecto: la del caso; los formularios de custodia siempre siguen el caso. |
| `--lang` (`-l`) | Idioma(s) de los informes: en, es, fr (separados por comas) o all. |
| `--actor` (`-a`) | Nombre del perito en el log de auditoría y en el dictamen (alias `--examiner`). |
| `--examiner-id` | La identificación del perito tal como debe figurar en el dictamen. |
| `--mandate` | Archivo de texto UTF-8 con el objeto del peritaje, citado textualmente; su SHA-256 se audita (alias `--request`). |
| `--case` (`-c`) | El id del caso: si se da, debe coincidir con `case.json`. |
| `--hash` (`-H`) | Uno o dos de md5, sha1, sha256, sha512, sha3-256, blake3 (por defecto sha256). |
| `--progress` (`-p`) | bar, jsonl (un evento JSON por línea) o none. |
| `--out` (`-o`) | Aceptada e ignorada: todas las salidas van dentro de la carpeta del caso. |
| `--tsa-url` | Autoridad RFC 3161 (por defecto `http://timestamp.digicert.com`). |
| `--no-timestamp` | Sin solicitud de sello de tiempo (laboratorios sin conexión). |
| `--include-tool`, `--exclude-tool` | Eligen las ejecuciones citadas (Tarea 2). |
| `--final`, `--sign-cert`, `--sign-pass-env` | La versión final y firmada (Tarea 3). |

## Tarea 2: Elegir qué ejecuciones se citan

1. Elija las herramientas: `--include-tool` conserva solo las ejecuciones de esas herramientas, `--exclude-tool` deja
   fuera las ejecuciones de esas herramientas (separadas por comas o repetidas, por ejemplo
   `--include-tool rv-pdfauth,rv-imgauth`).
2. Componga con esa elección, por ejemplo sin la línea de tiempo y con dos algoritmos de hash:

   ```powershell
   rv-report assemble --case-dir case --exclude-tool rv-timeline --hash sha256,md5 --no-timestamp
   ```

3. Lea el resumen (tras la Tarea 1 sobre la misma copia): las ejecuciones dejadas fuera se cuentan como omitidas,
   nunca se descartan en silencio:

   ```text
   DONE  run 20261130T224400Z-c702a7
     case:      RV-REPORT-SAMPLE
     report:    case\runs\rv-report\20261130T224400Z-c702a7\reports\expert-report.en.html (draft for the examiner's review)
     runs:      verified 3, excluded 0, skipped 3
     quoted:    14 findings  items: 4  elapsed: 0.5 s
     signals:   high 0, medium 0, low 1, info 1
     timestamp: off
     logs:      case\runs\rv-report\20261130T224400Z-c702a7\logs
   ```

**Qué escribe:** una nueva ejecución en `runs/rv-report/<RUN-ID>/`, como en la Tarea 1. Las ejecuciones omitidas se
listan en los anexos del dictamen y en el log de auditoría.

**Cómo leer el resultado:** `skipped 3` es la ejecución de la línea de tiempo, la ejecución anterior del dictamen y la
propia composición. Aquí `info 1` es `TIMELINE_ABSENT`: el dictamen no tiene sección de línea de tiempo. Un dictamen
que deja fuera la ejecución de una herramienta no dice nada sobre la evidencia que esa herramienta examinó; para un
dictamen judicial, cite todas las ejecuciones del caso y deje constancia de por qué se deja fuera alguna. El código de
salida 2 significa un nombre que no es un nombre de herramienta Rakvor (`rv-…`).

## Tarea 3: Hacer la versión final y firmarla

1. Revise el borrador (Tarea 1, o la **Vista previa** de la GUI), compruebe en los anexos las ejecuciones excluidas,
   vuelva a ejecutar una herramienta cuando falte su idioma, y escriba su opinión y su declaración en su propio
   documento.
2. Ponga la contraseña del certificado en la variable de entorno `RV_SIGN_PASSWORD` (o en la que nombra
   `--sign-pass-env`). Sin ella, el terminal pide la contraseña; no se muestra nada y nunca se registra.
3. Componga la versión final, firmada con su certificado (`.p12`/`.pfx`, RSA). Es una composición nueva del caso,
   no un cambio del borrador: usa solo las opciones de su propio comando, así que repita las opciones del borrador.
   El comando de abajo repite `--lang`, `--actor`, `--examiner-id` y `--mandate` de la Tarea 1 (añada
   `--jurisdiction` si su borrador lo tenía):

   ```powershell
   rv-report assemble --case-dir case --lang es --actor "Ana Ruiz" --examiner-id "TP 12345" `
       --mandate case\mandato.txt --final --sign-cert perito.p12 --no-timestamp
   ```

4. Lea el resumen. Con un certificado de prueba sintético (tras las Tareas 1 y 2 sobre la misma copia):

   ```text
   DONE  run 20261208T202150Z-424a6f
     case:      RV-REPORT-SAMPLE
     report:    case\runs\rv-report\20261208T202150Z-424a6f\reports\expert-report.es.html (final)
     runs:      verified 4, excluded 0, skipped 3
     quoted:    14 findings  items: 4  elapsed: 3.2 s
     signals:   high 0, medium 0, low 1, info 3
     timestamp: off
     logs:      case\runs\rv-report\20261208T202150Z-424a6f\logs
   ```

**Qué escribe:** una nueva ejecución, como en la Tarea 1, cuyo dictamen dice `(final)`; el log de auditoría registra
`report_marked_final` y `signing_certificate_loaded` (el sujeto y el SHA-256 del certificado, nunca la contraseña), y
cada PDF queda firmado. Los borradores anteriores permanecen en el caso.

**Cómo leer el resultado:** `--final` solo cambia el encabezado y se audita; la firma proviene de su certificado, y su
valor legal depende de ese certificado ([admissibility.md](admissibility.md)). Compruebe un PDF firmado en Adobe
Acrobat/Reader (panel Firmas). El código de salida 1 significa que el certificado no se puede leer o que la contraseña
es incorrecta: la ejecución se detiene (`run_failed`) antes de verificar o citar ninguna ejecución, y no se escribe
ningún dictamen.

## Tarea 4: Verificar el log de auditoría de una ejecución

1. Indique a `verify-log` la carpeta de logs de la ejecución (o el `audit.jsonl` que contiene):

   ```powershell
   rv-report verify-log case\runs\rv-report\20261130T224359Z-e2a088\logs
   ```

2. Lea la salida:

   ```text
   OK  28 entries, chain intact: case\runs\rv-report\20261130T224359Z-e2a088\logs\audit.jsonl
       truncation: the final entry #28 is anchored by the case log (run_finished)
       outputs: 52 verified of 52 recorded (sha256)
   ```

3. Si la ejecución tiene sello de tiempo, añada `--tsa-ca <TSA roots.pem>` para comprobar también la cadena de
   certificados de la TSA contra los certificados raíz de la propia TSA.

**Qué escribe:** nada. Solo lee.

**Cómo leer el resultado:** `OK` (código de salida 0) significa que ninguna entrada fue editada, borrada o reordenada,
que el log sigue llegando a la entrada que registró el registro del caso (la línea `truncation` dice qué entradas
están ancladas; las posteriores, como un `timestamp_obtained` añadido después, no se pueden probar completas), que
cada sello de
tiempo coincide, y que el dictamen, cada informe de elemento, `hashes.csv` y `environment.json` conservan los hashes
que registró el log. `BROKEN` (código de salida 3) lista un problema por línea. El código de salida 1 significa que el
log o el archivo `--tsa-ca` no se puede leer. La revocación del certificado de la TSA nunca se comprueba.

## Tarea 5: Verificar todo el caso

1. Ejecute `verify-case` sobre la carpeta del caso; añada `--rehash` cuando la evidencia registrada sea accesible
   (vuelve a leer cada elemento):

   ```powershell
   rv-report verify-case case
   ```

2. Lea la salida (tras las Tareas 1 a 3: las cuatro ejecuciones de herramientas de la muestra y las tres ejecuciones
   del dictamen):

   ```text
   OK  case RV-REPORT-SAMPLE: 16 case-log entries, 4 registered items, 7 runs verified: case
       outputs: 321 verified of 321 recorded by the runs' audit logs
       final case-log entry: #16 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**Qué escribe:** nada. Solo lee.

**Cómo leer el resultado:** `OK` (código de salida 0) significa que el registro del caso, el registro de evidencia, el
log de auditoría de cada ejecución (de todas las herramientas Rakvor) y cada salida registrada están íntegros. Las
advertencias se imprimen pero no hacen fallar la comprobación: en la muestra, `--rehash` imprime
`re-hashed 0 of 4 registered items` y una advertencia `not reachable from this workstation` por elemento, porque la
evidencia se registró en otra unidad. También es un problema una carpeta de ejecución que el log del caso no anuncia, o una ejecución terminada
cuyo final falta allí. Los elementos registrados en una ruta de red se nombran, no se abren, salvo que añada
`--allow-network-paths`: esa ruta la escribió quien creó el caso. Añada
`--tsa-ca <archivo de CA>` para comprobar también quién emitió los sellos de tiempo; sin él, es una advertencia. `BROKEN` (código de salida 3) lista cada comprobación fallida. El código de
salida 1 significa que la carpeta no es una carpeta de caso (no hay `case.json`).

## Tarea 6: Añadir el sello de tiempo tras trabajar sin conexión

1. Sin conexión, componga como siempre, o con `--no-timestamp` (o `RV_NO_TIMESTAMP=1`) para que no se envíe ninguna
   solicitud. Sin `--no-timestamp`, el resumen muestra `timestamp: pending`.

   ```powershell
   rv-report assemble --case-dir case --no-timestamp
   ```

2. Cuando vuelva la red, selle la carpeta de logs de la ejecución:

   ```powershell
   rv-report timestamp case\runs\rv-report\20261130T224417Z-66609f\logs
   ```

3. Lea el resultado: `OK  timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30`. Use
   `--tsa-url` para elegir otra autoridad, y `--actor` para nombrar al perito en la nueva entrada de auditoría.
4. Ejecute la Tarea 4 sobre la misma carpeta. Ahora muestra la línea del sello de tiempo y `TSA signature valid`:

   ```text
   OK  31 entries, chain intact: case\runs\rv-report\20261130T224417Z-66609f\logs\audit.jsonl
       timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation: entries up to #30 are anchored by the case log (run_finished); 1 entry after it (timestamp_obtained) cannot be proven complete
       outputs: 52 verified of 53 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00030.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**Qué escribe:** `timestamp-<SEQ>.tsr` (el token RFC 3161) y `timestamp-<SEQ>.json` en la carpeta de logs, y la entrada
`timestamp_obtained` en `audit.jsonl`.

**Cómo leer el resultado:** el código de salida 0 significa que el sello de tiempo se obtuvo y se registró. El código
de salida 1 significa que no se pudo alcanzar la autoridad; no cambió nada, así que inténtelo más tarde. El código de
salida 3 significa que el log falta o está roto; no se añade ningún sello de tiempo a un log con la cadena rota. El sello de tiempo
prueba cuándo existía el log, no que el contenido del dictamen sea cierto. Solo es cualificado según eIDAS si la
dirección de la TSA es la de un prestador cualificado de servicios de confianza (QTSP) incluido en una lista de
confianza de la UE; la dirección por defecto (DigiCert) no lo es (*to be verified*: por verificar con un abogado para
cada presentación).

## Otros comandos

| Comando | Qué hace |
| --- | --- |
| `rv-report self-test` | Comprueba cada algoritmo de hash contra valores de prueba publicados. |
| `rv-report update-check` | Le dice si hay una versión más reciente publicada. Solo avisa: no se descarga nada. `RV_NO_UPDATE_CHECK=1` lo desactiva. |
| `rv-report describe --json` | Imprime la descripción de la herramienta para RV Hub. No lee ni escribe nada. |

## Códigos de salida

| Código | Significado | Lo devuelve |
| --- | --- | --- |
| 0 | `assemble`: cada ejecución usada verificada y ninguna señal de severidad media o alta; comandos de verificación: todo lo comprobado está íntegro. | todos los comandos |
| 1 | Error de ejecución: registro del caso bloqueado por otra herramienta, salida no escribible, certificado de firma ilegible o contraseña incorrecta, TSA inalcanzable (solo `timestamp`; `assemble` muestra `timestamp: pending` y continúa), no es una carpeta de caso (`verify-case`), un autotest fallido, o una comprobación de versión que no se pudo hacer. | `assemble`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Error de uso: opción desconocida, más de dos algoritmos, idioma no admitido, un nombre que no es de herramienta Rakvor, archivo de mandato ausente, no UTF-8 o de más de 64 KiB, una carpeta que no es una carpeta de caso, `--case` de otro caso. | todos los comandos (opción desconocida); `assemble` |
| 3 | `assemble`: al menos una ejecución excluida o una señal de severidad media o alta, o la carpeta del caso no supera la verificación (no se escribe nada); un log roto, una comprobación del caso fallida, o (para `update-check`) una versión más reciente. | `assemble`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Cancelado con Ctrl+C: la cancelación está en el log de auditoría. | `assemble` |

## Dónde van las salidas

```mermaid
flowchart TB
    CASE["--case-dir CASE"] --> RUN["runs/rv-report/&lt;RUN-ID&gt;/"]
    RUN --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    RUN --> R["reports/<br/>expert-report.json/.LANG.html/.LANG.pdf<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-name/<br/>technical · summary · custody"]
    CASE --> CJ["case-log.jsonl<br/>run_started · run_finished"]
    CASE -. "read only" .-> O["runs/&lt;other tools&gt;/ · evidence/"]
```

Todas las salidas van dentro de la carpeta del caso, en `<CASE>/runs/rv-report/<RUN-ID>/`; `--out` se acepta y se
ignora. Cada composición es una nueva carpeta de ejecución. Conserve toda la carpeta del caso: la carpeta de logs de la
ejecución es la prueba de lo que se leyó y se citó.
