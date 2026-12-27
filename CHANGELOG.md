## [1.50.1](https://github.com/benelabs/crucible/compare/v1.50.0...v1.50.1) (2026-12-27)

### Bug Fixes

* harden Crucible production and contract panels ([#1601](https://github.com/benelabs/crucible/issues/1601)) ([1cab85c](https://github.com/benelabs/crucible/commit/1cab85c8fbfe840731faa9a8fd1fbc0bc11a53e1))

## [1.50.0](https://github.com/benelabs/crucible/compare/v1.49.0...v1.50.0) (2026-12-24)

### Features

* add per-test cost snapshot tolerance overrides, token burn & advance_time coverage, and access-controlled treasury example ([#1513](https://github.com/benelabs/crucible/issues/1513), [#1514](https://github.com/benelabs/crucible/issues/1514), [#1518](https://github.com/benelabs/crucible/issues/1518), [#1533](https://github.com/benelabs/crucible/issues/1533)) ([#1568](https://github.com/benelabs/crucible/issues/1568)) ([a1b0902](https://github.com/benelabs/crucible/commit/a1b0902d55c5aa016fbd42a7dbdb90912dc6937f))

## [1.49.0](https://github.com/benelabs/crucible/compare/v1.48.0...v1.49.0) (2026-12-24)

### Features

* harden production-ready dashboard workflows ([#1581](https://github.com/benelabs/crucible/issues/1581)) ([e724858](https://github.com/benelabs/crucible/commit/e724858d5d57b42b5ec80bb68c2062648ddd4a29))

## [1.48.0](https://github.com/benelabs/crucible/compare/v1.47.0...v1.48.0) (2026-12-24)

### Features

* **frontend:** harden analysis errors, onboarding, feed ([#1421](https://github.com/benelabs/crucible/issues/1421)-[#1424](https://github.com/benelabs/crucible/issues/1424)) ([#1583](https://github.com/benelabs/crucible/issues/1583)) ([7d39aad](https://github.com/benelabs/crucible/commit/7d39aadddcd81df3c7116d07291df89f2fa34252))

## [1.47.0](https://github.com/benelabs/crucible/compare/v1.46.1...v1.47.0) (2026-12-24)

### Features

* **frontend:** WS validation, offline storage hardening, typed API client, i18n fix ([#1585](https://github.com/benelabs/crucible/issues/1585)) ([79b87ef](https://github.com/benelabs/crucible/commit/79b87ef26345696a58a3a918b8bd43480935fac5)), closes [#1410](https://github.com/benelabs/crucible/issues/1410) [#1409](https://github.com/benelabs/crucible/issues/1409) [#1406](https://github.com/benelabs/crucible/issues/1406) [#1408](https://github.com/benelabs/crucible/issues/1408)

## [1.46.1](https://github.com/benelabs/crucible/compare/v1.46.0...v1.46.1) (2026-12-24)

### Bug Fixes

* **frontend:** service worker, auth handling, CSP headers, and RSC dashboard error state ([#1586](https://github.com/benelabs/crucible/issues/1586)) ([0fdda31](https://github.com/benelabs/crucible/commit/0fdda31f3086a0e67a3e8d0bd38c50ce8898d0eb)), closes [#1407](https://github.com/benelabs/crucible/issues/1407) [#1425](https://github.com/benelabs/crucible/issues/1425) [#1411](https://github.com/benelabs/crucible/issues/1411) [#1412](https://github.com/benelabs/crucible/issues/1412)

## [1.46.0](https://github.com/benelabs/crucible/compare/v1.45.0...v1.46.0) (2026-12-24)

### Features

* **frontend:** tablist nav, lazy tabs, typed state ([#1595](https://github.com/benelabs/crucible/issues/1595)) ([5ebbd7b](https://github.com/benelabs/crucible/commit/5ebbd7b371047d0c1ce8b33d26bd25382ecee56d))

## [1.45.0](https://github.com/benelabs/crucible/compare/v1.44.2...v1.45.0) (2026-12-23)

### Features

* **frontend:** explorer fallback, e2e, CI and panel states ([#1584](https://github.com/benelabs/crucible/issues/1584)) ([7b5ba4c](https://github.com/benelabs/crucible/commit/7b5ba4cbe35974342a32ef002c0f0cdbb4ce1349))

## [1.44.2](https://github.com/benelabs/crucible/compare/v1.44.1...v1.44.2) (2026-12-23)

### Bug Fixes

* **frontend:** break connect/subscription dependency cycle in useWebSocketEventStream ([#1596](https://github.com/benelabs/crucible/issues/1596)) ([67e225c](https://github.com/benelabs/crucible/commit/67e225c7e66991c8eef20645ea13c6271c599744))

## [1.44.1](https://github.com/benelabs/crucible/compare/v1.44.0...v1.44.1) (2026-12-22)

### Bug Fixes

* **frontend:** replace random gas estimates with deterministic API data ([#1597](https://github.com/benelabs/crucible/issues/1597)) ([774df7a](https://github.com/benelabs/crucible/commit/774df7a096986fefd893f2881ed03c622871159d))

## [1.44.0](https://github.com/benelabs/crucible/compare/v1.43.0...v1.44.0) (2026-12-19)

### Features

* add cost, upgrade, account, and event helpers ([#1573](https://github.com/benelabs/crucible/issues/1573)) ([87b6f46](https://github.com/benelabs/crucible/commit/87b6f46797be4eb0bfc6f3085500b1915c3d08f6))
* **backend:** make idempotency route-configurable, add GraphQL auth limits, fix Content-Type MIME parsing, accept real profiling payloads ([#1579](https://github.com/benelabs/crucible/issues/1579)) ([31f38d8](https://github.com/benelabs/crucible/commit/31f38d8420e808dfb598a43d84c8282fbcafec17)), closes [#1445](https://github.com/benelabs/crucible/issues/1445) [#1446](https://github.com/benelabs/crucible/issues/1446) [#1447](https://github.com/benelabs/crucible/issues/1447) [#1448](https://github.com/benelabs/crucible/issues/1448) [#1447](https://github.com/benelabs/crucible/issues/1447) [#1448](https://github.com/benelabs/crucible/issues/1448)
* **frontend:** add admin guards, docs viewer, and resilient reconnects ([#1575](https://github.com/benelabs/crucible/issues/1575)) ([80ffc6d](https://github.com/benelabs/crucible/commit/80ffc6de0bbda1ad6237b78b8627095b6392b68b))

### Bug Fixes

* **docs:** consolidate OpenAPI definitions, add ADR template, document issue triage, and add contract lifecycle integration test ([#1578](https://github.com/benelabs/crucible/issues/1578)) ([911fb41](https://github.com/benelabs/crucible/commit/911fb418aa3c3ad168be08e0cb60a87f6efec0cf)), closes [#1449](https://github.com/benelabs/crucible/issues/1449) [#1559](https://github.com/benelabs/crucible/issues/1559) [#1561](https://github.com/benelabs/crucible/issues/1561) [#1562](https://github.com/benelabs/crucible/issues/1562)

## [1.43.0](https://github.com/benelabs/crucible/compare/v1.42.0...v1.43.0) (2026-12-19)

### Features

* add checklist ([#1576](https://github.com/benelabs/crucible/issues/1576)) ([3b258d8](https://github.com/benelabs/crucible/commit/3b258d8d0cd8a14a22ba2dcdda9eb054939f4c6f))

## [1.42.0](https://github.com/benelabs/crucible/compare/v1.41.0...v1.42.0) (2026-12-19)

### Features

* **backend:** add audit_logs migration, ordered ws broadcast, p95/p99 histograms, and session cleanup ([#1572](https://github.com/benelabs/crucible/issues/1572)) ([ba0d79c](https://github.com/benelabs/crucible/commit/ba0d79c48de28b268b6c0065ed847150f34902ad))

## [1.41.0](https://github.com/benelabs/crucible/compare/v1.40.0...v1.41.0) (2026-12-19)

### Features

* **backend:** add pool metrics, graceful request draining, request ID propagation, and OpenAPI response validation ([#1523](https://github.com/benelabs/crucible/issues/1523), [#1524](https://github.com/benelabs/crucible/issues/1524), [#1525](https://github.com/benelabs/crucible/issues/1525), [#1526](https://github.com/benelabs/crucible/issues/1526)) ([#1567](https://github.com/benelabs/crucible/issues/1567)) ([eb84008](https://github.com/benelabs/crucible/commit/eb840088aa73f6d4942f621bb9b49b045029660d))

## [1.40.0](https://github.com/benelabs/crucible/compare/v1.39.0...v1.40.0) (2026-12-19)

### Features

* add per-test cost snapshot tolerance overrides, token burn & advance_time coverage, and access-controlled treasury example ([#1513](https://github.com/benelabs/crucible/issues/1513), [#1514](https://github.com/benelabs/crucible/issues/1514), [#1518](https://github.com/benelabs/crucible/issues/1518), [#1533](https://github.com/benelabs/crucible/issues/1533)) ([#1569](https://github.com/benelabs/crucible/issues/1569)) ([1cbd841](https://github.com/benelabs/crucible/commit/1cbd841023ad550b8507c6d4de44a7bbd6a5a50d))

## [1.39.0](https://github.com/benelabs/crucible/compare/v1.38.0...v1.39.0) (2026-12-19)

### Features

* **examples:** add vesting snapshots, reentrancy guard, upgradeable and factory contracts ([#1570](https://github.com/benelabs/crucible/issues/1570)) ([5f0ef45](https://github.com/benelabs/crucible/commit/5f0ef453d77df9e72d6a0d7eadcde12022c44658))

## [1.38.0](https://github.com/benelabs/crucible/compare/v1.37.5...v1.38.0) (2026-12-19)

### Features

* **examples:** add multisig wallet, rent optimization, event-indexed query, and rate-limited faucet ([#1571](https://github.com/benelabs/crucible/issues/1571)) ([1281aaf](https://github.com/benelabs/crucible/commit/1281aaf51ebd4783240c0a3940039f53de4a1c93))

## [1.37.5](https://github.com/benelabs/crucible/compare/v1.37.4...v1.37.5) (2026-12-18)

### Bug Fixes

* capture inner contract events, track account nonces, normalize IPv6 rate-limit keys, and add API key rotation ([#1521](https://github.com/benelabs/crucible/issues/1521), [#1522](https://github.com/benelabs/crucible/issues/1522), [#1527](https://github.com/benelabs/crucible/issues/1527), [#1528](https://github.com/benelabs/crucible/issues/1528)) ([#1566](https://github.com/benelabs/crucible/issues/1566)) ([0a8f633](https://github.com/benelabs/crucible/commit/0a8f63359050f1652373727eaa87adf5bc1153c8))

## [1.37.4](https://github.com/benelabs/crucible/compare/v1.37.3...v1.37.4) (2026-12-17)

### Bug Fixes

* **contracts:** use checked arithmetic for treasury balances, fees and repayments ([#1563](https://github.com/benelabs/crucible/issues/1563)) ([9bd6392](https://github.com/benelabs/crucible/commit/9bd63928c169176f1ded0c60829b577490ae72dd)), closes [#1478](https://github.com/benelabs/crucible/issues/1478)

## [1.37.3](https://github.com/benelabs/crucible/compare/v1.37.2...v1.37.3) (2026-12-15)

### Bug Fixes

* add options protocol and stabilize backend paths ([6dd882e](https://github.com/benelabs/crucible/commit/6dd882e3b8696ee07f91dfb4b991ed831df4335e))

## [1.37.2](https://github.com/benelabs/crucible/compare/v1.37.1...v1.37.2) (2026-11-26)

### Bug Fixes

* harden release profiles and token amount validation ([#1461](https://github.com/benelabs/crucible/issues/1461) [#1466](https://github.com/benelabs/crucible/issues/1466) [#1468](https://github.com/benelabs/crucible/issues/1468) [#1470](https://github.com/benelabs/crucible/issues/1470)) ([1ddb22e](https://github.com/benelabs/crucible/commit/1ddb22ef66ba741916d0c9eaa0ab441d8b965b89))

## [1.37.1](https://github.com/benelabs/crucible/compare/v1.37.0...v1.37.1) (2026-11-26)

### Bug Fixes

* validate packed governance fields and harden insurance initialization ([#1482](https://github.com/benelabs/crucible/issues/1482) [#1483](https://github.com/benelabs/crucible/issues/1483)) ([fca6359](https://github.com/benelabs/crucible/commit/fca63599b93576f7aa22ddf011048c06438b1be0))

## [1.37.0](https://github.com/benelabs/crucible/compare/v1.36.20...v1.37.0) (2026-11-26)

### Features

* drive sandbox limits from config and validate hostile WASM ([#1457](https://github.com/benelabs/crucible/issues/1457) [#1452](https://github.com/benelabs/crucible/issues/1452) [#1453](https://github.com/benelabs/crucible/issues/1453) [#1454](https://github.com/benelabs/crucible/issues/1454)) ([9ac5038](https://github.com/benelabs/crucible/commit/9ac5038c0d4007e2db31526aad7e3a0e0cf397d5))

## [1.36.20](https://github.com/benelabs/crucible/compare/v1.36.19...v1.36.20) (2026-11-26)

### Bug Fixes

* lint migrations, unify API errors, and authenticate contract initialization ([#1455](https://github.com/benelabs/crucible/issues/1455) [#1456](https://github.com/benelabs/crucible/issues/1456) [#1484](https://github.com/benelabs/crucible/issues/1484) [#1485](https://github.com/benelabs/crucible/issues/1485)) ([872c417](https://github.com/benelabs/crucible/commit/872c4176a7b391108e5f8cce8534c8e219fef26b))

## [1.36.19](https://github.com/benelabs/crucible/compare/v1.36.18...v1.36.19) (2026-11-26)

### Bug Fixes

* align production-readiness claims and harden contract test boundaries ([#1458](https://github.com/benelabs/crucible/issues/1458) [#1459](https://github.com/benelabs/crucible/issues/1459) [#1460](https://github.com/benelabs/crucible/issues/1460) [#1463](https://github.com/benelabs/crucible/issues/1463)) ([d81ddbe](https://github.com/benelabs/crucible/commit/d81ddbe4168bbc50a03f2a4d91f2a01961916070))

## [1.36.18](https://github.com/benelabs/crucible/compare/v1.36.17...v1.36.18) (2026-11-23)

### Bug Fixes

* **contracts:** replace mock ZK verifier with real BN254 Groth16 verification ([e3a6823](https://github.com/benelabs/crucible/commit/e3a6823f3cb2c324c3c856cd43dabeb06b206c56)), closes [#1486](https://github.com/benelabs/crucible/issues/1486)

## [1.36.17](https://github.com/benelabs/crucible/compare/v1.36.16...v1.36.17) (2026-11-23)

### Bug Fixes

* **ci:** make backend CI verify tests, lints, and SQLx drift ([e92759e](https://github.com/benelabs/crucible/commit/e92759e1b0bdf106bcd0ec2f63da0acad839b623)), closes [#1490](https://github.com/benelabs/crucible/issues/1490)

## [1.36.16](https://github.com/benelabs/crucible/compare/v1.36.15...v1.36.16) (2026-11-21)

### Bug Fixes

* **macros:** normalize parameter bindings in quickcheck macro ([#1063](https://github.com/benelabs/crucible/issues/1063)) ([5f1e498](https://github.com/benelabs/crucible/commit/5f1e498ebc0ff1832989be46e118952ced50cdcf)), closes [#pat](https://github.com/benelabs/crucible/issues/pat) [#ident](https://github.com/benelabs/crucible/issues/ident)

## [1.36.15](https://github.com/benelabs/crucible/compare/v1.36.14...v1.36.15) (2026-10-25)

### Bug Fixes

* **backend:** repair test regressions introduced by merged PRs ([#1370](https://github.com/benelabs/crucible/issues/1370)) ([c750b22](https://github.com/benelabs/crucible/commit/c750b22e7347e42beb7d679a50ef86a3253d68db)), closes [#1366](https://github.com/benelabs/crucible/issues/1366) [#1369](https://github.com/benelabs/crucible/issues/1369)

## [1.36.14](https://github.com/benelabs/crucible/compare/v1.36.13...v1.36.14) (2026-10-25)

### Bug Fixes

* **backend:** repair compilation errors introduced by recent merged PRs ([#1369](https://github.com/benelabs/crucible/issues/1369)) ([74312ab](https://github.com/benelabs/crucible/commit/74312ab9b6e73ec7785c16ea1c85c2ca583d308e))

## [1.36.13](https://github.com/benelabs/crucible/compare/v1.36.12...v1.36.13) (2026-10-25)

### Bug Fixes

* **governance:** prevent self-delegation state anomaly in delegate_voting_power ([7d6d7e7](https://github.com/benelabs/crucible/commit/7d6d7e7ce444584c62ce6bd2790c431e7c4127a3))
* **macros:** hygienically qualify MockEnv and contract client initializer bindings ([#1070](https://github.com/benelabs/crucible/issues/1070)) ([fe02508](https://github.com/benelabs/crucible/commit/fe02508d879ddca5f8ac5c95810ef151a918da68))

## [1.36.12](https://github.com/benelabs/crucible/compare/v1.36.11...v1.36.12) (2026-10-25)

### Bug Fixes

* **auth:** Incomplete Session Invalidation on User Suspension or Role Revocation  ([#1300](https://github.com/benelabs/crucible/issues/1300)) ([181fdd2](https://github.com/benelabs/crucible/commit/181fdd2a53aaf416c0f12b4113469c8b6d71091f)), closes [#1166](https://github.com/benelabs/crucible/issues/1166)
* **macros:** preserve syn error cause and chain diagnostics in parse_fixture_args ([#1069](https://github.com/benelabs/crucible/issues/1069)) ([e58ba87](https://github.com/benelabs/crucible/commit/e58ba87830e54d031730978dd3659fecec29f98a))

## [1.36.11](https://github.com/benelabs/crucible/compare/v1.36.10...v1.36.11) (2026-10-23)

### Bug Fixes

* **contracts:** verify soroban wasm export signatures on compile ([#1153](https://github.com/benelabs/crucible/issues/1153)) ([#1338](https://github.com/benelabs/crucible/issues/1338)) ([704710d](https://github.com/benelabs/crucible/commit/704710dd5842fee9c98b6f477af4ce39055662ff))

## [1.36.10](https://github.com/benelabs/crucible/compare/v1.36.9...v1.36.10) (2026-10-23)

### Bug Fixes

* **indexer:** stream historical events through bounded channel with chunked database inserts ([#1179](https://github.com/benelabs/crucible/issues/1179)) ([#1352](https://github.com/benelabs/crucible/issues/1352)) ([d9bd9a5](https://github.com/benelabs/crucible/commit/d9bd9a58c4359f3c0e38620d2d24181a593c8230))
* **vault:** implement in-memory secret cache with memory zeroization and logging protection ([#1253](https://github.com/benelabs/crucible/issues/1253)) ([#1361](https://github.com/benelabs/crucible/issues/1361)) ([6aff996](https://github.com/benelabs/crucible/commit/6aff996107db82dd2d8b099de800a8d8339c8f15))

## [1.36.9](https://github.com/benelabs/crucible/compare/v1.36.8...v1.36.9) (2026-10-23)

### Bug Fixes

* **alerts:** enforce 5-minute sliding-window deduplication on ingested alerts ([#1152](https://github.com/benelabs/crucible/issues/1152)) ([#1348](https://github.com/benelabs/crucible/issues/1348)) ([98ecdb5](https://github.com/benelabs/crucible/commit/98ecdb52e99fca6412d54626d4cc2bd68f670620))

## [1.36.8](https://github.com/benelabs/crucible/compare/v1.36.7...v1.36.8) (2026-10-23)

### Bug Fixes

* **admin:** invalidate sessions, blacklist tokens, and broadcast revocation on user suspension ([#1150](https://github.com/benelabs/crucible/issues/1150)) ([#1347](https://github.com/benelabs/crucible/issues/1347)) ([434b450](https://github.com/benelabs/crucible/commit/434b4507a6670e3b7f4c6551002edc164c498079))

## [1.36.7](https://github.com/benelabs/crucible/compare/v1.36.6...v1.36.7) (2026-10-23)

### Bug Fixes

* **sandbox:** enforce CPU instruction fuel metering and map fuel exhaustion ([#1138](https://github.com/benelabs/crucible/issues/1138)) ([#1343](https://github.com/benelabs/crucible/issues/1343)) ([db171fb](https://github.com/benelabs/crucible/commit/db171fbd80d0ecaf2be1749ddfb3554034c4efcc))
* **webhook:** protect against DNS rebinding SSRF via public IP pinning and explicit Host header ([#1182](https://github.com/benelabs/crucible/issues/1182)) ([#1345](https://github.com/benelabs/crucible/issues/1345)) ([b7becd9](https://github.com/benelabs/crucible/commit/b7becd9436e1f2ea03726209ffe36518cbc66b66))

## [1.36.6](https://github.com/benelabs/crucible/compare/v1.36.5...v1.36.6) (2026-10-23)

### Bug Fixes

* **idempotency:** atomically update record from processing to completed ([#1165](https://github.com/benelabs/crucible/issues/1165)) ([#1342](https://github.com/benelabs/crucible/issues/1342)) ([6b5785e](https://github.com/benelabs/crucible/commit/6b5785e0a7b85de329a8d78d552fddc3fbd20ab8))

## [1.36.5](https://github.com/benelabs/crucible/compare/v1.36.4...v1.36.5) (2026-10-23)

### Bug Fixes

* **deploy-health:** incorporate worker queue backlog and lag into deploy health probe ([#1158](https://github.com/benelabs/crucible/issues/1158)) ([#1340](https://github.com/benelabs/crucible/issues/1340)) ([ddaae3d](https://github.com/benelabs/crucible/commit/ddaae3d91beee29484242d5a7a53302b19e5f4cd))

## [1.36.4](https://github.com/benelabs/crucible/compare/v1.36.3...v1.36.4) (2026-10-23)

### Bug Fixes

* **coverage:** add composite index on contract test coverage historical records ([#1156](https://github.com/benelabs/crucible/issues/1156)) ([#1339](https://github.com/benelabs/crucible/issues/1339)) ([092170e](https://github.com/benelabs/crucible/commit/092170e4ce88249cd367cfc5a86456f27429d01c))

## [1.36.3](https://github.com/benelabs/crucible/compare/v1.36.2...v1.36.3) (2026-10-23)

### Bug Fixes

* Address 4 critical security and performance issues ([#1282](https://github.com/benelabs/crucible/issues/1282)) ([aed15f0](https://github.com/benelabs/crucible/commit/aed15f067e0b60b173931a3afc4e5895dde41345)), closes [#1164](https://github.com/benelabs/crucible/issues/1164) [#1157](https://github.com/benelabs/crucible/issues/1157) [#1174](https://github.com/benelabs/crucible/issues/1174) [#1175](https://github.com/benelabs/crucible/issues/1175) [#1164](https://github.com/benelabs/crucible/issues/1164) [#1157](https://github.com/benelabs/crucible/issues/1157) [#1174](https://github.com/benelabs/crucible/issues/1174) [#1175](https://github.com/benelabs/crucible/issues/1175)
* Address 4 critical security vulnerabilities ([#1227](https://github.com/benelabs/crucible/issues/1227), [#1228](https://github.com/benelabs/crucible/issues/1228), [#1229](https://github.com/benelabs/crucible/issues/1229), [#1230](https://github.com/benelabs/crucible/issues/1230)) ([#1328](https://github.com/benelabs/crucible/issues/1328)) ([b53a6ba](https://github.com/benelabs/crucible/commit/b53a6ba42b9009bdd63b7daa4720dd1127f32834)), closes [#1164](https://github.com/benelabs/crucible/issues/1164) [#1157](https://github.com/benelabs/crucible/issues/1157) [#1174](https://github.com/benelabs/crucible/issues/1174) [#1175](https://github.com/benelabs/crucible/issues/1175) [#1164](https://github.com/benelabs/crucible/issues/1164) [#1157](https://github.com/benelabs/crucible/issues/1157) [#1174](https://github.com/benelabs/crucible/issues/1174) [#1175](https://github.com/benelabs/crucible/issues/1175)
* **admin:** wrap role elevation operations in database transaction with immutable audit logging ([#1149](https://github.com/benelabs/crucible/issues/1149)) ([#1335](https://github.com/benelabs/crucible/issues/1335)) ([f9148ec](https://github.com/benelabs/crucible/commit/f9148ecf11e9c1f0c055244a54921f0c33dc1b2c))
* **alerts:** enforce service token and HMAC authentication with anti-DoS payload limiting ([#1151](https://github.com/benelabs/crucible/issues/1151)) ([#1337](https://github.com/benelabs/crucible/issues/1337)) ([0e6d5e9](https://github.com/benelabs/crucible/commit/0e6d5e905e3d5d3588601b3ff51120aeaed3f8ef))
* **alerts:** pre-compile regex with regexset and evaluate logs asynchronously ([#1233](https://github.com/benelabs/crucible/issues/1233)) ([#1294](https://github.com/benelabs/crucible/issues/1294)) ([2c93e1b](https://github.com/benelabs/crucible/commit/2c93e1bf220cdf3afcc3a42a449c21a9cfe5cdab))
* **analytics:** compute percentile latencies using PostgreSQL percentile_cont and t-digest ([#1221](https://github.com/benelabs/crucible/issues/1221)) ([#1306](https://github.com/benelabs/crucible/issues/1306)) ([a589fd6](https://github.com/benelabs/crucible/commit/a589fd6165a2e39979f4cc06f23f904ce4828433))
* **analytics:** pre-aggregated hourly and daily rollups for historical contract activity ([#1222](https://github.com/benelabs/crucible/issues/1222)) ([#1307](https://github.com/benelabs/crucible/issues/1307)) ([c3c64ab](https://github.com/benelabs/crucible/commit/c3c64ab37a1b77f4be2c525c4fefbb2b6179a18a))
* **backup:** isolate database credentials using temporary pgpass file for pg_dump ([#1257](https://github.com/benelabs/crucible/issues/1257)) ([#1360](https://github.com/benelabs/crucible/issues/1360)) ([e3ad939](https://github.com/benelabs/crucible/commit/e3ad9391d16ec38d182c7bda483c35f3b7b25ce6))
* **benchmark:** guard aggregate calculations against empty samples and division by zero ([#1213](https://github.com/benelabs/crucible/issues/1213)) ([#1311](https://github.com/benelabs/crucible/issues/1311)) ([452b345](https://github.com/benelabs/crucible/commit/452b34512abdc6e548baed0fb7b9eb82c1982c42))
* **benchmark:** persist benchmark runs and baselines to postgresql ([#1212](https://github.com/benelabs/crucible/issues/1212)) ([#1310](https://github.com/benelabs/crucible/issues/1310)) ([89f570f](https://github.com/benelabs/crucible/commit/89f570f20c6de9b55b00beca2f78cf5380acbd16))
* **ci:** inspect report status and exit with non-zero code on regressions ([#1258](https://github.com/benelabs/crucible/issues/1258)) ([#1355](https://github.com/benelabs/crucible/issues/1355)) ([c0c8bec](https://github.com/benelabs/crucible/commit/c0c8bec9b49f3a7757d4654e4f6e69497a1f039d))
* **circuit_breaker:** implement sliding time window for failure counting ([#1170](https://github.com/benelabs/crucible/issues/1170)) ([#1203](https://github.com/benelabs/crucible/issues/1203)) ([f8d25cc](https://github.com/benelabs/crucible/commit/f8d25ccf6f2c32bb40f560a1ce6b2ce6bc71a681))
* **circuit_breaker:** restrict HalfOpen state to single in-flight canary probe ([#1169](https://github.com/benelabs/crucible/issues/1169)) ([#1193](https://github.com/benelabs/crucible/issues/1193)) ([b63a2ad](https://github.com/benelabs/crucible/commit/b63a2adedf2df77f1b5c25e4b7a23dc007e7ae14))
* **contracts:** verify soroban wasm bytecode against deprecated host function table ([#1176](https://github.com/benelabs/crucible/issues/1176)) ([#1351](https://github.com/benelabs/crucible/issues/1351)) ([ca5dcd8](https://github.com/benelabs/crucible/commit/ca5dcd896c34fd4db8f49336ea5eb012075630a4))
* **cors:** reject wildcard allow_origin with allow_credentials across all environments ([#1246](https://github.com/benelabs/crucible/issues/1246)) ([#1281](https://github.com/benelabs/crucible/issues/1281)) ([a643ce0](https://github.com/benelabs/crucible/commit/a643ce0feb934c97f48f8080a8a5552cf445b917))
* **coverage:** sanitize LCOV source paths to prevent directory traversal ([#1155](https://github.com/benelabs/crucible/issues/1155)) ([#1264](https://github.com/benelabs/crucible/issues/1264)) ([b7864e5](https://github.com/benelabs/crucible/commit/b7864e5bda45b85b2a6045d5a9c85ba4a88b2b65))
* **coverage:** track macro expansions and map synthetic spans to prevent 0% line coverage ([#1237](https://github.com/benelabs/crucible/issues/1237)) ([#1362](https://github.com/benelabs/crucible/issues/1362)) ([8b8da04](https://github.com/benelabs/crucible/commit/8b8da04e817846c7cbac438649df96fa112d2791))
* **dashboard:** eliminate N+1 queries with batched contract stats aggregation ([#1147](https://github.com/benelabs/crucible/issues/1147)) ([#1333](https://github.com/benelabs/crucible/issues/1333)) ([5e51b24](https://github.com/benelabs/crucible/commit/5e51b244505fade1fc22434ffe823bf3a2b1de65))
* **dashboard:** prevent cache stampede with XFetch early expiration and mutex locking ([#1148](https://github.com/benelabs/crucible/issues/1148)) ([#1334](https://github.com/benelabs/crucible/issues/1334)) ([f55a790](https://github.com/benelabs/crucible/commit/f55a7908c748fd0309350e79745ce6895fbf7d2e))
* **db:** bound database connection acquire timeout to prevent request stalls ([#1247](https://github.com/benelabs/crucible/issues/1247)) ([#1288](https://github.com/benelabs/crucible/issues/1288)) ([f365a58](https://github.com/benelabs/crucible/commit/f365a58ac6f458c21647d981f308517d3c14fd07))
* **db:** configure tcp keepalive on postgresql connection pool ([#1248](https://github.com/benelabs/crucible/issues/1248)) ([#1286](https://github.com/benelabs/crucible/issues/1286)) ([886b0fc](https://github.com/benelabs/crucible/commit/886b0fc28b9828559cfa7549fd269ee83e56fca1))
* **dedup:** extend build locks with heartbeat and dependency-proportional ttl ([#1225](https://github.com/benelabs/crucible/issues/1225)) ([#1299](https://github.com/benelabs/crucible/issues/1299)) ([50a9bf3](https://github.com/benelabs/crucible/commit/50a9bf3f88a94c5f2873ae13735bc6231ff4f339))
* **distributed_lock:** trigger CancellationToken on heartbeat quorum loss ([#1171](https://github.com/benelabs/crucible/issues/1171)) ([#1194](https://github.com/benelabs/crucible/issues/1194)) ([db0e605](https://github.com/benelabs/crucible/commit/db0e6058e0ef40ef7ed882d57e6eac3ca8533954))
* **docs:** recursive type AST visitor for nested tuple returns and enums ([#1226](https://github.com/benelabs/crucible/issues/1226)) ([#1298](https://github.com/benelabs/crucible/issues/1298)) ([4d1043b](https://github.com/benelabs/crucible/commit/4d1043bf7b8d7565d7cc4a45d29c05df3063427e))
* **logging:** automated partitioning and TTL retention for contract call logs ([#1217](https://github.com/benelabs/crucible/issues/1217)) ([#1305](https://github.com/benelabs/crucible/issues/1305)) ([4bffb17](https://github.com/benelabs/crucible/commit/4bffb17813683093ac611473a7164abe79644519))
* **logging:** increase channel capacity and track dropped logs metric ([#1232](https://github.com/benelabs/crucible/issues/1232)) ([#1295](https://github.com/benelabs/crucible/issues/1295)) ([0e2bdfc](https://github.com/benelabs/crucible/commit/0e2bdfc2e52047a24d91fcdaee1028cd6215142a))
* **metrics:** maintain singleton hardware probe manager to prevent re-initialization on every scrape ([#1236](https://github.com/benelabs/crucible/issues/1236)) ([#1363](https://github.com/benelabs/crucible/issues/1363)) ([061a337](https://github.com/benelabs/crucible/commit/061a3374cf7a93a68db2e3415532d675d6ef1bae))
* **metrics:** normalize route paths to prevent cardinality explosion in http metrics ([#1231](https://github.com/benelabs/crucible/issues/1231)) ([#1296](https://github.com/benelabs/crucible/issues/1296)) ([0e23111](https://github.com/benelabs/crucible/commit/0e231110178839da267e1255890f8333c7369c77))
* **metrics:** upgrade cumulative metrics counters to Decimal and saturating u128 arithmetic ([#1223](https://github.com/benelabs/crucible/issues/1223)) ([#1313](https://github.com/benelabs/crucible/issues/1313)) ([c355270](https://github.com/benelabs/crucible/commit/c3552704ba3eb64adaa09250a4876da2176d2dcf))
* **middleware:** enforce tenant isolation in bitmask permission checks ([#1163](https://github.com/benelabs/crucible/issues/1163)) ([#1263](https://github.com/benelabs/crucible/issues/1263)) ([448e5ee](https://github.com/benelabs/crucible/commit/448e5ee3e7860860598060afc2a23436e4a80af3))
* **monitor:** eliminate scheduling drift with tokio interval MissedTickBehavior::Skip ([#1219](https://github.com/benelabs/crucible/issues/1219)) ([#1312](https://github.com/benelabs/crucible/issues/1312)) ([4e6d15f](https://github.com/benelabs/crucible/commit/4e6d15fc26de9c6acc0284803d64dfd603a2bfe3))
* **redis:** add exponential retry and startup timeout to Redis connection manager (fixes [#1249](https://github.com/benelabs/crucible/issues/1249)) ([#1269](https://github.com/benelabs/crucible/issues/1269)) ([323f490](https://github.com/benelabs/crucible/commit/323f490419d394d314d0912f389040c03a6e5ad0))
* **redis:** verify loading and read-only replica state during health checks ([#1256](https://github.com/benelabs/crucible/issues/1256)) ([#1284](https://github.com/benelabs/crucible/issues/1284)) ([bbb3b02](https://github.com/benelabs/crucible/commit/bbb3b02e60aabf7605b4980b2fd107486f336f83))
* **sandbox:** enforce recursion depth limits on XDR arguments ([#1140](https://github.com/benelabs/crucible/issues/1140)) ([#1315](https://github.com/benelabs/crucible/issues/1315)) ([31a8465](https://github.com/benelabs/crucible/commit/31a846501399123c22796744f6ea69c7ea32e1f7))
* **sandbox:** enforce validation bounds on simulated ledger sequence and timestamp ([#1139](https://github.com/benelabs/crucible/issues/1139)) ([#1314](https://github.com/benelabs/crucible/issues/1314)) ([e10261a](https://github.com/benelabs/crucible/commit/e10261a07a78aff9ce196d50e8bd5045efe4c721))
* **sandbox:** prevent blocking thread pool starvation on timeout ([#1137](https://github.com/benelabs/crucible/issues/1137)) ([#1265](https://github.com/benelabs/crucible/issues/1265)) ([aea1134](https://github.com/benelabs/crucible/commit/aea113435ad6e4ea0b45edd7d32368ea3f1b404a))
* **sanitize:** strip unicode bidirectional overrides and zero-width characters in input sanitizer ([#1254](https://github.com/benelabs/crucible/issues/1254)) ([#1359](https://github.com/benelabs/crucible/issues/1359)) ([c33cfdd](https://github.com/benelabs/crucible/commit/c33cfdd4c33eedb82b135d7aa8ca1bdf2e694f54))
* **scanner:** AST-scoped vulnerability inspection using syn ([#1210](https://github.com/benelabs/crucible/issues/1210)) ([#1308](https://github.com/benelabs/crucible/issues/1308)) ([4cc6784](https://github.com/benelabs/crucible/commit/4cc67843c21ba591027c5187223c7822cf04a496))
* **scanner:** extract and report accurate source line numbers ([#1211](https://github.com/benelabs/crucible/issues/1211)) ([#1309](https://github.com/benelabs/crucible/issues/1309)) ([d1e4bf7](https://github.com/benelabs/crucible/commit/d1e4bf7f3c7be6502d995ec9935fc35fb5efec58))
* **scheduler:** catch up missed scheduled jobs during leader failover ([#1184](https://github.com/benelabs/crucible/issues/1184)) ([#1353](https://github.com/benelabs/crucible/issues/1353)) ([f49187b](https://github.com/benelabs/crucible/commit/f49187bba23afb08edbcca5e3df2ab3db93b3412))
* **security_scanner:** validate wasm section header offsets and payload bounds ([#1235](https://github.com/benelabs/crucible/issues/1235)) ([#1279](https://github.com/benelabs/crucible/issues/1279)) ([f137fd5](https://github.com/benelabs/crucible/commit/f137fd5fdade987a8b8440540e6f9986ab8a93b9))
* **server:** bound HTTP/2 max concurrent streams to mitigate Rapid Reset (fixes [#1250](https://github.com/benelabs/crucible/issues/1250)) ([#1268](https://github.com/benelabs/crucible/issues/1268)) ([7738a43](https://github.com/benelabs/crucible/commit/7738a438fccd34dc8cd4526489ec787eb5e85804))
* **server:** drain background worker jobs gracefully before closing db pool (fixes [#1251](https://github.com/benelabs/crucible/issues/1251)) ([#1267](https://github.com/benelabs/crucible/issues/1267)) ([c57bf0b](https://github.com/benelabs/crucible/commit/c57bf0bb7d0b4fa70b56871de8fde6ee64b1196e))
* **services:** buffer contract call logs in bounded channel with async batch flushing ([#1216](https://github.com/benelabs/crucible/issues/1216)) ([#1277](https://github.com/benelabs/crucible/issues/1277)) ([602ede7](https://github.com/benelabs/crucible/commit/602ede74b8fe81d630ca209cd0c204e1c241540a))
* **services:** enforce 3-second timeout and manual review queue in compliance service ([#1224](https://github.com/benelabs/crucible/issues/1224)) ([#1273](https://github.com/benelabs/crucible/issues/1273)) ([e1f436b](https://github.com/benelabs/crucible/commit/e1f436b245502cbb8784887744e18f294e603034))
* **services:** enforce ownership and admin authorization on contract registry records ([#1218](https://github.com/benelabs/crucible/issues/1218)) ([#1276](https://github.com/benelabs/crucible/issues/1276)) ([3a2fbed](https://github.com/benelabs/crucible/commit/3a2fbed7352b76885dbe3703366569f44cef2d79))
* **services:** replace naive bytecode matching with wasmparser AST inspection ([#1209](https://github.com/benelabs/crucible/issues/1209)) ([#1278](https://github.com/benelabs/crucible/issues/1278)) ([cf2be5f](https://github.com/benelabs/crucible/commit/cf2be5fe44274138f7a7301675de241a16a893d6))
* **services:** restore contract temporary and persistent storage on rollback ([#1234](https://github.com/benelabs/crucible/issues/1234)) ([#1272](https://github.com/benelabs/crucible/issues/1272)) ([d94dff0](https://github.com/benelabs/crucible/commit/d94dff09b9dbd4f23a26230d073403e8739a6155))
* **stellar:** add transaction memo support and validation to faucet dispenser ([#1146](https://github.com/benelabs/crucible/issues/1146)) ([#1202](https://github.com/benelabs/crucible/issues/1202)) ([b176fe0](https://github.com/benelabs/crucible/commit/b176fe03745b2fed124288c58ccbc061759c4bad))
* **stellar:** migrate faucet rate limiter to centralized Redis sliding window ([#1144](https://github.com/benelabs/crucible/issues/1144)) ([#1319](https://github.com/benelabs/crucible/issues/1319)) ([774ff6d](https://github.com/benelabs/crucible/commit/774ff6d31db2f928176c6aa69bcc6a331f3c8489))
* **storage:** dynamic storage rent estimation via ledger config ([#1214](https://github.com/benelabs/crucible/issues/1214)) ([#1304](https://github.com/benelabs/crucible/issues/1304)) ([9fa24ac](https://github.com/benelabs/crucible/commit/9fa24ac46cb75693a5e2af1a476d43233edbc647))
* **storage:** serialize DataKeys to canonical base64 XDR in storage diffs ([#1215](https://github.com/benelabs/crucible/issues/1215)) ([#1303](https://github.com/benelabs/crucible/issues/1303)) ([312f553](https://github.com/benelabs/crucible/commit/312f553727ef95a0e4cb36e2e014c0fdcbbaf1df))
* **test_results:** add cryptographic checksum and witness receipt validation ([#1220](https://github.com/benelabs/crucible/issues/1220)) ([#1301](https://github.com/benelabs/crucible/issues/1301)) ([73c49fc](https://github.com/benelabs/crucible/commit/73c49fcfc45180d79550f65a2bb9a20c2f966fc7))
* **tracing:** implement persistent disk buffer fallback for telemetry spans during outages ([#1238](https://github.com/benelabs/crucible/issues/1238)) ([#1358](https://github.com/benelabs/crucible/issues/1358)) ([0f994e8](https://github.com/benelabs/crucible/commit/0f994e820d793f74a4590dd22a90618d9890bb20))
* **vault:** renew the client token in the background so it cannot silently expire ([#1252](https://github.com/benelabs/crucible/issues/1252)) ([#1291](https://github.com/benelabs/crucible/issues/1291)) ([bf3d96b](https://github.com/benelabs/crucible/commit/bf3d96b7be65316b8eee3691fd870624ef37dd2c))
* **workers:** add randomized jitter to bulk dlq replay to prevent retry waves ([#1245](https://github.com/benelabs/crucible/issues/1245)) ([#1283](https://github.com/benelabs/crucible/issues/1283)) ([d48b384](https://github.com/benelabs/crucible/commit/d48b3843ba4eafab6380c128efb890c7483c87b9))
* **workers:** catch panics, preserve diagnostic traces and permit release in TaskExecutor (fixes [#1239](https://github.com/benelabs/crucible/issues/1239)) ([#1271](https://github.com/benelabs/crucible/issues/1271)) ([766c5db](https://github.com/benelabs/crucible/commit/766c5dbd2e2fcd9823a72a9b51312994f790a0a3))
* **workers:** emit explicit phase transition events regardless of percentage progress ([#1244](https://github.com/benelabs/crucible/issues/1244)) ([#1357](https://github.com/benelabs/crucible/issues/1357)) ([48ab9b5](https://github.com/benelabs/crucible/commit/48ab9b55ed6e7734029c8a0a72eb1ef7c3c0aa71))
* **workers:** enforce per-task timeout deadline in TaskExecutor (fixes [#1240](https://github.com/benelabs/crucible/issues/1240)) ([#1270](https://github.com/benelabs/crucible/issues/1270)) ([b52491b](https://github.com/benelabs/crucible/commit/b52491b8829f8682b553610136364888bf401952))
* **workers:** implement cursor-based keyset pagination in contract cache pre-warming ([#1241](https://github.com/benelabs/crucible/issues/1241)) ([#1292](https://github.com/benelabs/crucible/issues/1292)) ([13bd88d](https://github.com/benelabs/crucible/commit/13bd88d41c58ecf35b785f597cb28016f28665cc))
* **workers:** implement weighted fair queuing in priority scheduler to prevent starvation ([#1243](https://github.com/benelabs/crucible/issues/1243)) ([#1289](https://github.com/benelabs/crucible/issues/1289)) ([d157708](https://github.com/benelabs/crucible/commit/d157708c9e46af303c11602ea47664b38fc834ef))
* **workers:** prune expired job runs in bounded batches to prevent table lock contention ([#1242](https://github.com/benelabs/crucible/issues/1242)) ([#1290](https://github.com/benelabs/crucible/issues/1290)) ([7e636b6](https://github.com/benelabs/crucible/commit/7e636b692161b71ccfcf60da0582a9885dee2f86))
* **ws:** enforce outbound buffer limit and slow consumer backpressure ([#1143](https://github.com/benelabs/crucible/issues/1143)) ([#1318](https://github.com/benelabs/crucible/issues/1318)) ([e99e7e2](https://github.com/benelabs/crucible/commit/e99e7e23d4c3c23bd840272cb990b1758a61ce7d))
* **ws:** require authentication during websocket handshake upgrade ([#1141](https://github.com/benelabs/crucible/issues/1141)) ([#1316](https://github.com/benelabs/crucible/issues/1316)) ([8586029](https://github.com/benelabs/crucible/commit/85860290faef740a06a13f86afaa3299a2026ef1))

## [1.36.2](https://github.com/benelabs/crucible/compare/v1.36.1...v1.36.2) (2026-10-23)

### Bug Fixes

* **auth:** gracefully extract bearer tokens and return RFC 7807 problem details ([#1162](https://github.com/benelabs/crucible/issues/1162)) ([#1204](https://github.com/benelabs/crucible/issues/1204)) ([8b3a7f1](https://github.com/benelabs/crucible/commit/8b3a7f103504b3edd17b90ffbf77f27c16b6a280))
* **contracts:** enforce cycle detection and 16-layer recursion depth limit on dependency analysis ([#1154](https://github.com/benelabs/crucible/issues/1154)) ([#1206](https://github.com/benelabs/crucible/issues/1206)) ([7746f10](https://github.com/benelabs/crucible/commit/7746f10c7ddab8a87221a3adc732745460d396a2))
* **db:** ensure database seed queries handle all unique key conflicts idempotently ([#1255](https://github.com/benelabs/crucible/issues/1255)) ([#1261](https://github.com/benelabs/crucible/issues/1261)) ([8cd5295](https://github.com/benelabs/crucible/commit/8cd5295077f86bf6ae39f77082729acc86e07e4d))
* **feature_flags:** implement atomic in-memory cache and safe Redis outage fallback ([#1180](https://github.com/benelabs/crucible/issues/1180)) ([#1197](https://github.com/benelabs/crucible/issues/1197)) ([b50e647](https://github.com/benelabs/crucible/commit/b50e647171923f56f50ab6f262278b40e421f2c3))
* **gas_optimizer:** include storage footprint estimates and rent balance projections ([#1159](https://github.com/benelabs/crucible/issues/1159)) ([#1208](https://github.com/benelabs/crucible/issues/1208)) ([e536e46](https://github.com/benelabs/crucible/commit/e536e46927a59e7db308656929f494842af9e4f2))
* **graphql:** configure query depth limit (max 6) and complexity caps ([#1160](https://github.com/benelabs/crucible/issues/1160)) ([#1207](https://github.com/benelabs/crucible/issues/1207)) ([0559780](https://github.com/benelabs/crucible/commit/05597801cdeaa09fde8ddaef5de66e8bff982d67))
* **idempotency:** implement atomic key reservation using SET NX PX ([#1166](https://github.com/benelabs/crucible/issues/1166)) ([#1201](https://github.com/benelabs/crucible/issues/1201)) ([d07c071](https://github.com/benelabs/crucible/commit/d07c071328225b42888c173d1f498d0c88add0ae))
* resolve event ingestion reorg reconciliation redlock drift and dlq quarantine ([#1259](https://github.com/benelabs/crucible/issues/1259)) ([acd5e99](https://github.com/benelabs/crucible/commit/acd5e9916a5365cb3befb8d89b179454f627dc85))

## [1.36.1](https://github.com/benelabs/crucible/compare/v1.36.0...v1.36.1) (2026-10-23)

### Bug Fixes

* **auth:** enforce JWT issuer and audience verification ([#1161](https://github.com/benelabs/crucible/issues/1161)) ([#1187](https://github.com/benelabs/crucible/issues/1187)) ([78d9c7d](https://github.com/benelabs/crucible/commit/78d9c7d236f3252c8a3a089c6adcabfb5a7df3f4))
* **crucible-macros:** normalize fixture paths for cycle detection and preserve parse errors ([#1134](https://github.com/benelabs/crucible/issues/1134)) ([21bb2f9](https://github.com/benelabs/crucible/commit/21bb2f91a165268c91edd78cc2372119d6ca8dd3))
* **insurance:** invoke reentrancy guard in state-mutating methods ([#1084](https://github.com/benelabs/crucible/issues/1084)) ([#1132](https://github.com/benelabs/crucible/issues/1132)) ([e5fdca1](https://github.com/benelabs/crucible/commit/e5fdca199c35ba22e1f6476338679c41db710353))
* **logging:** redact sensitive credentials and query parameters in HTTP logs ([#1167](https://github.com/benelabs/crucible/issues/1167)) ([#1190](https://github.com/benelabs/crucible/issues/1190)) ([71f2626](https://github.com/benelabs/crucible/commit/71f2626d40159bf1eeb167a552db083a38ee5cfd))
* **middleware:** enforce strict Content-Type validation and handle media parameters ([#1168](https://github.com/benelabs/crucible/issues/1168)) ([#1188](https://github.com/benelabs/crucible/issues/1188)) ([08055b5](https://github.com/benelabs/crucible/commit/08055b508a764cc60b2d9d83e5f15e17c33e0cbf))
* **stellar:** evict expired IP and account keys in faucet rate limiter ([#1145](https://github.com/benelabs/crucible/issues/1145)) ([#1196](https://github.com/benelabs/crucible/issues/1196)) ([af160e9](https://github.com/benelabs/crucible/commit/af160e95dfcaf330cceca6d2cd3562e0162de2a4))
* **storage_size:** replace unsafe pointer cast with StorageSize trait ([#1135](https://github.com/benelabs/crucible/issues/1135)) ([c9219f3](https://github.com/benelabs/crucible/commit/c9219f3bef546f03704a2f4adbe1440189efa3ab))
* **versioning:** conform SemVer ordering parser to ignore build metadata ([#1177](https://github.com/benelabs/crucible/issues/1177)) ([#1191](https://github.com/benelabs/crucible/issues/1191)) ([55ec6d6](https://github.com/benelabs/crucible/commit/55ec6d64c1071742bd0e74b9a39a9da5521246a6))
* **webhook:** enforce minimum backoff floor in jitter calculation ([#1181](https://github.com/benelabs/crucible/issues/1181)) ([#1189](https://github.com/benelabs/crucible/issues/1189)) ([99ccf5b](https://github.com/benelabs/crucible/commit/99ccf5b3f0a5bb638efdaa8c1b34386da74f95fb))
* **ws:** enforce pong heartbeat deadline on websocket connection stream ([#1142](https://github.com/benelabs/crucible/issues/1142)) ([#1195](https://github.com/benelabs/crucible/issues/1195)) ([0da96d2](https://github.com/benelabs/crucible/commit/0da96d2d3b1b4e3cc8842bf7546ee55a460ff6a4))

## [1.36.0](https://github.com/benelabs/crucible/compare/v1.35.0...v1.36.0) (2026-10-23)

### Features

* **backend:** connection acquire timeout, tcp keepalive, redis startup retry, and http2 stream limits ([#1247](https://github.com/benelabs/crucible/issues/1247), [#1248](https://github.com/benelabs/crucible/issues/1248), [#1249](https://github.com/benelabs/crucible/issues/1249), [#1250](https://github.com/benelabs/crucible/issues/1250)) ([0a37c8f](https://github.com/benelabs/crucible/commit/0a37c8f4bf2f55a76e5ee506407b6fa7101a1fa8))

## [1.35.0](https://github.com/benelabs/crucible/compare/v1.34.2...v1.35.0) (2026-10-22)

### Features

* **backend:** fix circuit breaker sliding window, distributed lock cancellation, config pool limits, and resilient cache invalidation ([cbd1118](https://github.com/benelabs/crucible/commit/cbd11184267380429c57cf00ac136af92fa49e7b)), closes [#1170](https://github.com/benelabs/crucible/issues/1170) [#1171](https://github.com/benelabs/crucible/issues/1171) [#1186](https://github.com/benelabs/crucible/issues/1186) [#1173](https://github.com/benelabs/crucible/issues/1173) [#1170](https://github.com/benelabs/crucible/issues/1170) [#1171](https://github.com/benelabs/crucible/issues/1171) [#1173](https://github.com/benelabs/crucible/issues/1173) [#1186](https://github.com/benelabs/crucible/issues/1186)

## [1.34.2](https://github.com/benelabs/crucible/compare/v1.34.1...v1.34.2) (2026-10-17)

### Bug Fixes

* **oracle:** enforce active DataSource on price submission and purge cached prices on deactivation ([#1080](https://github.com/benelabs/crucible/issues/1080)) ([928e337](https://github.com/benelabs/crucible/commit/928e337809077c2a3e34301f44b062ea5d05d891))

## [1.34.1](https://github.com/benelabs/crucible/compare/v1.34.0...v1.34.1) (2026-10-16)

### Bug Fixes

* **supply-chain:** enforce allowable status transitions ([#1092](https://github.com/benelabs/crucible/issues/1092)) ([c7a68f6](https://github.com/benelabs/crucible/commit/c7a68f65ce3678a235a3588d5e82e84ca94d4cdd))

## [1.34.0](https://github.com/benelabs/crucible/compare/v1.33.0...v1.34.0) (2026-10-01)

### Features

*  Treasury withdraw Omits Actual Token Transfer ([efe7d32](https://github.com/benelabs/crucible/commit/efe7d32959a7fa59b98b4dc03987e76ce74bf8ee))

## [1.33.0](https://github.com/benelabs/crucible/compare/v1.32.4...v1.33.0) (2026-09-30)

### Features

* Add Price Deviation Guard ([950990f](https://github.com/benelabs/crucible/commit/950990f2f58fddf7335a5a29fa4af02b82905c8d))
* **backend:** attach security headers middleware for strict HTTP response headers ([d9a0786](https://github.com/benelabs/crucible/commit/d9a07869b2d62b19cf2e5e76bae82dbeb36e7cd9)), closes [#1015](https://github.com/benelabs/crucible/issues/1015)
* **compilation:** integrate contract bytecode optimizer and custom section stripping (closes [#855](https://github.com/benelabs/crucible/issues/855)) ([cde43aa](https://github.com/benelabs/crucible/commit/cde43aaf880484f87e7ef926cbed858d5171c148))
* **crucible:** add cross-contract invocation call-graph and trace recorder ([a7a27e6](https://github.com/benelabs/crucible/commit/a7a27e677d9103449c0b4887ef8614217c5a918f)), closes [#810](https://github.com/benelabs/crucible/issues/810)
* **crucible:** add dynamic auth invocation tree verification engine ([9c9b16d](https://github.com/benelabs/crucible/commit/9c9b16d758d5bc2a9a27341e729e9ea2652c7134)), closes [#811](https://github.com/benelabs/crucible/issues/811)
* **crucible:** add time-warp and monotonic ledger clock virtualizer ([b233ac0](https://github.com/benelabs/crucible/commit/b233ac0e14de1449953ed7c4fd65ca471dc73fba)), closes [#812](https://github.com/benelabs/crucible/issues/812)
* **macros:** add declarative fixture dependency graph resolver ([c534ede](https://github.com/benelabs/crucible/commit/c534ede3a453e3834ab554e2a221d9d2f774f7ee)), closes [#814](https://github.com/benelabs/crucible/issues/814)
* Multiplication Overflow in Policy Duration Seconds Conversion ([1b0812b](https://github.com/benelabs/crucible/commit/1b0812b77f8853242af91551f3947cf07e53f914))
* payment streaming, insurance mutual, prediction market, rebalancer ([4b7c14d](https://github.com/benelabs/crucible/commit/4b7c14dd5e8a41fd359ef54465a421bd07fb2eb0)), closes [#872](https://github.com/benelabs/crucible/issues/872) [#875](https://github.com/benelabs/crucible/issues/875) [#876](https://github.com/benelabs/crucible/issues/876) [#878](https://github.com/benelabs/crucible/issues/878)

### Bug Fixes

* address issues [#1109](https://github.com/benelabs/crucible/issues/1109)-[#1112](https://github.com/benelabs/crucible/issues/1112) ([bd484cc](https://github.com/benelabs/crucible/commit/bd484cc6d9a111709390302294e49642cdeb2396))
* address security issues 1105-1108 ([2020bba](https://github.com/benelabs/crucible/commit/2020bbaf988cbd88db9e223e4107ce565c593896))
* **api:** handle immediate WebSocket disconnect and teardown stream channels ([9bb037a](https://github.com/benelabs/crucible/commit/9bb037a7a04e703672af4c3a13da903b492d11a6)), closes [#1012](https://github.com/benelabs/crucible/issues/1012)
* **backend:** add full jitter to webhook retry exponential backoff calculation ([e1ae14e](https://github.com/benelabs/crucible/commit/e1ae14e9f309cb84337787cc3cbd0a3ecff29596)), closes [#1018](https://github.com/benelabs/crucible/issues/1018)
* **backend:** enforce client IP and destination account rate limiting on faucet endpoint ([8363a67](https://github.com/benelabs/crucible/commit/8363a671a99d66b354704c148539a8682d0e3b0c)), closes [#1010](https://github.com/benelabs/crucible/issues/1010)
* **backend:** factor clock drift into Redlock validity window calculation ([df41021](https://github.com/benelabs/crucible/commit/df41021b6814232939f39cdfcb17540ed197f402)), closes [#1016](https://github.com/benelabs/crucible/issues/1016)
* **backend:** guard DLQ replay operations with distributed lock per job ID ([9c849e7](https://github.com/benelabs/crucible/commit/9c849e7f518e24c1c3c93d08ae5a16562ca2d241)), closes [#1019](https://github.com/benelabs/crucible/issues/1019)
* **backend:** map JsonRejection to AppError::BadRequest for standardized 400 response envelope ([a3f01b1](https://github.com/benelabs/crucible/commit/a3f01b1ba23cbfcd34a7d649f3d31719a4457daa)), closes [#1014](https://github.com/benelabs/crucible/issues/1014)
* **backend:** sanitize compiler output to strip absolute host filesystem paths ([a715f2f](https://github.com/benelabs/crucible/commit/a715f2f4c9f88b4e04925aee565992c074c20db1)), closes [#1011](https://github.com/benelabs/crucible/issues/1011)
* **backend:** type annotations, pgpass password parsing, and database error mapping ([bcc8f70](https://github.com/benelabs/crucible/commit/bcc8f70b14205349639bdaf9333d46a3620fb66a))
* **backend:** validate length bounds on audit search filter parameters ([ca01392](https://github.com/benelabs/crucible/commit/ca013922a6c6124ec574f616369510ff12ef3960)), closes [#1009](https://github.com/benelabs/crucible/issues/1009)
* **config:** separate web and worker SQLx database connection pools ([e2f3542](https://github.com/benelabs/crucible/commit/e2f3542cc28c50b640264ad3c4622bd551e86664)), closes [#1026](https://github.com/benelabs/crucible/issues/1026)
* **db:** wrap multi-step versioning and deployment updates in explicit transaction (closes [#1027](https://github.com/benelabs/crucible/issues/1027)) ([7c3939d](https://github.com/benelabs/crucible/commit/7c3939d1a7a280fd5d9fc168d14c44aa3a1c901a))
* event rollback, doc attrs, redis multiplexing, jwt revocation ([2f83474](https://github.com/benelabs/crucible/commit/2f8347430e93571359dfaa6fe62323788206cf78)), closes [#993](https://github.com/benelabs/crucible/issues/993) [#1006](https://github.com/benelabs/crucible/issues/1006) [#1007](https://github.com/benelabs/crucible/issues/1007)
* event rollback, doc attrs, redis multiplexing, jwt revocation ([70707d8](https://github.com/benelabs/crucible/commit/70707d8cdf1f6b651e1bf287ee47b588a227ee6f)), closes [#993](https://github.com/benelabs/crucible/issues/993) [#1006](https://github.com/benelabs/crucible/issues/1006) [#1007](https://github.com/benelabs/crucible/issues/1007)
* **flash-mint:** add re-entrancy guard to flash loan arbitrage callback ([71be226](https://github.com/benelabs/crucible/commit/71be22645c97fe90a82a5f6964d43787b0ed98c5)), closes [#1033](https://github.com/benelabs/crucible/issues/1033)
* **gaming-crafting:** use saturating_sub for durability degradation ([af92cb4](https://github.com/benelabs/crucible/commit/af92cb4cf2f488a6d86b45103da5280340e3baf1)), closes [#1032](https://github.com/benelabs/crucible/issues/1032)
* **gasless:** bind network ID and contract domain separator in meta-tx auth ([898bf20](https://github.com/benelabs/crucible/commit/898bf204a39c70094c10cdac25b63322882ef274)), closes [#1031](https://github.com/benelabs/crucible/issues/1031)
* **gasless:** import IntoVal and pass args vector to require_auth_for_args ([5582472](https://github.com/benelabs/crucible/commit/5582472a7da2da2cd6b7e71f2c7a29d0bace7bac))
* **graphql:** disable schema introspection in production environment ([98a6b8c](https://github.com/benelabs/crucible/commit/98a6b8c0525c20bd406fbfec4879fde27a7f1f77)), closes [#1013](https://github.com/benelabs/crucible/issues/1013)
* **ingestion:** apply backpressure channel writes with dead-letter queue (DLQ) spillover ([bd390dc](https://github.com/benelabs/crucible/commit/bd390dc8612d7b3d63c38c39313e5b6d1aa2feaa)), closes [#1017](https://github.com/benelabs/crucible/issues/1017)
* **liquid-staking:** enforce protocol-favoring floor rounding on deposit and redemption ([2da71c7](https://github.com/benelabs/crucible/commit/2da71c7e7a51dd2803bf4800295be79ca7e3f3ef)), closes [#1029](https://github.com/benelabs/crucible/issues/1029)
* **migrations:** follow strict zero-downtime expand-contract rules for column additions ([1ddabab](https://github.com/benelabs/crucible/commit/1ddababf1fd17125eb1be310a3ff141b35c81def)), closes [#1024](https://github.com/benelabs/crucible/issues/1024)
* **options-protocol:** enforce profitability condition prior to option settlement ([32750ad](https://github.com/benelabs/crucible/commit/32750adbed8da5714b3779ed72e338f97c5f7ae3)), closes [#1030](https://github.com/benelabs/crucible/issues/1030)
* resolve gas profiler, treasury, oracle, and cargo-audit issues ([2bcc391](https://github.com/benelabs/crucible/commit/2bcc3913bc14c7184908de2df596f4252eeee80e))
* resolve merge conflicts - use serde version ([addfc20](https://github.com/benelabs/crucible/commit/addfc204c513921e04b336548480a5cd2af09703))
* **scheduler:** set MissedTickBehavior::Skip on Tokio tickers to prevent burst execution ([dd839d7](https://github.com/benelabs/crucible/commit/dd839d73b7a055eed745d954bb26f777199137f7)), closes [#1022](https://github.com/benelabs/crucible/issues/1022)
* **tracing:** propagate OpenTelemetry trace context across asynchronous task spawns ([b572f2d](https://github.com/benelabs/crucible/commit/b572f2d60b9cf6699a0036bdd3e56107e5f6df52)), closes [#1023](https://github.com/benelabs/crucible/issues/1023)
* **webhook:** verify webhook HMAC signatures using constant-time comparison ([f83e33d](https://github.com/benelabs/crucible/commit/f83e33d620b09a9e4dc2f51d69802f62ad51a041)), closes [#1020](https://github.com/benelabs/crucible/issues/1020)
* **workers:** evict completed jobs and enforce TTL on job progress tracker ([1acdd3e](https://github.com/benelabs/crucible/commit/1acdd3e1870e770d237a994a6f856ac21e54a8ed)), closes [#1021](https://github.com/benelabs/crucible/issues/1021)

### Performance Improvements

* **db:** add composite indexes for audit_logs user_id and event_type (closes [#1025](https://github.com/benelabs/crucible/issues/1025)) ([1bab197](https://github.com/benelabs/crucible/commit/1bab1970dfa20019ce2ac98d963707ce918378bb))

## [1.32.4](https://github.com/benelabs/crucible/compare/v1.32.3...v1.32.4) (2026-09-30)

### Bug Fixes

* clawback flags, treasury timelock, zk curve checks, fixture hygiene ([55caad2](https://github.com/benelabs/crucible/commit/55caad2d2c2e43ec57bb355902b3fac67f233c8c)), closes [#991](https://github.com/benelabs/crucible/issues/991) [#998](https://github.com/benelabs/crucible/issues/998) [#999](https://github.com/benelabs/crucible/issues/999) [#1004](https://github.com/benelabs/crucible/issues/1004)
* harden backup credentials, AMM swap guards, CI Node 24, and read-only containers ([f3d2427](https://github.com/benelabs/crucible/commit/f3d24278195b53771ce389c6467ff0c905503a74)), closes [#1028](https://github.com/benelabs/crucible/issues/1028) [#1034](https://github.com/benelabs/crucible/issues/1034) [#1035](https://github.com/benelabs/crucible/issues/1035) [#1036](https://github.com/benelabs/crucible/issues/1036)
* harden macros, governance overflow, quickcheck depth, and test env cleanup ([7c06bf2](https://github.com/benelabs/crucible/commit/7c06bf274b8e6125881e0e2d89fd1b14b2477cd7)), closes [#1002](https://github.com/benelabs/crucible/issues/1002) [#1003](https://github.com/benelabs/crucible/issues/1003) [#1005](https://github.com/benelabs/crucible/issues/1005)

## [1.32.3](https://github.com/benelabs/crucible/compare/v1.32.2...v1.32.3) (2026-09-28)

### Bug Fixes

* **assertions:** panic assert_emitted! when no events emitted ([#770](https://github.com/benelabs/crucible/issues/770)) ([1181662](https://github.com/benelabs/crucible/commit/11816628b4a55454320f4b16354b444da8aca0f5))

## [1.32.2](https://github.com/benelabs/crucible/compare/v1.32.1...v1.32.2) (2026-09-27)

### Bug Fixes

* **api:** handle immediate WebSocket disconnect and teardown stream channels ([#1051](https://github.com/benelabs/crucible/issues/1051)) ([051c35d](https://github.com/benelabs/crucible/commit/051c35d57b4c7411129179a5bf9cd692fd324991)), closes [#1012](https://github.com/benelabs/crucible/issues/1012)
* **config:** separate web and worker SQLx database connection pools ([#1044](https://github.com/benelabs/crucible/issues/1044)) ([032c3d2](https://github.com/benelabs/crucible/commit/032c3d2e45f736feaa2f29512521ad073ad36ce7)), closes [#1026](https://github.com/benelabs/crucible/issues/1026)
* **database:** add composite indexes to audit_logs table (resolves [#1025](https://github.com/benelabs/crucible/issues/1025)) ([562b8c1](https://github.com/benelabs/crucible/commit/562b8c16eb6d1d8b07772ba70c332c8cc76ff380))
* **db:** wrap multi-step versioning and deployment updates in explicit transaction (closes [#1027](https://github.com/benelabs/crucible/issues/1027)) ([#1040](https://github.com/benelabs/crucible/issues/1040)) ([fe88c61](https://github.com/benelabs/crucible/commit/fe88c6187fc239bc700df545e59924cc6ae61a9c))
* **gasless:** bind network ID and contract domain separator in meta-tx auth ([#1046](https://github.com/benelabs/crucible/issues/1046)) ([9e35738](https://github.com/benelabs/crucible/commit/9e357389e8ff6542d30d40de7e14636593d4406f)), closes [#1031](https://github.com/benelabs/crucible/issues/1031)
* **graphql:** disable schema introspection in production environment ([#1052](https://github.com/benelabs/crucible/issues/1052)) ([8fcd2f6](https://github.com/benelabs/crucible/commit/8fcd2f684df713e4f5876024583714b13567aba4)), closes [#1013](https://github.com/benelabs/crucible/issues/1013)
* **ingestion:** apply backpressure channel writes with dead-letter queue (DLQ) spillover ([#1053](https://github.com/benelabs/crucible/issues/1053)) ([6bd3cac](https://github.com/benelabs/crucible/commit/6bd3cac035ed3cfd48afb9532b26f57472841c50)), closes [#1017](https://github.com/benelabs/crucible/issues/1017)
* **liquid-staking:** enforce protocol-favoring floor rounding on deposit and redemption ([#1050](https://github.com/benelabs/crucible/issues/1050)) ([e714a35](https://github.com/benelabs/crucible/commit/e714a352948f8db97280e28a0583fdf4ced57004)), closes [#1029](https://github.com/benelabs/crucible/issues/1029)
* **migrations:** follow strict zero-downtime expand-contract rules for column additions ([#1049](https://github.com/benelabs/crucible/issues/1049)) ([a7a69c8](https://github.com/benelabs/crucible/commit/a7a69c8e5b014845511031f41e7d8d2d04cca519)), closes [#1024](https://github.com/benelabs/crucible/issues/1024)
* **options-protocol:** enforce profitability condition prior to option settlement ([#1045](https://github.com/benelabs/crucible/issues/1045)) ([c0814e9](https://github.com/benelabs/crucible/commit/c0814e986637726459aa835a668b1326c79d7e94)), closes [#1030](https://github.com/benelabs/crucible/issues/1030)
* **scheduler:** set MissedTickBehavior::Skip on Tokio tickers to prevent burst execution ([#1048](https://github.com/benelabs/crucible/issues/1048)) ([fd2b72d](https://github.com/benelabs/crucible/commit/fd2b72d91bd99d071b7ff2993cf244e465ef31c3)), closes [#1022](https://github.com/benelabs/crucible/issues/1022)
* **tracing:** propagate OpenTelemetry trace context across asynchronous task spawns ([#1043](https://github.com/benelabs/crucible/issues/1043)) ([d4ba3cb](https://github.com/benelabs/crucible/commit/d4ba3cb554484bc4b732d434f85fe428fc06d07f)), closes [#1023](https://github.com/benelabs/crucible/issues/1023)
* **workers:** evict completed jobs and enforce TTL on job progress tracker ([#1047](https://github.com/benelabs/crucible/issues/1047)) ([cd9441f](https://github.com/benelabs/crucible/commit/cd9441fe0979869e31efceb759e4edb0ddbfafd4)), closes [#1021](https://github.com/benelabs/crucible/issues/1021)

## [1.32.1](https://github.com/benelabs/crucible/compare/v1.32.0...v1.32.1) (2026-09-27)

### Bug Fixes

* **security:** resolve cargo-deny licenses, cargo-audit advisories, and CodeQL rust build mode ([17b86d4](https://github.com/benelabs/crucible/commit/17b86d4f89d412166392dc967aa395a7f685ad48))

## [1.32.0](https://github.com/benelabs/crucible/compare/v1.31.0...v1.32.0) (2026-09-27)

### Features

* **time:** add advance_epoch combined helper for ledger epoch simulation ([#773](https://github.com/benelabs/crucible/issues/773)) ([caa6043](https://github.com/benelabs/crucible/commit/caa60437aa295920d7adfae1b5e61c9486e5e27f))

## [1.31.0](https://github.com/benelabs/crucible/compare/v1.30.1...v1.31.0) (2026-09-27)

### Features

* **token:** add MockToken::usdc() and MockToken::eurc() convenience constructors ([#769](https://github.com/benelabs/crucible/issues/769)) ([626e886](https://github.com/benelabs/crucible/commit/626e8864d1eb77e8c532680b92bdb1a822aab002))

## [1.30.1](https://github.com/benelabs/crucible/compare/v1.30.0...v1.30.1) (2026-09-24)

### Bug Fixes

* **ci:** resolve CI, SAST, Docker, and security audit workflow failures ([0a431cb](https://github.com/benelabs/crucible/commit/0a431cbf91815c773172cb30aaa5cb471aa1f877))

## [1.30.0](https://github.com/benelabs/crucible/compare/v1.29.0...v1.30.0) (2026-09-03)

### Features

* **compilation:** integrate contract bytecode optimizer and custom section stripping (closes [#855](https://github.com/benelabs/crucible/issues/855)) ([#934](https://github.com/benelabs/crucible/issues/934)) ([c46f0c5](https://github.com/benelabs/crucible/commit/c46f0c58c4d0c4fb0416a0447c8afb481ab56435))

## [1.29.0](https://github.com/benelabs/crucible/compare/v1.28.0...v1.29.0) (2026-09-03)

### Features

* **macros:** add declarative fixture dependency graph resolver ([#962](https://github.com/benelabs/crucible/issues/962)) ([6605c10](https://github.com/benelabs/crucible/commit/6605c10a285e0fab547e83a206b3e0cd4f2a944a)), closes [#814](https://github.com/benelabs/crucible/issues/814)

## [1.28.0](https://github.com/benelabs/crucible/compare/v1.27.0...v1.28.0) (2026-09-03)

### Features

* **crucible:** add cross-contract invocation call-graph and trace recorder ([#959](https://github.com/benelabs/crucible/issues/959)) ([5b69c5d](https://github.com/benelabs/crucible/commit/5b69c5d1a9e7dd39b36b2ec13cfa9fd45578bdd9)), closes [#810](https://github.com/benelabs/crucible/issues/810)
* **crucible:** add dynamic auth invocation tree verification engine ([#960](https://github.com/benelabs/crucible/issues/960)) ([2e4ab8f](https://github.com/benelabs/crucible/commit/2e4ab8f95cef0e31213d7d061653881485582169)), closes [#811](https://github.com/benelabs/crucible/issues/811)
* **crucible:** add time-warp and monotonic ledger clock virtualizer ([#961](https://github.com/benelabs/crucible/issues/961)) ([2a40eff](https://github.com/benelabs/crucible/commit/2a40effb5c8be1bf2b7a6634cd76530908ec606d)), closes [#812](https://github.com/benelabs/crucible/issues/812)

## [1.27.0](https://github.com/benelabs/crucible/compare/v1.26.0...v1.27.0) (2026-09-03)

### Features

* payment streaming, insurance mutual, prediction market, rebalancer ([#945](https://github.com/benelabs/crucible/issues/945)) ([781e90a](https://github.com/benelabs/crucible/commit/781e90ae54eb070254fcc362ca575dc1038090c0)), closes [#872](https://github.com/benelabs/crucible/issues/872) [#875](https://github.com/benelabs/crucible/issues/875) [#876](https://github.com/benelabs/crucible/issues/876) [#878](https://github.com/benelabs/crucible/issues/878)

## [1.26.0](https://github.com/benelabs/crucible/compare/v1.25.0...v1.26.0) (2026-08-31)

### Features

* **stellar:** ephemeral testnet faucet & account dispenser service (closes [#857](https://github.com/benelabs/crucible/issues/857)) ([f593ce4](https://github.com/benelabs/crucible/commit/f593ce47c044539e0374aabec9b03eb6dfc8d0f8))

## [1.25.0](https://github.com/benelabs/crucible/compare/v1.24.0...v1.25.0) (2026-08-31)

### Features

* implement Stellar Wave issues [#908](https://github.com/benelabs/crucible/issues/908), [#910](https://github.com/benelabs/crucible/issues/910), [#917](https://github.com/benelabs/crucible/issues/917), [#918](https://github.com/benelabs/crucible/issues/918) ([a05f148](https://github.com/benelabs/crucible/commit/a05f148efb0e3cdd740ae4cddac914ae5ab749f4))

## 1.0.0 (2026-08-26)

### Features

*  Build Permission Validation Middleware ([2e77a3b](https://github.com/ayomideadeniran/crucible/commit/2e77a3b4a096fd256083190a4766955cb0ee1a48))
* **#567:** Add sanitized config dumping for support diagnostics ([249e420](https://github.com/ayomideadeniran/crucible/commit/249e4204bd2063fcb69104de80936799e6dc01dc)), closes [#567](https://github.com/ayomideadeniran/crucible/issues/567)
* add assert_approx_eq macro and allowance-flow mock tests ([f0035fc](https://github.com/ayomideadeniran/crucible/commit/f0035fc760133bfde6015834d5a7be55eff72178)), closes [#631](https://github.com/ayomideadeniran/crucible/issues/631) [#632](https://github.com/ayomideadeniran/crucible/issues/632)
* add contract logging, compliance checks, admin APIs, template library and backend build fixes ([4278099](https://github.com/ayomideadeniran/crucible/commit/4278099466d84a3bc7c55848ae8a89210cb4cd89))
* add cross-contract communication example ([274edcf](https://github.com/ayomideadeniran/crucible/commit/274edcf02e41ad2927fe95b6ba149f3ee29aca1d)), closes [#417](https://github.com/ayomideadeniran/crucible/issues/417)
* add database backup and restore service binary ([f93c8ad](https://github.com/ayomideadeniran/crucible/commit/f93c8adecace79e75ec7d0677624a4bb9d307f57))
* add database seeding utilities and feature flag service ([6a3ac74](https://github.com/ayomideadeniran/crucible/commit/6a3ac7474e058a3c601b060d1d5688cd19fd44ee))
* add deploy_health handler with DB, Redis caching, and tests ([8b806f1](https://github.com/ayomideadeniran/crucible/commit/8b806f1ee131506f4035ce42b650aac492d7ab80))
* add human-unit helpers for MockToken display amounts ([2d8a02f](https://github.com/ayomideadeniran/crucible/commit/2d8a02f980f634c125df9a4b5e205d0938d71e27))
* add JSON schema generator to backend ([c5a07c4](https://github.com/ayomideadeniran/crucible/commit/c5a07c40850195028c7be4aa68abe4b9b9c69f31))
* add request validation and payload size limits for contract endpoints ([69db7ea](https://github.com/ayomideadeniran/crucible/commit/69db7ea73f1cf802b6a7308c4af27b2079481edc)), closes [#569](https://github.com/ayomideadeniran/crucible/issues/569)
* add safe Stroops constructors and avoid lossy f64 conversion ([ebdaaf1](https://github.com/ayomideadeniran/crucible/commit/ebdaaf16a1fc0b5dbc92662e8d9737916fd2301c))
* add scoped mock auth API (with_mock_all_auths, mock_all_auths_scoped) ([fda0c77](https://github.com/ayomideadeniran/crucible/commit/fda0c77df0fc8d5c3c95d327219f75a8186cfd00))
* add structured logger utility ([88813bb](https://github.com/ayomideadeniran/crucible/commit/88813bb7d36c75e99a29c04f65406262b39c026f))
* added the required contracts ([c5ffee6](https://github.com/ayomideadeniran/crucible/commit/c5ffee638c6ea8ffe2541ddaddeb56a8f172ec96))
* **api:** implement Build Error Analytics Dashboard API with Axum, SQLx, Redis, tracing, and tests ([#169](https://github.com/ayomideadeniran/crucible/issues/169)) ([ae755c6](https://github.com/ayomideadeniran/crucible/commit/ae755c6168bc67997555061c6811c27db41e2532))
* **audit:** implement audit log export functionality (Issue [#409](https://github.com/ayomideadeniran/crucible/issues/409)) ([d244764](https://github.com/ayomideadeniran/crucible/commit/d244764ae3241b7b53ab6043ecbc364f67ac25d0))
* **backend:** add audit logging for security events with Axum, SQLx, Redis, tracing, docs, and tests ([#171](https://github.com/ayomideadeniran/crucible/issues/171)) ([8ec0ced](https://github.com/ayomideadeniran/crucible/commit/8ec0ceddac5350800b74e28b447b6e9afcd3db2f))
* **backend:** add build dedup and fixture factory ([b1a5d48](https://github.com/ayomideadeniran/crucible/commit/b1a5d489595dcdbdd26af42664db5b233a8aa360))
* **backend:** add contract execution sandbox service ([995f5c9](https://github.com/ayomideadeniran/crucible/commit/995f5c97c393b1440d8d4f703cbe8c07927bb1a9))
* **backend:** add contract upgrade path management ([a8038c3](https://github.com/ayomideadeniran/crucible/commit/a8038c349ba64688e91e75a3f299992851b539ea))
* **backend:** add OpenTelemetry tracing across services ([#251](https://github.com/ayomideadeniran/crucible/issues/251)) ([13b7d7e](https://github.com/ayomideadeniran/crucible/commit/13b7d7ef97f86e22139f4d02477a2e4870f9e1ab))
* **backend:** add Stellar contract benchmarking service ([2a246a0](https://github.com/ayomideadeniran/crucible/commit/2a246a0322b7998eaee50a92ef14ad4e2faa8228))
* **backend:** add test coverage reporting with PostgreSQL persistence and Redis caching ([#235](https://github.com/ayomideadeniran/crucible/issues/235)) ([97895c9](https://github.com/ayomideadeniran/crucible/commit/97895c97644035daa96ac6d2890cdd87b82987f9))
* **backend:** add typed contracts and cache metrics ([054c669](https://github.com/ayomideadeniran/crucible/commit/054c669e244f28fc1f9a042508a76e589935dc31))
* **backend:** expose cache metrics routes ([1e31c5e](https://github.com/ayomideadeniran/crucible/commit/1e31c5e3c016b06a381a12b8e8645c04b820217d))
* **backend:** harden CORS configuration for production ([e541266](https://github.com/ayomideadeniran/crucible/commit/e54126692fca51990bfff8aa27452d040d4433ca))
* **backend:** implement comprehensive request validation (issue [#193](https://github.com/ayomideadeniran/crucible/issues/193)) ([2e50cca](https://github.com/ayomideadeniran/crucible/commit/2e50ccafb35f07cd0338d04636830abbd434b521))
* **backend:** implement contract test coverage reporting service ([9059176](https://github.com/ayomideadeniran/crucible/commit/9059176e47f83fa87ec33747267fdebdcb8889d0))
* **backend:** implement database backup and restore (issue [#170](https://github.com/ayomideadeniran/crucible/issues/170)) ([884e440](https://github.com/ayomideadeniran/crucible/commit/884e4407a0aa98597575807c459bfcfc7d95dfaf))
* **backend:** implement graceful shutdown, concurrent executor, test db utils, and Redis job queue ([402912d](https://github.com/ayomideadeniran/crucible/commit/402912de746a3dc37eb2b1ed738ad6b808daa4d9)), closes [#176](https://github.com/ayomideadeniran/crucible/issues/176) [#186](https://github.com/ayomideadeniran/crucible/issues/186) [#179](https://github.com/ayomideadeniran/crucible/issues/179) [#174](https://github.com/ayomideadeniran/crucible/issues/174)
* **backend:** implement HTTP 411 Length Required status code handling ([f196c71](https://github.com/ayomideadeniran/crucible/commit/f196c7192b642d768a48334e949387779ff646ca)), closes [#411](https://github.com/ayomideadeniran/crucible/issues/411)
* **backend:** implement integration test framework ([#225](https://github.com/ayomideadeniran/crucible/issues/225)) ([c89b514](https://github.com/ayomideadeniran/crucible/commit/c89b514e39a70a6602e8924e593048317310ec99))
* **backend:** implement issues [#214](https://github.com/ayomideadeniran/crucible/issues/214), [#219](https://github.com/ayomideadeniran/crucible/issues/219), [#256](https://github.com/ayomideadeniran/crucible/issues/256), [#264](https://github.com/ayomideadeniran/crucible/issues/264) ([f2abe0b](https://github.com/ayomideadeniran/crucible/commit/f2abe0ba6080f5655856cc1f0dcc03ca2e75ba68))
* **backend:** implement job priority system (issue [#190](https://github.com/ayomideadeniran/crucible/issues/190)) ([f54d93b](https://github.com/ayomideadeniran/crucible/commit/f54d93bc8059defebe6059d75086ea4cb57c5ee9))
* **backend:** implement Redis cache invalidation system (issue [#195](https://github.com/ayomideadeniran/crucible/issues/195)) ([402ac9b](https://github.com/ayomideadeniran/crucible/commit/402ac9b072ee053545389778455594e526fe340a))
* **backend:** implement User factory and standardize test utility APIs ([d0a7f54](https://github.com/ayomideadeniran/crucible/commit/d0a7f54bc8b3e4022478f116ab28c293540f700d))
* **backend:** require admin auth on privileged admin/config endpoints ([31c1ef8](https://github.com/ayomideadeniran/crucible/commit/31c1ef8afe4e5f16c63442656d173b2e3a8b5294))
* **backup:** add backup HTTP binary with Redis+SQLx backend and tests ([efa2839](https://github.com/ayomideadeniran/crucible/commit/efa283978ae3f36f94063de072f389e759a66a2e))
* Build Dashboard Data API ([0455fe1](https://github.com/ayomideadeniran/crucible/commit/0455fe1855dda933c3ff08fa2981eb8eb4116eea))
* build developer onboarding tutorial interface ([#357](https://github.com/ayomideadeniran/crucible/issues/357)) ([842ff40](https://github.com/ayomideadeniran/crucible/commit/842ff40ac49144775785d05cb59a4d87c74c7118))
* **ci:** add automated Docker multi-arch build pipeline ([#746](https://github.com/ayomideadeniran/crucible/issues/746)) ([501be57](https://github.com/ayomideadeniran/crucible/commit/501be570a1e3d72fddeec19c750855bd4c0bdf48))
* **ci:** add cargo-deny license and dependency check workflow ([#745](https://github.com/ayomideadeniran/crucible/issues/745)) ([d72ec64](https://github.com/ayomideadeniran/crucible/commit/d72ec6444ccda06916ba5e10f265dbf870dd80e2))
* **contracts:** add lending borrowing contract with interest rates ([6e870f1](https://github.com/ayomideadeniran/crucible/commit/6e870f163980a4af86093524d841ebe7de53ea73))
* **contracts:** add prediction market contract ([dab2f30](https://github.com/ayomideadeniran/crucible/commit/dab2f300f6e28f0f7f383ca4b1eb3de9fb1a4918))
* **cost:** add plain cost report output ([2f1e229](https://github.com/ayomideadeniran/crucible/commit/2f1e229f18d3ef224747c9d6f0c34ab696bf1120))
* **crucible:** add 'full' feature flag ([#788](https://github.com/ayomideadeniran/crucible/issues/788)) and MockEnv token accessors ([#786](https://github.com/ayomideadeniran/crucible/issues/786)) ([2469c30](https://github.com/ayomideadeniran/crucible/commit/2469c300a5fec35179db105fe5bcfbb2d1d87fe1))
* **dashboard:** enhance dashboard metrics and contract stats endpoints ([d6ba30c](https://github.com/ayomideadeniran/crucible/commit/d6ba30c1b0390adf10a26c0e6d43b86f08027e07))
* enhance MockEnv and MockToken with duration and stroops helpers ([ea4c9dc](https://github.com/ayomideadeniran/crucible/commit/ea4c9dcc5eb9a22c879a5f5ba0a6ab3bfe627072))
* **errors:** build custom error type hierarchy ([#211](https://github.com/ayomideadeniran/crucible/issues/211)) ([a16c6a1](https://github.com/ayomideadeniran/crucible/commit/a16c6a1383a056df6fb116b42920247a54564e81))
* expose token admin handles and admin rotation state in MockToken ([9f21e8e](https://github.com/ayomideadeniran/crucible/commit/9f21e8e280c796e83131ab27fd29362db40a291c)), closes [#545](https://github.com/ayomideadeniran/crucible/issues/545)
* extract router construction into testable build_router function ([bf399f1](https://github.com/ayomideadeniran/crucible/commit/bf399f1888becd0275fb434ba4a801b81b619a0f)), closes [#561](https://github.com/ayomideadeniran/crucible/issues/561)
* **file-validation:** implement file upload validation ([#206](https://github.com/ayomideadeniran/crucible/issues/206)) ([56730a2](https://github.com/ayomideadeniran/crucible/commit/56730a2afa2940a6bc17ea1bd6254262183d75a1))
* **frontend:** add event listener dashboard live feed ([1be633e](https://github.com/ayomideadeniran/crucible/commit/1be633ec825825b18cc4fb4419ac7f386263129e))
* **frontend:** Create gas cost estimator with visualization ([73f3245](https://github.com/ayomideadeniran/crucible/commit/73f3245b28d94d069369e97c18d2a4365aa553c7))
* **frontend:** implement transaction simulator interface for Soroban contract dry-runs ([dfc0d16](https://github.com/ayomideadeniran/crucible/commit/dfc0d1628570d92cc03d5b05dcf7a54c34fa0ade))
* implement [#784](https://github.com/ayomideadeniran/crucible/issues/784) - derive macro for typed contract client wrappers ([7a6382c](https://github.com/ayomideadeniran/crucible/commit/7a6382cfa97347aae26344c4095a1d990e881e8e))
* implement AccountHandle and AccountBuilder for pre-funded test accounts ([2c1f7e3](https://github.com/ayomideadeniran/crucible/commit/2c1f7e37efa03842a7330ea40e59e454963f92a8))
* implement actual solutions for ADRs, prometheus metrics, argocd manifest and packed state ([d88e528](https://github.com/ayomideadeniran/crucible/commit/d88e5280cffd20bb61bde040dea2502f651ccae8))
* implement assert_emitted! and assert_not_emitted! macros ([cf22efc](https://github.com/ayomideadeniran/crucible/commit/cf22efc5502fa6b0f7d2150af74e250988471988))
* implement assert_reverts and assert_approx_eq macros ([417dd9e](https://github.com/ayomideadeniran/crucible/commit/417dd9eef16d07393dbcf4e7c46b25b062cff149))
* implement audit logging, deploy health, performance profiling, and config hot-reload ([3d70a66](https://github.com/ayomideadeniran/crucible/commit/3d70a6698ece7f576f7196c466e4801868e7a795)), closes [#503](https://github.com/ayomideadeniran/crucible/issues/503) [#487](https://github.com/ayomideadeniran/crucible/issues/487) [#505](https://github.com/ayomideadeniran/crucible/issues/505) [#506](https://github.com/ayomideadeniran/crucible/issues/506) [#503](https://github.com/ayomideadeniran/crucible/issues/503) [#487](https://github.com/ayomideadeniran/crucible/issues/487) [#505](https://github.com/ayomideadeniran/crucible/issues/505) [#506](https://github.com/ayomideadeniran/crucible/issues/506)
* implement backend service layer and APIs ([99ccbc1](https://github.com/ayomideadeniran/crucible/commit/99ccbc157b749493c59ff40620110897ea3fb6f6)), closes [#215](https://github.com/ayomideadeniran/crucible/issues/215) [#216](https://github.com/ayomideadeniran/crucible/issues/216) [#217](https://github.com/ayomideadeniran/crucible/issues/217) [#218](https://github.com/ayomideadeniran/crucible/issues/218)
* Implement Build System Metrics Exporter ([#253](https://github.com/ayomideadeniran/crucible/issues/253)) ([49822c7](https://github.com/ayomideadeniran/crucible/commit/49822c7874220b2f4d76547b0339a20803cbfd0b))
* implement business metrics tracking service ([#220](https://github.com/ayomideadeniran/crucible/issues/220)) ([29a946c](https://github.com/ayomideadeniran/crucible/commit/29a946cf7ee7fba6b0dc2ba9c35eea0a4b0721d6))
* implement business metrics tracking service ([#220](https://github.com/ayomideadeniran/crucible/issues/220)) ([925a46c](https://github.com/ayomideadeniran/crucible/commit/925a46cbb3360368ac275df787d11cb32f84e0cd))
* implement config hot-reload and fix corrupted backend files ([69caa37](https://github.com/ayomideadeniran/crucible/commit/69caa37e33d4b4ad426557f8bccfe1043b798dd9))
* implement contract registry, doc generator, monitor alert, and security scanner services ([4690510](https://github.com/ayomideadeniran/crucible/commit/4690510c5c47f00a4f97375bdfcf991b906d7c2e)), closes [#412](https://github.com/ayomideadeniran/crucible/issues/412) [#384](https://github.com/ayomideadeniran/crucible/issues/384) [#381](https://github.com/ayomideadeniran/crucible/issues/381) [#370](https://github.com/ayomideadeniran/crucible/issues/370) [#412](https://github.com/ayomideadeniran/crucible/issues/412) [#384](https://github.com/ayomideadeniran/crucible/issues/384) [#381](https://github.com/ayomideadeniran/crucible/issues/381) [#370](https://github.com/ayomideadeniran/crucible/issues/370)
* implement contract rollback, governance, insurance, and oracle contracts ([f715fe0](https://github.com/ayomideadeniran/crucible/commit/f715fe063b11fe636d5f85b0ec70c641ebd0ae15))
* implement CostReport and MockEnv::measure ([4b05e92](https://github.com/ayomideadeniran/crucible/commit/4b05e92942080a5a31d1a324f264ad29075c8d69))
* implement env.events_matching() ergonomics ([#630](https://github.com/ayomideadeniran/crucible/issues/630)) and i18n framework ([#714](https://github.com/ayomideadeniran/crucible/issues/714)) ([f08fb85](https://github.com/ayomideadeniran/crucible/commit/f08fb85e9fb86d04c0a94593570894b1181c4182))
* implement issues [#645](https://github.com/ayomideadeniran/crucible/issues/645), [#646](https://github.com/ayomideadeniran/crucible/issues/646), [#647](https://github.com/ayomideadeniran/crucible/issues/647), [#648](https://github.com/ayomideadeniran/crucible/issues/648) ([d94b9ba](https://github.com/ayomideadeniran/crucible/commit/d94b9ba50f5d998898073caf17bffed9595c09c6))
* implement issues [#650](https://github.com/ayomideadeniran/crucible/issues/650) [#651](https://github.com/ayomideadeniran/crucible/issues/651) [#652](https://github.com/ayomideadeniran/crucible/issues/652) [#653](https://github.com/ayomideadeniran/crucible/issues/653) ([75de3ca](https://github.com/ayomideadeniran/crucible/commit/75de3cae5b59704711a100f5e213a778260c19f7))
* implement issues [#783](https://github.com/ayomideadeniran/crucible/issues/783) and [#785](https://github.com/ayomideadeniran/crucible/issues/785) - audit export endpoint and Content-Type middleware ([dee3e2f](https://github.com/ayomideadeniran/crucible/commit/dee3e2fd3d95de6e6a2931b67c941601005e62b0))
* implement MockEnv and MockToken for Soroban contract testing ([446afc1](https://github.com/ayomideadeniran/crucible/commit/446afc13d20bfdc6a09f2f24e10765b04e229f77))
* implement multi-chain dashboard, compilation service, ABI explorer and dependency analyzer ([2e54713](https://github.com/ayomideadeniran/crucible/commit/2e54713d639ac8e156372bdc75a94da6a647fccc))
* implement request id propagation and mock testing utilities ([4b8e1fa](https://github.com/ayomideadeniran/crucible/commit/4b8e1fa18d6d4c0dab64776c46c7d973c9caf46d))
* implement SimulatedTx for transaction dry-runs and fee estimation ([03d85dd](https://github.com/ayomideadeniran/crucible/commit/03d85dd052fe16d4a7d2fe43b28f2aa40274d6fa))
* implement structured simulation error reporting ([2e06a03](https://github.com/ayomideadeniran/crucible/commit/2e06a03404a1bd7032537a31758d6732ae766c41))
* implement system profiling API and build metrics service for performance tracking ([6583943](https://github.com/ayomideadeniran/crucible/commit/6583943d28109ca1771614ee83369aac3d83c563))
* implement WebSocket dashboard, circuit breaker, event indexer, and analytics aggregator ([a45895f](https://github.com/ayomideadeniran/crucible/commit/a45895fdbb6fa7902f093c6271e55ac5e173db77)), closes [#358](https://github.com/ayomideadeniran/crucible/issues/358) [#364](https://github.com/ayomideadeniran/crucible/issues/364) [#373](https://github.com/ayomideadeniran/crucible/issues/373) [#382](https://github.com/ayomideadeniran/crucible/issues/382) [#358](https://github.com/ayomideadeniran/crucible/issues/358) [#364](https://github.com/ayomideadeniran/crucible/issues/364) [#373](https://github.com/ayomideadeniran/crucible/issues/373) [#382](https://github.com/ayomideadeniran/crucible/issues/382)
* Implements contract gas optimization service ([bd20d35](https://github.com/ayomideadeniran/crucible/commit/bd20d35786746c19718309a20836d9e4daf35549))
* improve backend error responses, redis retry strategy, sys metrics, and worker shutdown ([53c94e0](https://github.com/ayomideadeniran/crucible/commit/53c94e0579d2a651743f5feacd4810cf3fa461af))
* introduce explicit std feature boundary for filesystem and host-only helpers ([#531](https://github.com/ayomideadeniran/crucible/issues/531)) ([d6ab9d1](https://github.com/ayomideadeniran/crucible/commit/d6ab9d174d0c2e54624141fa654e9ce244548cfc))
* **metrics:** implement Prometheus metrics collection ([#210](https://github.com/ayomideadeniran/crucible/issues/210)) ([7a7bf38](https://github.com/ayomideadeniran/crucible/commit/7a7bf3825c8e8452acfe39350826606d4eb2b69a))
* **MockToken:** add transfer_from helper and allowance tests ([7fa546d](https://github.com/ayomideadeniran/crucible/commit/7fa546d176f3a47b7f742c43d92c81e268c74b98))
* **prelude:** export CapturedEvent and add events_parsed doc + tests ([4647778](https://github.com/ayomideadeniran/crucible/commit/46477783277dd2703deddc199f34a61be853296d)), closes [#532](https://github.com/ayomideadeniran/crucible/issues/532)
* Provide CLI report output for CI integration [#644](https://github.com/ayomideadeniran/crucible/issues/644) ([549ff82](https://github.com/ayomideadeniran/crucible/commit/549ff8211afaf606cfcd50faa0f6af948da6eadb))
* reconcile auth helper naming ([#670](https://github.com/ayomideadeniran/crucible/issues/670)) and add calendar/time edge case tests ([#669](https://github.com/ayomideadeniran/crucible/issues/669)) ([a05b9bf](https://github.com/ayomideadeniran/crucible/commit/a05b9bfaf3edcba708766cdfa9039b0734235677))
* relax SimulatedTx closure lifetime requirements ([#547](https://github.com/ayomideadeniran/crucible/issues/547)) ([0d967c8](https://github.com/ayomideadeniran/crucible/commit/0d967c811981d066090caa2ca7f04fea65a4236a))
* resolve issues [#680](https://github.com/ayomideadeniran/crucible/issues/680), [#683](https://github.com/ayomideadeniran/crucible/issues/683), [#684](https://github.com/ayomideadeniran/crucible/issues/684), [#691](https://github.com/ayomideadeniran/crucible/issues/691) (Governance, GraphQL, Rate Limiting, RSC) ([cb066af](https://github.com/ayomideadeniran/crucible/commit/cb066af846fd4856e1e345b4b9770193cdcef517))
* resolve issues [#681](https://github.com/ayomideadeniran/crucible/issues/681), [#686](https://github.com/ayomideadeniran/crucible/issues/686), [#687](https://github.com/ayomideadeniran/crucible/issues/687), [#689](https://github.com/ayomideadeniran/crucible/issues/689) ([a7bd8ee](https://github.com/ayomideadeniran/crucible/commit/a7bd8ee436b4777e9b22de77aad3c8e2b496dd66))
* resolve issues [#699](https://github.com/ayomideadeniran/crucible/issues/699), [#702](https://github.com/ayomideadeniran/crucible/issues/702), [#685](https://github.com/ayomideadeniran/crucible/issues/685), and [#690](https://github.com/ayomideadeniran/crucible/issues/690) ([e3c071b](https://github.com/ayomideadeniran/crucible/commit/e3c071b7749de5c48939d7d743135d5da87f4505))
* resolve issues [#703](https://github.com/ayomideadeniran/crucible/issues/703), [#693](https://github.com/ayomideadeniran/crucible/issues/693), [#705](https://github.com/ayomideadeniran/crucible/issues/705), and [#707](https://github.com/ayomideadeniran/crucible/issues/707) ([b4b5b85](https://github.com/ayomideadeniran/crucible/commit/b4b5b85f6f2482d78dda998d88e6223d113b136d))
* resolve issues 697, 700, 696, and 688 ([9bda658](https://github.com/ayomideadeniran/crucible/commit/9bda65841d0a2ad2349b0fcfe0c9b1a807b7f11f)), closes [#697](https://github.com/ayomideadeniran/crucible/issues/697) [#700](https://github.com/ayomideadeniran/crucible/issues/700) [#696](https://github.com/ayomideadeniran/crucible/issues/696) [#688](https://github.com/ayomideadeniran/crucible/issues/688)
* resolve multiple infrastructure and quality issues ([ff92567](https://github.com/ayomideadeniran/crucible/commit/ff925673f920c80d5cbc90d7962b44ba98c3bb54)), closes [#713](https://github.com/ayomideadeniran/crucible/issues/713) [#711](https://github.com/ayomideadeniran/crucible/issues/711) [#710](https://github.com/ayomideadeniran/crucible/issues/710) [#704](https://github.com/ayomideadeniran/crucible/issues/704)
* **security,testing:** implement dynamic rate limiting and property tests ([#741](https://github.com/ayomideadeniran/crucible/issues/741), [#740](https://github.com/ayomideadeniran/crucible/issues/740)) ([406ee20](https://github.com/ayomideadeniran/crucible/commit/406ee2072db500ad859186e9dca779219f448297))
* **security:** add audit log tamper protection hashes with SHA-256 chaining ([#743](https://github.com/ayomideadeniran/crucible/issues/743)) ([c0729de](https://github.com/ayomideadeniran/crucible/commit/c0729dede7cac1b84f78e0addb8d774bf726b836))
* **security:** sanitize log payload inputs to prevent log injection ([#744](https://github.com/ayomideadeniran/crucible/issues/744)) ([c8a401a](https://github.com/ayomideadeniran/crucible/commit/c8a401a73de8d410c6aab8190eff541306c5867c))
* split worker startup from http server lifecycle using cancellation token ([659dfed](https://github.com/ayomideadeniran/crucible/commit/659dfedb81e7d8373686c5913d7c737b4c312832))
* **token:** add token_client/asset_client escape hatches ([#546](https://github.com/ayomideadeniran/crucible/issues/546)) ([0f168e6](https://github.com/ayomideadeniran/crucible/commit/0f168e68f04dab9fa4896c107931e4b86807367c))
* **vesting:** implement checked arithmetic for vesting schedule boundaries ([0863bc5](https://github.com/ayomideadeniran/crucible/commit/0863bc53b1f43f1fe8a56083d28fa82ad830d909))

### Bug Fixes

* [#782](https://github.com/ayomideadeniran/crucible/issues/782) - Add Display impl and caching for CostReport::report() ([d9067c1](https://github.com/ayomideadeniran/crucible/commit/d9067c185f927b0b14dc796f119894029df57b95))
* **#535:** skip events without contract_id to avoid panics ([849bbfb](https://github.com/ayomideadeniran/crucible/commit/849bbfb31cba3588800ce522330bb58a33ec459f)), closes [#535](https://github.com/ayomideadeniran/crucible/issues/535)
* add prometheus to Cargo.toml, wire router, remove dangling state file ([2f49c95](https://github.com/ayomideadeniran/crucible/commit/2f49c959221aad9e461aba45b439beaf7bf8b00b))
* assert_emitted! searches for matching event instead of full-log equality ([d5aed26](https://github.com/ayomideadeniran/crucible/commit/d5aed26a052629489febe6da6b91829cf3d35c9a))
* **backend,contracts:** resolve [#787](https://github.com/ayomideadeniran/crucible/issues/787) 503 pool timeout and [#789](https://github.com/ayomideadeniran/crucible/issues/789) property fuzz tests ([25ec017](https://github.com/ayomideadeniran/crucible/commit/25ec01791ce0f30f4a5485d491b0d5dfdc166e98))
* **backend:** remove duplicate config and workers module declarations in lib.rs ([62788e3](https://github.com/ayomideadeniran/crucible/commit/62788e3e7f2baa68b24de59892bc0649841b8940))
* **ci:** Stabilize snapshot CI testing and compilation ([8264dd0](https://github.com/ayomideadeniran/crucible/commit/8264dd0db48ed9105d4e68a94c4a7a327cb81a0c))
* correctly overwrite files and finalize simulation logic ([c9d45df](https://github.com/ayomideadeniran/crucible/commit/c9d45dfab55dd7fa39ef8219e80afb1d26b74969))
* create accounts before lookup in reputation contract tests ([#493](https://github.com/ayomideadeniran/crucible/issues/493)) ([aa7732d](https://github.com/ayomideadeniran/crucible/commit/aa7732d0077ee4043480674a70d6ecd187f9c34f))
* **crucible-macros:** improve fixture reset() diagnostic for missing setup() ([62e5dc8](https://github.com/ayomideadeniran/crucible/commit/62e5dc802424de9fdfb7c935382232132805e691))
* **crucible:** clear mock_all_auths after simulate() to prevent auth bypass leaking ([7aa6ae2](https://github.com/ayomideadeniran/crucible/commit/7aa6ae279026445d8aacb19f758293fdd7b5ea30))
* **crucible:** implement real snapshot storage/comparison in CostReport ([0661169](https://github.com/ayomideadeniran/crucible/commit/0661169de8a5ec404d16794c1d693228e21396e8)), closes [#486](https://github.com/ayomideadeniran/crucible/issues/486)
* **crucible:** remove cdylib crate type - crucible is a test utility library, not a Soroban contract ([73c2338](https://github.com/ayomideadeniran/crucible/commit/73c233811f4eddf6d366768aa697168d9c5b90ea)), closes [#530](https://github.com/ayomideadeniran/crucible/issues/530)
* **frontend,backend:** resolve syntax errors, duplicate declarations, and test setup localStorage mocks ([60908ed](https://github.com/ayomideadeniran/crucible/commit/60908edd23777454b7a5500205b43b61e93ca190))
* **frontend:** merge upstream/main — integrate MultiChainDashboard, ContractAbiExplorer, and backend compiler/dependency services; resolve App.tsx and App.css conflicts; fix upstream test assertions ([2200bd8](https://github.com/ayomideadeniran/crucible/commit/2200bd84d139a63d00971913a90150920ebed59a))
* **frontend:** resolve module resolution errors in App.tsx by removing missing imports ([92fd4ad](https://github.com/ayomideadeniran/crucible/commit/92fd4ad910cab72949d1b12e48d2c511742a20f0))
* **issue-205:** Add proper error handling and overflow protection in trigger_profile_collection handler ([f2bba7a](https://github.com/ayomideadeniran/crucible/commit/f2bba7af4381cb0084ece3d7e9dad8498850419d))
* remove crate-wide deprecated API suppression and update SDK calls ([8a8c71a](https://github.com/ayomideadeniran/crucible/commit/8a8c71a129d80f3eaac283604d87ca86348e3e5d))
* resolve clippy unused variable warning in simulation logic ([cc70bee](https://github.com/ayomideadeniran/crucible/commit/cc70beedf6b7d9b4a98da6cc89b229b3da0e809c))
* resolve duplicate config imports and add backend check to CI ([2b8e77d](https://github.com/ayomideadeniran/crucible/commit/2b8e77db014d030b5d9bd44d91cef9297c08e60e))
* resolve issues 695, 682, 698, and 692 ([8e9eaa0](https://github.com/ayomideadeniran/crucible/commit/8e9eaa05c6a1174785cdde3fc300cf4359d57fb2)), closes [#682](https://github.com/ayomideadeniran/crucible/issues/682) [#695](https://github.com/ayomideadeniran/crucible/issues/695) [#698](https://github.com/ayomideadeniran/crucible/issues/698) [#692](https://github.com/ayomideadeniran/crucible/issues/692)
* **routes:** deduplicate /api/v1/contracts, /networks, /admin, /coverage and define contracts_router ([#560](https://github.com/ayomideadeniran/crucible/issues/560)) ([8e8d76c](https://github.com/ayomideadeniran/crucible/commit/8e8d76c2d4e64df949b76b9303589f3ec63079cc))
* **snapshots:** fail on missing snapshots instead of writing files silently ([b70a66a](https://github.com/ayomideadeniran/crucible/commit/b70a66a5cb015af9e83b5d929d19ff95d581f586)), closes [#550](https://github.com/ayomideadeniran/crucible/issues/550)
* **treasury:** require auth from each signer in withdraw ([0c002f6](https://github.com/ayomideadeniran/crucible/commit/0c002f6b246125b1423e54a928538cc0ccaf86cd)), closes [#496](https://github.com/ayomideadeniran/crucible/issues/496)
* unify event topic comparison strategy across public helpers ([#533](https://github.com/ayomideadeniran/crucible/issues/533)) ([e833486](https://github.com/ayomideadeniran/crucible/commit/e83348674d45d5e2f056fb81192cfbab2faa2372))
* update simulation test expectations for mocked rollback and fix formatting ([8cfd6ab](https://github.com/ayomideadeniran/crucible/commit/8cfd6abb803565b9980003dee40c063f3cc665a9))
* **vesting:** validate initialization parameters before transferring funds ([883c79a](https://github.com/ayomideadeniran/crucible/commit/883c79ab9dcfb4bbe826bc181b15b59017dc9f56)), closes [#556](https://github.com/ayomideadeniran/crucible/issues/556)

## [1.3.0](https://github.com/benelabs/crucible/compare/v1.2.0...v1.3.0) (2026-08-02)

### Features

* **crucible:** add 'full' feature flag ([#788](https://github.com/benelabs/crucible/issues/788)) and MockEnv token accessors ([#786](https://github.com/benelabs/crucible/issues/786)) ([2469c30](https://github.com/benelabs/crucible/commit/2469c300a5fec35179db105fe5bcfbb2d1d87fe1))

### Bug Fixes

* **backend,contracts:** resolve [#787](https://github.com/benelabs/crucible/issues/787) 503 pool timeout and [#789](https://github.com/benelabs/crucible/issues/789) property fuzz tests ([25ec017](https://github.com/benelabs/crucible/commit/25ec01791ce0f30f4a5485d491b0d5dfdc166e98))

## [1.2.0](https://github.com/benelabs/crucible/compare/v1.1.0...v1.2.0) (2026-08-02)

### Features

* implement request id propagation and mock testing utilities ([4b8e1fa](https://github.com/benelabs/crucible/commit/4b8e1fa18d6d4c0dab64776c46c7d973c9caf46d))

## [1.1.0](https://github.com/benelabs/crucible/compare/v1.0.0...v1.1.0) (2026-08-02)

### Features

* add assert_approx_eq macro and allowance-flow mock tests ([f0035fc](https://github.com/benelabs/crucible/commit/f0035fc760133bfde6015834d5a7be55eff72178)), closes [#631](https://github.com/benelabs/crucible/issues/631) [#632](https://github.com/benelabs/crucible/issues/632)
* improve backend error responses, redis retry strategy, sys metrics, and worker shutdown ([53c94e0](https://github.com/benelabs/crucible/commit/53c94e0579d2a651743f5feacd4810cf3fa461af))

## 1.0.0 (2026-08-02)

### Features

*  Build Permission Validation Middleware ([2e77a3b](https://github.com/benelabs/crucible/commit/2e77a3b4a096fd256083190a4766955cb0ee1a48))
* **#567:** Add sanitized config dumping for support diagnostics ([249e420](https://github.com/benelabs/crucible/commit/249e4204bd2063fcb69104de80936799e6dc01dc)), closes [#567](https://github.com/benelabs/crucible/issues/567)
* add contract logging, compliance checks, admin APIs, template library and backend build fixes ([4278099](https://github.com/benelabs/crucible/commit/4278099466d84a3bc7c55848ae8a89210cb4cd89))
* add cross-contract communication example ([274edcf](https://github.com/benelabs/crucible/commit/274edcf02e41ad2927fe95b6ba149f3ee29aca1d)), closes [#417](https://github.com/benelabs/crucible/issues/417)
* add database backup and restore service binary ([f93c8ad](https://github.com/benelabs/crucible/commit/f93c8adecace79e75ec7d0677624a4bb9d307f57))
* add database seeding utilities and feature flag service ([6a3ac74](https://github.com/benelabs/crucible/commit/6a3ac7474e058a3c601b060d1d5688cd19fd44ee))
* add deploy_health handler with DB, Redis caching, and tests ([8b806f1](https://github.com/benelabs/crucible/commit/8b806f1ee131506f4035ce42b650aac492d7ab80))
* add human-unit helpers for MockToken display amounts ([2d8a02f](https://github.com/benelabs/crucible/commit/2d8a02f980f634c125df9a4b5e205d0938d71e27))
* add JSON schema generator to backend ([c5a07c4](https://github.com/benelabs/crucible/commit/c5a07c40850195028c7be4aa68abe4b9b9c69f31))
* add request validation and payload size limits for contract endpoints ([69db7ea](https://github.com/benelabs/crucible/commit/69db7ea73f1cf802b6a7308c4af27b2079481edc)), closes [#569](https://github.com/benelabs/crucible/issues/569)
* add safe Stroops constructors and avoid lossy f64 conversion ([ebdaaf1](https://github.com/benelabs/crucible/commit/ebdaaf16a1fc0b5dbc92662e8d9737916fd2301c))
* add scoped mock auth API (with_mock_all_auths, mock_all_auths_scoped) ([fda0c77](https://github.com/benelabs/crucible/commit/fda0c77df0fc8d5c3c95d327219f75a8186cfd00))
* add structured logger utility ([88813bb](https://github.com/benelabs/crucible/commit/88813bb7d36c75e99a29c04f65406262b39c026f))
* added the required contracts ([c5ffee6](https://github.com/benelabs/crucible/commit/c5ffee638c6ea8ffe2541ddaddeb56a8f172ec96))
* **api:** implement Build Error Analytics Dashboard API with Axum, SQLx, Redis, tracing, and tests ([#169](https://github.com/benelabs/crucible/issues/169)) ([ae755c6](https://github.com/benelabs/crucible/commit/ae755c6168bc67997555061c6811c27db41e2532))
* **audit:** implement audit log export functionality (Issue [#409](https://github.com/benelabs/crucible/issues/409)) ([d244764](https://github.com/benelabs/crucible/commit/d244764ae3241b7b53ab6043ecbc364f67ac25d0))
* **backend:** add audit logging for security events with Axum, SQLx, Redis, tracing, docs, and tests ([#171](https://github.com/benelabs/crucible/issues/171)) ([8ec0ced](https://github.com/benelabs/crucible/commit/8ec0ceddac5350800b74e28b447b6e9afcd3db2f))
* **backend:** add build dedup and fixture factory ([b1a5d48](https://github.com/benelabs/crucible/commit/b1a5d489595dcdbdd26af42664db5b233a8aa360))
* **backend:** add contract execution sandbox service ([995f5c9](https://github.com/benelabs/crucible/commit/995f5c97c393b1440d8d4f703cbe8c07927bb1a9))
* **backend:** add contract upgrade path management ([a8038c3](https://github.com/benelabs/crucible/commit/a8038c349ba64688e91e75a3f299992851b539ea))
* **backend:** add OpenTelemetry tracing across services ([#251](https://github.com/benelabs/crucible/issues/251)) ([13b7d7e](https://github.com/benelabs/crucible/commit/13b7d7ef97f86e22139f4d02477a2e4870f9e1ab))
* **backend:** add Stellar contract benchmarking service ([2a246a0](https://github.com/benelabs/crucible/commit/2a246a0322b7998eaee50a92ef14ad4e2faa8228))
* **backend:** add test coverage reporting with PostgreSQL persistence and Redis caching ([#235](https://github.com/benelabs/crucible/issues/235)) ([97895c9](https://github.com/benelabs/crucible/commit/97895c97644035daa96ac6d2890cdd87b82987f9))
* **backend:** add typed contracts and cache metrics ([054c669](https://github.com/benelabs/crucible/commit/054c669e244f28fc1f9a042508a76e589935dc31))
* **backend:** expose cache metrics routes ([1e31c5e](https://github.com/benelabs/crucible/commit/1e31c5e3c016b06a381a12b8e8645c04b820217d))
* **backend:** harden CORS configuration for production ([e541266](https://github.com/benelabs/crucible/commit/e54126692fca51990bfff8aa27452d040d4433ca))
* **backend:** implement comprehensive request validation (issue [#193](https://github.com/benelabs/crucible/issues/193)) ([2e50cca](https://github.com/benelabs/crucible/commit/2e50ccafb35f07cd0338d04636830abbd434b521))
* **backend:** implement contract test coverage reporting service ([9059176](https://github.com/benelabs/crucible/commit/9059176e47f83fa87ec33747267fdebdcb8889d0))
* **backend:** implement database backup and restore (issue [#170](https://github.com/benelabs/crucible/issues/170)) ([884e440](https://github.com/benelabs/crucible/commit/884e4407a0aa98597575807c459bfcfc7d95dfaf))
* **backend:** implement graceful shutdown, concurrent executor, test db utils, and Redis job queue ([402912d](https://github.com/benelabs/crucible/commit/402912de746a3dc37eb2b1ed738ad6b808daa4d9)), closes [#176](https://github.com/benelabs/crucible/issues/176) [#186](https://github.com/benelabs/crucible/issues/186) [#179](https://github.com/benelabs/crucible/issues/179) [#174](https://github.com/benelabs/crucible/issues/174)
* **backend:** implement HTTP 411 Length Required status code handling ([f196c71](https://github.com/benelabs/crucible/commit/f196c7192b642d768a48334e949387779ff646ca)), closes [#411](https://github.com/benelabs/crucible/issues/411)
* **backend:** implement integration test framework ([#225](https://github.com/benelabs/crucible/issues/225)) ([c89b514](https://github.com/benelabs/crucible/commit/c89b514e39a70a6602e8924e593048317310ec99))
* **backend:** implement issues [#214](https://github.com/benelabs/crucible/issues/214), [#219](https://github.com/benelabs/crucible/issues/219), [#256](https://github.com/benelabs/crucible/issues/256), [#264](https://github.com/benelabs/crucible/issues/264) ([f2abe0b](https://github.com/benelabs/crucible/commit/f2abe0ba6080f5655856cc1f0dcc03ca2e75ba68))
* **backend:** implement job priority system (issue [#190](https://github.com/benelabs/crucible/issues/190)) ([f54d93b](https://github.com/benelabs/crucible/commit/f54d93bc8059defebe6059d75086ea4cb57c5ee9))
* **backend:** implement Redis cache invalidation system (issue [#195](https://github.com/benelabs/crucible/issues/195)) ([402ac9b](https://github.com/benelabs/crucible/commit/402ac9b072ee053545389778455594e526fe340a))
* **backend:** implement User factory and standardize test utility APIs ([d0a7f54](https://github.com/benelabs/crucible/commit/d0a7f54bc8b3e4022478f116ab28c293540f700d))
* **backend:** require admin auth on privileged admin/config endpoints ([31c1ef8](https://github.com/benelabs/crucible/commit/31c1ef8afe4e5f16c63442656d173b2e3a8b5294))
* **backup:** add backup HTTP binary with Redis+SQLx backend and tests ([efa2839](https://github.com/benelabs/crucible/commit/efa283978ae3f36f94063de072f389e759a66a2e))
* Build Dashboard Data API ([0455fe1](https://github.com/benelabs/crucible/commit/0455fe1855dda933c3ff08fa2981eb8eb4116eea))
* build developer onboarding tutorial interface ([#357](https://github.com/benelabs/crucible/issues/357)) ([842ff40](https://github.com/benelabs/crucible/commit/842ff40ac49144775785d05cb59a4d87c74c7118))
* **ci:** add automated Docker multi-arch build pipeline ([#746](https://github.com/benelabs/crucible/issues/746)) ([501be57](https://github.com/benelabs/crucible/commit/501be570a1e3d72fddeec19c750855bd4c0bdf48))
* **ci:** add cargo-deny license and dependency check workflow ([#745](https://github.com/benelabs/crucible/issues/745)) ([d72ec64](https://github.com/benelabs/crucible/commit/d72ec6444ccda06916ba5e10f265dbf870dd80e2))
* **contracts:** add lending borrowing contract with interest rates ([6e870f1](https://github.com/benelabs/crucible/commit/6e870f163980a4af86093524d841ebe7de53ea73))
* **contracts:** add prediction market contract ([dab2f30](https://github.com/benelabs/crucible/commit/dab2f300f6e28f0f7f383ca4b1eb3de9fb1a4918))
* **cost:** add plain cost report output ([2f1e229](https://github.com/benelabs/crucible/commit/2f1e229f18d3ef224747c9d6f0c34ab696bf1120))
* **dashboard:** enhance dashboard metrics and contract stats endpoints ([d6ba30c](https://github.com/benelabs/crucible/commit/d6ba30c1b0390adf10a26c0e6d43b86f08027e07))
* enhance MockEnv and MockToken with duration and stroops helpers ([ea4c9dc](https://github.com/benelabs/crucible/commit/ea4c9dcc5eb9a22c879a5f5ba0a6ab3bfe627072))
* **errors:** build custom error type hierarchy ([#211](https://github.com/benelabs/crucible/issues/211)) ([a16c6a1](https://github.com/benelabs/crucible/commit/a16c6a1383a056df6fb116b42920247a54564e81))
* expose token admin handles and admin rotation state in MockToken ([9f21e8e](https://github.com/benelabs/crucible/commit/9f21e8e280c796e83131ab27fd29362db40a291c)), closes [#545](https://github.com/benelabs/crucible/issues/545)
* extract router construction into testable build_router function ([bf399f1](https://github.com/benelabs/crucible/commit/bf399f1888becd0275fb434ba4a801b81b619a0f)), closes [#561](https://github.com/benelabs/crucible/issues/561)
* **file-validation:** implement file upload validation ([#206](https://github.com/benelabs/crucible/issues/206)) ([56730a2](https://github.com/benelabs/crucible/commit/56730a2afa2940a6bc17ea1bd6254262183d75a1))
* **frontend:** add event listener dashboard live feed ([1be633e](https://github.com/benelabs/crucible/commit/1be633ec825825b18cc4fb4419ac7f386263129e))
* **frontend:** Create gas cost estimator with visualization ([73f3245](https://github.com/benelabs/crucible/commit/73f3245b28d94d069369e97c18d2a4365aa553c7))
* **frontend:** implement transaction simulator interface for Soroban contract dry-runs ([dfc0d16](https://github.com/benelabs/crucible/commit/dfc0d1628570d92cc03d5b05dcf7a54c34fa0ade))
* implement [#784](https://github.com/benelabs/crucible/issues/784) - derive macro for typed contract client wrappers ([7a6382c](https://github.com/benelabs/crucible/commit/7a6382cfa97347aae26344c4095a1d990e881e8e))
* implement AccountHandle and AccountBuilder for pre-funded test accounts ([2c1f7e3](https://github.com/benelabs/crucible/commit/2c1f7e37efa03842a7330ea40e59e454963f92a8))
* implement actual solutions for ADRs, prometheus metrics, argocd manifest and packed state ([d88e528](https://github.com/benelabs/crucible/commit/d88e5280cffd20bb61bde040dea2502f651ccae8))
* implement assert_emitted! and assert_not_emitted! macros ([cf22efc](https://github.com/benelabs/crucible/commit/cf22efc5502fa6b0f7d2150af74e250988471988))
* implement assert_reverts and assert_approx_eq macros ([417dd9e](https://github.com/benelabs/crucible/commit/417dd9eef16d07393dbcf4e7c46b25b062cff149))
* implement audit logging, deploy health, performance profiling, and config hot-reload ([3d70a66](https://github.com/benelabs/crucible/commit/3d70a6698ece7f576f7196c466e4801868e7a795)), closes [#503](https://github.com/benelabs/crucible/issues/503) [#487](https://github.com/benelabs/crucible/issues/487) [#505](https://github.com/benelabs/crucible/issues/505) [#506](https://github.com/benelabs/crucible/issues/506) [#503](https://github.com/benelabs/crucible/issues/503) [#487](https://github.com/benelabs/crucible/issues/487) [#505](https://github.com/benelabs/crucible/issues/505) [#506](https://github.com/benelabs/crucible/issues/506)
* implement backend service layer and APIs ([99ccbc1](https://github.com/benelabs/crucible/commit/99ccbc157b749493c59ff40620110897ea3fb6f6)), closes [#215](https://github.com/benelabs/crucible/issues/215) [#216](https://github.com/benelabs/crucible/issues/216) [#217](https://github.com/benelabs/crucible/issues/217) [#218](https://github.com/benelabs/crucible/issues/218)
* Implement Build System Metrics Exporter ([#253](https://github.com/benelabs/crucible/issues/253)) ([49822c7](https://github.com/benelabs/crucible/commit/49822c7874220b2f4d76547b0339a20803cbfd0b))
* implement business metrics tracking service ([#220](https://github.com/benelabs/crucible/issues/220)) ([29a946c](https://github.com/benelabs/crucible/commit/29a946cf7ee7fba6b0dc2ba9c35eea0a4b0721d6))
* implement business metrics tracking service ([#220](https://github.com/benelabs/crucible/issues/220)) ([925a46c](https://github.com/benelabs/crucible/commit/925a46cbb3360368ac275df787d11cb32f84e0cd))
* implement config hot-reload and fix corrupted backend files ([69caa37](https://github.com/benelabs/crucible/commit/69caa37e33d4b4ad426557f8bccfe1043b798dd9))
* implement contract registry, doc generator, monitor alert, and security scanner services ([4690510](https://github.com/benelabs/crucible/commit/4690510c5c47f00a4f97375bdfcf991b906d7c2e)), closes [#412](https://github.com/benelabs/crucible/issues/412) [#384](https://github.com/benelabs/crucible/issues/384) [#381](https://github.com/benelabs/crucible/issues/381) [#370](https://github.com/benelabs/crucible/issues/370) [#412](https://github.com/benelabs/crucible/issues/412) [#384](https://github.com/benelabs/crucible/issues/384) [#381](https://github.com/benelabs/crucible/issues/381) [#370](https://github.com/benelabs/crucible/issues/370)
* implement contract rollback, governance, insurance, and oracle contracts ([f715fe0](https://github.com/benelabs/crucible/commit/f715fe063b11fe636d5f85b0ec70c641ebd0ae15))
* implement CostReport and MockEnv::measure ([4b05e92](https://github.com/benelabs/crucible/commit/4b05e92942080a5a31d1a324f264ad29075c8d69))
* implement env.events_matching() ergonomics ([#630](https://github.com/benelabs/crucible/issues/630)) and i18n framework ([#714](https://github.com/benelabs/crucible/issues/714)) ([f08fb85](https://github.com/benelabs/crucible/commit/f08fb85e9fb86d04c0a94593570894b1181c4182))
* implement issues [#645](https://github.com/benelabs/crucible/issues/645), [#646](https://github.com/benelabs/crucible/issues/646), [#647](https://github.com/benelabs/crucible/issues/647), [#648](https://github.com/benelabs/crucible/issues/648) ([d94b9ba](https://github.com/benelabs/crucible/commit/d94b9ba50f5d998898073caf17bffed9595c09c6))
* implement issues [#650](https://github.com/benelabs/crucible/issues/650) [#651](https://github.com/benelabs/crucible/issues/651) [#652](https://github.com/benelabs/crucible/issues/652) [#653](https://github.com/benelabs/crucible/issues/653) ([75de3ca](https://github.com/benelabs/crucible/commit/75de3cae5b59704711a100f5e213a778260c19f7))
* implement issues [#783](https://github.com/benelabs/crucible/issues/783) and [#785](https://github.com/benelabs/crucible/issues/785) - audit export endpoint and Content-Type middleware ([dee3e2f](https://github.com/benelabs/crucible/commit/dee3e2fd3d95de6e6a2931b67c941601005e62b0))
* implement MockEnv and MockToken for Soroban contract testing ([446afc1](https://github.com/benelabs/crucible/commit/446afc13d20bfdc6a09f2f24e10765b04e229f77))
* implement multi-chain dashboard, compilation service, ABI explorer and dependency analyzer ([2e54713](https://github.com/benelabs/crucible/commit/2e54713d639ac8e156372bdc75a94da6a647fccc))
* implement SimulatedTx for transaction dry-runs and fee estimation ([03d85dd](https://github.com/benelabs/crucible/commit/03d85dd052fe16d4a7d2fe43b28f2aa40274d6fa))
* implement structured simulation error reporting ([2e06a03](https://github.com/benelabs/crucible/commit/2e06a03404a1bd7032537a31758d6732ae766c41))
* implement system profiling API and build metrics service for performance tracking ([6583943](https://github.com/benelabs/crucible/commit/6583943d28109ca1771614ee83369aac3d83c563))
* implement WebSocket dashboard, circuit breaker, event indexer, and analytics aggregator ([a45895f](https://github.com/benelabs/crucible/commit/a45895fdbb6fa7902f093c6271e55ac5e173db77)), closes [#358](https://github.com/benelabs/crucible/issues/358) [#364](https://github.com/benelabs/crucible/issues/364) [#373](https://github.com/benelabs/crucible/issues/373) [#382](https://github.com/benelabs/crucible/issues/382) [#358](https://github.com/benelabs/crucible/issues/358) [#364](https://github.com/benelabs/crucible/issues/364) [#373](https://github.com/benelabs/crucible/issues/373) [#382](https://github.com/benelabs/crucible/issues/382)
* Implements contract gas optimization service ([bd20d35](https://github.com/benelabs/crucible/commit/bd20d35786746c19718309a20836d9e4daf35549))
* introduce explicit std feature boundary for filesystem and host-only helpers ([#531](https://github.com/benelabs/crucible/issues/531)) ([d6ab9d1](https://github.com/benelabs/crucible/commit/d6ab9d174d0c2e54624141fa654e9ce244548cfc))
* **metrics:** implement Prometheus metrics collection ([#210](https://github.com/benelabs/crucible/issues/210)) ([7a7bf38](https://github.com/benelabs/crucible/commit/7a7bf3825c8e8452acfe39350826606d4eb2b69a))
* **MockToken:** add transfer_from helper and allowance tests ([7fa546d](https://github.com/benelabs/crucible/commit/7fa546d176f3a47b7f742c43d92c81e268c74b98))
* **prelude:** export CapturedEvent and add events_parsed doc + tests ([4647778](https://github.com/benelabs/crucible/commit/46477783277dd2703deddc199f34a61be853296d)), closes [#532](https://github.com/benelabs/crucible/issues/532)
* Provide CLI report output for CI integration [#644](https://github.com/benelabs/crucible/issues/644) ([549ff82](https://github.com/benelabs/crucible/commit/549ff8211afaf606cfcd50faa0f6af948da6eadb))
* reconcile auth helper naming ([#670](https://github.com/benelabs/crucible/issues/670)) and add calendar/time edge case tests ([#669](https://github.com/benelabs/crucible/issues/669)) ([a05b9bf](https://github.com/benelabs/crucible/commit/a05b9bfaf3edcba708766cdfa9039b0734235677))
* relax SimulatedTx closure lifetime requirements ([#547](https://github.com/benelabs/crucible/issues/547)) ([0d967c8](https://github.com/benelabs/crucible/commit/0d967c811981d066090caa2ca7f04fea65a4236a))
* resolve issues [#680](https://github.com/benelabs/crucible/issues/680), [#683](https://github.com/benelabs/crucible/issues/683), [#684](https://github.com/benelabs/crucible/issues/684), [#691](https://github.com/benelabs/crucible/issues/691) (Governance, GraphQL, Rate Limiting, RSC) ([cb066af](https://github.com/benelabs/crucible/commit/cb066af846fd4856e1e345b4b9770193cdcef517))
* resolve issues [#681](https://github.com/benelabs/crucible/issues/681), [#686](https://github.com/benelabs/crucible/issues/686), [#687](https://github.com/benelabs/crucible/issues/687), [#689](https://github.com/benelabs/crucible/issues/689) ([a7bd8ee](https://github.com/benelabs/crucible/commit/a7bd8ee436b4777e9b22de77aad3c8e2b496dd66))
* resolve issues [#699](https://github.com/benelabs/crucible/issues/699), [#702](https://github.com/benelabs/crucible/issues/702), [#685](https://github.com/benelabs/crucible/issues/685), and [#690](https://github.com/benelabs/crucible/issues/690) ([e3c071b](https://github.com/benelabs/crucible/commit/e3c071b7749de5c48939d7d743135d5da87f4505))
* resolve issues [#703](https://github.com/benelabs/crucible/issues/703), [#693](https://github.com/benelabs/crucible/issues/693), [#705](https://github.com/benelabs/crucible/issues/705), and [#707](https://github.com/benelabs/crucible/issues/707) ([b4b5b85](https://github.com/benelabs/crucible/commit/b4b5b85f6f2482d78dda998d88e6223d113b136d))
* resolve issues 697, 700, 696, and 688 ([9bda658](https://github.com/benelabs/crucible/commit/9bda65841d0a2ad2349b0fcfe0c9b1a807b7f11f)), closes [#697](https://github.com/benelabs/crucible/issues/697) [#700](https://github.com/benelabs/crucible/issues/700) [#696](https://github.com/benelabs/crucible/issues/696) [#688](https://github.com/benelabs/crucible/issues/688)
* resolve multiple infrastructure and quality issues ([ff92567](https://github.com/benelabs/crucible/commit/ff925673f920c80d5cbc90d7962b44ba98c3bb54)), closes [#713](https://github.com/benelabs/crucible/issues/713) [#711](https://github.com/benelabs/crucible/issues/711) [#710](https://github.com/benelabs/crucible/issues/710) [#704](https://github.com/benelabs/crucible/issues/704)
* **security,testing:** implement dynamic rate limiting and property tests ([#741](https://github.com/benelabs/crucible/issues/741), [#740](https://github.com/benelabs/crucible/issues/740)) ([406ee20](https://github.com/benelabs/crucible/commit/406ee2072db500ad859186e9dca779219f448297))
* **security:** add audit log tamper protection hashes with SHA-256 chaining ([#743](https://github.com/benelabs/crucible/issues/743)) ([c0729de](https://github.com/benelabs/crucible/commit/c0729dede7cac1b84f78e0addb8d774bf726b836))
* **security:** sanitize log payload inputs to prevent log injection ([#744](https://github.com/benelabs/crucible/issues/744)) ([c8a401a](https://github.com/benelabs/crucible/commit/c8a401a73de8d410c6aab8190eff541306c5867c))
* split worker startup from http server lifecycle using cancellation token ([659dfed](https://github.com/benelabs/crucible/commit/659dfedb81e7d8373686c5913d7c737b4c312832))
* **token:** add token_client/asset_client escape hatches ([#546](https://github.com/benelabs/crucible/issues/546)) ([0f168e6](https://github.com/benelabs/crucible/commit/0f168e68f04dab9fa4896c107931e4b86807367c))
* **vesting:** implement checked arithmetic for vesting schedule boundaries ([0863bc5](https://github.com/benelabs/crucible/commit/0863bc53b1f43f1fe8a56083d28fa82ad830d909))

### Bug Fixes

* [#782](https://github.com/benelabs/crucible/issues/782) - Add Display impl and caching for CostReport::report() ([d9067c1](https://github.com/benelabs/crucible/commit/d9067c185f927b0b14dc796f119894029df57b95))
* **#535:** skip events without contract_id to avoid panics ([849bbfb](https://github.com/benelabs/crucible/commit/849bbfb31cba3588800ce522330bb58a33ec459f)), closes [#535](https://github.com/benelabs/crucible/issues/535)
* add prometheus to Cargo.toml, wire router, remove dangling state file ([2f49c95](https://github.com/benelabs/crucible/commit/2f49c959221aad9e461aba45b439beaf7bf8b00b))
* assert_emitted! searches for matching event instead of full-log equality ([d5aed26](https://github.com/benelabs/crucible/commit/d5aed26a052629489febe6da6b91829cf3d35c9a))
* **backend:** remove duplicate config and workers module declarations in lib.rs ([62788e3](https://github.com/benelabs/crucible/commit/62788e3e7f2baa68b24de59892bc0649841b8940))
* **ci:** Stabilize snapshot CI testing and compilation ([8264dd0](https://github.com/benelabs/crucible/commit/8264dd0db48ed9105d4e68a94c4a7a327cb81a0c))
* correctly overwrite files and finalize simulation logic ([c9d45df](https://github.com/benelabs/crucible/commit/c9d45dfab55dd7fa39ef8219e80afb1d26b74969))
* create accounts before lookup in reputation contract tests ([#493](https://github.com/benelabs/crucible/issues/493)) ([aa7732d](https://github.com/benelabs/crucible/commit/aa7732d0077ee4043480674a70d6ecd187f9c34f))
* **crucible-macros:** improve fixture reset() diagnostic for missing setup() ([62e5dc8](https://github.com/benelabs/crucible/commit/62e5dc802424de9fdfb7c935382232132805e691))
* **crucible:** clear mock_all_auths after simulate() to prevent auth bypass leaking ([7aa6ae2](https://github.com/benelabs/crucible/commit/7aa6ae279026445d8aacb19f758293fdd7b5ea30))
* **crucible:** implement real snapshot storage/comparison in CostReport ([0661169](https://github.com/benelabs/crucible/commit/0661169de8a5ec404d16794c1d693228e21396e8)), closes [#486](https://github.com/benelabs/crucible/issues/486)
* **crucible:** remove cdylib crate type - crucible is a test utility library, not a Soroban contract ([73c2338](https://github.com/benelabs/crucible/commit/73c233811f4eddf6d366768aa697168d9c5b90ea)), closes [#530](https://github.com/benelabs/crucible/issues/530)
* **frontend,backend:** resolve syntax errors, duplicate declarations, and test setup localStorage mocks ([60908ed](https://github.com/benelabs/crucible/commit/60908edd23777454b7a5500205b43b61e93ca190))
* **frontend:** merge upstream/main — integrate MultiChainDashboard, ContractAbiExplorer, and backend compiler/dependency services; resolve App.tsx and App.css conflicts; fix upstream test assertions ([2200bd8](https://github.com/benelabs/crucible/commit/2200bd84d139a63d00971913a90150920ebed59a))
* **frontend:** resolve module resolution errors in App.tsx by removing missing imports ([92fd4ad](https://github.com/benelabs/crucible/commit/92fd4ad910cab72949d1b12e48d2c511742a20f0))
* **issue-205:** Add proper error handling and overflow protection in trigger_profile_collection handler ([f2bba7a](https://github.com/benelabs/crucible/commit/f2bba7af4381cb0084ece3d7e9dad8498850419d))
* remove crate-wide deprecated API suppression and update SDK calls ([8a8c71a](https://github.com/benelabs/crucible/commit/8a8c71a129d80f3eaac283604d87ca86348e3e5d))
* resolve clippy unused variable warning in simulation logic ([cc70bee](https://github.com/benelabs/crucible/commit/cc70beedf6b7d9b4a98da6cc89b229b3da0e809c))
* resolve duplicate config imports and add backend check to CI ([2b8e77d](https://github.com/benelabs/crucible/commit/2b8e77db014d030b5d9bd44d91cef9297c08e60e))
* resolve issues 695, 682, 698, and 692 ([8e9eaa0](https://github.com/benelabs/crucible/commit/8e9eaa05c6a1174785cdde3fc300cf4359d57fb2)), closes [#682](https://github.com/benelabs/crucible/issues/682) [#695](https://github.com/benelabs/crucible/issues/695) [#698](https://github.com/benelabs/crucible/issues/698) [#692](https://github.com/benelabs/crucible/issues/692)
* **routes:** deduplicate /api/v1/contracts, /networks, /admin, /coverage and define contracts_router ([#560](https://github.com/benelabs/crucible/issues/560)) ([8e8d76c](https://github.com/benelabs/crucible/commit/8e8d76c2d4e64df949b76b9303589f3ec63079cc))
* **snapshots:** fail on missing snapshots instead of writing files silently ([b70a66a](https://github.com/benelabs/crucible/commit/b70a66a5cb015af9e83b5d929d19ff95d581f586)), closes [#550](https://github.com/benelabs/crucible/issues/550)
* **treasury:** require auth from each signer in withdraw ([0c002f6](https://github.com/benelabs/crucible/commit/0c002f6b246125b1423e54a928538cc0ccaf86cd)), closes [#496](https://github.com/benelabs/crucible/issues/496)
* unify event topic comparison strategy across public helpers ([#533](https://github.com/benelabs/crucible/issues/533)) ([e833486](https://github.com/benelabs/crucible/commit/e83348674d45d5e2f056fb81192cfbab2faa2372))
* update simulation test expectations for mocked rollback and fix formatting ([8cfd6ab](https://github.com/benelabs/crucible/commit/8cfd6abb803565b9980003dee40c063f3cc665a9))
* **vesting:** validate initialization parameters before transferring funds ([883c79a](https://github.com/benelabs/crucible/commit/883c79ab9dcfb4bbe826bc181b15b59017dc9f56)), closes [#556](https://github.com/benelabs/crucible/issues/556)
