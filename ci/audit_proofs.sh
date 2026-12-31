#!/usr/bin/env bash
# AX-068 proof-registry audit gate. See tools/audit_proofs.py.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
exec python3 "$ROOT/tools/audit_proofs.py" "$@"
