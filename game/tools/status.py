#!/usr/bin/env python3
"""Port progress per package: `cargo xtask status [pkg]` (with a package: lists non-done files)."""
import collections, sys
from portlib import *

own = ownership()
total = collections.Counter()
for pkg in sorted(own):
    c = collections.Counter(status_of(p) for p in package_files(pkg))
    total.update(c)
    print(f"{pkg:22s} " + "  ".join(f"{k}:{v}" for k, v in sorted(c.items())))
    if len(sys.argv) > 1 and sys.argv[1] == pkg:
        for p in package_files(pkg):
            if status_of(p) != "done":
                print("   ", status_of(p), p)
print(f"{'TOTAL':22s} " + "  ".join(f"{k}:{v}" for k, v in sorted(total.items())))
