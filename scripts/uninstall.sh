#!/usr/bin/env bash
# Removes Finance completely: quits the app, deletes /Applications/Finance.app
# and everything in ~/.finance (transactions, uploads, settings) plus the
# caches macOS keeps for it. This repository is never touched, and neither are
# files already saved in a shared folder on your NAS.
#
# Usage: ./scripts/uninstall.sh [--yes]
set -euo pipefail

exec "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/maintenance.sh" uninstall "$@"
