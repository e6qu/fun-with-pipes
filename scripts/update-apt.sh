#!/usr/bin/env bash
# Read the Ubuntu package lists on a GitHub runner; any list that fails is an error.
# The runner image also lists packages.microsoft.com, which limits requests (HTTP 429).
# Nothing is installed from there, so its entries are removed first.
set -euo pipefail

test "${GITHUB_ACTIONS:-}" = true
test "$(uname -s)" = Linux

for list in /etc/apt/sources.list.d/*; do
    if test -f "$list" && grep -q 'packages\.microsoft\.com' "$list"; then
        sudo rm "$list"
    fi
done
sudo apt-get -o Acquire::http::Timeout=30 -o Acquire::https::Timeout=30 \
    -o Acquire::Retries=3 -o APT::Update::Error-Mode=any update
