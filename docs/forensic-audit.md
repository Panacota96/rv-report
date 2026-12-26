# Forensic audit trail

Everything RV Report does is written to `<CASE>/runs/rv-report/<RUN-ID>/logs/` (an assembly always runs inside
the case folder it reads). The folder is designed so that a second
examiner, months later, can check **what was done, to which files, by whom, with which tool version**, and
whether the record was changed in a way its chain and anchors detect.

| File | Content |
| --- | --- |
| `audit.jsonl` | One JSON object per action, hash-chained (authoritative) |
| `audit.log` | The same actions as readable text (convenience copy) |
| `hashes.csv` | Hash register: `index,path,size,<algo1>[,<algo2>],status,error` |
| `environment.json` | Tool version, compiler, target, every dependency version, OS, host, OS user, working folder, command line |

## The hash chain

```mermaid
flowchart LR
    G["GENESIS<br/>000…000"] --> E1
    E1["#1 run_started<br/>prev = GENESIS<br/>entry_hash = H1"] --> E2
    E2["#2 environment_recorded<br/>prev = H1<br/>entry_hash = H2"] --> E3
    E3["#3 inputs_resolved<br/>prev = H2<br/>entry_hash = H3"] --> EN["… #N run_finished"]
```

Each entry has: `seq`, `ts_utc`, `run_id`, `actor`, `action`, optional `item`, `details`,
`prev_entry_hash`, `entry_hash`.

```text
entry_hash = SHA-256( canonical JSON of the entry without "entry_hash" )
canonical  = keys sorted at every level, no spaces, UTF-8, integers only
             (Python: json.dumps(e, sort_keys=True, separators=(",", ":"), ensure_ascii=False))
```

Editing a value changes that entry's hash; deleting or re-ordering breaks `seq` and `prev_entry_hash`.
Verify with either implementation:

```bash
rv-report verify-log <CASE>/runs/rv-report/<RUN-ID>/logs          # exit 0 intact, 3 broken, truncated or an output changed
python tests/verify_chain.py <CASE>/runs/rv-report/<RUN-ID>/logs   # independent re-implementation (chain + hashes.csv + recorded outputs)
```

> The chain proves the log is **internally consistent**. On its own it does not prove *when* it was written —
> that is what the trusted timestamp below adds — nor that it is *complete*: removing the last entries leaves a
> shorter chain that is still valid. Storing the final `entry_hash` (printed in the statistics report) in your
> case management system remains good practice.

### Truncation: what anchors the end of the log

A chain cannot vouch for its own length, so `verify-log` compares the end of the log with the records kept
**outside** it:

```mermaid
flowchart LR
    L["audit.jsonl<br/>entries #1 … #N"] --> V{"verify-log"}
    T["timestamp-K.json + .tsr<br/>covers_seq K, head = hash of #K"] --> V
    C["case-log.jsonl run_finished<br/>audit_entries M, audit_head"] --> V
    V -->|"#K or #M missing, or another hash"| B["BROKEN: truncated (exit 3)"]
    V -->|"no entries"| B
    V -->|"the records agree"| O["OK + which entries are anchored"]
    V -->|"no timestamp, not in a case"| N["OK + 'truncation not detectable<br/>without a timestamp or case record'"]
```

| Record | Where | What `verify-log` checks |
| --- | --- | --- |
| RFC 3161 timestamp | `timestamp-<K>.json` / `.tsr` next to the log | entry `#K` still exists and its `entry_hash` is the head the token signs; every `timestamp_obtained` entry still has its token file |
| Case log | `<CASE>/case-log.jsonl`, for a run in `<CASE>/runs/<tool>/<RUN-ID>/logs` | `run_finished` of this run records `audit_entries` and `audit_head`: entry `#M` exists with that hash, and only `timestamp_obtained` follows it |

The output names the last anchored entry. A timestamp anchors entries only with `--tsa-ca`: anyone can make a token
with a certificate of their own, so without a trusted list the output says `truncation not excluded`. A standalone run timestamps the head **before** writing
`timestamp_obtained`, `statistics_report_written` and `run_finished`, so those 3 entries are reported as
"cannot be proven complete"; a run in a case folder is anchored to its last entry by the case log. Without either
record `verify-log` prints `truncation not detectable without a timestamp or case record` (exit 0: nothing
contradicts the log, but nothing vouches for its length). Deleting the timestamp files **and** the entries that
refer to them is detectable only through the case log or a head kept elsewhere.

### Recorded outputs: the files the log vouches for

The chain detects an edited, deleted or reordered *digest* entry in the log; it does not show that the files the digests describe still
have them. `verify-log` (and `verify-case`, for every run) therefore re-hashes every output file the log records
and compares it with every digest recorded for it ([src/core/src/outputs.rs](../src/core/src/outputs.rs), shared
byte-identical by every Rakvor tool):

```mermaid
flowchart LR
    A["audit.jsonl (chain intact)"] --> R["recorded files<br/>path → digests; the latest entry wins"]
    R --> S{"safe relative path,<br/>inside the run folder?"}
    S -- no --> X["problem: rejected, not read"]
    S -- yes --> E{"exists, regular file?"}
    E -- no --> M["problem: missing / replaced"]
    E -- yes --> H{"every recorded<br/>digest equal?"}
    H -- no --> C["problem: changed (named, both digests)"]
    H -- yes --> V["verified"]
```

| Entry | File (run folder) |
| --- | --- |
| `environment_recorded`, `hash_register_written` | `logs/environment.json`, `logs/hashes.csv` |
| `item_reports_written` | `reports/<folder>/<file>` for every file of the item |
| `statistics_report_written` | `reports/statistics.json` and every `statistics.<LANG>.html/.pdf` |
| `timestamp_obtained` | not re-hashed here: the token is checked by the timestamp verification below |

A standalone run's folders are `<OUT>/logs/<RUN-ID>` and `<OUT>/reports/<RUN-ID>` (each its own boundary); a
case run's are `<CASE>/runs/<tool>/<RUN-ID>/logs` and `/reports` (the run folder is the boundary). A recorded path
that is absolute, contains `..`, a drive, `\` or `:`, or resolves outside the boundary through a symlink or
junction is rejected and never read. Output: `outputs: N verified of M recorded (algorithms)`, then any file not
re-hashed with the reason. Files the run never recorded (added to the folder later) are not checked, and the
human-readable `audit.log` is a copy that nothing vouches for: read `audit.jsonl`.

## Trusted timestamp (RFC 3161)

Every run asks a Time-Stamp Authority (TSA) to sign the chain head **just before the statistics report** is
written, so the report can show the result. Default TSA: `http://timestamp.digicert.com` (`--tsa-url` to change).

```mermaid
sequenceDiagram
    participant T as rv-report
    participant L as audit.jsonl
    participant A as TSA (RFC 3161)
    T->>L: … item_reports_written (entry #N)
    T->>A: entry_hash of #N (the head, a SHA-256) + nonce
    alt reachable
        A-->>T: signed token (genTime)
        T->>L: timestamp_obtained (covers_seq N, gen_time, tsa, token_sha256)
    else offline
        T->>L: timestamp_pending (reason) — warning on the statistics report
        Note over T: later: rv-report timestamp logs/RUN-ID
    end
    T->>L: statistics_report_written · run_finished
```

- The token is stored next to the log: `timestamp-<N>.tsr` (DER) and `timestamp-<N>.json` (readable summary).
- Offline or air-gapped: the run still completes. When the network is back, `rv-report timestamp <log folder>`
  re-verifies the chain and appends `timestamp_obtained` — earlier entries are never rewritten.
- A token whose signature does not verify when it arrives is not kept; the timestamp stays pending. Only RSA
  signatures are supported: with an authority that signs otherwise it stays pending every time.
- The TSA receives the chain head itself: the `entry_hash` of entry `#N` (already a SHA-256 digest) is the
  message imprint of the request (hash algorithm SHA-256); it is not hashed a second time.
- `verify-log` checks each token: imprint = stored head, and entry `#N` still exists with that hash (a missing
  entry `#N` is reported as truncation), and the TSA's CMS signature (ESS signing-certificate, message digest,
  RSA signature, critical `timeStamping`-only key usage); `verify-case` does the same for every run. The tokens
  come from the log's `timestamp_obtained` entries: a recorded token whose `.tsr` or `.json` is missing is a
  problem, never a skipped check.
- The TSA certificate chain is validated only with `--tsa-ca <CA bundle>` (`verify-log` and `verify-case`, at genTime); without it
  the output says "chain not checked". Revocation is never checked.
- Independent signature/chain check: `openssl ts -verify -digest <head> -in timestamp-<N>.tsr -CAfile <TSA chain>`.
  It does not check revocation (no CRL supplied, no OCSP query): establish the TSA certificate's revocation
  status separately from CRL/OCSP evidence covering genTime (e.g. `openssl verify -crl_check -CRLfile <crl>
  -attime <genTime-epoch> …`, or `rv-certcheck analyze --crl/--ocsp`).
- `--no-timestamp` (or `RV_NO_TIMESTAMP=1`) disables it; tests use a local TSA (`tests/fake_tsa.py`).
- **Limitation:** a timestamp proves the log existed at that time, not that its content is true.

> **CRL dates and `-attime`.** OpenSSL applies `-attime` to the CRL as well, so `openssl verify -crl_check -attime <genTime-epoch>` only works with a CRL whose `thisUpdate`–`nextUpdate` interval contains genTime; a CRL issued after genTime fails with "CRL is not yet valid". To use a later CRL as evidence, check its signature (`openssl crl -in tsa-ca.crl -CAfile <TSA root.pem> -noout -verify`), then look up the TSA certificate's serial in it (`openssl crl -in tsa-ca.crl -noout -text`): absent, or listed with a revocation date after genTime, means not revoked at genTime. A CA may drop expired certificates from its CRLs, so for a TSA certificate that has since expired an absent serial is not conclusive: use a CRL from before its expiry, or an OCSP response archived at stamping time.

## Signed PDF reports

`--sign-cert examiner.p12` (GUI: *3. Trust → Signing certificate*) signs every PDF — the expert report, statistics,
technical, summary and custody — with **your own** certificate. The password comes from the environment variable named by
`--sign-pass-env` (default `RV_SIGN_PASSWORD`) or an interactive prompt; it is never written to any log.
The log records `signing_certificate_loaded` with the certificate subject and SHA-256 fingerprint; a wrong password
stops the run (`run_failed`, exit 1) before any evidence is read. HTML and JSON reports are not signed: their
digests are in the audit chain, which is timestamped.

## Chain-of-custody form per item

`--jurisdiction co` (default) writes, for each item, a Colombian *registro de cadena de custodia* in Spanish
(fields of the Fiscalía manual, Ley 906 de 2004); `--jurisdiction fr` a French *fiche de scellé / suivi* in French
(Code de procédure pénale art. 156 ff.). An English version is always added. The form is pre-filled from the run
(case, item, size, both digests, UTC times, tool, examiner, audit entries) and leaves signature lines for the
physical transfers. This is a working aid, not legal advice: check it against the current official form.

## Actions recorded

| Action | When | Key details |
| --- | --- | --- |
<!-- forge:domain -->
| `run_started` | first | tool, version, frontend, purpose `expert_report`, algorithms, langs, case, `report` {structure, requested_jurisdiction, examiner_id, mandate path, include/exclude tools, final} |
| `case_linked` | second | case id, run folder, case-log entry that announced the run, registry digest, jurisdiction |
| `ui_*` | GUI only, before the run | case folder, structure, languages, examiner, mandate (name + SHA-256), tool filters, final, hashes, timestamp, certificate, preview built, start clicked |
| `environment_recorded` | | digests of `environment.json` |
| `signing_certificate_loaded` | with `--sign-cert` | subject, SHA-256 fingerprint (never the password) |
| `report_marked_final` | with `--final` | actor, examiner id, time |
| `mandate_read` | with `--mandate` | file name, bytes, SHA-256 (the text is in the report, not in the log) |
| `run_skipped` | each skipped run | tool, version, run folder, reason `self`, `verification`, `tool_filter`, `superseded` |
| `run_verified` | each verified run | audit entries and head, outputs verified of recorded; `review_log_problem` when the run's log of later viewing (`review.jsonl`) does not verify |
| `run_excluded` | each run that fails verification or whose results cannot be read | reason (`unreadable`, `chain_broken`, `not_finished`, `digest_mismatch`, `timestamp_invalid`, `unknown_format`) and detail |
| `run_quoted` | each verified run used | items, findings quoted, every source file with its SHA-256 |
| `report_assembled` | | structure, sections, status, totals, RV Report's signal codes, timeline run used |
| `hash_register_written` | | digests of `hashes.csv` (the files read) |
| `output_written` | each expert-report file | `expert-report.json` / `.<lang>.html` / `.<lang>.pdf`, bytes, digests, signed |
| `item_assembled` | each registered item | evidence id, runs and findings quoted, custody rows, signals |
| `item_reports_written` | each item | digests of every report file |
| `timestamp_obtained` / `timestamp_pending` | | RFC 3161 token of the chain head |
| `statistics_report_written` | | digests of statistics files |
| `run_cancelled`, `run_finished` / `run_failed` | last | totals, severities, elapsed |
<!-- /forge:domain -->

## Evidence handling

```mermaid
flowchart LR
    O[("Original media")] -->|write blocker + imaging tool| C[("Verified working copy")]
    C -->|"tools of the case (read-only)"| K0[("Case folder<br/>runs + registry")]
    K0 -->|"verified outputs only"| T["RV Report"]
    T --> L["logs/"]
    T --> R["reports/"]
    L & R --> K["Case file<br/>(keep together)"]
```

<!-- forge:domain -->
- RV Report never opens the evidence: it reads only the case folder's records and the outputs each tool run
  recorded with a digest, after verifying them ([case-folder.md](case-folder.md)).
- Every file it reads is listed in `hashes.csv`; symbolic links or junctions leading out of the case are refused.
- It writes only its own run folder and two case-log entries. The tool does not replace imaging tools or write
  blockers: the evidence was handled by the tools whose runs it quotes.
<!-- /forge:domain -->

## Mapping to ISO/IEC 27037:2012

| 27037 principle / activity | How RV Report supports it |
| --- | --- |
| Auditability (5.3.2) | Every action logged with actor, UTC time and chain hash; `verify-log` checks the chain and its end against the timestamp and the case log, and re-hashes every output the log records |
| Repeatability (5.3.3) | `environment.json` records exact tool and dependency versions; same input → same hashes |
| Reproducibility (5.3.4) | Independent verifier (`tests/verify_chain.py`), standard algorithms, and a second implementation of the tool (the other profile) that numbers, hashes and verifies identically |
| Justifiability (5.3.5) | Every finding states what it shows and what it does **not** prove; limitations in every report |
| Preservation (7.1.4) | Evidence never opened; every file read and every report produced hashed and logged |
| Documentation / chain of custody | Hash register, reports, and log folder form the record of the examination |

Colombian practice (Ley 906 de 2004, Manual de cadena de custodia) and French practice (Code de procédure
pénale, art. 156 ff. for expertise) both expect the examiner to document the method and preserve integrity;
the log folder plus the reports are that documentation for this step of the examination.
