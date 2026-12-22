#!/usr/bin/env bash
# A test that is switched off still looks green, so none may be.
set -euo pipefail
cd "$(dirname "$0")/.."

if grep -rnE '#\[ignore' src tests --include='*.rs'; then
  echo "These tests are switched off. Fix the cause and switch them on." >&2
  exit 1
fi
