#!/usr/bin/env python3
"""Project independently pinned UCD17 unassigned ranges for V2 compatibility."""
import argparse
import hashlib
import re
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("derived_general_category", type=Path)
    args = parser.parse_args()
    data = args.derived_general_category.read_bytes()
    expected = "d62e5bab70ca74f099343f71224fa051cb1fdd61a1ab45c0488c44cfc0b6102e"
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError("wrong Unicode 17 DerivedGeneralCategory.txt digest")
    ranges = []
    for line in data.decode("utf-8").splitlines():
        match = re.match(r"([0-9A-F]+)(?:\.\.([0-9A-F]+))?\s*;\s*Cn\b", line)
        if match:
            first, last = match.groups()
            ranges.append((int(first, 16), int(last or first, 16)))
    assert ranges == sorted(ranges)
    print("# Unicode 17.0.0 General_Category Cn ranges, inclusive")
    for first, last in ranges:
        print(f"{first:X}\t{last:X}")


if __name__ == "__main__":
    main()
