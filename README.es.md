> La versión de referencia es la inglesa ([README.md](README.md)); esta traducción la sigue.

<p align="center"><img src="assets/brand/rv-mark.png" width="96" alt="Logo RV de Rakvor"></p>

# RV Report

[English](README.md) · **Español** · [Français](README.fr.md)

<!-- forge:description -->
**Compositor de dictámenes periciales.** Construye un único dictamen pericial o *rapport d'expertise* a partir de todas las herramientas que se ejecutaron sobre un caso, con el método, los límites y la custodia completados desde los logs de auditoría.
<!-- /forge:description -->

[![CI](https://github.com/Panacota96/rv-report/actions/workflows/ci.yml/badge.svg)](https://github.com/Panacota96/rv-report/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-6B00FF)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)

RV Report lee una carpeta de caso Rakvor, **verifica cada ejecución de herramienta antes de usarla** (cadena de
auditoría, finalización, ancla en el registro del caso, sellos de tiempo, nuevo cálculo del hash de cada salida
registrada) y compone un único dictamen para el tribunal: identificación, evidencia recibida con su custodia, método
por herramienta, resultados por elemento citados **textualmente** de los propios informes de cada herramienta, el
último resumen de RV Timeline, limitaciones, lo no examinado y anexos. Una ejecución que no supera la verificación se
excluye con su motivo y nunca se cita. El dictamen es un **borrador para la revisión del perito** hasta `--final`; nunca
escribe una conclusión. Cada referencia legal que imprime está marcada "to be verified" (por verificar).

![Ventana principal con el caso de muestra y su vista previa por secciones](docs/images/gui-main.png)

```mermaid
flowchart LR
    C[("Case folder<br/>registry + case log + runs")] --> V{"verify each run"}
    V -- fails --> X["annex: excluded + reason<br/>never quoted"]
    V -- ok --> Q["quote findings + limitations<br/>verbatim, with SHA-256"]
    Q --> M[["expert-report.json<br/>rakvor.expert-report/1"]]
    M --> H["HTML + signed PDF<br/>EN / ES / FR, CO or FR structure"]
    V -.-> L[("Audit log<br/>hash-chained")]
    H -.-> L
```

## Contenido

- [Qué obtiene](#qué-obtiene) · [Instalar](#instalar) · [Inicio rápido](#inicio-rápido) · [Salidas](#salidas) ·
  [Códigos de salida](#códigos-de-salida) · [Documentación](#documentación) · [Estructura del proyecto](#estructura-del-proyecto) ·
  [Licencia](#licencia)

## Qué obtiene

| Parte | Qué hace |
| --- | --- |
| `rv-report assemble` | el dictamen de una carpeta de caso (CLI, `--help` completo) |
| `rv-report-gui` | selector de la carpeta del caso, vista previa por secciones (solo lectura), generar, abrir el dictamen |
| Estructuras | Colombia: dictamen pericial (Ley 906 de 2004); Francia: *rapport d'expertise* (CPP arts. 156–169), ambas por verificar por un abogado (*to be verified*) |
| Idiomas | dictamen en EN, ES, FR (el texto de las herramientas nunca se traduce: se muestra marcado `[EN]` cuando falta) |
| Confianza | log de auditoría encadenado por hash, sello de tiempo RFC 3161, PDF firmados con el certificado del perito |
| Verificación | `verify-log`, `verify-case`, verificador Python independiente, esquema JSON |

## Instalar

Zip portable o instalador por usuario desde las versiones publicadas ([docs/installation.es.md](docs/installation.es.md)),
o desde el código fuente:

```bash
cargo build --release --locked -p rv-report-cli -p rv-report-gui
# binaries: target/release/rv-report and target/release/rv-report-gui
```

## Inicio rápido

```powershell
rv-report self-test
# Draft report of a case, in Spanish, with the mandate quoted
rv-report assemble --case-dir E:\CASE-014 --lang es --mandate E:\CASE-014\mandato.txt
# French structure, French + English
rv-report assemble --case-dir E:\CASE-014 --jurisdiction fr --lang fr,en --examiner-id "CA Paris 2026-117"
# After review: final, signed
rv-report assemble --case-dir E:\CASE-014 --lang es --final --sign-cert C:\certs\perito.p12
rv-report verify-case E:\CASE-014
```

Pruébelo con la muestra: `sh examples/sample/run.sh target/release/rv-report` (o `run.ps1` en Windows).

Las seis tareas habituales, paso a paso, y cada botón de la aplicación de escritorio:
[docs/quick-guide.es.md](docs/quick-guide.es.md).

## Salidas

```text
<CASE>/runs/rv-report/<RUN-ID>/
  logs/      audit.jsonl  audit.log  hashes.csv (files read)  environment.json  timestamp-<SEQ>.tsr|.json
  reports/   expert-report.json  expert-report.<LANG>.html  expert-report.<LANG>.pdf
             statistics.json|.<LANG>.html|.pdf
             items/<NNNNN>-<NAME>/technical|summary|custody.*
```

## Códigos de salida

| Código | Significado |
| :-: | --- |
| 0 | Dictamen compuesto; cada ejecución usada verificada, ninguna señal media/alta |
| 1 | Error de ejecución (bloqueo, salida, certificado) |
| 2 | Error de uso (opciones, archivo de mandato, no es una carpeta de caso, otro caso) |
| 3 | Una ejecución excluida o una señal media/alta; o el caso no supera la verificación (no se escribe nada) |
| 130 | Cancelado |

## Documentación

| Página | Para |
| --- | --- |
| [docs/quick-guide.es.md](docs/quick-guide.es.md) | Las seis tareas habituales (borrador, elegir las ejecuciones, versión final firmada, verify-log, verify-case, timestamp), cada botón de la GUI, códigos de salida |
| [docs/usage.es.md](docs/usage.es.md) | De una carpeta de caso a un dictamen firmado; leer cada sección; solución de problemas |
| [docs/reports.md](docs/reports.md) | El dictamen por sección y por jurisdicción, señales, esquemas (en inglés) |
| [docs/theory.md](docs/theory.md) | Parte en lenguaje sencillo y parte pericial (verificación, citas, custodia) (en inglés) |
| [docs/admissibility.md](docs/admissibility.md) | Borrador de correspondencia legal (Colombia, Francia/UE, ISO, EE. UU./Reino Unido), brechas, lista de control del perito (en inglés) |
| [docs/contracts.md](docs/contracts.md) | Los formatos que comparten todas las herramientas Rakvor: quién escribe cada archivo, quién lo lee y las reglas para ambos (en inglés) |
| [docs/case-folder.md](docs/case-folder.md) | Qué se lee y se escribe en la carpeta del caso, qué ejecuciones se usan (en inglés) |
| [docs/usage-cli.md](docs/usage-cli.md) | Cada comando y opción (generado desde `--help`, en inglés) |
| [docs/usage-gui.es.md](docs/usage-gui.es.md) | La aplicación de escritorio |
| [docs/architecture.md](docs/architecture.md) | Módulos y una ejecución paso a paso (en inglés) |
| [docs/forensic-audit.md](docs/forensic-audit.md) | Rastro de auditoría, acciones, correspondencia con ISO/IEC 27037 (en inglés) |
| [docs/installation.es.md](docs/installation.es.md) | Instalar y verificar una versión; compilar desde el código fuente |
| [docs/development.md](docs/development.md) · [docs/release-process.md](docs/release-process.md) | Compilar, probar, publicar (en inglés) |
| [docs/adr/](docs/adr/0002-scope.md) | Decisiones: [0001 lenguaje](docs/adr/0001-language.md), [0002 alcance y supuestos](docs/adr/0002-scope.md) |

El README, la guía rápida, la guía de uso, la guía de la aplicación de escritorio y la guía de instalación existen
también en español (`.es.md`) y en francés (`.fr.md`); las páginas en inglés son la referencia.

## Estructura del proyecto

```text
rv-report/
├── src/core/      model.rs (frozen report model), sources.rs (verify runs), assemble.rs, report/expert.rs, run.rs
├── src/cli/       rv-report command line (clap); tests/cli.rs end-to-end on the sample case
├── src/gui/       rv-report-gui (egui); state.rs holds all testable rules
├── templates/     HTML templates + CSS (expert-report.html, statistics, technical, summary, custody)
├── i18n/          wording: en.json, es.json, fr.json
├── schemas/       JSON Schemas (expert-report, statistics, item reports, case, registry, describe)
├── examples/      sample case written by the released Rakvor tools + its synthetic evidence
├── scripts/       docs checks (translations keep the shape of the English pages)
├── tests/         Python verifier, schema and PDF-signature validators, sample-case builder
└── packaging/     Windows installer (Inno Setup)
```

## Contribuir, seguridad, licencia

- Cómo contribuir: [CONTRIBUTING.md](CONTRIBUTING.md) · Cambios: [CHANGELOG.md](CHANGELOG.md)
- Reportar una vulnerabilidad de forma privada: [SECURITY.md](SECURITY.md)
- Licencia: ver [Licencia](#licencia). Avisos de terceros: [NOTICE](NOTICE).

## Licencia

Código disponible, uso no comercial: [PolyForm Noncommercial 1.0.0](LICENSE). Cualquiera puede usar, estudiar,
modificar y compartir RV Report con fines no comerciales. Se exige el crédito en todo uso: "RV Report by Rakvor", y
conservar la línea `Required Notice:` de [LICENSE](LICENSE). El uso comercial (venderla, servicios pagos, uso en el
trabajo remunerado de una empresa con fines de lucro) requiere una licencia escrita de Rakvor: ver
[COMMERCIAL.md](COMMERCIAL.md). Rakvor conserva todos los derechos comerciales como titular de los derechos de autor.
Los textos de licencia de Rakvor ([COMMERCIAL.md](COMMERCIAL.md), [NOTICE](NOTICE), esta sección) son borradores,
pendientes de verificación por un abogado (*to be verified*; Colombia, Francia), y no constituyen asesoría legal. Los
componentes de terceros conservan sus propias licencias: [NOTICE](NOTICE).
