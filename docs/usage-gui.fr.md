> La version de référence est la version anglaise ([usage-gui.md](usage-gui.md)) ; cette traduction la suit.

# Utiliser l'application de bureau (Windows 10/11)

`rv-report-gui.exe` est le même cœur que la CLI avec une fenêtre : choisir un dossier d'affaire, vérifier les réglages,
prévisualiser chaque section, générer le rapport. Ce que fait chaque bouton et ce qu'il écrit, tâche par tâche :
[quick-guide.fr.md](quick-guide.fr.md).

![Fenêtre principale avec l'affaire d'exemple et la section Résultats de l'aperçu](images/gui-main.png)

## Mode d'emploi (aide intégrée)

Le bouton **Mode d'emploi** (barre du haut, à droite) ouvre un panneau au-dessus de la fenêtre : à quoi elle sert, les
étapes dans l'ordre, un tableau de chaque champ et bouton (son libellé tel qu'affiché, ce qu'il signifie, s'il est
obligatoire et, s'il est facultatif, sa valeur par défaut, quoi saisir, ce qui le rend invalide), ce que l'exécution
écrit et où, et le chemin du guide complet dans le dossier d'installation (`docs\quick-guide.fr.md`, dans la langue de
l'interface). **Fermer** ou Échap le ferme. Dans le formulaire, les champs obligatoires se terminent par ` *`, et le
survol d'un champ affiche la même signification. L'ouverture du panneau, l'ouverture du guide et la fermeture du
panneau sont consignées dans le journal d'audit de la prochaine génération (`ui_help_opened`, `ui_help_guide_opened`,
`ui_help_closed`). Le même texte, généré depuis les mêmes données, est dans [quick-guide.fr.md](quick-guide.fr.md)
(« Aide intégrée »).

```mermaid
flowchart LR
    B["Mode d'emploi<br/>(barre du haut)"] --> P["Panneau d'aide"]
    P --> S["à quoi elle sert / étapes"]
    P --> F["tableau des champs<br/>libellé / sens / obligatoire/défaut / saisie / invalide si"]
    P --> O["sorties<br/>runs/rv-report/RUN-ID : journaux + rapports"]
    P --> G["docs\quick-guide*.md<br/>dans le dossier d'installation"]
    D[("i18n/LANG.json<br/>section help")] --> P
    D --> Q["tableaux du guide rapide<br/>(générés, testés)"]
    D --> T["texte au survol et * sur<br/>les champs obligatoires"]
```

Pendant une exécution, la fenêtre ignore les dossiers déposés et affiche un avis. Si le traitement s'arrête de façon inattendue, l'application marque l'exécution comme échouée. Son dossier est incomplet.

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
| 2. Rapport | structure (comme l'affaire / Colombie / France), langue des rapports (EN, ES, FR, les trois), nom et identification de l'expert, fichier de mission (contrôlé aussitôt : UTF-8, ≤ 64 Kio), filtres d'outils, 1–2 algorithmes d'empreinte, **Version finale**. Choisir une autre affaire efface la mission et décoche **Version finale**, avec un avis |
| 3. Confiance | horodatage + URL de la TSA, certificat de signature (.p12/.pfx) et mot de passe (en mémoire seulement) |
| 4. Aperçu par section | **Aperçu** vérifie l'affaire et chaque exécution sans rien écrire ; décomptes (vérifiées, écartées, cités, non examinés) et la liste des sections avec leur texte, depuis le modèle de vue du rapport lui-même |
| Exécution | **Générer le rapport** / Annuler, progression par exécutions, temps écoulé, décomptes du résultat, Ouvrir le rapport, Ouvrir le dossier des journaux, avertissements (exécutions écartées). Fermer la fenêtre pendant une exécution demande aussi son annulation. RV Report vérifie la demande une seule fois, juste après l'assemblage. Si elle est déjà arrivée, il consigne `run_cancelled`. Dans les deux cas, la fenêtre reste ouverte pendant que RV Report écrit les rapports et termine le journal d'audit par `run_finished` (une demande d'horodatage en cours peut prendre jusqu'à 15 secondes, et un fichier sur un stockage qui ne répond pas, davantage). Si l'exécution elle-même échoue ou si le journal de l'affaire ne peut pas être complété, l'erreur s'affiche et il faut refermer la fenêtre. |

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
