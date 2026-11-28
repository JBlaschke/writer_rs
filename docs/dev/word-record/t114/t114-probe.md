---
lang: en-GB
---

<!-- T114's scratch probe for the Word reading (docs/dev/word-record,
"T114 Word record"), built with tests/xfmt/case-p.toml: writer's built-in
design. Page 1: the column split of an automatic full-width table with a
long text column and a short numeric one (D30); a loose list item whose
first block is a table (C40); a table of a head row only (C36). Page 2: a
table first on the page after a forced break (does Word keep the cells'
space before at a page top?) and a table that ends the body (C38: no blank
page). Every cell starts with its tag; no cell wraps. -->

TA1 EFH

| TB1 EFH item | TB2 n |
|--------------|-------|
| TC1 EFH the longer text of this column, which stays on one line | TC2 12 |
| TD1 EFH short | TD2 345 |

TE1 EFH

- TF1 EFH

- | TG1 EFH | TG2 EFH |
  |---------|---------|
  | TH1 EFH | TH2 EFH |

- TK1 EFH

TL1 EFH

| TM1 EFH | TM2 EFH |
|---------|---------|

TN1 EFH

:::pagebreak
:::

| TP1 EFH | TP2 EFH |
|---------|---------|
| TQ1 EFH | TQ2 EFH |

TR1 EFH

| TS1 EFH | TS2 EFH |
|---------|---------|
| TT1 EFH | TT2 EFH |
