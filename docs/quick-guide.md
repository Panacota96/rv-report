# Quick guide

RV Report assembles one expert report (a *dictamen pericial* structured for Colombia, or a *rapport d'expertise*
structured for France) from the runs of the other Rakvor tools in a case folder. It never opens the evidence: it
verifies the case and every tool run first (audit chain intact, run finished and anchored in the case log, timestamp
tokens, every output it reads still has the digest of the run's own audit log), then quotes each verified run's
findings and limitations **verbatim**, with the source file and its SHA-256, and fills in the identification,
evidence, custody, method, timeline, limitations and annexes. A run that fails verification is excluded with its
reason and never quoted. The tools report **signals, not verdicts**: each quoted finding says what it shows and what
it does not prove, and an item without findings is not proven authentic. RV Report writes no conclusion: the report
is a draft for the examiner's review until `--final`, and every legal reference in it is marked "to be verified".
This page covers the six common tasks. The full guide is [usage.md](usage.md), and every option is in
[usage-cli.md](usage-cli.md).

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

## Two ways to use it

| Mode | Program | When to use it |
| --- | --- | --- |
| Desktop app (GUI) | `rv-report-gui.exe` (Start menu: *RV Report*) | Windows 10/11. You choose the case folder and the settings, press **Preview** to read every section without writing anything, then **Generate report**. |
| Command line (CLI) | `rv-report.exe` | Scripts, batches and the verification commands (`verify-log`, `verify-case`, `timestamp`). |

Both use the same engine. With the same case and settings they quote the same findings and raise the same signals.

## Desktop app: what each button does

Nothing is written to disk until you press **Generate report**. Each change you make before that is kept in memory,
then written to the run's audit log as a `ui_*` entry when the run starts.

| Button or box | What it does | What it writes |
| --- | --- | --- |
| **Browse…** next to the case folder field (section *1. Case folder*, or drag the folder onto the window) | Chooses the case folder. It is opened and verified at once; the line below shows the case id, the registered items, the case jurisdiction and the output folder `<case>\runs\rv-report\<RUN-ID>`. | `ui_case_dir_changed` |
| **Structure** (section *2. Report*) | As the case (`case.json`), Colombia (*dictamen pericial*) or France (*rapport d'expertise*). The custody forms always follow the case's jurisdiction. | `ui_jurisdiction_changed` |
| **Report language** | English, Español, Français, or all three. RV Report never translates a tool's wording. | `ui_language_changed` |
| **Expert (examiner)** and **Expert identification** (text fields) | The examiner's name (default: your Windows user) and the identification printed in the report (personal data). | `ui_examiner_changed` |
| **Browse…** next to **Mandate / request (text file)** | Chooses the mandate: UTF-8 text, at most 64 KiB, quoted verbatim. It is checked at once. | `ui_mandate_changed` (path and SHA-256, never the text) |
| **Only these tools** and **Leave out these tools** (text fields) | Tool names separated by commas (`rv-pdfauth, rv-imgauth`). The other runs are skipped and listed in the annexes. | `ui_tool_filter_changed` |
| Hash algorithm tick boxes (**Hash algorithms (1 or 2)**) | One or two of md5, sha1, sha256, sha512, sha3-256, blake3 for the files the run reads and writes (default sha256). | `ui_hash_selection_changed` |
| **Final version (examiner's sign-off, audited); unticked = draft** | Marks the report as your final version. It does not sign: use the certificate below. | `ui_final_changed`; the run then records `report_marked_final` |
| **Trusted timestamp** (tick box and address, section *3. Trust*) | On by default. Asks the RFC 3161 authority at that address to timestamp the audit log. | `ui_timestamp_changed` |
| **Browse…** next to **Signing certificate (.p12/.pfx)** | Chooses your certificate. Every PDF (the expert report included) is then signed with it. Type the **Certificate password** in the field below it. The password is kept in memory only and is never logged. | `ui_signing_certificate_changed` (the path only) |
| **Preview** (section *4. Section preview*) | Verifies the case and every run and shows the counts (runs verified, excluded, findings quoted, items not examined) and every section of the report, read-only. Nothing is written. | `ui_preview_built` (the counts), written with the next run |
| **Generate report** | Starts the run with the settings shown. | `ui_start_clicked`, then the whole run (see [Where the outputs go](#where-the-outputs-go)) |
| **Cancel** | Stops the run; the cancellation is written to the audit log. | `run_cancelled` |
| **Open report** | Opens the expert report (`expert-report.<LANG>.html`) of the finished run. | Nothing |
| **Open log folder** | Opens the run's log folder. | Nothing |

The **Interface language** selector (top right) is recorded as `ui_interface_language_changed`. When RV Hub opens the
app on a case folder, the log starts with `ui_case_dir_from_launcher`.

## In-app help

In the top bar, click **How to use**. Hover over the form controls to read their descriptions. Click **Close** or press Escape to close the panel. **Open the guide** opens the installed copy of this guide when available.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV Report

Assemble an expert report from an existing Rakvor case. RV Report checks the case and eligible tool runs before quoting their findings as technical signals. The examiner reviews the report and owns its conclusions.

1. Choose the case folder, then check Structure, Report language and the examiner details.
2. Optionally add the mandate and tool filters. Keep one or two hash algorithms selected and check your timestamp and signing options.
3. Use Preview to review the sections, exclusions and gaps. Leave the version as draft until it is ready for examiner sign-off.
4. Click Generate report. Use Open report or Open log folder when the result appears. Review any warnings and the signal counts.

| Field (as shown) | What it means | Required? | What to enter | Invalid when |
| --- | --- | --- | --- | --- |
| **Interface language** | Changes the window and its help. Report language is set separately. | Optional (default: English) | English, Español or Français. | - |
| **1. Case folder** | The existing case to assemble a report from. | Required | Enter the folder path and leave the field, use the folder picker, or drop the folder on the window. | Preview and generation require a case folder with case.json that passes verification. |
| **Browse…** | Opens the case folder picker. | Button | Select the folder containing case.json. | Windows only. |
| **Structure** | Selects the expert report structure. Custody forms follow the case jurisdiction. | Optional (default: As the case (case.json)) | As the case (case.json), Colombia or France. | - |
| **Report language** | Sets report languages. Preview uses the first language in the selection. | Optional (default: English) | English, Español, Français or EN + ES + FR. | - |
| **Expert (examiner)** | Names the examiner in the report and audit log. | Optional (default: OS user name) | Enter a name. Blank uses the OS user name. | - |
| **Expert identification** | Adds the examiner's identification to the report. | Optional (default: Empty) | Enter the examiner's identifier. | - |
| **Mandate / request (text file)** | Quotes the mandate in the report and records its SHA-256 in the audit log. Choosing another case clears it. | Optional (default: Empty) | Enter a UTF-8 text file path or use the file picker. | The file must be readable, non-blank UTF-8 text and within the size limit (65536 bytes). |
| **Browse…** | Opens the mandate file picker. | Button | Select a .txt file. | Windows only. |
| **Only these tools** | Restricts assembly to runs from these tools. | Optional (default: All tools eligible for assembly) | Comma-separated names, e.g. rv-pdfauth, rv-imgauth. | Use rv- followed by one or more lowercase ASCII letters, digits or hyphens. |
| **Leave out these tools** | Leaves these tools out, even if they are listed under Only these tools. | Optional (default: Empty) | Comma-separated names, e.g. rv-pdfauth, rv-imgauth. | Use rv- followed by one or more lowercase ASCII letters, digits or hyphens. |
| **Hash algorithms (1 or 2)** | Algorithms for the hash register and generated output digests. | Required | Select one or two algorithms. | At least one must remain selected. A third choice is disabled. |
| **md5** | Includes md5 in the hash selection. | Optional (default: Off) | Tick or clear the checkbox. | The only selected box and any third choice are locked. |
| **sha1** | Includes sha1 in the hash selection. | Optional (default: Off) | Tick or clear the checkbox. | The only selected box and any third choice are locked. |
| **sha256** | Includes sha256 in the hash selection. | Optional (default: On) | Tick or clear the checkbox. | The only selected box and any third choice are locked. |
| **sha512** | Includes sha512 in the hash selection. | Optional (default: Off) | Tick or clear the checkbox. | The only selected box and any third choice are locked. |
| **sha3-256** | Includes sha3-256 in the hash selection. | Optional (default: Off) | Tick or clear the checkbox. | The only selected box and any third choice are locked. |
| **blake3** | Includes blake3 in the hash selection. | Optional (default: Off) | Tick or clear the checkbox. | The only selected box and any third choice are locked. |
| **Final version (examiner's sign-off, audited); unticked = draft** | Records the examiner's sign-off and marks the report final. PDF signing uses the certificate setting. Choosing another case unticks it. | Optional (default: Unticked (draft)) | Tick after reviewing the draft. | - |
| **Trusted timestamp** | Sends the run's audit chain head digest to the configured authority for an RFC 3161 timestamp. | Optional (default: On) | Tick to request a timestamp at the configured URL. | A failed request is recorded as pending and generation continues. |
| **Timestamp authority URL** | The endpoint for the timestamp request. | Optional (default: http://timestamp.digicert.com) | Enter the timestamp authority's HTTP or HTTPS URL. | Unavailable while Trusted timestamp is off. An empty or invalid URL causes the request to fail and be recorded as pending. |
| **Signing certificate (.p12/.pfx)** | Signs generated PDFs using the selected certificate and private key. The file must contain an RSA private key. | Optional (default: Empty) | Enter a PKCS#12 (.p12/.pfx) file path or use the file picker. | A missing file is refused before preview or generation. Generation fails if the certificate or private key cannot be loaded. |
| **Browse…** | Opens the signing certificate picker. | Button | Select a .p12 or .pfx file. | Windows only. |
| **Certificate password** | Unlocks the signing certificate. The password stays in memory and is omitted from logs. | Optional (default: Empty) | Enter the PKCS#12 password. Leave blank for an empty password. | The run fails if the supplied password cannot unlock the selected file. |
| **Preview** | Verifies and assembles a preview from eligible runs without writing files or appending to the case log. | Button | Click. | Available while idle with a verified case. Settings are checked again on click. |
| **Preview sections** | Displays a section in the preview's report structure and the first selected report language. | Optional (default: First section) | Select a section title in the list. | Available after a successful preview. |
| **Generate report** | Starts a new report run inside the case folder. | Button | Click. | Available while idle with a verified case. Settings are checked again on click. |
| **Cancel** | Requests cancellation. The run checks once after assembly and still writes outputs when cancellation is recorded. | Button | Click. | Available during a run. A request after the check can arrive too late. |
| **Open report** | Opens the expert report HTML in the report language (English for EN + ES + FR). | Button | Click. | Available when a completed or cancelled run has an outcome. |
| **Open log folder** | Opens the run's logs folder. | Button | Click. | Available when a completed or cancelled run has an outcome. |
| **Warnings** | Expands or collapses the warnings and their count. | Button | Click the header. Initially expanded. | Visible when there are warnings. |

What it writes and shows:

- Preview shows sections and counts without writing files. Its audit event is included when you next generate a report.
- In the case folder, runs/rv-report/RUN-ID/logs/ contains audit.jsonl, audit.log, hashes.csv for the files read, and environment.json. A successful timestamp adds timestamp-SEQ.tsr and timestamp-SEQ.json. Generation also appends events to case-log.jsonl.
- In the same run, reports/ contains expert-report.json, statistics.json, and expert-report.LANG and statistics.LANG files in HTML and PDF for each selected language. Each registered item gets technical.json, summary.json and localized technical and summary HTML and PDF files under reports/items/.
- The window shows the run status and signal counts. Review any warnings about excluded runs and timestamp requests.
- A successful audit-chain check found no edited, deleted or reordered entry. Detecting truncation or a full rewrite requires an outside anchor.

The evidence is never modified: Rakvor tools only read it. Every result is a signal, not a verdict: it says what was observed, not what it proves.
<!-- help:end -->

## Task 1: Assemble the draft report of a case

1. Check the build once on this PC: `rv-report self-test` must print `PASS` for every algorithm (exit code 0).
2. Make sure the case is complete: rv-hashinv registered the evidence, every analysis tool finished its run in the
   case folder in the report's language (`--lang es` for a Colombian filing, `fr` for a French one), and RV Timeline
   built the timeline. A run that did not finish is excluded.
3. Assemble the draft. Leave out `--no-timestamp` when the PC can reach the TSA: the run then also obtains the
   timestamp (`timestamp: ok …`).

   ```powershell
   rv-report assemble --case-dir case --lang es --actor "Ana Ruiz" --examiner-id "TP 12345" `
       --mandate case\mandato.txt --no-timestamp
   ```

4. Read the summary. On a copy of the sample case (`examples\sample\case`, written by the released Rakvor tools on
   synthetic evidence) in `case`, with a one-line mandate in `case\mandato.txt`, offline (`--no-timestamp`), the
   command above prints:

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

5. Open the `report:` file and read it section by section: identification, mandate, evidence and custody, method per
   tool, results per item, timeline, limitations, what was not examined, annexes.

**What it writes:** only inside the case folder: `runs/rv-report/<RUN-ID>/logs/` (audit log, `hashes.csv` of every
file whose content entered the report, `environment.json`), `runs/rv-report/<RUN-ID>/reports/` (`expert-report.json`,
`expert-report.<LANG>.html` and `.pdf`, the statistics report, and per item a technical review, a summary and a
custody form), and the run's `run_started` and `run_finished` entries in `case-log.jsonl`. The evidence and the other
tools' runs are only read.

**How to read the result:** `DONE` with exit code 0 means that every run used was verified and no medium- or
high-severity signal was raised. `skipped 1` is the assembly itself. On the sample, `low 1` is `ITEM_NOT_EXAMINED`
(E0003, a text file no analysis tool examined) and `info 3` are `TRANSLATION_UNAVAILABLE`: three runs wrote English
only, so their wording appears marked `[EN]` in the Spanish report. `DONE (to review: …)` with exit code 3 is a normal
outcome, not an error: a run was excluded (an `excluded:` line gives its reason), or a signal needs review;
[usage.md](usage.md#4-interpreting-each-finding) says what to check first. Exit code 3 before anything is written
means that the case folder failed verification. Exit code 2 means a usage error: a folder that is not a case folder,
a mandate file that is not UTF-8 or is over 64 KiB, `--case` of another case.

Assemble options:

| Option | What it sets |
| --- | --- |
| `--case-dir` | The case folder (the one that holds `case.json`). Required. |
| `--jurisdiction` (`-j`) | The report's structure: co (*dictamen pericial*) or fr (*rapport d'expertise*). Default: the case's own; the custody forms always follow the case. |
| `--lang` (`-l`) | Report language(s): en, es, fr (comma-separated) or all. |
| `--actor` (`-a`) | Examiner name in the audit log and the report (alias `--examiner`). |
| `--examiner-id` | The expert's identification as it must appear in the report. |
| `--mandate` | UTF-8 text file with the object of the expertise, quoted verbatim; its SHA-256 is audited (alias `--request`). |
| `--case` (`-c`) | The case id: when given, it must match `case.json`. |
| `--hash` (`-H`) | One or two of md5, sha1, sha256, sha512, sha3-256, blake3 (default sha256). |
| `--progress` (`-p`) | bar, jsonl (one JSON event per line) or none. |
| `--out` (`-o`) | Accepted and ignored: every output goes inside the case folder. |
| `--tsa-url` | RFC 3161 authority (default `http://timestamp.digicert.com`). |
| `--no-timestamp` | No timestamp request (offline labs). |
| `--include-tool`, `--exclude-tool` | Choose the runs quoted (Task 2). |
| `--final`, `--sign-cert`, `--sign-pass-env` | The final, signed version (Task 3). |

## Task 2: Choose which runs are quoted

1. Choose the tools: `--include-tool` keeps only the runs of those tools, `--exclude-tool` leaves out the runs of
   those tools (comma-separated or repeated, for example `--include-tool rv-pdfauth,rv-imgauth`).
2. Assemble with that choice, for example without the timeline and with two hash algorithms:

   ```powershell
   rv-report assemble --case-dir case --exclude-tool rv-timeline --hash sha256,md5 --no-timestamp
   ```

3. Read the summary (after Task 1 on the same copy): the runs left out are counted as skipped, never silently
   dropped:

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

**What it writes:** a new run under `runs/rv-report/<RUN-ID>/`, as in Task 1. The runs skipped are listed in the
report's annexes and in the audit log.

**How to read the result:** `skipped 3` is the timeline run, the earlier report run and the assembly itself. Here
`info 1` is `TIMELINE_ABSENT`: the report has no timeline section. A report that leaves out a tool's run does not say
anything about the evidence that tool examined; for a court report, quote every run of the case and record why any
run is left out. Exit code 2 means a name that is not a Rakvor tool name (`rv-…`).

## Task 3: Make the final version and sign it

1. Review the draft (Task 1, or the GUI's **Preview**), check the annexes for excluded runs, re-run a tool where its
   language is missing, and write your opinion and declaration in your own document.
2. Put the certificate password in the environment variable `RV_SIGN_PASSWORD` (or the one named by
   `--sign-pass-env`). Without it, the terminal asks for the password; nothing is echoed and it is never logged.
3. Assemble the final version, signed with your certificate (`.p12`/`.pfx`, RSA). This is a fresh assembly of the
   case, not a change to the draft: it uses only the options of its own command, so repeat the draft's options.
   The command below repeats Task 1's `--lang`, `--actor`, `--examiner-id` and `--mandate` (add `--jurisdiction`
   if your draft had it):

   ```powershell
   rv-report assemble --case-dir case --lang es --actor "Ana Ruiz" --examiner-id "TP 12345" `
       --mandate case\mandato.txt --final --sign-cert perito.p12 --no-timestamp
   ```

4. Read the summary. With a synthetic test certificate (after Tasks 1 and 2 on the same copy):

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

**What it writes:** a new run, as in Task 1, whose report says `(final)`; the audit log records
`report_marked_final` and `signing_certificate_loaded` (the subject and the certificate's SHA-256, never the
password), and every PDF is signed. The earlier drafts stay in the case.

**How to read the result:** `--final` only changes the banner and is audited; the signature comes from your
certificate, and its legal weight depends on that certificate ([admissibility.md](admissibility.md)). Check a signed
PDF in Adobe Acrobat/Reader (Signature panel). Exit code 1 means that the certificate cannot be read or the password
is wrong: the run stops (`run_failed`) before any run is verified or quoted, and no report is written.

## Task 4: Verify a run's audit log

1. Point `verify-log` at the run's log folder (or at the `audit.jsonl` in it):

   ```powershell
   rv-report verify-log case\runs\rv-report\20261130T224359Z-e2a088\logs
   ```

2. Read the output:

   ```text
   OK  28 entries, chain intact: case\runs\rv-report\20261130T224359Z-e2a088\logs\audit.jsonl
       truncation: the final entry #28 is anchored by the case log (run_finished)
       outputs: 52 verified of 52 recorded (sha256)
   ```

3. If the run has a timestamp, add `--tsa-ca <TSA roots.pem>` to also check the TSA certificate chain against the
   TSA's own root certificates.

**What it writes:** nothing. It only reads.

**How to read the result:** `OK` (exit code 0) means that no entry was edited, deleted or re-ordered, that the log
still reaches the entry the case log recorded (the `truncation` line says which entries are anchored; entries
after it, such as a later `timestamp_obtained`, cannot be proven complete), that each timestamp token matches, and
that the
expert report, every item report, `hashes.csv` and `environment.json` still have the digests the log recorded.
`BROKEN` (exit code 3) lists one problem per line. Exit code 1 means that the log or the `--tsa-ca` file cannot be
read. Revocation of the TSA certificate is never checked.

## Task 5: Verify the whole case

1. Run `verify-case` on the case folder; add `--rehash` where the registered evidence is reachable (it reads every
   item again):

   ```powershell
   rv-report verify-case case
   ```

2. Read the output (after Tasks 1 to 3: the four tool runs of the sample and the three report runs):

   ```text
   OK  case RV-REPORT-SAMPLE: 16 case-log entries, 4 registered items, 7 runs verified: case
       outputs: 321 verified of 321 recorded by the runs' audit logs
       final case-log entry: #16 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**What it writes:** nothing. It only reads.

**How to read the result:** `OK` (exit code 0) means that the case log, the registry, every run's audit log (of every
Rakvor tool) and every recorded output are intact. Warnings are printed but do not fail the check: on the sample,
`--rehash` prints `re-hashed 0 of 4 registered items` and one `not reachable from this workstation` warning per item,
because the evidence was registered on another drive. A run folder that the case log does not announce, or a finished run whose end
is missing there, is a problem too. Items registered on a network path are named, not opened, unless you add
`--allow-network-paths`: whoever made the case wrote that path. Add
`--tsa-ca <CA bundle>` to check who issued the timestamps too; without it, that is a warning. `BROKEN` (exit code 3) lists each failed check. Exit code 1
means that the folder is not a case folder (no `case.json`).

## Task 6: Add the timestamp after offline work

1. Offline, assemble as usual, or with `--no-timestamp` (or `RV_NO_TIMESTAMP=1`) so that no request is sent. Without
   `--no-timestamp`, the summary shows `timestamp: pending`.

   ```powershell
   rv-report assemble --case-dir case --no-timestamp
   ```

2. Once the network is back, timestamp the run's log folder:

   ```powershell
   rv-report timestamp case\runs\rv-report\20261130T224417Z-66609f\logs
   ```

3. Read the result: `OK  timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30`. Use
   `--tsa-url` to choose another authority, and `--actor` to name the examiner in the new audit entry.
4. Run Task 4 on the same folder. It now shows the timestamp line and `TSA signature valid`:

   ```text
   OK  31 entries, chain intact: case\runs\rv-report\20261130T224417Z-66609f\logs\audit.jsonl
       timestamp 2026-11-30T22:44:26Z by http://timestamp.digicert.com covers entry #30: TSA signature valid (signer: CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1,O=DigiCert\, Inc.,C=US); chain not checked (pass --tsa-ca <CA bundle> to validate it)
       truncation: entries up to #30 are anchored by the case log (run_finished); 1 entry after it (timestamp_obtained) cannot be proven complete
       outputs: 52 verified of 53 recorded (sha256), 1 skipped
       not re-hashed: logs/timestamp-00030.tsr (RFC 3161 token: checked by the timestamp verification)
   ```

**What it writes:** `timestamp-<SEQ>.tsr` (the RFC 3161 token) and `timestamp-<SEQ>.json` in the log folder, and
the `timestamp_obtained` entry in `audit.jsonl`.

**How to read the result:** exit code 0 means that the timestamp was obtained and logged. Exit code 1 means that the
authority could not be reached; nothing changed, so try again later. Exit code 3 means that the log is missing or
broken; no timestamp is added to a log whose chain is broken. The timestamp proves when the log existed, not that the report's
content is true. It is eIDAS-qualified only if the TSA address is that of a qualified trust service provider (QTSP)
on an EU trusted list; the default address (DigiCert) is not one (to be verified with counsel for each filing).

## Other commands

| Command | What it does |
| --- | --- |
| `rv-report self-test` | Checks every hash algorithm against published test values. |
| `rv-report update-check` | Tells you whether a newer release is published. It only notifies: nothing is downloaded. `RV_NO_UPDATE_CHECK=1` turns it off. |
| `rv-report describe --json` | Prints the tool's description for RV Hub. It reads and writes nothing. |

## Exit codes

| Code | Meaning | Returned by |
| --- | --- | --- |
| 0 | `assemble`: every run used verified and no medium- or high-severity signal; verification commands: everything checked is intact. | every command |
| 1 | Runtime error: case log locked by another tool, output not writable, signing certificate unreadable or wrong password, TSA unreachable (`timestamp` only; `assemble` shows `timestamp: pending` and goes on), not a case folder (`verify-case`), a failed self-test, or an update check that could not be made. | `assemble`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Usage error: unknown option, more than two algorithms, unsupported language, a name that is not a Rakvor tool, mandate file missing, not UTF-8 or over 64 KiB, a folder that is not a case folder, `--case` of another case. | every command (unknown option); `assemble` |
| 3 | `assemble`: at least one run excluded or one medium- or high-severity signal, or the case folder fails verification (nothing written); a broken log, a failed case check, or (for `update-check`) a newer release. | `assemble`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Cancelled with Ctrl+C: the cancellation is in the audit log. | `assemble` |

## Where the outputs go

```mermaid
flowchart TB
    CASE["--case-dir CASE"] --> RUN["runs/rv-report/&lt;RUN-ID&gt;/"]
    RUN --> L["logs/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    RUN --> R["reports/<br/>expert-report.json/.LANG.html/.LANG.pdf<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-name/<br/>technical · summary · custody"]
    CASE --> CJ["case-log.jsonl<br/>run_started · run_finished"]
    CASE -. "read only" .-> O["runs/&lt;other tools&gt;/ · evidence/"]
```

Every output goes inside the case folder, under `<CASE>/runs/rv-report/<RUN-ID>/`; `--out` is accepted and ignored.
Every assembly is a new run folder. Keep the whole case folder: the run's log folder is the proof of what was read
and quoted.
