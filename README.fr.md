> La version de référence est la version anglaise ([README.md](README.md)) ; cette traduction la suit.

<p align="center"><img src="assets/brand/rv-mark.png" width="96" alt="Logo RV de Rakvor"></p>

# RV Report

[English](README.md) · [Español](README.es.md) · **Français**

<!-- forge:description -->
**Assembleur de rapports d'expertise.** Construit un rapport d'expertise unique ou un *dictamen pericial* à partir de tous les outils exécutés sur une affaire, avec la méthode, les limites et la chaîne de garde remplies depuis les journaux d'audit.
<!-- /forge:description -->

[![CI](https://github.com/Panacota96/rv-report/actions/workflows/ci.yml/badge.svg)](https://github.com/Panacota96/rv-report/actions/workflows/ci.yml)
![License](https://img.shields.io/badge/license-PolyForm%20Noncommercial%201.0.0-6B00FF)
![Windows 10/11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)

RV Report lit un dossier d'affaire Rakvor, **vérifie chaque exécution d'outil avant de l'utiliser** (chaîne d'audit,
achèvement, ancrage dans le journal de l'affaire, jetons d'horodatage, nouveau calcul de l'empreinte de chaque sortie
enregistrée) et assemble un rapport unique pour le tribunal : identification, scellés reçus avec leur chaîne de garde,
méthode par outil, résultats par élément cités **mot pour mot** depuis les propres rapports de chaque outil, le dernier
résumé de RV Timeline, limites, ce qui n'a pas été examiné et annexes. Une exécution qui échoue à la vérification est
écartée avec son motif et n'est jamais citée. Le rapport est un **projet soumis à la relecture de l'expert** jusqu'à
`--final` ; il n'écrit jamais de conclusion. Chaque référence juridique qu'il imprime est marquée « to be verified »
(à vérifier).

![Fenêtre principale avec l'affaire d'exemple et son aperçu par section](docs/images/gui-main.png)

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

## Sommaire

- [Ce que vous obtenez](#ce-que-vous-obtenez) · [Installer](#installer) · [Démarrage rapide](#démarrage-rapide) ·
  [Sorties](#sorties) · [Codes de sortie](#codes-de-sortie) · [Documentation](#documentation) ·
  [Organisation du projet](#organisation-du-projet) · [Licence](#licence)

## Ce que vous obtenez

| Partie | Ce qu'elle fait |
| --- | --- |
| `rv-report assemble` | le rapport d'expertise d'un dossier d'affaire (CLI, `--help` complet) |
| `rv-report-gui` | choix du dossier de l'affaire, aperçu par section (lecture seule), génération, ouverture du rapport |
| Structures | Colombie : *dictamen pericial* (Ley 906 de 2004) ; France : rapport d'expertise (CPP art. 156–169), toutes deux à faire vérifier par un avocat (*to be verified*) |
| Langues | rapport en EN, ES, FR (le texte des outils n'est jamais traduit : il est affiché marqué `[EN]` quand il manque) |
| Confiance | journal d'audit chaîné par empreinte, horodatage RFC 3161, PDF signés avec le certificat de l'expert |
| Vérification | `verify-log`, `verify-case`, vérificateur Python indépendant, schéma JSON |

## Installer

Zip portable ou programme d'installation par utilisateur depuis les versions publiées
([docs/installation.fr.md](docs/installation.fr.md)), ou depuis les sources :

```bash
cargo build --release --locked -p rv-report-cli -p rv-report-gui
# binaries: target/release/rv-report and target/release/rv-report-gui
```

## Démarrage rapide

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

Essayez-le sur l'exemple : `sh examples/sample/run.sh target/release/rv-report` (ou `run.ps1` sous Windows).

Les six tâches courantes, pas à pas, et chaque bouton de l'application de bureau :
[docs/quick-guide.fr.md](docs/quick-guide.fr.md).

## Sorties

```text
<CASE>/runs/rv-report/<RUN-ID>/
  logs/      audit.jsonl  audit.log  hashes.csv (files read)  environment.json  timestamp-<SEQ>.tsr|.json
  reports/   expert-report.json  expert-report.<LANG>.html  expert-report.<LANG>.pdf
             statistics.json|.<LANG>.html|.pdf
             items/<NNNNN>-<NAME>/technical|summary|custody.*
```

## Codes de sortie

| Code | Signification |
| :-: | --- |
| 0 | Rapport assemblé ; chaque exécution utilisée vérifiée, aucun signal moyen/haut |
| 1 | Erreur d'exécution (verrou, sortie, certificat) |
| 2 | Erreur d'utilisation (options, fichier de mission, pas un dossier d'affaire, autre affaire) |
| 3 | Une exécution écartée ou un signal moyen/haut ; ou l'affaire échoue à la vérification (rien n'est écrit) |
| 130 | Annulé |

## Documentation

| Page | Pour |
| --- | --- |
| [docs/quick-guide.fr.md](docs/quick-guide.fr.md) | Les six tâches courantes (projet, choix des exécutions, version finale signée, verify-log, verify-case, timestamp), chaque bouton de la GUI, codes de sortie |
| [docs/usage.fr.md](docs/usage.fr.md) | D'un dossier d'affaire à un rapport signé ; lire chaque section ; dépannage |
| [docs/reports.md](docs/reports.md) | Le rapport par section et par juridiction, signaux, schémas (en anglais) |
| [docs/theory.md](docs/theory.md) | Partie en langage simple et partie experte (vérification, citations, chaîne de garde) (en anglais) |
| [docs/admissibility.md](docs/admissibility.md) | Projet de correspondance juridique (Colombie, France/UE, ISO, États-Unis/Royaume-Uni), lacunes, liste de contrôle de l'expert (en anglais) |
| [docs/contracts.md](docs/contracts.md) | Les formats communs à tous les outils Rakvor : qui écrit chaque fichier, qui le lit et les règles pour les deux (en anglais) |
| [docs/case-folder.md](docs/case-folder.md) | Ce qui est lu et écrit dans le dossier de l'affaire, quelles exécutions sont utilisées (en anglais) |
| [docs/usage-cli.md](docs/usage-cli.md) | Chaque commande et option (généré depuis `--help`, en anglais) |
| [docs/usage-gui.fr.md](docs/usage-gui.fr.md) | L'application de bureau |
| [docs/architecture.md](docs/architecture.md) | Modules et une exécution pas à pas (en anglais) |
| [docs/forensic-audit.md](docs/forensic-audit.md) | Piste d'audit, actions, correspondance ISO/IEC 27037 (en anglais) |
| [docs/installation.fr.md](docs/installation.fr.md) | Installer et vérifier une version ; compiler depuis les sources |
| [docs/development.md](docs/development.md) · [docs/release-process.md](docs/release-process.md) | Compiler, tester, publier (en anglais) |
| [docs/adr/](docs/adr/0002-scope.md) | Décisions : [0001 langage](docs/adr/0001-language.md), [0002 périmètre et hypothèses](docs/adr/0002-scope.md) |

Le README, le guide rapide, le guide d'utilisation, le guide de l'application de bureau et le guide d'installation
existent aussi en espagnol (`.es.md`) et en français (`.fr.md`) ; les pages en anglais font référence.

## Organisation du projet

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

## Contribuer, sécurité, licence

- Comment contribuer : [CONTRIBUTING.md](CONTRIBUTING.md) · Modifications : [CHANGELOG.md](CHANGELOG.md)
- Signaler une vulnérabilité en privé : [SECURITY.md](SECURITY.md)
- Licence : voir [Licence](#licence). Mentions des tiers : [NOTICE](NOTICE).

## Licence

Code source disponible, usage non commercial : [PolyForm Noncommercial 1.0.0](LICENSE). Toute personne peut
utiliser, étudier, modifier et partager RV Report à des fins non commerciales. La mention est obligatoire dans tout
usage : « RV Report by Rakvor », en conservant la ligne `Required Notice:` de [LICENSE](LICENSE). L'usage commercial
(le vendre, des services payants, l'usage dans le travail rémunéré d'une entreprise à but lucratif) nécessite une
licence écrite de Rakvor : voir [COMMERCIAL.md](COMMERCIAL.md). Rakvor conserve tous les droits commerciaux en tant
que titulaire du droit d'auteur. Les textes de licence de Rakvor ([COMMERCIAL.md](COMMERCIAL.md), [NOTICE](NOTICE),
cette section) sont des projets, à faire vérifier par un avocat (*to be verified* ; Colombie, France), et ne
constituent pas un avis juridique. Les composants tiers conservent leurs propres licences : [NOTICE](NOTICE).
