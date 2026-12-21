// Copyright 2026 The c-kzg-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The program's root for Cargo.

mod blobs;

use std::process::ExitCode;

fn main() -> ExitCode {
    blobs::main()
}
