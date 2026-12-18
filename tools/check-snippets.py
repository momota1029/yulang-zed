"""Type-check the default snippets as a parent manuscript and a chapter."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile


def defaults(body):
    # Only the forms in this extension: escaped literals, a numbered field
    # with a single-line default, and the final insertion point.
    text = body if isinstance(body, str) else "\n".join(body)
    text = re.sub(r"\$\{\d+:([^{}]*)\}", r"\1", text).replace("$0", "")
    return re.sub(r"\\([\\$])", r"\1", text)


source = Path(__file__).resolve().parents[1] / "snippets/yulang.json"
snippets = json.loads(source.read_text())
values = {v["prefix"]: defaults(v["body"]) for v in snippets.values()}
assert len(values) == len(snippets)
with tempfile.TemporaryDirectory() as folder:
    parent = Path(folder) / "main.yu"
    chapter = Path(folder) / "chapter1.yu"
    parent.write_text(values["ymarticle"] + "\n")
    subprocess.run([sys.argv[1], "check", parent], check=True)
    parts = ("ymarticle", "ymcontents", "ymembed")
    child = ("ymchapter", "ymheading", "ymtheorem", "ymproof", "ymequation")
    assert set(values) == set(parts + child)
    assert all("\n\n...\n\n" in values[key] for key in ("ymarticle", "ymchapter"))
    parent.write_text("\n\n".join(values[key] for key in parts) + "\n")
    chapter.write_text("\n\n".join(values[key] for key in child) + "\n")
    subprocess.run([sys.argv[1], "check", parent], check=True)
print(f"Checked {len(values)} Yulang snippets")
