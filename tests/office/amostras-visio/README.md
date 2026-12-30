# Visio test fixtures

These `.vsd` files are the test documents of the **libvisio** project
(https://git.libreoffice.org/libvisio), licensed under the **Mozilla Public
License 2.0** (same as this workspace). They were fetched from the libvisio
git repository (`src/test/data/`) on 2026-08-24 and are used here as black-box
test inputs.

| File | Binary version | What it exercises |
|---|---|---|
| `Visio6TextFieldsWithUnits.vsd` | 6 (Visio 2000) | v6 ANSI shape text, page shell |
| `Visio6PlanWithDimensions.vsd` | 6 | v6 page shell / embedded-OLE plan |
| `Visio11PlanWithDimensions.vsd` | 11 (Visio 2002/03) | rich page, 44 shapes, geometry sections, text, page scale |
| `Visio11FormatLine.vsd` | 11 | 100 shapes with line-format geometry (move/line rows) |
| `tdf76829-numeric-format.vsd` | 11 | numeric + date text fields |
| `fdo86729-ms1252.vsd` | 11 | small drawing + ANSI text |
| `Visio5PlanWithDimensions.vsd` | 5 | older (1992-1999) binary format — must be rejected cleanly |

SHA-256 hashes:

```
0245e65872e1af88e2f2ebfcb4b3f661d68b9b0cf05bd4207625a61db8f4bc88  Visio6TextFieldsWithUnits.vsd
e2369c41a0d7b25c4e3f7167033684fc436b3662ba78d08c1e3f8fe97a23f640  Visio6PlanWithDimensions.vsd
8fbd687000f3b7d3d3d409ff2e1a4a4ab95f5c38f5c6ca734ac3799a2b504a87  Visio11PlanWithDimensions.vsd
55ca3aae6fe1ac96150cea0783aeac8059eee2575c0c46760fd9f7828fa683bd  Visio11FormatLine.vsd
bed31fd569992e6777ca4fcef6c25460fa6fa639d20eaed4a660787a489cc031  tdf76829-numeric-format.vsd
b570b47d68d9e3a84ac3683034dde3fa72b624d8037de3c5c3707ef3a8a6e686  fdo86729-ms1252.vsd
7ca19851d2aab6b30b1e6a11f1d95f4e05c00d1557e4594d63a9a9cf22126b02  Visio5PlanWithDimensions.vsd
```
