> La version de référence est la version anglaise ([quick-guide.md](quick-guide.md)) ; cette traduction la suit.

# Guide rapide

RV Report assemble un rapport d'expertise unique (structuré pour la France) ou un *dictamen pericial* (structuré pour
la Colombie) à partir des exécutions des autres outils Rakvor dans un dossier d'affaire. Il n'ouvre jamais les
scellés : il vérifie d'abord l'affaire et chaque exécution d'outil (chaîne d'audit intacte, exécution terminée et
ancrée dans le journal de l'affaire, jetons d'horodatage, et chaque sortie qu'il lit a toujours l'empreinte notée dans
le journal d'audit de l'exécution), puis il cite **mot pour mot** les constats et les limites de chaque exécution
vérifiée, avec le fichier source et son SHA-256, et remplit l'identification, les scellés, la chaîne de garde, la
méthode, la chronologie, les limites et les annexes. Une exécution qui échoue à la vérification est écartée avec son
motif et n'est jamais citée. Les outils rapportent des **signaux, pas des verdicts** : chaque constat cité dit ce qu'il
montre et ce qu'il ne prouve pas, et un élément sans constat n'est pas prouvé authentique. RV Report n'écrit aucune
conclusion : le rapport est un projet soumis à la relecture de l'expert jusqu'à `--final`, et chaque référence
juridique qu'il contient est marquée « to be verified » (à vérifier). Cette page couvre les six tâches courantes. Le
guide complet est [usage.fr.md](usage.fr.md), et chaque option est dans [usage-cli.md](usage-cli.md).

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

## Deux façons de l'utiliser

| Mode | Programme | Quand l'utiliser |
| --- | --- | --- |
| Application de bureau (GUI) | `rv-report-gui.exe` (menu Démarrer : *RV Report*) | Windows 10/11. Vous choisissez le dossier de l'affaire et les réglages, appuyez sur **Aperçu** pour lire chaque section sans rien écrire, puis sur **Générer le rapport**. |
| Ligne de commande (CLI) | `rv-report.exe` | Scripts, traitements par lots et commandes de vérification (`verify-log`, `verify-case`, `timestamp`). |

Les deux utilisent le même moteur. Avec la même affaire et les mêmes réglages, ils citent les mêmes constats et lèvent
les mêmes signaux.

## Application de bureau : ce que fait chaque bouton

Rien n'est écrit sur le disque avant que vous appuyiez sur **Générer le rapport**. Chaque modification faite avant est
gardée en mémoire, puis écrite dans le journal d'audit de l'exécution sous forme d'entrée `ui_*` au démarrage.

| Bouton ou case | Ce qu'il fait | Ce qu'il écrit |
| --- | --- | --- |
| **Parcourir…** à côté du champ du dossier de l'affaire (section *1. Dossier de l'affaire*, ou glissez le dossier sur la fenêtre) | Choisit le dossier de l'affaire. Il est ouvert et vérifié aussitôt ; la ligne en dessous montre l'identifiant de l'affaire, les éléments enregistrés, la juridiction de l'affaire et le dossier de sortie `<case>\runs\rv-report\<RUN-ID>`. | `ui_case_dir_changed` |
| **Structure** (section *2. Rapport*) | Comme l'affaire (`case.json`), Colombie (*dictamen pericial*) ou France (rapport d'expertise). Les formulaires de chaîne de garde suivent toujours la juridiction de l'affaire. | `ui_jurisdiction_changed` |
| **Langue des rapports** | English, Español, Français, ou les trois. RV Report ne traduit jamais le texte d'un outil. | `ui_language_changed` |
| **Expert** et **Identification de l'expert** (champs texte) | Le nom de l'expert (par défaut : votre utilisateur Windows) et l'identification imprimée dans le rapport (données personnelles). | `ui_examiner_changed` |
| **Parcourir…** à côté de **Mission / demande (fichier texte)** | Choisit la mission : texte UTF-8, 64 Kio au plus, citée mot pour mot. Elle est contrôlée aussitôt. | `ui_mandate_changed` (chemin et SHA-256, jamais le texte) |
| **Seulement ces outils** et **Écarter ces outils** (champs texte) | Noms d'outils séparés par des virgules (`rv-pdfauth, rv-imgauth`). Les autres exécutions sont ignorées et listées dans les annexes. | `ui_tool_filter_changed` |
| Cases des algorithmes (**Algorithmes d'empreinte (1 ou 2)**) | Un ou deux parmi md5, sha1, sha256, sha512, sha3-256, blake3 pour les fichiers que l'exécution lit et écrit (sha256 par défaut). | `ui_hash_selection_changed` |
| **Version finale (validation de l'expert, auditée) ; non coché = projet** | Marque le rapport comme votre version finale. Elle ne signe pas : utilisez le certificat ci-dessous. | `ui_final_changed` ; l'exécution enregistre alors `report_marked_final` |
| **Horodatage de confiance** (case et adresse, section *3. Confiance*) | Activé par défaut. Demande à l'autorité RFC 3161 de cette adresse d'horodater le journal d'audit. Ce jeton n'est qualifié eIDAS qu'avec un prestataire qualifié (voir la tâche 6). | `ui_timestamp_changed` |
| **Parcourir…** à côté de **Certificat de signature (.p12/.pfx)** | Choisit votre certificat. Chaque PDF (le rapport d'expertise compris) est alors signé avec lui. Saisissez le **Mot de passe du certificat** dans le champ en dessous. Le mot de passe reste en mémoire seulement et n'est jamais journalisé. | `ui_signing_certificate_changed` (le chemin seulement) |
| **Aperçu** (section *4. Aperçu par section*) | Vérifie l'affaire et chaque exécution et affiche les décomptes (exécutions vérifiées, écartées, constats cités, éléments non examinés) et chaque section du rapport, en lecture seule. Rien n'est écrit. | `ui_preview_built` (les décomptes), écrit avec l'exécution suivante |
| **Générer le rapport** | Lance l'exécution avec les réglages affichés. | `ui_start_clicked`, puis toute l'exécution (voir [Où vont les sorties](#où-vont-les-sorties)) |
| **Annuler** | Arrête l'exécution ; l'annulation est écrite dans le journal d'audit. | `run_cancelled` |
| **Ouvrir le rapport** | Ouvre le rapport d'expertise (`expert-report.<LANG>.html`) de l'exécution terminée. | Rien |
| **Ouvrir le dossier des journaux** | Ouvre le dossier des journaux de l'exécution. | Rien |

Le sélecteur **Langue de l'interface** (en haut à droite) est enregistré comme `ui_interface_language_changed`. Quand
RV Hub ouvre l'application sur un dossier d'affaire, le journal commence par `ui_case_dir_from_launcher`.

## Aide intégrée

Dans la barre du haut, cliquez sur **Mode d'emploi**. Survolez les commandes du formulaire pour lire leur description. Cliquez sur **Fermer** ou appuyez sur Échap pour fermer le panneau. **Ouvrir le guide** ouvre la copie installée de ce guide si elle est disponible.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV Report

Assemblez un rapport d'expertise à partir d'une affaire Rakvor existante. RV Report vérifie l'affaire et les exécutions admissibles avant de citer leurs constats comme signaux techniques. L'expert relit le rapport et assume ses conclusions.

1. Choisissez le dossier de l'affaire, puis vérifiez Structure, Langue des rapports et les renseignements sur l'expert.
2. Ajoutez éventuellement la mission et les filtres d'outils. Gardez un ou deux algorithmes d'empreinte sélectionnés et vérifiez les options d'horodatage et de signature.
3. Utilisez Aperçu pour examiner les sections, les exclusions et les lacunes. Gardez la version en projet jusqu'à ce qu'elle soit prête pour la validation de l'expert.
4. Cliquez sur Générer le rapport. Utilisez Ouvrir le rapport ou Ouvrir le dossier des journaux lorsque le résultat apparaît. Examinez les avertissements et les nombres de signaux.

| Champ (tel qu'affiché) | Ce qu'il signifie | Obligatoire ? | Quoi saisir | Invalide si |
| --- | --- | --- | --- | --- |
| **Langue de l'interface** | Change la langue de la fenêtre et de son aide. La langue des rapports se règle séparément. | Facultatif (par défaut : English) | English, Español ou Français. | - |
| **1. Dossier de l'affaire** | L'affaire existante à partir de laquelle assembler le rapport. | Obligatoire | Saisissez le chemin et quittez le champ, utilisez le sélecteur de dossiers ou déposez le dossier dans la fenêtre. | L'aperçu et la génération exigent un dossier contenant case.json qui passe la vérification. |
| **Parcourir…** | Ouvre le sélecteur du dossier de l'affaire. | Bouton | Sélectionnez le dossier contenant case.json. | Sous Windows uniquement. |
| **Structure** | Sélectionne la structure du rapport d'expertise. Les fiches de possession suivent la juridiction de l'affaire. | Facultatif (par défaut : Comme l'affaire (case.json)) | Comme l'affaire (case.json), Colombie ou France. | - |
| **Langue des rapports** | Définit les langues des rapports. L'aperçu utilise la première langue de la sélection. | Facultatif (par défaut : English) | English, Español, Français ou EN + ES + FR. | - |
| **Expert** | Identifie l'expert dans le rapport et le journal d'audit. | Facultatif (par défaut : Nom d'utilisateur du système) | Saisissez un nom. Un champ vide reprend le nom d'utilisateur du système. | - |
| **Identification de l'expert** | Ajoute l'identification de l'expert au rapport. | Facultatif (par défaut : Vide) | Saisissez l'identifiant de l'expert. | - |
| **Mission / demande (fichier texte)** | Cite la mission dans le rapport et inscrit son SHA-256 au journal d'audit. Choisir une autre affaire efface ce champ. | Facultatif (par défaut : Vide) | Saisissez le chemin d'un fichier texte UTF-8 ou utilisez le sélecteur de fichiers. | Le fichier doit être lisible, contenir du texte UTF-8 autre que des espaces blancs et respecter la limite de 65536 octets. |
| **Parcourir…** | Ouvre le sélecteur du fichier de mission. | Bouton | Sélectionnez un fichier .txt. | Sous Windows uniquement. |
| **Seulement ces outils** | Limite l'assemblage aux exécutions de ces outils. | Facultatif (par défaut : Tous les outils admissibles à l'assemblage) | Noms séparés par des virgules, par ex. rv-pdfauth, rv-imgauth. | Utilisez rv- suivi d'au moins une lettre ASCII minuscule, un chiffre ou un trait d'union. |
| **Écarter ces outils** | Écarte ces outils même s'ils figurent dans Seulement ces outils. | Facultatif (par défaut : Vide) | Noms séparés par des virgules, par ex. rv-pdfauth, rv-imgauth. | Utilisez rv- suivi d'au moins une lettre ASCII minuscule, un chiffre ou un trait d'union. |
| **Algorithmes d'empreinte (1 ou 2)** | Algorithmes pour le registre des empreintes et les empreintes des fichiers générés. | Obligatoire | Sélectionnez un ou deux algorithmes. | Au moins un doit rester sélectionné. Un troisième choix est désactivé. |
| **md5** | Inclut md5 dans la sélection des empreintes. | Facultatif (par défaut : Désactivé) | Cochez ou décochez la case. | La seule case cochée et tout troisième choix sont bloqués. |
| **sha1** | Inclut sha1 dans la sélection des empreintes. | Facultatif (par défaut : Désactivé) | Cochez ou décochez la case. | La seule case cochée et tout troisième choix sont bloqués. |
| **sha256** | Inclut sha256 dans la sélection des empreintes. | Facultatif (par défaut : Activé) | Cochez ou décochez la case. | La seule case cochée et tout troisième choix sont bloqués. |
| **sha512** | Inclut sha512 dans la sélection des empreintes. | Facultatif (par défaut : Désactivé) | Cochez ou décochez la case. | La seule case cochée et tout troisième choix sont bloqués. |
| **sha3-256** | Inclut sha3-256 dans la sélection des empreintes. | Facultatif (par défaut : Désactivé) | Cochez ou décochez la case. | La seule case cochée et tout troisième choix sont bloqués. |
| **blake3** | Inclut blake3 dans la sélection des empreintes. | Facultatif (par défaut : Désactivé) | Cochez ou décochez la case. | La seule case cochée et tout troisième choix sont bloqués. |
| **Version finale (validation de l'expert, auditée) ; non coché = projet** | Enregistre la validation de l'expert et marque le rapport comme final. La signature PDF utilise le certificat configuré. Choisir une autre affaire décoche cette case. | Facultatif (par défaut : Non coché (projet)) | Cochez après avoir relu le projet. | - |
| **Horodatage de confiance** | Envoie l'empreinte de la tête de la chaîne d'audit de l'exécution à l'autorité configurée pour obtenir un horodatage RFC 3161. | Facultatif (par défaut : Activé) | Cochez pour demander un horodatage à l'URL configurée. | Si la demande échoue, elle reste en attente et la génération continue. |
| **URL de l'autorité d'horodatage** | L'adresse pour la demande d'horodatage. | Facultatif (par défaut : http://timestamp.digicert.com) | Saisissez l'URL HTTP ou HTTPS de l'autorité d'horodatage. | Indisponible si Horodatage de confiance est désactivé. Une URL vide ou invalide fait échouer la demande, qui reste en attente. |
| **Certificat de signature (.p12/.pfx)** | Signe les PDF générés avec le certificat et la clé privée sélectionnés. Le fichier doit contenir une clé privée RSA. | Facultatif (par défaut : Vide) | Saisissez le chemin d'un fichier PKCS#12 (.p12/.pfx) ou utilisez le sélecteur de fichiers. | Un fichier introuvable est refusé avant l'aperçu ou la génération. La génération échoue si le certificat ou la clé privée ne peut pas être chargé. |
| **Parcourir…** | Ouvre le sélecteur du certificat de signature. | Bouton | Sélectionnez un fichier .p12 ou .pfx. | Sous Windows uniquement. |
| **Mot de passe du certificat** | Déverrouille le certificat de signature. Le mot de passe reste en mémoire et est omis des journaux. | Facultatif (par défaut : Vide) | Saisissez le mot de passe PKCS#12. Laissez le champ vide si le mot de passe est vide. | L'exécution échoue si le mot de passe ne permet pas de déverrouiller le fichier sélectionné. |
| **Aperçu** | Vérifie et assemble un aperçu à partir des exécutions admissibles sans écrire de fichiers ni ajouter d'entrées au journal de l'affaire. | Bouton | Cliquez. | Disponible hors exécution avec une affaire vérifiée. Un clic déclenche une nouvelle vérification des réglages. |
| **Sections de l'aperçu** | Affiche une section selon la structure du rapport de l'aperçu et dans la première langue de rapport sélectionnée. | Facultatif (par défaut : Première section) | Sélectionnez un titre de section dans la liste. | Disponible après un aperçu réussi. |
| **Générer le rapport** | Lance une nouvelle génération de rapport dans le dossier de l'affaire. | Bouton | Cliquez. | Disponible hors exécution avec une affaire vérifiée. Un clic déclenche une nouvelle vérification des réglages. |
| **Annuler** | Demande l'annulation. L'exécution vérifie la demande une fois après l'assemblage et écrit les fichiers de sortie même si l'annulation est enregistrée. | Bouton | Cliquez. | Disponible pendant l'exécution. Une demande après la vérification peut arriver trop tard. |
| **Ouvrir le rapport** | Ouvre le rapport d'expertise HTML dans la langue des rapports (anglais pour EN + ES + FR). | Bouton | Cliquez. | Disponible lorsqu'une exécution terminée ou annulée a produit un résultat. |
| **Ouvrir le dossier des journaux** | Ouvre le dossier des journaux de l'exécution. | Bouton | Cliquez. | Disponible lorsqu'une exécution terminée ou annulée a produit un résultat. |
| **Avertissements** | Développe ou replie les avertissements et leur nombre. | Bouton | Cliquez sur l'en-tête. Il est initialement développé. | Visible en présence d'avertissements. |

Ce qu'il écrit et affiche:

- L'aperçu affiche les sections et les nombres sans écrire de fichiers. Son événement d'audit est inclus lors de la prochaine génération de rapport.
- Dans le dossier de l'affaire, runs/rv-report/RUN-ID/logs/ contient audit.jsonl, audit.log, hashes.csv pour les fichiers lus et environment.json. Un horodatage réussi ajoute timestamp-SEQ.tsr et timestamp-SEQ.json. La génération ajoute aussi des événements à case-log.jsonl.
- Dans la même exécution, reports/ contient expert-report.json, statistics.json et les fichiers expert-report.LANG et statistics.LANG en HTML et PDF pour chaque langue sélectionnée. Pour chaque élément enregistré, reports/items/ contient technical.json, summary.json et les fichiers techniques et de synthèse en HTML et PDF par langue.
- La fenêtre affiche l'état de l'exécution et les nombres de signaux. Examinez les avertissements sur les exécutions écartées et les demandes d'horodatage.
- La vérification réussie de la chaîne d'audit n'a trouvé aucune entrée modifiée, supprimée ou réordonnée. Un ancrage externe est nécessaire pour détecter une troncature ou une réécriture complète.

Les éléments de preuve ne sont jamais modifiés : les outils Rakvor les lisent seulement. Chaque résultat est un signal, pas un verdict : il dit ce qui a été observé, pas ce que cela prouve.
<!-- help:end -->

## Tâche 1 : Assembler le projet de rapport d'une affaire

1. Vérifiez une fois le binaire sur ce PC : `rv-report self-test` doit afficher `PASS` pour chaque algorithme (code de
   sortie 0).
2. Assurez-vous que l'affaire est complète : rv-hashinv a enregistré les scellés, chaque outil d'analyse a terminé son
   exécution dans le dossier de l'affaire dans la langue du rapport (`--lang fr` pour un dépôt en France, `es` pour la
   Colombie), et RV Timeline a construit la chronologie. Une exécution non terminée est écartée.
3. Assemblez le projet. Retirez `--no-timestamp` quand le PC peut joindre la TSA : l'exécution obtient alors aussi
   l'horodatage (`timestamp: ok …`).

   ```powershell
   rv-report assemble --case-dir case --lang es --actor "Ana Ruiz" --examiner-id "TP 12345" `
       --mandate case\mandato.txt --no-timestamp
   ```

4. Lisez le résumé. Sur une copie de l'affaire d'exemple (`examples\sample\case`, écrite par les outils Rakvor publiés
   sur des scellés synthétiques) dans `case`, avec une mission d'une ligne dans `case\mandato.txt`, hors ligne
   (`--no-timestamp`), la commande ci-dessus affiche :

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

5. Ouvrez le fichier `report:` et lisez-le section par section : identification, mission, scellés et chaîne de garde,
   méthode par outil, résultats par élément, chronologie, limites, ce qui n'a pas été examiné, annexes.

**Ce qu'elle écrit :** seulement dans le dossier de l'affaire : `runs/rv-report/<RUN-ID>/logs/` (journal d'audit,
`hashes.csv` de chaque fichier dont le contenu est entré dans le rapport, `environment.json`),
`runs/rv-report/<RUN-ID>/reports/` (`expert-report.json`, `expert-report.<LANG>.html` et `.pdf`, le rapport
statistique et, par élément, une revue technique, un résumé et un formulaire de chaîne de garde), et les entrées
`run_started` et `run_finished` de l'exécution dans `case-log.jsonl`. Les scellés et les exécutions des autres outils
sont seulement lus.

**Comment lire le résultat :** `DONE` avec le code de sortie 0 signifie que chaque exécution utilisée a été vérifiée et
qu'aucun signal de gravité moyenne ou haute n'a été levé. `skipped 1` est l'assemblage lui-même. Sur l'exemple, `low 1`
est `ITEM_NOT_EXAMINED` (E0003, un fichier texte qu'aucun outil d'analyse n'a examiné) et `info 3` sont
`TRANSLATION_UNAVAILABLE` : trois exécutions n'ont écrit qu'en anglais, donc leur texte apparaît marqué `[EN]` dans le
rapport en espagnol. `DONE (to review: …)` avec le code de sortie 3 est un résultat normal, pas une erreur : une
exécution a été écartée (une ligne `excluded:` donne son motif) ou un signal demande une revue ;
[usage.fr.md](usage.fr.md#4-interpréter-chaque-constat) dit quoi vérifier d'abord. Le code de sortie 3 avant toute
écriture signifie que le dossier de l'affaire a échoué à la vérification. Le code de sortie 2 signifie une erreur
d'utilisation : un dossier qui n'est pas un dossier d'affaire, un fichier de mission qui n'est pas en UTF-8 ou dépasse
64 Kio, `--case` d'une autre affaire.

Options d'assemble :

| Option | Ce qu'elle règle |
| --- | --- |
| `--case-dir` | Le dossier de l'affaire (celui qui contient `case.json`). Obligatoire. |
| `--jurisdiction` (`-j`) | La structure du rapport : co (*dictamen pericial*) ou fr (rapport d'expertise). Par défaut : celle de l'affaire ; les formulaires de chaîne de garde suivent toujours l'affaire. |
| `--lang` (`-l`) | Langue(s) des rapports : en, es, fr (séparées par des virgules) ou all. |
| `--actor` (`-a`) | Nom de l'expert dans le journal d'audit et le rapport (alias `--examiner`). |
| `--examiner-id` | L'identification de l'expert telle qu'elle doit figurer dans le rapport. |
| `--mandate` | Fichier texte UTF-8 avec l'objet de l'expertise, cité mot pour mot ; son SHA-256 est audité (alias `--request`). |
| `--case` (`-c`) | L'identifiant de l'affaire : s'il est donné, il doit correspondre à `case.json`. |
| `--hash` (`-H`) | Un ou deux parmi md5, sha1, sha256, sha512, sha3-256, blake3 (sha256 par défaut). |
| `--progress` (`-p`) | bar, jsonl (un événement JSON par ligne) ou none. |
| `--out` (`-o`) | Acceptée et ignorée : toutes les sorties vont dans le dossier de l'affaire. |
| `--tsa-url` | Autorité RFC 3161 (par défaut `http://timestamp.digicert.com`). |
| `--no-timestamp` | Pas de demande d'horodatage (laboratoires hors ligne). |
| `--include-tool`, `--exclude-tool` | Choisissent les exécutions citées (tâche 2). |
| `--final`, `--sign-cert`, `--sign-pass-env` | La version finale et signée (tâche 3). |

## Tâche 2 : Choisir les exécutions citées

1. Choisissez les outils : `--include-tool` garde seulement les exécutions de ces outils, `--exclude-tool` écarte les
   exécutions de ces outils (séparés par des virgules ou répétés, par exemple `--include-tool rv-pdfauth,rv-imgauth`).
2. Assemblez avec ce choix, par exemple sans la chronologie et avec deux algorithmes d'empreinte :

   ```powershell
   rv-report assemble --case-dir case --exclude-tool rv-timeline --hash sha256,md5 --no-timestamp
   ```

3. Lisez le résumé (après la tâche 1 sur la même copie) : les exécutions laissées de côté sont comptées comme
   ignorées, jamais écartées en silence :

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

**Ce qu'elle écrit :** une nouvelle exécution dans `runs/rv-report/<RUN-ID>/`, comme dans la tâche 1. Les exécutions
ignorées sont listées dans les annexes du rapport et dans le journal d'audit.

**Comment lire le résultat :** `skipped 3` est l'exécution de la chronologie, l'exécution précédente du rapport et
l'assemblage lui-même. Ici `info 1` est `TIMELINE_ABSENT` : le rapport n'a pas de section de chronologie. Un rapport qui
écarte l'exécution d'un outil ne dit rien des scellés que cet outil a examinés ; pour un rapport destiné au tribunal,
citez toutes les exécutions de l'affaire et notez pourquoi une exécution est écartée. Le code de sortie 2 signifie un
nom qui n'est pas un nom d'outil Rakvor (`rv-…`).

## Tâche 3 : Établir la version finale et la signer

1. Relisez le projet (tâche 1, ou l'**Aperçu** de la GUI), vérifiez dans les annexes les exécutions écartées, relancez
   un outil quand sa langue manque, et rédigez votre avis et votre déclaration dans votre propre document.
2. Mettez le mot de passe du certificat dans la variable d'environnement `RV_SIGN_PASSWORD` (ou celle que nomme
   `--sign-pass-env`). Sans elle, le terminal demande le mot de passe ; rien n'est affiché et il n'est jamais
   journalisé.
3. Assemblez la version finale, signée avec votre certificat (`.p12`/`.pfx`, RSA). C'est un nouvel assemblage de
   l'affaire, pas une modification du projet : il n'utilise que les options de sa propre commande, donc répétez
   les options du projet. La commande ci-dessous reprend `--lang`, `--actor`, `--examiner-id` et `--mandate` de la
   tâche 1 (ajoutez `--jurisdiction` si votre projet l'avait) :

   ```powershell
   rv-report assemble --case-dir case --lang es --actor "Ana Ruiz" --examiner-id "TP 12345" `
       --mandate case\mandato.txt --final --sign-cert perito.p12 --no-timestamp
   ```

4. Lisez le résumé. Avec un certificat de test synthétique (après les tâches 1 et 2 sur la même copie) :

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

**Ce qu'elle écrit :** une nouvelle exécution, comme dans la tâche 1, dont le rapport porte `(final)` ; le journal
d'audit enregistre `report_marked_final` et `signing_certificate_loaded` (le sujet et le SHA-256 du certificat, jamais
le mot de passe), et chaque PDF est signé. Les projets précédents restent dans l'affaire.

**Comment lire le résultat :** `--final` change seulement le bandeau et est audité ; la signature vient de votre
certificat, et sa valeur juridique dépend de ce certificat ([admissibility.md](admissibility.md)). Contrôlez un PDF
signé dans Adobe Acrobat/Reader (panneau Signatures). Le code de sortie 1 signifie que le certificat ne peut pas être
lu ou que le mot de passe est faux : l'exécution s'arrête (`run_failed`) avant de vérifier ou de citer la moindre
exécution, et aucun rapport n'est écrit.

## Tâche 4 : Vérifier le journal d'audit d'une exécution

1. Indiquez à `verify-log` le dossier des journaux de l'exécution (ou le `audit.jsonl` qu'il contient) :

   ```powershell
   rv-report verify-log case\runs\rv-report\20261130T224359Z-e2a088\logs
   ```

2. Lisez la sortie :

   ```text
   OK  28 entries, chain intact: case\runs\rv-report\20261130T224359Z-e2a088\logs\audit.jsonl
       truncation: the final entry #28 is anchored by the case log (run_finished)
       outputs: 52 verified of 52 recorded (sha256)
   ```

3. Si l'exécution a un horodatage, ajoutez `--tsa-ca <TSA roots.pem>` pour contrôler aussi la chaîne de certificats de
   la TSA par rapport aux certificats racine de la TSA elle-même.

**Ce qu'elle écrit :** rien. Elle lit seulement.

**Comment lire le résultat :** `OK` (code de sortie 0) signifie qu'aucune entrée n'a été modifiée, supprimée ou
réordonnée, que le journal atteint toujours l'entrée que le journal de l'affaire a enregistrée (la ligne
`truncation` dit quelles entrées sont ancrées ; celles d'après, comme un `timestamp_obtained` ajouté plus tard, ne
peuvent pas être prouvées complètes), que chaque jeton d'horodatage correspond, et que le rapport d'expertise, chaque rapport d'élément,
`hashes.csv` et `environment.json` ont toujours les empreintes notées dans le journal. `BROKEN` (code de sortie 3)
liste un problème par ligne. Le code de sortie 1 signifie que le journal ou le fichier `--tsa-ca` ne peut pas être lu.
La révocation du certificat de la TSA n'est jamais contrôlée.

## Tâche 5 : Vérifier toute l'affaire

1. Lancez `verify-case` sur le dossier de l'affaire ; ajoutez `--rehash` quand les scellés enregistrés sont
   accessibles (il relit chaque élément) :

   ```powershell
   rv-report verify-case case
   ```

2. Lisez la sortie (après les tâches 1 à 3 : les quatre exécutions d'outils de l'exemple et les trois exécutions du
   rapport) :

   ```text
   OK  case RV-REPORT-SAMPLE: 16 case-log entries, 4 registered items, 7 runs verified: case
       outputs: 321 verified of 321 recorded by the runs' audit logs
       final case-log entry: #16 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**Ce qu'elle écrit :** rien. Elle lit seulement.

**Comment lire le résultat :** `OK` (code de sortie 0) signifie que le journal de l'affaire, le registre, le journal
d'audit de chaque exécution (de tous les outils Rakvor) et chaque sortie enregistrée sont intacts. Les avertissements
sont affichés mais ne font pas échouer le contrôle : sur l'exemple, `--rehash` affiche
`re-hashed 0 of 4 registered items` et un avertissement `not reachable from this workstation` par élément, car les
scellés ont été enregistrés sur un autre lecteur. Un dossier d'exécution que le journal de l'affaire n'annonce pas, ou une exécution terminée
dont la fin y manque, est aussi un problème. Les éléments enregistrés sur un chemin réseau sont nommés, pas ouverts,
sauf si vous ajoutez `--allow-network-paths` : ce chemin a été écrit par la personne qui a créé l'affaire. Ajoutez
`--tsa-ca <fichier de CA>` pour vérifier aussi qui a émis les horodatages ; sans lui, c'est un avertissement. `BROKEN` (code de sortie 3) liste chaque contrôle échoué. Le code de
sortie 1 signifie que le dossier n'est pas un dossier d'affaire (pas de `case.json`).

## Tâche 6 : Ajouter l'horodatage après un travail hors ligne

1. Hors ligne, assemblez comme d'habitude, ou avec `--no-timestamp` (ou `RV_NO_TIMESTAMP=1`) pour qu'aucune demande ne
   soit envoyée. Sans `--no-timestamp`, le résumé affiche `timestamp: pending`.

   ```powershell
   rv-report assemble --case-dir case --no-timestamp
   ```

2. Une fois le réseau revenu, horodatez le dossier des journaux de l'exécution :

   ```powershell
   rv-report timestamp case\runs\rv-report\20261130T224417Z-66609f\logs
   ```

3. Lisez le résultat : `OK  timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30`.
   Utilisez `--tsa-url` pour choisir une autre autorité, et `--actor` pour nommer l'expert dans la nouvelle entrée
   d'audit.
4. Lancez la tâche 4 sur le même dossier. Elle affiche maintenant la ligne d'horodatage et `TSA signature valid` :

   ```text
   OK  31 entries, chain intact: case\runs\rv-report\20261130T224417Z-66609f\logs\audit.jsonl
       timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation: entries up to #30 are anchored by the case log (run_finished); 1 entry after it (timestamp_obtained) cannot be proven complete
       outputs: 52 verified of 53 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00030.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**Ce qu'elle écrit :** `timestamp-<SEQ>.tsr` (le jeton RFC 3161) et `timestamp-<SEQ>.json` dans le dossier des
journaux, et l'entrée `timestamp_obtained` dans `audit.jsonl`.

**Comment lire le résultat :** le code de sortie 0 signifie que l'horodatage a été obtenu et journalisé. Le code de
sortie 1 signifie que l'autorité n'a pas pu être jointe ; rien n'a changé, réessayez plus tard. Le code de sortie 3
signifie que le journal manque ou est cassé ; aucun horodatage n'est ajouté à un journal dont la chaîne est rompue. L'horodatage prouve
quand le journal existait, pas que le contenu du rapport est vrai. Il n'est qualifié au sens d'eIDAS que si l'adresse
de la TSA est celle d'un prestataire de services de confiance qualifié (QTSP) inscrit sur une liste de confiance de
l'UE ; l'adresse par défaut (DigiCert) n'en est pas un (*to be verified* : à vérifier avec un avocat pour chaque
dépôt).

## Autres commandes

| Commande | Ce qu'elle fait |
| --- | --- |
| `rv-report self-test` | Contrôle chaque algorithme d'empreinte avec des valeurs de test publiées. |
| `rv-report update-check` | Vous dit si une version plus récente est publiée. Elle prévient seulement : rien n'est téléchargé. `RV_NO_UPDATE_CHECK=1` la désactive. |
| `rv-report describe --json` | Affiche la description de l'outil pour RV Hub. Elle ne lit ni n'écrit rien. |

## Codes de sortie

| Code | Signification | Renvoyé par |
| --- | --- | --- |
| 0 | `assemble` : chaque exécution utilisée vérifiée et aucun signal de gravité moyenne ou haute ; commandes de vérification : tout ce qui est contrôlé est intact. | toutes les commandes |
| 1 | Erreur d'exécution : journal de l'affaire verrouillé par un autre outil, sortie impossible à écrire, certificat de signature illisible ou mot de passe faux, TSA injoignable (`timestamp` seulement ; `assemble` affiche `timestamp: pending` et continue), pas un dossier d'affaire (`verify-case`), un autotest échoué, ou une vérification de version impossible. | `assemble`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Erreur d'utilisation : option inconnue, plus de deux algorithmes, langue non prise en charge, un nom qui n'est pas un outil Rakvor, fichier de mission absent, pas en UTF-8 ou de plus de 64 Kio, un dossier qui n'est pas un dossier d'affaire, `--case` d'une autre affaire. | toutes les commandes (option inconnue) ; `assemble` |
| 3 | `assemble` : au moins une exécution écartée ou un signal de gravité moyenne ou haute, ou le dossier de l'affaire échoue à la vérification (rien n'est écrit) ; un journal cassé, un contrôle d'affaire échoué, ou (pour `update-check`) une version plus récente. | `assemble`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Annulé avec Ctrl+C : l'annulation est dans le journal d'audit. | `assemble` |

## Où vont les sorties

```mermaid
flowchart TB
    CASE["--case-dir CASE"] --> RUN["runs/rv-report/&lt;RUN-ID&gt;/"]
    RUN --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    RUN --> R["reports/<br/>expert-report.json/.LANG.html/.LANG.pdf<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-name/<br/>technical · summary · custody"]
    CASE --> CJ["case-log.jsonl<br/>run_started · run_finished"]
    CASE -. "read only" .-> O["runs/&lt;other tools&gt;/ · evidence/"]
```

Toutes les sorties vont dans le dossier de l'affaire, sous `<CASE>/runs/rv-report/<RUN-ID>/` ; `--out` est acceptée
et ignorée. Chaque assemblage est un nouveau dossier d'exécution. Gardez tout le dossier de l'affaire : le dossier des
journaux de l'exécution est la preuve de ce qui a été lu et cité.
