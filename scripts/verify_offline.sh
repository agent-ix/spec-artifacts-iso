#!/usr/bin/env bash
set -euo pipefail

# NFR-001 metric 2: dependency installation happens before this verifier
# (`make install modules` and `cargo fetch --locked`). Each measured command
# runs in its own network namespace, and failure to establish isolation stops
# the gate before either command is launched. CARGO_NET_OFFLINE keeps cargo
# from trying the network at all.
unshare --net /bin/true
unshare --net make schemas-check
CARGO_NET_OFFLINE=true unshare --net make test
