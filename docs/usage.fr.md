> La version de référence est la version anglaise ([usage.md](usage.md)) ; cette traduction la suit.

# Guide d'utilisation : d'un dossier d'affaire à un rapport d'expertise signé

C'est le guide complet pour un expert. Il parcourt une affaire, explique chaque sortie, dit comment lire chaque constat
et comment prouver ensuite que rien n'a changé. Les listes d'options ne sont pas répétées ici :

- les six tâches courantes en bref, chaque bouton de la GUI et les codes de sortie : [quick-guide.fr.md](quick-guide.fr.md) ;
- chaque commande, option, valeur par défaut, exemple et code de sortie : [usage-cli.md](usage-cli.md) (généré depuis `--help`) ;
- l'application de bureau, fenêtre par fenêtre : [usage-gui.fr.md](usage-gui.fr.md) ;
- le contrat du dossier d'affaire : [case-folder.md](case-folder.md) ;
- pourquoi chaque contrôle fonctionne : [theory.md](theory.md) ; valeur juridique : [admissibility.md](admissibility.md) ;
- installer et vérifier l'outil : [installation.fr.md](installation.fr.md).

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

## 1. Avant de commencer

| Contrôle | Pourquoi | Comment |
| --- | --- | --- |
| Travailler sur une **copie vérifiée** (image forensique, export avec bloqueur d'écriture), jamais sur le support original | L'outil est en lecture seule par logiciel, ce n'est pas un bloqueur d'écriture | Outil d'image + bloqueur d'écriture ; notez le modèle et le numéro de série |
| L'outil installé est la version publiée authentique | Question du tribunal : « comment savez-vous ce que vous avez exécuté ? » | [installation.fr.md](installation.fr.md) étapes 2–4 et 6 |
| Politique d'empreinte | MD5/SHA-1 seuls ne résistent pas aux collisions | Incluez toujours `sha256` (ou `sha512`) : `--hash sha256,md5` quand un ancien relevé utilise MD5 |
| Horloge | Les heures d'audit viennent de l'horloge du poste | Vérifiez la synchronisation de l'heure Windows avant l'exécution |
| Juridiction | Choisit la structure du rapport (Colombie ou France) | `--jurisdiction co` ou `fr` ; par défaut : la juridiction de l'affaire (`case.json`), qui fixe toujours les formulaires de chaîne de garde |
| Horodatage | TSA en ligne par défaut | `--no-timestamp` hors ligne, puis `rv-report timestamp` plus tard ; `--tsa-url` pour une TSA qualifiée / ECD |
| Certificat de l'expert | Signe chaque rapport PDF | `--sign-cert examiner.p12` ([signature](#7-signer-les-rapports-avec-le-certificat-de-lexpert)) |
| Une affaire, un dossier | Chaque outil de l'affaire se lie au même registre et au même journal de l'affaire | Créez le dossier de l'affaire sur le volume de l'affaire, par ex. `D:\cases\CASE-2026-014` |

## 2. Déroulé d'une affaire

L'affaire d'exemple : `CASE-2026-014`, juridiction colombienne, experte Ana Ruiz, un export du client sur `E:\export`
(l'affaire d'exemple le reproduit avec des fichiers synthétiques). Les sorties ci-dessous viennent d'exécutions réelles ;
les chemins sont raccourcis.

<!-- forge:domain -->
### 2.1 Les exécutions des outils (enregistrement, analyses, chronologie)

RV Report cite ce que les autres outils ont enregistré, donc l'affaire est d'abord construite avec eux, tous sur le même
`--case-dir` (leurs propres guides d'utilisation donnent les détails) :

```powershell
rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co -i E:\export -r --lang es
rv-pdfauth analyze --case-dir D:\cases\CASE-2026-014 -i E:\export\pdf --lang es
rv-imgauth analyze --case-dir D:\cases\CASE-2026-014 -i E:\export\images --lang es
rv-timeline build --case-dir D:\cases\CASE-2026-014 --lang es
```

Lancez chaque outil dans la langue du rapport (`--lang es` pour un dépôt en Colombie, `fr` pour un dépôt en France) :
RV Report cite le texte propre à chaque outil et ne le traduit jamais.

### 2.2 Assembler le projet

```powershell
rv-report assemble --case-dir D:\cases\CASE-2026-014 --lang es --actor "Ana Ruiz" `
    --examiner-id "TP 12345" --mandate D:\cases\CASE-2026-014\mandato.txt
```

Sortie sur l'affaire d'exemple (`examples/sample/case`, `--lang es`, sans mission ; chemins raccourcis) :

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

Dans l'ordre : le journal de l'affaire, `case.json` et le registre ont été vérifiés, et `run_started` a été ajouté ;
chaque exécution de l'affaire a été vérifiée (4) ou ignorée (1 : l'assemblage lui-même, `self`) ; les constats (14) et
les limites de chaque exécution vérifiée ont été cités mot pour mot ; la dernière exécution de RV Timeline a été
résumée ; E0003 (`notes/acta.txt`) a été listé comme non examiné (`ITEM_NOT_EXAMINED`, low) ; trois exécutions n'ont
écrit qu'en anglais, donc leur texte apparaît marqué `[EN]` dans le rapport en espagnol (`TRANSLATION_UNAVAILABLE`,
info). Code de sortie 0.

### 2.3 Relire, puis la version finale

Lisez le projet section par section (l'aperçu de la GUI montre le même texte). Vérifiez dans l'annexe les exécutions
écartées, relancez les outils quand une langue manque, rédigez l'avis et la déclaration dans votre propre document ou
sur le projet imprimé, puis assemblez de nouveau. C'est un nouvel assemblage, pas une modification du projet :
il n'utilise que les options de sa propre commande, donc répétez les options du projet (ici celles de 2.2) :

```powershell
rv-report assemble --case-dir D:\cases\CASE-2026-014 --lang es --actor "Ana Ruiz" `
    --examiner-id "TP 12345" --mandate D:\cases\CASE-2026-014\mandato.txt `
    --final --sign-cert C:\certs\ana-ruiz.p12
```

`--final` change seulement le bandeau et est enregistré (`report_marked_final`) ; la signature vient de votre
certificat. Chaque assemblage est un nouveau dossier d'exécution ; les projets précédents restent dans l'affaire.
<!-- /forge:domain -->

### 2.4 Vérifier toute l'affaire

```powershell
rv-report verify-case D:\cases\CASE-2026-014
```

Sortie sur l'affaire d'exemple après l'assemblage de 2.2 (quatre exécutions d'outils et une exécution du rapport ;
`case` est la copie) :

```text
OK  case RV-REPORT-SAMPLE: 12 case-log entries, 4 registered items, 5 runs verified: case
    outputs: 217 verified of 217 recorded by the runs' audit logs
    final case-log entry: #12 9f2c…
    note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
```

Chaque outil Rakvor a `verify-case` et ils concordent (une affaire écrite par la version Rust se vérifie avec la version
Python et inversement). Il contrôle la chaîne du journal de l'affaire, `case.json`, l'empreinte du registre, la chaîne
d'audit et les jetons d'horodatage de chaque exécution, et les liens croisés entre le journal de l'affaire et chaque
exécution ([theory.md B7](theory.md#b7-the-case-folder)). Sortie 0 = intact (les avertissements, comme une exécution
encore en cours, sont affichés), 3 = cassé, 1 = pas un dossier d'affaire. Par défaut il ne recalcule pas l'empreinte
des scellés ; ajoutez `--rehash` pour relire chaque élément enregistré encore accessible à son chemin enregistré et
comparer ses empreintes avec le registre (un chemin enregistré plusieurs fois est comparé avec son dernier
enregistrement) :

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

Les scellés de l'exemple ont été enregistrés sur le lecteur `R:`, donc sur un autre poste chaque élément est un
avertissement ; avec les scellés accessibles, la ligne indique `re-hashed N of N registered items: N match the
registry`. Un fichier qui diffère est listé comme `E0002 <path>: sha256 differs from the registry (registered …, now …)`
et le code de sortie est 3 ; un fichier inaccessible depuis ce poste est un avertissement, pas un échec.

Un chemin sur un partage réseau a été écrit par la personne qui a créé l'affaire : aucun outil ne l'ouvre de lui-même.
`verify-case` le nomme et ne l'ouvre qu'avec `--allow-network-paths`. Une exécution qui prend ses éléments dans le
registre s'arrête et indique lequel est concerné : ajoutez ce fichier, ou son dossier, aux entrées.

### 2.5 La même chose depuis l'application de bureau

Lancez **RV Report**, choisissez le dossier de l'affaire dans *1. Dossier de l'affaire* (**Parcourir…**, ou déposez le
dossier sur la fenêtre ; il est vérifié aussitôt), réglez la structure, la langue des rapports, l'expert, la mission,
les filtres d'outils, les algorithmes d'empreinte et la **Version finale** dans *2. Rapport*, l'horodatage et le
certificat dans *3. Confiance*, appuyez sur **Aperçu** dans *4. Aperçu par section* pour lire chaque section sans rien
écrire, puis sur **Générer le rapport**. Le dossier de sortie découle du dossier de l'affaire
(`<CASE>\runs\rv-report\<RUN-ID>`) ; **Ouvrir le rapport** et **Ouvrir le dossier des journaux** ouvrent le résultat.
Chaque réglage modifié avant le démarrage est écrit dans le journal d'audit de l'exécution (actions `ui_*`). Le moteur,
les sorties et les constats sont ceux de la CLI. Détails : [usage-gui.fr.md](usage-gui.fr.md).

### Démarrer depuis RV Hub : `--case-dir` et `describe --json`

RV Hub (le lanceur Rakvor) trouve les outils installés, les ouvre sur un dossier d'affaire et suggère celui qui convient
à un fichier. Il s'appuie sur deux points d'entrée de RV Report :

- **`rv-report-gui.exe --case-dir <CASE> [FILES...]`** lance l'application de bureau avec le dossier de l'affaire déjà
  rempli (`--case-dir=<CASE>` fonctionne aussi) ; une affaire vérifiée s'ouvre sur son aperçu par section. Sans
  `--case-dir`, un dossier d'affaire passé en argument (ou déposé sur l'icône) est ouvert de la même façon ; les autres
  arguments sont ignorés. Le préréglage est écrit dans le journal d'audit de l'exécution comme
  `ui_case_dir_from_launcher` (chemin et `at_utc`) suivi de `ui_case_dir_changed`. `--case-dir` sans dossier est
  ignoré : la fenêtre le dit et le journal d'audit enregistre `ui_launch_argument_ignored`.
- **`rv-report describe --json`** affiche un objet JSON (clés triées) que lit RV Hub ; il est masqué dans
  `rv-report --help` mais listé dans [usage-cli.md](usage-cli.md). Il ne lit ni n'écrit rien. Schéma :
  [`schemas/describe.schema.json`](../schemas/describe.schema.json) (`rakvor.describe/1`, identique dans chaque outil
  Rakvor).

| Champ | Signification |
| --- | --- |
| `schema` | `rakvor.describe/1` |
| `tool`, `title`, `version` | `rv-report`, `RV Report`, la version du produit (`version.txt`) |
| `role` | `analysis` (lit le dossier de l'affaire ; n'écrit jamais le registre) |
| `main_verb` | `assemble` : la commande qui fait le travail principal |
| `accepts` | `extensions` (en minuscules, sans point) et `signatures` de contenu (`format` + `match` : octets hex à un décalage) ; `"*"` = tout fichier |
| `case_formats`, `log_formats` | `rakvor.case/1` ; `rakvor.audit/1` = `logs/audit.jsonl` |
| `cli_exe`, `gui_exe` | `rv-report.exe`, `rv-report-gui.exe` |
| `exit_codes` | La signification de 0, 1, 2, 3 et 130 (tableau de la section 9) |

```powershell
rv-report describe --json
```

## 3. Lire les sorties

```mermaid
flowchart TB
    RUN["&lt;CASE&gt;/runs/rv-report/&lt;RUN-ID&gt;/"] --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-NNNNN.tsr/.json"]
    RUN --> R["reports/"]
    R --> E["expert-report.json · .LANG.html · .LANG.pdf"]
    R --> S["statistics.*"]
    R --> I["items/NNNNN-name/ technical · summary · custody"]
```

| Sortie | Pour | À quoi elle sert |
| --- | --- | --- |
| `expert-report.<lang>.html/.pdf` | Expert, tribunal | Le rapport, section par section ([reports.md](reports.md)) ; projet jusqu'à `--final` |
| `expert-report.json` | Scripts, expert de la partie adverse | Le modèle : chaque citation avec son fichier source, son SHA-256 et son pointeur |
| `statistics.*` | Expert | Les signaux de RV Report, les éléments, l'horodatage, la tête d'audit |
| `items/*/technical.*` | Expert | Par élément enregistré : les signaux de RV Report et les résultats cités |
| `items/*/custody.*` | Chaîne de garde | Formulaire dans la juridiction de l'affaire + anglais, lignes de transfert vierges |
| `audit.jsonl` / `audit.log` | Vérification | Chaque action, chaînée par empreinte (exécutions vérifiées, écartées, citées) |
| `hashes.csv` | Vérification | Chaque fichier à partir duquel le rapport a été construit, avec les empreintes de l'exécution |
| `environment.json` | Reproductibilité | Outil, compilateur, dépendances, OS, poste, utilisateur, ligne de commande (ou réglages de la GUI) |

**Le code de sortie 3** signifie qu'au moins une exécution a été écartée ou qu'il y a un signal moyen/haut de RV
Report : relisez l'annexe avant de vous appuyer sur le rapport.

## 4. Interpréter chaque constat

Gravité entre parenthèses. « Vérifier ensuite » est ce qu'un expert doit faire avant de s'appuyer sur le constat ; « ne
pas conclure » est l'excès à éviter dans un rapport. Le texte exact imprimé dans les rapports est dans `i18n/en.json`
(es, fr).

<!-- forge:domain -->
| Code | Vérifier ensuite | Ne pas conclure |
| --- | --- | --- |
| `RUN_EXCLUDED` (medium) | Le motif dans l'annexe (`chain_broken`, `digest_mismatch`, `not_finished`, …) ; `verify-log` sur cette exécution ; refaire l'exécution sur une copie vérifiée | Que les scellés ou l'expert aient mal fait quoi que ce soit |
| `RUN_RESULTS_UNREADABLE` (medium) | Le rapport de cette exécution ; réassembler avec une version plus récente de RV Report | Que l'exécution, l'élément ou l'expert soient en défaut |
| `RUN_REVIEW_LOG_DAMAGED` (low) | `verify-log` sur cette exécution ; qui a eu accès au dossier de l'affaire | Que les résultats de l'exécution ont été modifiés |
| `REGISTRY_MISMATCH_REPORTED` (high) | Le constat `EVIDENCE_HASH_MISMATCH_WITH_CASE` de l'exécution citée ; `verify-case --rehash` ; stockage et transferts depuis l'enregistrement | Quelle copie est l'originale, ou que quelqu'un l'ait modifiée |
| `ITEM_NOT_EXAMINED` (low) | Si la mission couvre l'élément ; lancer l'outil d'analyse adapté | Que l'élément soit suspect |
| `TIMELINE_SUMMARY_UNREADABLE` (medium) | Le rapport de cette chronologie ; réassembler avec une version plus récente de RV Report | Que la chronologie soit sans événement ni signal |
| `TIMELINE_PREDATES_RUNS` (low) | Reconstruire la chronologie avec RV Timeline, puis réassembler | Que la chronologie soit fausse |
| `TRANSLATION_UNAVAILABLE` (info) | Relancer cet outil avec le `--lang` du rapport | Un changement de résultat |
| `UNKNOWN_TOOL` / `TIMELINE_ABSENT` / `JURISDICTION_DIFFERS_FROM_CASE` (info) | La documentation de cet outil / si une chronologie est nécessaire / la structure voulue | Quoi que ce soit sur les scellés |

Les constats cités gardent le sens que leur donne leur propre outil ; voyez le guide d'utilisation de cet outil.
<!-- /forge:domain -->


## 5. Progression lisible par machine

```powershell
rv-report assemble --case-dir D:\cases\CASE-2026-014 --progress jsonl > events.jsonl
```

Un événement JSON par ligne sur stdout : `run_started` (total = exécutions trouvées), `item_started` / `item_finished`
par exécution (état `verified`, `excluded`, `skipped`), `progress`, `report_written`, `timestamp`, `run_finished`. Les
exclusions sont répétées sur stderr. RV Report travaille toujours dans un dossier d'affaire ; `--out` est acceptée et
ignorée.

## 6. Horodatages

Par défaut chaque exécution demande à la TSA (`http://timestamp.digicert.com`, à changer avec `--tsa-url`) de signer
la tête de la chaîne d'audit juste avant l'écriture du rapport statistique. Le jeton couvre chaque empreinte source,
chaque citation et chaque empreinte de rapport enregistrées avant lui (le rapport d'expertise et les rapports par
élément compris), pas le rapport statistique ni `run_finished`, écrits après
([theory.md B8](theory.md#b8-rfc-3161-trusted-timestamp)).

| Situation | Ce qui se passe | Que faire |
| --- | --- | --- |
| TSA joignable | `timestamp_obtained` ; fichiers `timestamp-NNNNN.tsr` et `.json` dans le dossier des journaux ; le rapport statistique affiche l'heure | Vérifier avec OpenSSL (ci-dessous) |
| Hors ligne | `timestamp_pending` ; l'exécution se termine ; avertissement dans le rapport statistique et la console | Plus tard, en ligne : `rv-report timestamp <log folder>` |
| `--no-timestamp` / `RV_NO_TIMESTAMP=1` / GUI décochée | Aucune demande | Utilisez `rv-report timestamp` plus tard si nécessaire |
| Chaîne cassée | `rv-report timestamp` refuse (sortie 3) : aucun horodatage n'est ajouté à un journal dont la chaîne est rompue | Enquêter ; ne pas réparer |

`verify-log` contrôle l'empreinte du jeton, qu'il couvre la tête journalisée et la signature CMS de la TSA
(`TSA signature valid (signer: …)`). La chaîne de certificats de la TSA n'est validée qu'avec `--tsa-ca` :

```bash
rv-report verify-log <log folder> --tsa-ca <TSA roots.pem>
# → … TSA signature valid (signer: …); chain validated to … (revocation not checked)
# without --tsa-ca: … chain not checked (pass --tsa-ca <CA bundle> to validate it)
```

Un paquet illisible sort avec 1 ; un échec de signature ou de chaîne sort avec 3 ; un jeton enregistré dans le journal
dont le `.tsr` ou le `.json` manque sort aussi avec 3. La révocation n'est jamais contrôlée (lacune G18). Comme contrôle
indépendant de la **signature et de la chaîne**, utilisez OpenSSL (Git for Windows fournit `openssl.exe`) ; il ne
contrôle pas non plus la révocation (aucune CRL n'est fournie et OpenSSL n'interroge pas OCSP) :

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

Établissez séparément l'état de révocation du certificat de la TSA, à partir de preuves CRL/OCSP qui couvrent genTime
(une CRL émise après genTime par l'AC de la TSA, ou une réponse OCSP archivée au moment de l'horodatage), par ex.
`openssl verify -crl_check -CRLfile tsa-ca.crl -CAfile <TSA root.pem> -untrusted tsa-certs.pem -attime <genTime-epoch> tsa.pem`,
ou `rv-certcheck analyze --crl … --ocsp …`. Prenez le certificat racine de la TSA dans le dépôt propre de la TSA, pas
dans le jeton. Versez la sortie au dossier : c'est la preuve que l'heure est authentique.

> **Dates de la CRL et `-attime`.** OpenSSL applique `-attime` aussi à la CRL, donc `openssl verify -crl_check -attime <genTime-epoch>` ne fonctionne qu'avec une CRL dont l'intervalle `thisUpdate`–`nextUpdate` contient genTime ; une CRL émise après genTime échoue avec « CRL is not yet valid ». Pour utiliser une CRL ultérieure comme preuve, contrôlez sa signature (`openssl crl -in tsa-ca.crl -CAfile <TSA root.pem> -noout -verify`), puis cherchez-y le numéro de série du certificat de la TSA (`openssl crl -in tsa-ca.crl -noout -text`) : absent, ou listé avec une date de révocation postérieure à genTime, signifie non révoqué à genTime. Une AC peut retirer les certificats expirés de ses CRL, donc pour un certificat de TSA expiré depuis, un numéro de série absent n'est pas concluant : utilisez une CRL antérieure à son expiration, ou une réponse OCSP archivée au moment de l'horodatage.

## 7. Signer les rapports avec le certificat de l'expert

`--sign-cert <file.p12|.pfx>` signe **chaque rapport PDF** (le rapport d'expertise, statistiques, technique, résumé,
chaîne de garde) avec votre propre certificat (clés RSA seulement). Le mot de passe est lu dans la variable
d'environnement nommée par `--sign-pass-env` (par défaut `RV_SIGN_PASSWORD`) ou demandé dans le terminal (rien n'est
affiché pendant la saisie). Il n'est jamais journalisé ; le journal enregistre `signing_certificate_loaded` avec le
sujet et le SHA-256 du certificat, et chaque rapport imprime les deux (`Signed by <subject> (certificate SHA-256
<fingerprint>)`). Un mot de passe faux arrête l'exécution (`run_failed`, sortie 1) avant de vérifier ou de citer la
moindre exécution. Dans la GUI : *3. Confiance → Certificat de signature* et *Mot de passe du certificat* (en mémoire
seulement).

```powershell
$s = Read-Host "Certificate password" -AsSecureString
$env:RV_SIGN_PASSWORD = [Runtime.InteropServices.Marshal]::PtrToStringBSTR(
    [Runtime.InteropServices.Marshal]::SecureStringToBSTR($s))
rv-report assemble --case-dir D:\cases\CASE-2026-014 --lang es --sign-cert C:\certs\ana-ruiz.p12
Remove-Item Env:RV_SIGN_PASSWORD
(Get-PfxCertificate C:\certs\ana-ruiz.p12).GetCertHashString("SHA256")   # publish this fingerprint
```

Contrôlez un rapport signé avec Adobe Acrobat/Reader (panneau Signatures) ou pyHanko :
`pyhanko sign validate --pretty-print --trust <your CA or certificate .pem> technical.en.pdf` (attendu : intact,
couverture du fichier entier). Les rapports HTML et JSON ne sont pas signés ; leurs empreintes sont dans la chaîne
d'audit horodatée. La valeur juridique de cette signature dépend du certificat ([admissibility.md](admissibility.md)
G3).

## 8. Vérifier une exécution

N'importe qui — vous, un collègue, l'expert de la partie adverse — peut contrôler une exécution avec son dossier des
journaux, son dossier des rapports et la copie des scellés :

```powershell
rv-report verify-log case\runs\rv-report\20261130T224417Z-66609f\logs
# OK  31 entries, chain intact: case\runs\rv-report\20261130T224417Z-66609f\logs\audit.jsonl
#     timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30: TSA signature valid (…); chain not checked (…)
#     truncation: entries up to #30 are anchored by the case log (run_finished); 1 entry after it (timestamp_obtained) cannot be proven complete
#     outputs: 52 verified of 53 recorded (sha256), 1 skipped
#     not re-hashed: logs/timestamp-00030.tsr (RFC 3161 token: checked by the timestamp verification)
```

La ligne `truncation:` dit ce qui garantit la longueur du journal. Cette exécution (sur une copie de l'affaire
d'exemple) a été assemblée hors ligne puis horodatée avec `rv-report timestamp`, donc une entrée suit la tête d'audit
que le journal de l'affaire a enregistrée. Une exécution horodatée pendant l'assemblage affiche `truncation: the final
entry #N is anchored by the case log (run_finished)`. Un horodatage n'ancre des entrées qu'avec `--tsa-ca`, car
n'importe qui peut en créer un. Un journal plus court que son horodatage ou son enregistrement
dans l'affaire est `BROKEN` (`truncated: …`, sortie 3).

La ligne `outputs:` est le recalcul de l'empreinte de chaque fichier que le journal dit avoir été écrit par l'exécution
(le rapport d'expertise, les rapports de chaque élément, les rapports statistiques, `hashes.csv`, `environment.json`),
avec chaque algorithme que le journal a enregistré ; pour un fichier, la dernière entrée l'emporte. Un fichier modifié,
supprimé ou remplacé après l'exécution rend l'exécution `BROKEN` (sortie 3) et est nommé :

```text
BROKEN  …\logs\audit.jsonl
  - output reports/expert-report.es.pdf: missing (recorded by audit entry #18): deleted or moved after the run
  - output reports/statistics.json: sha256 differs from audit entry #27 (recorded 60b3…, now bce5…): edited or replaced after the run
    outputs: 50 verified of 52 recorded (sha256), 1 missing, 1 changed
    final case-log entry: #12 9f2c…
    note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
```

Un chemin enregistré absolu, qui contient `..` ou qui se résout hors du dossier de l'exécution par un lien symbolique
ou une jonction est rejeté et jamais lu. Le jeton d'horodatage est listé comme `not re-hashed` parce que le contrôle de
l'horodatage ci-dessus le vérifie déjà. Les fichiers que l'exécution n'a pas enregistrés (tout ce qui est ajouté plus
tard au dossier) ne sont pas contrôlés.

| Étape | Commande | Prouve |
| --- | --- | --- |
| 1 | `rv-report verify-log <log>` (sortie 0 intact, 3 cassé ou tronqué) | Aucune entrée modifiée, supprimée ou réordonnée ; le jeton d'horodatage correspond à la tête qu'il couvre ; le journal atteint toujours l'entrée que couvre son horodatage et, dans un dossier d'affaire, l'entrée finale enregistrée dans le journal de l'affaire (la ligne `truncation:` nomme l'ancre) |
| 2 | `python tests/verify_chain.py <log>` (arbre des sources) | La même chose, avec une implémentation indépendante ; recalcule aussi l'empreinte des scellés listés dans `hashes.csv` et de chaque sortie que le journal d'audit enregistre |
| 3 | OpenSSL ([Horodatages](#6-horodatages)) | La TSA a réellement signé cette tête à ce moment |
| 4 | Étape 1 (ligne `outputs:`) ; script ci-dessous pour un contrôle indépendant | Chaque fichier de rapport, `environment.json` et `hashes.csv` ont toujours l'empreinte notée dans le journal |
| 5 | `rv-report verify-case <CASE> --rehash` | L'exécution est celle que le journal de l'affaire a annoncée, complète jusqu'à son entrée finale enregistrée, avec chaque sortie enregistrée inchangée ; les scellés accessibles correspondent toujours au registre |
| 6 | `python tests/validate_reports.py <CASE or report folder>` | Chaque rapport JSON, `case.json` et `registry.json` respectent leurs schémas |

L'étape 4 est intégrée à `verify-log` et `verify-case`. Pour la contrôler avec un code qui tient sur un écran (une
implémentation indépendante, par ex. pour l'expert de la partie adverse), recalculez l'empreinte de chaque fichier que
l'exécution a enregistré :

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

Sur une exécution du rapport de l'affaire d'exemple (4 éléments, une langue), il contrôle 52 fichiers, autant que la
ligne `outputs:` de `verify-log` ; ajouter un octet à `statistics.json` donne `MISMATCH … statistics.json` et le code de
sortie 3. Un seul fichier dans PowerShell : `(Get-FileHash <file> -Algorithm SHA256).Hash.ToLower()` et cherchez la
valeur dans `audit.jsonl`.

## 9. Dépannage

### Codes de sortie

| Commande | 0 | 1 | 2 | 3 | 130 |
| --- | --- | --- | --- | --- | --- |
| `assemble` | rapport assemblé, chaque exécution vérifiée, aucun signal moyen/haut | erreur d'exécution (journal de l'affaire verrouillé, sortie impossible à écrire, mot de passe du certificat faux) | erreur d'utilisation (option inconnue, trois algorithmes, langue inconnue, mauvais nom d'outil, fichier de mission, pas un dossier d'affaire, autre affaire) | une exécution écartée ou un signal moyen/haut ; ou le dossier de l'affaire échoue à la vérification (rien n'est écrit) | annulé (Ctrl+C) |
| `verify-log` | intact | journal illisible | — | chaîne cassée, jeton qui ne correspond pas, ou tronqué (plus court que son horodatage ou son enregistrement dans l'affaire) | — |
| `verify-case` | affaire intacte (avertissements affichés) | pas un dossier d'affaire (pas de `case.json`) | — | au moins un contrôle échoué (avec `--rehash` : un fichier de scellé diffère du registre) | — |
| `timestamp` | obtenu et journalisé | TSA injoignable (rien n'a changé) | — | journal absent, cassé ou illisible (rien n'est ajouté) | — |
| `self-test` | tout passe | un échec : n'utilisez pas ce binaire | — | — | — |
| `describe` | description affichée | — | erreur d'utilisation (option inconnue) | — | — |

### Messages

<!-- forge:domain -->
| Message | Correction |
| --- | --- |
| `… is not a case folder (no case.json)` | Pointez `--case-dir` sur le dossier qui contient `case.json` |
| `mandate file … is not UTF-8 text` / `… at most 65536 are accepted` | Enregistrez la mission en texte UTF-8 ; citez l'objet, pas tout le fichier |
| `--include-tool '…': a Rakvor tool name such as rv-pdfauth` | Utilisez les noms d'outils des dossiers `runs/` de l'affaire |
| `warning: run excluded (not quoted): runs/…` | Voir `RUN_EXCLUDED` ci-dessus |
<!-- /forge:domain -->

| Message | Correction |
| --- | --- |
| `the case folder … belongs to case X, not Y` | Mauvais dossier ou mauvais `--case` ; `--case` est facultatif (l'identifiant est lu dans `case.json`) |
| `refusing to extend a broken case (…)` / `the case folder … fails verification` | Lancez `verify-case` ; cherchez ce qui a changé ; **ne réparez pas** un journal d'affaire à la main : ouvrez un nouveau dossier d'affaire et documentez pourquoi |
| `the case log is locked by <tool> run <id> (since …)` | Un autre outil écrit ; attendez et relancez |
| `stale case lock … held by … for more than 10 minutes` | Assurez-vous qu'aucun outil Rakvor ne travaille sur l'affaire, puis supprimez `case-log.lock` à la main (jamais automatiquement) et notez-le au dossier |
| `cannot load signing certificate …: wrong password or unsupported file` | Vérifiez `RV_SIGN_PASSWORD` ; le fichier doit être un `.p12`/`.pfx` avec une clé privée |
| `only RSA signing certificates are supported` | Utilisez un certificat RSA (ECDSA n'est pas pris en charge pour signer les rapports) |
| `warning: timestamp pending (…)` | Voir [Horodatages](#6-horodatages) |
| `refusing to append to a broken audit log` (`timestamp`) | Le journal a été modifié ; enquêtez avec `verify-log` ; ne réparez pas |
| `no audit log at …: nothing to timestamp` (`timestamp`) | Pointez sur le dossier `<CASE>\runs\rv-report\<RUN-ID>\logs` de l'exécution (ou son `audit.jsonl`) |
| `truncated: …` (`verify-log`) | Des entrées ont été retirées de la fin du journal après l'horodatage ou l'enregistrement dans l'affaire ; enquêtez, ne réparez pas |
