"""One benchmark cell in one fresh process: prepare the inputs, run the operation once to warm up
(imports, caches, allocator), prepare fresh inputs, then time one run. Prints one JSON object."""

import argparse
import json
import sys
import time
import warnings
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import contenders  # noqa: E402
import workloads  # noqa: E402


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--contender", required=True, choices=contenders.NAMES)
    parser.add_argument("--workload", required=True, choices=workloads.NAMES)
    args = parser.parse_args()
    warnings.simplefilter("error")
    contender = contenders.load(args.contender)
    prepare, run = workloads.WORKLOADS[args.workload](contender.module)
    run(prepare())
    inputs = prepare()
    start = time.perf_counter()
    run(inputs)
    seconds = time.perf_counter() - start
    print(json.dumps({
        "contender": contender.id,
        "version": contender.version,
        "workload": args.workload,
        "seconds": seconds,
        "ms": seconds * 1000,
    }))


if __name__ == "__main__":
    main()
