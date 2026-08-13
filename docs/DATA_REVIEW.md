# Calendar Data Review

**Review date:** 2026-08-13
**Scope:** Patro's embedded BS 1970–2100 month-length table, conversion anchor,
and independently sourced regression pairs.

This record documents the evidence behind the product data. It does not vendor
an upstream repository, lookup table, or audit tool.

## Pinned source verification

The runtime table in [`src/calendar/data.rs`](../src/calendar/data.rs) is
normalized from [`skshetry/bscal`](https://github.com/skshetry/bscal) commit
[`ecdbd6925391c369497e27d7c9722e73f7ac77e1`](https://github.com/skshetry/bscal/tree/ecdbd6925391c369497e27d7c9722e73f7ac77e1).
The review checked that:

- `bscal/__init__.py` has SHA-256
  `707cb62fa7df8f880d246c9d5ab8a313ac57385005a0e5222913c7d634f6c955`;
- the repository's [`LICENSE`](https://github.com/skshetry/bscal/blob/ecdbd6925391c369497e27d7c9722e73f7ac77e1/LICENSE)
  is MIT, copyright 2024 skshetry; and
- its conversion tests record the same supported endpoints: BS 1970-01-01 = AD
  1913-04-13 and BS 2100-12-30 = AD 2044-04-12.

The module documentation, product specification, and README contain the same
commit, hash, range, anchor, and license. A future table correction must update
all of those records, add a regression test, and add a changelog entry.

## Independent golden dates

The following values come from implementations independent of Patro's selected
runtime source. They are encoded as reciprocal regression tests in
[`src/date/mod.rs`](../src/date/mod.rs).

| BS date | AD date | Independent source |
| --- | --- | --- |
| 2073-12-15 | 2017-03-28 | [`medic/bikram-sambat` README](https://github.com/medic/bikram-sambat/blob/1aabdf9d6dd9ab560f289fc0427ae410cfd523c2/README.md) |
| 2077-05-19 | 2020-09-04 | [`4mritGiri/npdatetime` README](https://github.com/4mritGiri/npdatetime/blob/a8a860a53006ac5d71c4b87fd8eadb8f5f724f54/README.md) |
| 2081-04-09 | 2024-07-24 | [`medic/bikram-sambat` README](https://github.com/medic/bikram-sambat/blob/1aabdf9d6dd9ab560f289fc0427ae410cfd523c2/README.md) |

`npdatetime` describes a lookup-table and astronomical conversion design;
`medic/bikram-sambat` is a separate JavaScript/Java implementation. Review of
the pinned source trees found no reference to `skshetry/bscal`. Agreement on
these three dates does not establish universal historical correctness; it
protects representative, independently reported conversions against accidental
table or algorithm drift.

## Reproduction

Review the pinned upstream source without adding it to this repository:

```console
git clone https://github.com/skshetry/bscal.git /tmp/bscal-audit
git -C /tmp/bscal-audit checkout --detach ecdbd6925391c369497e27d7c9722e73f7ac77e1
sha256sum /tmp/bscal-audit/bscal/__init__.py
```

Then run Patro's complete validation suite:

```console
./scripts/check.sh
```
