#!/bin/sh
# Copyright 2026 The c-kzg-rattle Authors
# SPDX-License-Identifier: GPL-3.0-only

# Downloads the official test vectors, also those of the curve, into tests/vectors, and checks their SHA-256.
set -eu
cd "$(dirname "$0")"
mkdir -p vectors/bls vectors/crypto
cd vectors

fetch() { # FILE SHA256 URL
    if ! echo "$2  $1" | sha256sum --check --status 2>/dev/null; then
        curl --fail --location --silent --show-error --output "$1" "$3"
        echo "$2  $1" | sha256sum --check
    fi
}

fetch bls_tests_yaml.tar.gz a4ef909b6248395094949a3bcdeb4e1b5b999733d4436f2c5006edba99d29279 \
    https://github.com/ethereum/bls12-381-tests/releases/download/v0.1.2/bls_tests_yaml.tar.gz
tar -xzf bls_tests_yaml.tar.gz -C bls
fetch crypto.zip eeb4893eb544f770810d9499007ebb0b9319431ea412bd54736e1c274da3d037 \
    https://github.com/ethereum/cryptography-specs/releases/download/v0.1.0/tests.zip
python3 -m zipfile -e crypto.zip crypto
echo "the vectors are in tests/vectors"
