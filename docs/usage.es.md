> La versión de referencia es la inglesa ([usage.md](usage.md)); esta traducción la sigue.

# Guía de uso: de una carpeta de caso a un dictamen pericial firmado

Esta es la guía completa para un perito. Recorre un caso, explica cada salida, dice cómo leer cada hallazgo y cómo
demostrar después que nada cambió. Las listas de opciones no se repiten aquí:

- las seis tareas habituales en resumen, cada botón de la GUI y los códigos de salida: [quick-guide.es.md](quick-guide.es.md);
- cada comando, opción, valor por defecto, ejemplo y código de salida: [usage-cli.md](usage-cli.md) (generado desde `--help`);
- la aplicación de escritorio, ventana por ventana: [usage-gui.es.md](usage-gui.es.md);
- el contrato de la carpeta de caso: [case-folder.md](case-folder.md);
- por qué funciona cada comprobación: [theory.md](theory.md); valor legal: [admissibility.md](admissibility.md);
- instalar y verificar la herramienta: [installation.es.md](installation.es.md).

```mermaid
sequenceDiagram
    autonumber
    actor X as Examiner
    participant O as Other Rakvor tools
    participant C as Case folder
    participant R as rv-report
    participant T as TSA
    X->>O: intake, analyses, timeline (--case-dir CASE)
    O->>C: registry, runs/TOOL/RUN-ID, case-log entries
    X->>R: assemble --case-dir CASE --lang es --mandate mandato.txt
    R->>C: verify case, verify every run, quote verified ones
    R->>T: audit chain head
    T-->>R: RFC 3161 token
    R->>C: runs/rv-report/RUN-ID (draft report), case-log run_finished
    X->>X: review, write the opinion
    X->>R: assemble --final --sign-cert
    X->>R: verify-case CASE
```

## 1. Antes de empezar

| Comprobación | Por qué | Cómo |
| --- | --- | --- |
| Trabajar sobre una **copia verificada** (imagen forense, exportación con bloqueador de escritura), nunca sobre el soporte original | La herramienta es de solo lectura por software, no es un bloqueador de escritura | Herramienta de imagen + bloqueador de escritura; anote modelo y número de serie |
| La herramienta instalada es la versión publicada auténtica | Pregunta del tribunal: "¿cómo sabe qué ejecutó?" | [installation.es.md](installation.es.md) pasos 2–4 y 6 |
| Política de hash | MD5/SHA-1 solos no son resistentes a colisiones | Incluya siempre `sha256` (o `sha512`): `--hash sha256,md5` cuando un registro anterior usa MD5 |
| Reloj | Las horas de auditoría vienen del reloj del equipo | Compruebe la sincronización horaria de Windows antes de la ejecución |
| Jurisdicción | Elige la estructura del dictamen (Colombia o Francia) | `--jurisdiction co` o `fr`; por defecto: la jurisdicción propia del caso (`case.json`), que siempre fija los formularios de custodia |
| Sello de tiempo | TSA en línea por defecto | `--no-timestamp` sin conexión, luego `rv-report timestamp` más tarde; `--tsa-url` para una TSA cualificada / ECD |
| Certificado del perito | Firma cada informe PDF | `--sign-cert examiner.p12` ([firma](#7-firmar-los-informes-con-el-certificado-del-perito)) |
| Un caso, una carpeta | Todas las herramientas del caso se enlazan al mismo registro de evidencia y registro del caso | Cree la carpeta del caso en el volumen del caso, p. ej. `D:\cases\CASE-2026-014` |

## 2. Recorrido de un caso

El caso de ejemplo: `CASE-2026-014`, jurisdicción colombiana, perita Ana Ruiz, una exportación del cliente en
`E:\export` (el caso de muestra lo reproduce con archivos sintéticos). Las salidas de abajo vienen de ejecuciones
reales; las rutas están acortadas.

<!-- forge:domain -->
### 2.1 Las ejecuciones de las herramientas (ingreso, análisis, línea de tiempo)

RV Report cita lo que registraron las demás herramientas, así que el caso se construye primero con ellas, todas sobre
la misma `--case-dir` (sus propias guías de uso dan los detalles):

```powershell
rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co -i E:\export -r --lang es
rv-pdfauth analyze --case-dir D:\cases\CASE-2026-014 -i E:\export\pdf --lang es
rv-imgauth analyze --case-dir D:\cases\CASE-2026-014 -i E:\export\images --lang es
rv-timeline build --case-dir D:\cases\CASE-2026-014 --lang es
```

Ejecute cada herramienta en el idioma del dictamen (`--lang es` para una presentación en Colombia, `fr` para una en
Francia): RV Report cita el texto propio de cada herramienta y nunca lo traduce.

### 2.2 Componer el borrador

```powershell
rv-report assemble --case-dir D:\cases\CASE-2026-014 --lang es --actor "Ana Ruiz" `
    --examiner-id "TP 12345" --mandate D:\cases\CASE-2026-014\mandato.txt
```

Salida sobre el caso de muestra (`examples/sample/case`, `--lang es`, sin mandato; rutas acortadas):

```text
DONE  run 20261118T114444Z-ad8a02
  case:      RV-REPORT-SAMPLE
  report:    <CASE>\runs\rv-report\20261118T114444Z-ad8a02\reports\expert-report.es.html (draft for the examiner's review)
  runs:      verified 4, excluded 0, skipped 1
  quoted:    14 findings  items: 4  elapsed: 1.2 s
  signals:   high 0, medium 0, low 1, info 3
  timestamp: off
  logs:      <CASE>\runs\rv-report\20261118T114444Z-ad8a02\logs
```

En orden: se verificaron el registro del caso, `case.json` y el registro de evidencia, y se añadió `run_started`; cada
ejecución del caso se verificó (4) o se omitió (1: la propia composición, `self`); los hallazgos (14) y las
limitaciones de cada ejecución verificada se citaron textualmente; se resumió la última ejecución de RV Timeline;
E0003 (`notes/acta.txt`) se listó como no examinado (`ITEM_NOT_EXAMINED`, low); tres ejecuciones escribieron solo en
inglés, así que su texto aparece marcado `[EN]` en el dictamen en español (`TRANSLATION_UNAVAILABLE`, info). Código de
salida 0.

### 2.3 Revisar y luego la versión final

Lea el borrador sección por sección (la vista previa de la GUI muestra el mismo texto). Compruebe en el anexo las
ejecuciones excluidas, vuelva a ejecutar las herramientas cuando falte un idioma, escriba la opinión y la declaración en
su propio documento o sobre el borrador impreso, y luego vuelva a componer. Es una composición nueva, no un
cambio del borrador: usa solo las opciones de su propio comando, así que repita las opciones del borrador
(aquí las de 2.2):

```powershell
rv-report assemble --case-dir D:\cases\CASE-2026-014 --lang es --actor "Ana Ruiz" `
    --examiner-id "TP 12345" --mandate D:\cases\CASE-2026-014\mandato.txt `
    --final --sign-cert C:\certs\ana-ruiz.p12
```

`--final` solo cambia el encabezado y queda registrado (`report_marked_final`); la firma viene de su certificado. Cada
composición es una nueva carpeta de ejecución; los borradores anteriores permanecen en el caso.
<!-- /forge:domain -->

### 2.4 Verificar todo el caso

```powershell
rv-report verify-case D:\cases\CASE-2026-014
```

Salida sobre el caso de muestra tras la composición de 2.2 (cuatro ejecuciones de herramientas y una del dictamen;
`case` es la copia):

```text
OK  case RV-REPORT-SAMPLE: 12 case-log entries, 4 registered items, 5 runs verified: case
    outputs: 217 verified of 217 recorded by the runs' audit logs
    final case-log entry: #12 9f2c…
    note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
```

Todas las herramientas Rakvor tienen `verify-case` y coinciden (un caso escrito por la compilación Rust se verifica con
la compilación Python y al revés). Comprueba la cadena del registro del caso, `case.json`, el hash del registro de
evidencia, la cadena de auditoría y los sellos de tiempo de cada ejecución, y los enlaces cruzados entre el registro del
caso y cada ejecución ([theory.md B7](theory.md#b7-the-case-folder)). Salida 0 = íntegro (las advertencias, como una
ejecución aún en curso, se imprimen), 3 = roto, 1 = no es una carpeta de caso. Por defecto no vuelve a calcular el
hash de la evidencia; añada `--rehash` para leer cada elemento registrado que siga accesible en su ruta registrada y
comparar sus hashes con el registro (una ruta registrada varias veces se compara con su último registro):

```text
rv-report verify-case case --rehash
OK  case RV-REPORT-SAMPLE: 12 case-log entries, 4 registered items, 5 runs verified: case
    outputs: 217 verified of 217 recorded by the runs' audit logs
    re-hashed 0 of 4 registered items: 0 match the registry
  warning: E0001 R:\evidence\images\edited-gimp.jpg: not reachable from this workstation: not re-hashed
  warning: E0002 R:\evidence\images\photo.webp: not reachable from this workstation: not re-hashed
  warning: E0003 R:\evidence\notes\acta.txt: not reachable from this workstation: not re-hashed
  warning: E0004 R:\evidence\pdf\edited-incremental.pdf: not reachable from this workstation: not re-hashed
```

La evidencia de muestra se registró en la unidad `R:`, así que en otro equipo cada elemento es una advertencia; con la
evidencia accesible, la línea dice `re-hashed N of N registered items: N match the registry`. Un archivo que difiere se
lista como `E0002 <path>: sha256 differs from the registry (registered …, now …)` y el código de salida es 3; un archivo
no accesible desde este equipo es una advertencia, no un fallo.

Una ruta en una carpeta compartida de red la escribió quien creó el caso, así que ninguna herramienta la abre por sí
sola. `verify-case` la nombra y solo la abre con `--allow-network-paths`. Una ejecución que toma su evidencia del
registro se detiene y dice de qué elemento se trata: agregue ese archivo, o su carpeta, a las entradas.

### 2.5 Lo mismo desde la aplicación de escritorio

Inicie **RV Report**, elija la carpeta del caso en *1. Carpeta del caso* (**Examinar…**, o suelte la carpeta en la
ventana; se verifica en el acto), fije la estructura, el idioma de los informes, el perito, el mandato, los filtros de
herramientas, los algoritmos de hash y la **Versión final** en *2. Dictamen*, el sello de tiempo y el certificado en
*3. Confianza*, pulse **Vista previa** en *4. Vista previa por secciones* para leer cada sección sin escribir nada, y
luego **Generar dictamen**. La carpeta de salida se deriva de la carpeta del caso (`<CASE>\runs\rv-report\<RUN-ID>`);
**Abrir dictamen** y **Abrir carpeta de logs** abren el resultado. Cada ajuste que cambie antes de empezar se escribe en
el log de auditoría de la ejecución (acciones `ui_*`). El motor, las salidas y los hallazgos son los mismos que los de
la CLI. Detalles: [usage-gui.es.md](usage-gui.es.md).

### Inicio desde RV Hub: `--case-dir` y `describe --json`

RV Hub (el lanzador de Rakvor) encuentra las herramientas instaladas, las abre sobre una carpeta de caso y sugiere cuál
conviene a un archivo. Se apoya en dos puntos de entrada de RV Report:

- **`rv-report-gui.exe --case-dir <CASE> [FILES...]`** inicia la aplicación de escritorio con la carpeta del caso ya
  rellenada (`--case-dir=<CASE>` también funciona); un caso verificado se abre en su vista previa por secciones. Sin
  `--case-dir`, una carpeta de caso dada como argumento (o soltada sobre el icono) se abre de la misma forma; los demás
  argumentos se ignoran. El valor preestablecido se escribe en el log de auditoría de la ejecución como
  `ui_case_dir_from_launcher` (ruta y `at_utc`) seguido de `ui_case_dir_changed`. `--case-dir` sin carpeta se ignora:
  la ventana lo dice y el log de auditoría registra `ui_launch_argument_ignored`.
- **`rv-report describe --json`** imprime un objeto JSON (claves ordenadas) que lee RV Hub; está oculto en
  `rv-report --help` pero listado en [usage-cli.md](usage-cli.md). No lee ni escribe nada. Esquema:
  [`schemas/describe.schema.json`](../schemas/describe.schema.json) (`rakvor.describe/1`, idéntico en todas las
  herramientas Rakvor).

| Campo | Significado |
| --- | --- |
| `schema` | `rakvor.describe/1` |
| `tool`, `title`, `version` | `rv-report`, `RV Report`, la versión del producto (`version.txt`) |
| `role` | `analysis` (lee la carpeta del caso; nunca escribe el registro de evidencia) |
| `main_verb` | `assemble`: el comando que hace el trabajo principal |
| `accepts` | `extensions` (en minúsculas, sin punto) y `signatures` de contenido (`format` + `match`: bytes hex en un desplazamiento); `"*"` = cualquier archivo |
| `case_formats`, `log_formats` | `rakvor.case/1`; `rakvor.audit/1` = `logs/audit.jsonl` |
| `cli_exe`, `gui_exe` | `rv-report.exe`, `rv-report-gui.exe` |
| `exit_codes` | El significado de 0, 1, 2, 3 y 130 (tabla en la sección 9) |

```powershell
rv-report describe --json
```

## 3. Leer las salidas

```mermaid
flowchart TB
    RUN["&lt;CASE&gt;/runs/rv-report/&lt;RUN-ID&gt;/"] --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-NNNNN.tsr/.json"]
    RUN --> R["reports/"]
    R --> E["expert-report.json · .LANG.html · .LANG.pdf"]
    R --> S["statistics.*"]
    R --> I["items/NNNNN-name/ technical · summary · custody"]
```

| Salida | Para | Para qué usarla |
| --- | --- | --- |
| `expert-report.<lang>.html/.pdf` | Perito, tribunal | El dictamen, sección por sección ([reports.md](reports.md)); borrador hasta `--final` |
| `expert-report.json` | Scripts, perito de la contraparte | El modelo: cada cita con su archivo de origen, SHA-256 y puntero |
| `statistics.*` | Perito | Las señales de RV Report, los elementos, el sello de tiempo, la cabeza de auditoría |
| `items/*/technical.*` | Perito | Por elemento registrado: las señales de RV Report y los resultados citados |
| `items/*/custody.*` | Registro de custodia | Formulario en la jurisdicción del caso + inglés, filas de transferencia en blanco |
| `audit.jsonl` / `audit.log` | Verificación | Cada acción, encadenada por hash (ejecuciones verificadas, excluidas, citadas) |
| `hashes.csv` | Verificación | Cada archivo con el que se construyó el dictamen, con los hashes de la ejecución |
| `environment.json` | Reproducibilidad | Herramienta, compilador, dependencias, SO, equipo, usuario, línea de comandos (o ajustes de la GUI) |

**El código de salida 3** significa que al menos una ejecución se excluyó o que hay una señal media/alta de RV Report:
revise el anexo antes de apoyarse en el dictamen.

## 4. Interpretar cada hallazgo

Severidad entre paréntesis. "Comprobar después" es lo que un perito debe hacer antes de apoyarse en el hallazgo; "no
concluir" es el exceso que hay que evitar en un dictamen. El texto exacto impreso en los informes está en
`i18n/en.json` (es, fr).

<!-- forge:domain -->
| Código | Comprobar después | No concluir |
| --- | --- | --- |
| `RUN_EXCLUDED` (medium) | El motivo en el anexo (`chain_broken`, `digest_mismatch`, `not_finished`, …); `verify-log` sobre esa ejecución; repetir la ejecución sobre una copia verificada | Que la evidencia o el perito hicieran algo mal |
| `RUN_RESULTS_UNREADABLE` (medium) | El informe de esa ejecución; volver a componer con una versión más reciente de RV Report | Que haya un fallo en la ejecución, la evidencia o el perito |
| `RUN_REVIEW_LOG_DAMAGED` (low) | `verify-log` sobre esa ejecución; quién tuvo acceso a la carpeta del caso | Que los resultados de la ejecución se hayan modificado |
| `REGISTRY_MISMATCH_REPORTED` (high) | El hallazgo `EVIDENCE_HASH_MISMATCH_WITH_CASE` de la ejecución citada; `verify-case --rehash`; almacenamiento y transferencias desde el ingreso | Qué copia es la original, o que alguien la alterara |
| `ITEM_NOT_EXAMINED` (low) | Si el mandato cubre el elemento; ejecutar la herramienta de análisis adecuada | Que el elemento sea sospechoso |
| `TIMELINE_SUMMARY_UNREADABLE` (medium) | El informe de esa línea de tiempo; volver a componer con una versión más reciente de RV Report | Que la línea de tiempo carezca de eventos o señales |
| `TIMELINE_PREDATES_RUNS` (low) | Reconstruir la línea de tiempo con RV Timeline y volver a componer | Que la línea de tiempo sea errónea |
| `TRANSLATION_UNAVAILABLE` (info) | Volver a ejecutar esa herramienta con el `--lang` del dictamen | Ningún cambio de resultado |
| `UNKNOWN_TOOL` / `TIMELINE_ABSENT` / `JURISDICTION_DIFFERS_FROM_CASE` (info) | La documentación de esa herramienta / si hace falta una línea de tiempo / la estructura que quiere | Nada sobre la evidencia |

Los hallazgos citados conservan el significado que les da su propia herramienta; vea la guía de uso de esa
herramienta.
<!-- /forge:domain -->


## 5. Progreso legible por máquina

```powershell
rv-report assemble --case-dir D:\cases\CASE-2026-014 --progress jsonl > events.jsonl
```

Un evento JSON por línea en stdout: `run_started` (total = ejecuciones encontradas), `item_started` / `item_finished`
por ejecución (estado `verified`, `excluded`, `skipped`), `progress`, `report_written`, `timestamp`, `run_finished`.
Las exclusiones se repiten en stderr. RV Report siempre trabaja dentro de una carpeta de caso; `--out` se acepta y se
ignora.

## 6. Sellos de tiempo

Por defecto cada ejecución pide a la TSA (`http://timestamp.digicert.com`, cámbiela con `--tsa-url`) que firme la
cabeza de la cadena de auditoría justo antes de escribir el informe estadístico. El token cubre cada hash de origen,
cada cita y cada hash de informe registrado antes (incluidos el dictamen y los informes por elemento), no el informe
estadístico ni `run_finished`, escritos después ([theory.md B8](theory.md#b8-rfc-3161-trusted-timestamp)).

| Situación | Qué ocurre | Qué hacer |
| --- | --- | --- |
| TSA accesible | `timestamp_obtained`; archivos `timestamp-NNNNN.tsr` y `.json` en la carpeta de logs; el informe estadístico muestra la hora | Verificar con OpenSSL (abajo) |
| Sin conexión | `timestamp_pending`; la ejecución termina; advertencia en el informe estadístico y en la consola | Más tarde, en línea: `rv-report timestamp <log folder>` |
| `--no-timestamp` / `RV_NO_TIMESTAMP=1` / GUI sin marcar | Ninguna solicitud | Use `rv-report timestamp` más tarde si hace falta |
| Cadena rota | `rv-report timestamp` se niega (salida 3): no se añade ningún sello de tiempo a un log con la cadena rota | Investigar; no reparar |

`verify-log` comprueba el hash del token, que cubre la cabeza registrada y la firma CMS de la TSA
(`TSA signature valid (signer: …)`). La cadena de certificados de la TSA solo se valida con `--tsa-ca`:

```bash
rv-report verify-log <log folder> --tsa-ca <TSA roots.pem>
# → … TSA signature valid (signer: …); chain validated to … (revocation not checked)
# without --tsa-ca: … chain not checked (pass --tsa-ca <CA bundle> to validate it)
```

Un paquete ilegible sale con 1; un fallo de firma o de cadena sale con 3; un token registrado en el log cuyo `.tsr` o
`.json` falta también sale con 3. La revocación nunca se comprueba (brecha G18). Como comprobación independiente de
**firma y cadena**, use OpenSSL (Git for Windows incluye `openssl.exe`); tampoco comprueba la revocación (no se da
ninguna CRL y OpenSSL no consulta OCSP):

```bash
cd <log folder>
N=00022                                                   # from the file name timestamp-00022.tsr
H=$(python -c "import json;print(json.load(open('timestamp-$N.json'))['head'])")
openssl ts -reply -in timestamp-$N.tsr -text              # genTime, policy OID, TSA name, serial, nonce, accuracy
openssl ts -reply -in timestamp-$N.tsr -token_out -out token.der
openssl pkcs7 -inform DER -in token.der -print_certs > tsa-certs.pem   # certificates sent by the TSA
openssl ts -verify -digest "$H" -in timestamp-$N.tsr -CAfile <TSA root.pem> -untrusted tsa-certs.pem
# → "Verification: OK"  (signature and chain only, not revocation)
```

Establezca el estado de revocación del certificado de la TSA por separado, con evidencia CRL/OCSP que cubra genTime
(una CRL emitida después de genTime por la CA de la TSA, o una respuesta OCSP archivada en el momento del sellado), p.
ej. `openssl verify -crl_check -CRLfile tsa-ca.crl -CAfile <TSA root.pem> -untrusted tsa-certs.pem -attime <genTime-epoch> tsa.pem`,
o `rv-certcheck analyze --crl … --ocsp …`. Obtenga el certificado raíz de la TSA en el repositorio propio de la TSA, no
en el token. Guarde la salida en el expediente: es la evidencia de que la hora es auténtica.

> **Fechas de la CRL y `-attime`.** OpenSSL aplica `-attime` también a la CRL, así que `openssl verify -crl_check -attime <genTime-epoch>` solo funciona con una CRL cuyo intervalo `thisUpdate`–`nextUpdate` contenga genTime; una CRL emitida después de genTime falla con "CRL is not yet valid". Para usar una CRL posterior como evidencia, compruebe su firma (`openssl crl -in tsa-ca.crl -CAfile <TSA root.pem> -noout -verify`) y busque en ella el número de serie del certificado de la TSA (`openssl crl -in tsa-ca.crl -noout -text`): ausente, o listado con una fecha de revocación posterior a genTime, significa no revocado en genTime. Una CA puede quitar los certificados caducados de sus CRL, así que para un certificado de TSA ya caducado un número de serie ausente no es concluyente: use una CRL anterior a su caducidad, o una respuesta OCSP archivada en el momento del sellado.

## 7. Firmar los informes con el certificado del perito

`--sign-cert <file.p12|.pfx>` firma **cada informe PDF** (el dictamen, estadísticas, técnico, resumen, custodia) con su
propio certificado (solo claves RSA). La contraseña se lee de la variable de entorno nombrada por `--sign-pass-env`
(por defecto `RV_SIGN_PASSWORD`) o se pide en el terminal (no se muestra nada mientras escribe). Nunca se registra; el
log registra `signing_certificate_loaded` con el sujeto y el SHA-256 del certificado, y cada informe imprime ambos
(`Signed by <subject> (certificate SHA-256 <fingerprint>)`). Una contraseña incorrecta detiene la ejecución
(`run_failed`, salida 1) antes de verificar o citar ninguna ejecución. En la GUI: *3. Confianza → Certificado de firma*
y *Contraseña del certificado* (solo en memoria).

```powershell
$s = Read-Host "Certificate password" -AsSecureString
$env:RV_SIGN_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringBSTR(
    [Runtime.InteropServices.Marshal]::SecureStringToBSTR($s))
rv-report assemble --case-dir D:\cases\CASE-2026-014 --lang es --sign-cert C:\certs\ana-ruiz.p12
Remove-Item Env:RV_SIGN_PASSWORD
(Get-PfxCertificate C:\certs\ana-ruiz.p12).GetCertHashString("SHA256")   # publish this fingerprint
```

Compruebe un informe firmado con Adobe Acrobat/Reader (panel Firmas) o pyHanko:
`pyhanko sign validate --pretty-print --trust <your CA or certificate .pem> technical.en.pdf` (esperado: íntegro,
cobertura de todo el archivo). Los informes HTML y JSON no se firman; sus hashes están en la cadena de auditoría
sellada. El valor legal de esta firma depende del certificado ([admissibility.md](admissibility.md) G3).

## 8. Verificar una ejecución

Cualquiera —usted, un colega, el perito de la contraparte— puede comprobar una ejecución con su carpeta de logs, su
carpeta de informes y la copia de la evidencia:

```powershell
rv-report verify-log case\runs\rv-report\20261130T224417Z-66609f\logs
# OK  31 entries, chain intact: case\runs\rv-report\20261130T224417Z-66609f\logs\audit.jsonl
#     timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30: TSA signature valid (…); chain not checked (…)
#     truncation: entries up to #30 are anchored by the case log (run_finished); 1 entry after it (timestamp_obtained) cannot be proven complete
#     outputs: 52 verified of 53 recorded (sha256), 1 skipped
#     not re-hashed: logs/timestamp-00030.tsr (RFC 3161 token: checked by the timestamp verification)
```

La línea `truncation:` dice qué garantiza la longitud del log. Esa ejecución (sobre una copia del caso de muestra) se
compuso sin conexión y se selló después con `rv-report timestamp`, así que una entrada sigue a la cabeza de auditoría
que registró el registro del caso. Una ejecución sellada durante la composición imprime `truncation: the final entry
#N is anchored by the case log (run_finished)`. Un sello de tiempo solo ancla entradas con `--tsa-ca`, porque
cualquiera puede crear uno. Un log más corto que su sello de tiempo o su registro en el caso es
`BROKEN` (`truncated: …`, salida 3).

La línea `outputs:` es el nuevo cálculo del hash de cada archivo que el log dice que la ejecución escribió (el
dictamen, los informes de cada elemento, los informes estadísticos, `hashes.csv`, `environment.json`), con cada
algoritmo que registró el log; para un archivo vale la última entrada. Un archivo editado, borrado o reemplazado tras
la ejecución deja la ejecución `BROKEN` (salida 3) y se nombra:

```text
BROKEN  …\logs\audit.jsonl
  - output reports/expert-report.es.pdf: missing (recorded by audit entry #18): deleted or moved after the run
  - output reports/statistics.json: sha256 differs from audit entry #27 (recorded 60b3…, now bce5…): edited or replaced after the run
    outputs: 50 verified of 52 recorded (sha256), 1 missing, 1 changed
    final case-log entry: #12 9f2c…
    note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
```

Una ruta registrada que es absoluta, contiene `..` o se resuelve fuera de la carpeta de la ejecución mediante un
enlace simbólico o una unión se rechaza y nunca se lee. El token del sello de tiempo aparece como `not re-hashed`
porque la comprobación del sello de tiempo de arriba ya lo verifica. Los archivos que la ejecución no registró
(cualquier cosa añadida después a la carpeta) no se comprueban.

| Paso | Comando | Prueba |
| --- | --- | --- |
| 1 | `rv-report verify-log <log>` (salida 0 íntegro, 3 roto o truncado) | Ninguna entrada editada, borrada o reordenada; el token del sello de tiempo coincide con la cabeza que cubre; el log sigue llegando a la entrada que cubre su sello de tiempo y, en una carpeta de caso, a la entrada final registrada en el registro del caso (la línea `truncation:` nombra el ancla) |
| 2 | `python tests/verify_chain.py <log>` (árbol de fuentes) | Lo mismo, con una implementación independiente; también recalcula el hash de la evidencia listada en `hashes.csv` y de cada salida que registra el log de auditoría |
| 3 | OpenSSL ([Sellos de tiempo](#6-sellos-de-tiempo)) | La TSA firmó realmente esa cabeza en ese momento |
| 4 | Paso 1 (línea `outputs:`); script de abajo para una comprobación independiente | Cada archivo de informe, `environment.json` y `hashes.csv` conservan el hash registrado en el log |
| 5 | `rv-report verify-case <CASE> --rehash` | La ejecución es la que anunció el registro del caso, completa hasta su entrada final registrada, con cada salida registrada sin cambios; la evidencia accesible sigue coincidiendo con el registro |
| 6 | `python tests/validate_reports.py <CASE or report folder>` | Cada informe JSON, `case.json` y `registry.json` cumplen sus esquemas |

El paso 4 está integrado en `verify-log` y `verify-case`. Para comprobarlo con código que se lee en una pantalla (una
implementación independiente, p. ej. para el perito de la contraparte), recalcule el hash de cada archivo que registró
la ejecución:

```bash
python - "<log folder>" "<report folder>" <<'EOF'
import hashlib, json, pathlib, sys
log, rep = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
def digest(p, algo):
    h = hashlib.new({"sha3-256": "sha3_256"}.get(algo, algo)); h.update(p.read_bytes()); return h.hexdigest()
checked = bad = 0
for line in (log / "audit.jsonl").open(encoding="utf-8"):
    e = json.loads(line); a, d = e["action"], e["details"]
    if a == "item_reports_written":
        files = {rep / d["folder"] / k: v for k, v in d["files"].items()}
    elif a == "statistics_report_written":
        files = {rep / k: v for k, v in d["files"].items()}
    elif a == "output_written":
        files = {rep / d["file"]: d["hashes"]}
    elif a in ("environment_recorded", "hash_register_written"):
        files = {log / e["item"]: d}
    else:
        continue
    for p, digests in files.items():
        algo = next(x for x in ("sha256", "sha512", "sha3-256", "sha1", "md5") if x in digests)
        checked += 1
        got = digest(p, algo) if p.is_file() else "missing"
        if got != digests[algo]:
            bad += 1; print("MISMATCH", p, algo, got)
print(f"{checked} files checked, {bad} mismatches"); sys.exit(3 if bad else 0)
EOF
```

Sobre una ejecución del dictamen del caso de muestra (4 elementos, un idioma) comprueba 52 archivos, tantos como la
línea `outputs:` de `verify-log`; añadir un byte a `statistics.json` da `MISMATCH … statistics.json` y el código de
salida 3. Un solo archivo en PowerShell: `(Get-FileHash <file> -Algorithm SHA256).Hash.ToLower()` y busque el valor en
`audit.jsonl`.

## 9. Solución de problemas

### Códigos de salida

| Comando | 0 | 1 | 2 | 3 | 130 |
| --- | --- | --- | --- | --- | --- |
| `assemble` | dictamen compuesto, cada ejecución verificada, ninguna señal media/alta | error de ejecución (registro del caso bloqueado, salida no escribible, contraseña del certificado incorrecta) | error de uso (opción desconocida, tres algoritmos, idioma desconocido, nombre de herramienta erróneo, archivo de mandato, no es una carpeta de caso, otro caso) | una ejecución excluida o una señal media/alta; o la carpeta del caso no supera la verificación (no se escribe nada) | cancelado (Ctrl+C) |
| `verify-log` | íntegro | log ilegible | — | cadena rota, token que no coincide, o truncado (más corto que su sello de tiempo o su registro en el caso) | — |
| `verify-case` | caso íntegro (advertencias impresas) | no es una carpeta de caso (no hay `case.json`) | — | al menos una comprobación fallida (con `--rehash`: un archivo de evidencia difiere del registro) | — |
| `timestamp` | obtenido y registrado | TSA inalcanzable (nada cambió) | — | log ausente, roto o ilegible (no se añade nada) | — |
| `self-test` | todo pasa | un fallo: no use la compilación | — | — | — |
| `describe` | descripción impresa | — | error de uso (opción desconocida) | — | — |

### Mensajes

<!-- forge:domain -->
| Mensaje | Solución |
| --- | --- |
| `… is not a case folder (no case.json)` | Apunte `--case-dir` a la carpeta que contiene `case.json` |
| `mandate file … is not UTF-8 text` / `… at most 65536 are accepted` | Guarde el mandato como texto UTF-8; cite el objeto, no todo el archivo |
| `--include-tool '…': a Rakvor tool name such as rv-pdfauth` | Use los nombres de herramienta de las carpetas `runs/` del caso |
| `warning: run excluded (not quoted): runs/…` | Vea `RUN_EXCLUDED` arriba |
<!-- /forge:domain -->

| Mensaje | Solución |
| --- | --- |
| `the case folder … belongs to case X, not Y` | Carpeta equivocada o `--case` equivocado; `--case` es opcional (el id se lee de `case.json`) |
| `refusing to extend a broken case (…)` / `the case folder … fails verification` | Ejecute `verify-case`; investigue qué cambió; **no repare** a mano un registro del caso: abra una nueva carpeta de caso y documente el motivo |
| `the case log is locked by <tool> run <id> (since …)` | Otra herramienta está escribiendo; espere y vuelva a ejecutar |
| `stale case lock … held by … for more than 10 minutes` | Asegúrese de que ninguna herramienta Rakvor trabaja en el caso, luego borre `case-log.lock` a mano (nunca de forma automática) y anótelo en el expediente |
| `cannot load signing certificate …: wrong password or unsupported file` | Compruebe `RV_SIGN_PASSWORD`; el archivo debe ser un `.p12`/`.pfx` con clave privada |
| `only RSA signing certificates are supported` | Use un certificado RSA (ECDSA no se admite para firmar informes) |
| `warning: timestamp pending (…)` | Vea [Sellos de tiempo](#6-sellos-de-tiempo) |
| `refusing to append to a broken audit log` (`timestamp`) | El log fue editado; investigue con `verify-log`; no repare |
| `no audit log at …: nothing to timestamp` (`timestamp`) | Apunte a la carpeta `<CASE>\runs\rv-report\<RUN-ID>\logs` de la ejecución (o a su `audit.jsonl`) |
| `truncated: …` (`verify-log`) | Se quitaron entradas del final del log después de hacer el sello de tiempo o el registro en el caso; investigue, no repare |
