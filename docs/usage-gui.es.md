> La versión de referencia es la inglesa ([usage-gui.md](usage-gui.md)); esta traducción la sigue.

# Usar la aplicación de escritorio (Windows 10/11)

`rv-report-gui.exe` es el mismo núcleo que la CLI con una ventana: elegir una carpeta de caso, revisar los ajustes,
previsualizar cada sección, generar el dictamen. Qué hace cada botón y qué escribe, tarea por tarea:
[quick-guide.es.md](quick-guide.es.md).

![Ventana principal con el caso de muestra y la sección Resultados de la vista previa](images/gui-main.png)

## Cómo usar (ayuda en la aplicación)

El botón **Cómo usar** (barra superior, a la derecha) abre un panel sobre la ventana: para qué sirve, los pasos en
orden, una tabla de cada campo y botón (su etiqueta tal como se ve, qué significa, si es obligatorio y, si es
opcional, su valor por defecto, qué escribir, qué lo hace no válido), qué escribe la ejecución y dónde, y la ruta de la
guía completa en la carpeta de instalación (`docs\quick-guide.es.md`, en el idioma de la interfaz). **Cerrar** o
Escape lo cierra. En el formulario, los campos obligatorios terminan en ` *`, y al pasar el ratón sobre un campo se ve
el mismo significado. Al abrir el panel, abrir la guía y cerrar el panel, cada acción queda registrada en el log de
auditoría de la próxima generación (`ui_help_opened`, `ui_help_guide_opened`, `ui_help_closed`). El mismo texto,
generado desde los mismos datos, está en
[quick-guide.es.md](quick-guide.es.md) ("Ayuda en la aplicación").

```mermaid
flowchart LR
    B["Cómo usar<br/>(barra superior)"] --> P["Panel de ayuda"]
    P --> S["para qué sirve / pasos"]
    P --> F["tabla de campos<br/>etiqueta / significado / obligatorio/defecto / qué escribir / no válido si"]
    P --> O["salidas<br/>runs/rv-report/RUN-ID: logs + informes"]
    P --> G["docs\quick-guide*.md<br/>en la carpeta de instalación"]
    D[("i18n/LANG.json<br/>sección help")] --> P
    D --> Q["tablas de la guía rápida<br/>(generadas, probadas)"]
    D --> T["texto al pasar el ratón y * en<br/>los campos obligatorios"]
```

Durante una ejecución, la ventana ignora las carpetas que se suelten en ella y muestra un aviso. Si el proceso de trabajo se detiene de forma inesperada, la aplicación marca la ejecución como fallida. Su carpeta está incompleta.

## Flujo de trabajo

```mermaid
flowchart LR
    A["1 Case folder<br/>picker, drop, or RV Hub --case-dir"] --> B{"verified?"}
    B -- no --> E["error shown, nothing enabled"]
    B -- yes --> C["2 Report settings<br/>3 Trust"]
    C --> P["4 Preview<br/>read-only, every section"]
    P --> G["Generate report"]
    G --> O["Open report / Open log folder"]
```

## La ventana

| Zona | Controles |
| --- | --- |
| Cabecera | Marca RV, descriptor, versión, **Idioma de la interfaz** (EN/ES/FR, se aplica al instante) |
| 1. Carpeta del caso | campo de ruta, **Examinar…** (Windows), arrastrar y soltar la carpeta; muestra el id del caso, los elementos registrados, la jurisdicción del caso y la carpeta de salida `<CASE>\runs\rv-report\<RUN-ID>` |
| 2. Dictamen | estructura (según el caso / Colombia / Francia), idioma de los informes (EN, ES, FR, los tres), nombre e identificación del perito, archivo de mandato (comprobado al instante: UTF-8, ≤ 64 KiB), filtros de herramientas, 1–2 algoritmos de hash, **Versión final**. Al elegir otro caso se borra el mandato y se desmarca **Versión final**, con un aviso |
| 3. Confianza | sello de tiempo confiable + URL de la TSA, certificado de firma (.p12/.pfx) y contraseña (solo en memoria) |
| 4. Vista previa por secciones | **Vista previa** verifica el caso y cada ejecución sin escribir nada; conteos (verificadas, excluidas, citados, no examinados) y la lista de secciones con su texto, desde el propio modelo de vista del dictamen |
| Ejecución | **Generar dictamen** / Cancelar, progreso por ejecuciones, tiempo transcurrido, conteos del resultado, Abrir dictamen, Abrir carpeta de logs, advertencias (ejecuciones excluidas). Cerrar la ventana durante una ejecución también solicita la cancelación. RV Report comprueba la solicitud una sola vez, justo después del ensamblaje. Si la solicitud ya ha llegado, registra `run_cancelled`. En ambos casos, la ventana sigue abierta mientras RV Report escribe los informes y termina el registro de auditoría con `run_finished` (una solicitud de sello de tiempo pendiente puede tardar hasta 15 segundos, y un archivo en un almacenamiento que no responde, más). Si la propia ejecución falla o no se puede completar el registro del caso, se muestra el error y hay que cerrar la ventana otra vez. |

Cuando se inicia con una carpeta de caso (`--case-dir` de RV Hub, o una carpeta de caso soltada sobre el .exe) la
vista previa se construye al instante.

## Qué registra la GUI

El log no existe antes de Generar, así que los ajustes se guardan con su hora (`at_utc`) y se escriben como las
primeras entradas tras `run_started` / `case_linked`:

`ui_case_dir_changed`, `ui_case_dir_from_launcher`, `ui_launch_argument_ignored`, `ui_jurisdiction_changed`,
`ui_language_changed`, `ui_interface_language_changed`, `ui_examiner_changed`, `ui_mandate_changed` (ruta y SHA-256,
nunca el texto), `ui_tool_filter_changed`, `ui_final_changed`, `ui_hash_selection_changed`, `ui_timestamp_changed`,
`ui_signing_certificate_changed` (solo la ruta), `ui_preview_built` (conteos), `ui_start_clicked` (ajustes finales).
La contraseña nunca se registra. `environment.json` guarda los ajustes de la GUI como su línea de comandos.

## Mismos resultados que la línea de comandos

La GUI llama a `run::run_assemble` exactamente como lo hace `rv-report assemble`; las pruebas de `state.rs` ejecutan el
núcleo real con los ajustes de la GUI y comprueban el log de auditoría
([src/gui/src/state.rs](../src/gui/src/state.rs)).
