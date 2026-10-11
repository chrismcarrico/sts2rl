#!/usr/bin/env python3
"""Replace the Rust body of a scaffolded content file, keeping its C# header.

usage: setport.py <file.rs> [status]   (Rust body on stdin; status defaults to "done")
"""
import sys

path = sys.argv[1]
status = sys.argv[2] if len(sys.argv) > 2 else "done"
body = sys.stdin.read().strip("\n") + "\n"
lines = open(path).read().split("\n")
cut = next(i for i, l in enumerate(lines) if l.startswith("#[allow(unused_imports)]"))
head = lines[:cut]
head[0] = f"// PORT-STATUS: {status}"
open(path, "w").write("\n".join(head) + "\n#[allow(unused_imports)]\nuse sts2_core::prelude::*;\n\n" + body)
