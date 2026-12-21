#!/usr/bin/env python3
"""List source files with executed lines in a Cobertura coverage report.

The output is one filename per line, so it can be used to scope mutation
testing to files reached by tests. For example:

    python3 tools/covered_files.py cobertura.xml

This might print ``src/lib.rs``; pass that path to cargo-mutants with
``--file src/lib.rs``.
"""

import argparse
import xml.etree.ElementTree as ET
from pathlib import Path


def main() -> None:
    parser = argparse.ArgumentParser(
        description="List source files with covered lines in a Cobertura report."
    )
    parser.add_argument("report", type=Path)
    args = parser.parse_args()

    root = ET.parse(args.report).getroot()
    covered = {
        filename
        for class_element in root.iter("class")
        if (filename := class_element.get("filename"))
        and any(
            int(line.get("hits", "0")) > 0
            for line in class_element.findall("./lines/line")
        )
    }

    for filename in sorted(covered):
        print(filename)


if __name__ == "__main__":
    main()
