#!/usr/bin/env bash
# Run portion 2.6.4's own test suite (LGPL-3.0-or-later) against spanwise.
#
# The suite is cloned at the pinned tag (commit checked) into a scratch directory, run there
# through the test-only `portion` shim in compat/shim (a re-export of spanwise), and deleted. It
# is never committed to this repository, and nobody working on spanwise reads it: only pass/fail
# and assertion messages are looked at. The suite's README.md stays beside tests/ because one
# test runs the README's examples.
#
# By default the benchmark tests run once as plain tests (`-o addopts= --benchmark-disable`), so
# every one of the 246 tests runs and none is skipped.
#
# Usage: compat/run-upstream-suite.sh [PYTEST ARGS]   (uses `python` on PATH)
#        PYTHON=/path/to/python compat/run-upstream-suite.sh
# The interpreter must have spanwise, pytest and pytest-benchmark installed, and not portion.
set -euo pipefail

PY="${PYTHON:-python}"
PY="$("$PY" -c 'import sys; print(sys.executable)')"
REPO="https://github.com/AlexandreDecan/portion"
TAG="2.6.4"
COMMIT="d3d738bb0671850c385f021ad963c8f0e90f26d6"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if "$PY" -c 'import importlib.metadata as m, sys; m.distribution("portion"); sys.exit(0)' 2>/dev/null; then
  echo "the real portion is installed for $PY; use an environment without it" >&2
  exit 1
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

git clone --quiet --depth 1 --branch "$TAG" "$REPO" "$work/upstream" 2>/dev/null
actual="$(git -C "$work/upstream" rev-parse HEAD)"
if [ "$actual" != "$COMMIT" ]; then
  echo "tag $TAG resolved to $actual, expected $COMMIT" >&2
  exit 1
fi
# The clone's own package directory must not shadow the shim.
rm -rf "$work/upstream/portion"

export PYTHONPATH="$here/shim${PYTHONPATH:+:$PYTHONPATH}"
resolved="$(cd "$work/upstream" && "$PY" -c 'import portion, spanwise; print(portion.Interval is spanwise.Interval)')"
if [ "$resolved" != "True" ]; then
  echo "portion does not resolve to the spanwise shim" >&2
  exit 1
fi

cd "$work/upstream"
"$PY" -m pytest -ra --tb=line -p no:cacheprovider -o addopts= --benchmark-disable tests "$@"
