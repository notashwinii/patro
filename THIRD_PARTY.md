# Third-Party Notices

Patro is distributed under Apache-2.0. This file records third-party code and
data included in, derived into, or required to build the project. Full resolved
dependency licensing is checked in CI with `cargo-deny` using
[`deny.toml`](deny.toml).

## Calendar data

`src/calendar/data.rs` is normalized from the lookup table in
[`skshetry/bscal`](https://github.com/skshetry/bscal) commit
[`ecdbd6925391c369497e27d7c9722e73f7ac77e1`](https://github.com/skshetry/bscal/tree/ecdbd6925391c369497e27d7c9722e73f7ac77e1),
copyright 2024 skshetry, under the MIT License. The normalized source file hash,
anchor, supported range, and review procedure are recorded in
[`docs/DATA_REVIEW.md`](docs/DATA_REVIEW.md).

No upstream source code or lookup file is vendored in this repository.

The derived table retains this required MIT notice:

```text
MIT License

Copyright (c) 2024 skshetry

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## Direct Rust dependencies

| Package | Locked version | License |
| --- | --- | --- |
| [chrono](https://crates.io/crates/chrono) | 0.4.45 | MIT OR Apache-2.0 |
| [clap](https://crates.io/crates/clap) | 4.6.6 | MIT OR Apache-2.0 |
| [crossterm](https://crates.io/crates/crossterm) | 0.29.0 | MIT |
| [serde](https://crates.io/crates/serde) | 1.0.229 | MIT OR Apache-2.0 |
| [serde_json](https://crates.io/crates/serde_json) | 1.0.151 | MIT OR Apache-2.0 |
| [terminal_size](https://crates.io/crates/terminal_size) | 0.4.4 | MIT OR Apache-2.0 |
| [unicode-width](https://crates.io/crates/unicode-width) | 0.2.2 | MIT OR Apache-2.0 |

The locked transitive dependency graph is in [`Cargo.lock`](Cargo.lock). Its
licenses are governed by the policy in `deny.toml`; update this record whenever
direct dependencies or data sources change.
