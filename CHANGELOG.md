# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Entries are generated from
[Conventional Commits](https://www.conventionalcommits.org/) by release-please and reviewed by a human.

## [0.4.2](https://github.com/Panacota96/rv-report/compare/v0.4.1...v0.4.2) (2026-12-30)


### Bug Fixes

* check a case the same way in every tool ([#35](https://github.com/Panacota96/rv-report/issues/35)) ([2bad181](https://github.com/Panacota96/rv-report/commit/2bad181fa855250064e8570df8427a7790f993b4))
* **gui:** end the audit log when the window closes during a run ([#44](https://github.com/Panacota96/rv-report/issues/44)) ([362dad3](https://github.com/Panacota96/rv-report/commit/362dad39fd990b6b007132219c453209e61de099))
* keep the review log and registered paths on the named folder ([#42](https://github.com/Panacota96/rv-report/issues/42)) ([acfaf32](https://github.com/Panacota96/rv-report/commit/acfaf321ea58114d1fd5b931316e3d51bc022e53))
* say what could not be read or was left out, and why ([#33](https://github.com/Panacota96/rv-report/issues/33)) ([2ce4dfc](https://github.com/Panacota96/rv-report/commit/2ce4dfccbfd9fc50dc8746913dfc0075f42e3d6d))

## [0.4.1](https://github.com/Panacota96/rv-report/compare/v0.4.0...v0.4.1) (2026-12-22)


### Bug Fixes

* report dead workers and failed guide launches ([#30](https://github.com/Panacota96/rv-report/issues/30)) ([e5f0813](https://github.com/Panacota96/rv-report/commit/e5f0813ae0742a144599e6b5a2eb2b39860e2756))

## [0.4.0](https://github.com/Panacota96/rv-report/compare/v0.3.4...v0.4.0) (2026-12-20)


### Features

* **gui:** in-app How to use help (R-045) ([#25](https://github.com/Panacota96/rv-report/issues/25)) ([b9465b4](https://github.com/Panacota96/rv-report/commit/b9465b4c8d1f8a31ce6cd88100d4e5bb6d51a629))


### Bug Fixes

* **core:** surface missing Triage files in evidence reports ([#29](https://github.com/Panacota96/rv-report/issues/29)) ([fcc3b3f](https://github.com/Panacota96/rv-report/commit/fcc3b3f8931f5a201d93adee0dd444f3433257f4))

## [0.3.4](https://github.com/Panacota96/rv-report/compare/v0.3.3...v0.3.4) (2026-12-15)


### Bug Fixes

* **core:** compare log paths case-insensitively on Windows (R-047) ([#24](https://github.com/Panacota96/rv-report/issues/24)) ([e41af1f](https://github.com/Panacota96/rv-report/commit/e41af1f22e49364ce169d7a5f8e37c6fc3a0e043))
* **gui:** open links in the browser ([#22](https://github.com/Panacota96/rv-report/issues/22)) ([7a213ba](https://github.com/Panacota96/rv-report/commit/7a213baab00ae0239f8e2ea58dffad658976404a))

## [0.3.3](https://github.com/Panacota96/rv-report/compare/v0.3.2...v0.3.3) (2026-12-08)


### Bug Fixes

* **deps:** bump serde_json to 1.0.157 for RUSTSEC-2026-0649/0650 (R-036) ([#20](https://github.com/Panacota96/rv-report/issues/20)) ([ff79627](https://github.com/Panacota96/rv-report/commit/ff79627163981c8c26fa99dddf7dc9de98b56344))
* **deps:** bump yanked pin-project-lite 0.2.17 to 0.2.19 (R-034) ([#18](https://github.com/Panacota96/rv-report/issues/18)) ([eb560c7](https://github.com/Panacota96/rv-report/commit/eb560c7420066743027f01ca9acc6e05d2f5c844))

## [0.3.2](https://github.com/Panacota96/rv-report/compare/v0.3.1...v0.3.2) (2026-11-25)


### Bug Fixes

* **trust:** accept leap seconds only at 23:59:60; test imprint and nonce bounds ([#15](https://github.com/Panacota96/rv-report/issues/15)) ([986eb1c](https://github.com/Panacota96/rv-report/commit/986eb1c71e1b42b743d910ea7ae752d08b2c7f1e))
* **trust:** reject malformed timestamp times instead of panicking; require the nonce ([#12](https://github.com/Panacota96/rv-report/issues/12)) ([92870ae](https://github.com/Panacota96/rv-report/commit/92870aedfebf8c3fc4386e75a0530d7c42a71adf))

## [0.3.1](https://github.com/Panacota96/rv-report/compare/v0.3.0...v0.3.1) (2026-11-24)


### Performance Improvements

* **verify:** stream the audit log instead of holding every entry ([#10](https://github.com/Panacota96/rv-report/issues/10)) ([914ec6d](https://github.com/Panacota96/rv-report/commit/914ec6d452ba2706ee19a32c45b28ce8b0a3605c))

## [0.3.0](https://github.com/Panacota96/rv-report/compare/v0.2.0...v0.3.0) (2026-11-21)


### Features

* **update:** check for a newer release (update-check, start-up banner) ([#8](https://github.com/Panacota96/rv-report/issues/8)) ([d8a97c3](https://github.com/Panacota96/rv-report/commit/d8a97c3793a1d07379807ab35e34472dc03377df))

## [0.2.0](https://github.com/Panacota96/rv-report/compare/v0.1.0...v0.2.0) (2026-11-19)


### Features

* RV Report v0.1 — expert report assembled from a verified case ([#7](https://github.com/Panacota96/rv-report/issues/7)) ([616ad02](https://github.com/Panacota96/rv-report/commit/616ad025a1e8c3560a158550057cf5c01e11bf8c))


### Bug Fixes

* **core:** late audit entries and redirected run folders cannot hide an edited output ([b5e2e73](https://github.com/Panacota96/rv-report/commit/b5e2e73ac6b365d230e160dc5c64caeef55f25fb))
* **core:** re-hash the outputs a run's audit log records in verify-log and verify-case ([7a7a848](https://github.com/Panacota96/rv-report/commit/7a7a848ef86fc46b3c842f428ca26dae7cbcc6f5))
* verify-log and verify-case re-hash the outputs the audit log records ([c841655](https://github.com/Panacota96/rv-report/commit/c84165570b110a95a561711b84d7d28124e6e098))

## [Unreleased]

### Added
- `rv-report assemble`: one expert report (dictamen pericial, Colombia; rapport d'expertise, France) from the
  verified runs of a case folder, as JSON (`rakvor.expert-report/1`) + HTML + signed PDF in EN/ES/FR: identification,
  mandate, evidence and custody, method per tool, results quoted verbatim, RV Timeline summary, limitations, what
  was not examined, annexes, declaration template; draft until `--final`; every legal reference "to be verified".
- Verify before quote: runs that fail verification are excluded with their reason and never quoted.
- GUI: case folder picker, read-only section preview, generation, audited `ui_*` actions.
- Sample case written by the released Rakvor tools; end-to-end and tampering tests.
- Project scaffolded with rakvor-tool-forge (rust profile) on 2026-11-11.
