# Architecture Decision Records

This directory contains the Architecture Decision Records (ADRs) for the Crucible project.

ADRs document important architectural decisions, including the context, alternatives considered, and the final decision.

## Index

| ADR | Title | Status |
|-----|-------|--------|
| [0001](0001-record-architecture-decisions.md) | Record Architecture Decisions | Accepted |

## Creating a New ADR

1. Copy [`TEMPLATE.md`](TEMPLATE.md) to a new file `docs/adr/NNNN-title-with-dashes.md`,
   where `NNNN` is the next sequential number.
2. Fill in every section of the template.
3. Add a row to the index table above.
4. Open a pull request; ADRs follow the same review process as code changes.
5. Once merged, the status moves from **Proposed** to **Accepted**.

### Status lifecycle

```
Proposed → Accepted → Deprecated
                    ↘ Superseded by ADR-XXXX
```

### Naming convention

```
docs/adr/NNNN-short-title-with-dashes.md
```

Example: `docs/adr/0002-use-axum-as-http-framework.md`
