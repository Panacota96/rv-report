> La version de référence est la version anglaise ([usage-gui.md](usage-gui.md)) ; cette traduction la suit.

# Utiliser l'application de bureau (Windows 10/11)

`rv-report-gui.exe` est le même cœur que la CLI avec une fenêtre : choisir un dossier d'affaire, vérifier les réglages,
prévisualiser chaque section, générer le rapport. Ce que fait chaque bouton et ce qu'il écrit, tâche par tâche :
[quick-guide.fr.md](quick-guide.fr.md).

![Fenêtre principale avec l'affaire d'exemple et la section Résultats de l'aperçu](images/gui-main.png)

## Déroulement

```mermaid
flowchart LR
    A["1 Case folder<br/>picker, drop, or RV Hub --case-dir"] --> B{"verified?"}
    B -- no --> E["error shown, nothing enabled"]
    B -- yes --> C["2 Report settings<br/>3 Trust"]
    C --> P["4 Preview<br/>read-only, every section"]
    P --> G["Generate report"]
    G --> O["Open report / Open log folder"]
```

## La fenêtre

| Zone | Contrôles |
| --- | --- |
| En-tête | Marque RV, descripteur, version, **Langue de l'interface** (EN/ES/FR, appliquée aussitôt) |
| 1. Dossier de l'affaire | champ de chemin, **Parcourir…** (Windows), glisser-déposer du dossier ; affiche l'identifiant de l'affaire, les éléments enregistrés, la juridiction de l'affaire et le dossier de sortie `<CASE>\runs\rv-report\<RUN-ID>` |
| 2. Rapport | structure (comme l'affaire / Colombie / France), langue des rapports (EN, ES, FR, les trois), nom et identification de l'expert, fichier de mission (contrôlé aussitôt : UTF-8, ≤ 64 Kio), filtres d'outils, 1–2 algorithmes d'empreinte, **Version finale** |
| 3. Confiance | horodatage + URL de la TSA, certificat de signature (.p12/.pfx) et mot de passe (en mémoire seulement) |
| 4. Aperçu par section | **Aperçu** vérifie l'affaire et chaque exécution sans rien écrire ; décomptes (vérifiées, écartées, cités, non examinés) et la liste des sections avec leur texte, depuis le modèle de vue du rapport lui-même |
| Exécution | **Générer le rapport** / Annuler, progression par exécutions, temps écoulé, décomptes du résultat, Ouvrir le rapport, Ouvrir le dossier des journaux, avertissements (exécutions écartées) |

Lancée avec un dossier d'affaire (`--case-dir` de RV Hub, ou un dossier d'affaire déposé sur le .exe), l'application
construit l'aperçu aussitôt.

## Ce que la GUI enregistre

Le journal n'existe pas avant Générer, donc les réglages sont gardés avec leur heure (`at_utc`) et écrits comme
premières entrées après `run_started` / `case_linked` :

`ui_case_dir_changed`, `ui_case_dir_from_launcher`, `ui_launch_argument_ignored`, `ui_jurisdiction_changed`,
`ui_language_changed`, `ui_interface_language_changed`, `ui_examiner_changed`, `ui_mandate_changed` (chemin et
SHA-256, jamais le texte), `ui_tool_filter_changed`, `ui_final_changed`, `ui_hash_selection_changed`,
`ui_timestamp_changed`, `ui_signing_certificate_changed` (chemin seulement), `ui_preview_built` (décomptes),
`ui_start_clicked` (réglages finaux). Le mot de passe n'est jamais enregistré. `environment.json` garde les réglages de
la GUI comme ligne de commande.

## Mêmes résultats que la ligne de commande

La GUI appelle `run::run_assemble` exactement comme `rv-report assemble` ; les tests de `state.rs` lancent le vrai cœur
avec les réglages de la GUI et contrôlent le journal d'audit ([src/gui/src/state.rs](../src/gui/src/state.rs)).
