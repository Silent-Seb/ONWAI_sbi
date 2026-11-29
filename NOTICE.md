# NOTICE

ONWAI_sbi
Copyright 2026 the ONWAI_sbi contributors. The code in this repository is licensed under the
Apache License, Version 2.0 (see [`LICENSE`](LICENSE)).

## Third-party material: 3GPP OpenAPI specifications

The generated crates in this repository are derived from the OpenAPI specification files published by 3GPP:

- Source: <https://forge.3gpp.org/rep/all/5G_APIs> (`https://forge.3gpp.org/rep/all/5G_APIs.git`)
- Release: Rel-20 (branch `REL-20`), API version "September 2026"
- Pinned commit: `a781a631e6f0096224040e08b1dd2fd4bdd071b5` (2026-10-03)
- Location in this repo: `specs/5G_APIs` (git submodule pinned to the commit above, unmodified; see `codegen/spec-source.toml`)

> © 2026, 3GPP Organizational Partners (ARIB, ATIS, CCSA, ETSI, TSDSI, TTA, TTC). All rights reserved.

The specification files are not covered by this repository's Apache-2.0 licence. They remain subject to
the terms stated by 3GPP in the upstream repository. Rust code and documentation generated from them
carry the 3GPP attribution: the crate root and the `mod.rs` of every generated module name the source file, the pinned
commit and the copyright holders, and every other generated file names its source file and commit. The normative definitions are the 3GPP
Technical Specifications referenced by each file's `externalDocs` entry; where this software and a
specification disagree, the specification prevails.

"3GPP" is a trademark of ETSI on behalf of the 3GPP Organizational Partners. This project is not
affiliated with or endorsed by 3GPP.
