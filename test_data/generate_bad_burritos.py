#!/usr/bin/env python3
"""Regenerate the badly-formed burritos in test_data/resources/bad_burritos.

Each one is derived from the well-formed fr_psle burrito in test_data/sources/repos
with a single defect. Run from anywhere; the output directory is wiped first.
"""
import json
import shutil
from pathlib import Path

HERE = Path(__file__).resolve().parent
SOURCE = HERE / "sources" / "repos" / "fr_psle"
OUTPUT = HERE / "resources" / "bad_burritos"


def no_metadata(dest):
    (dest / "metadata.json").unlink()


def metadata_not_json(dest):
    (dest / "metadata.json").write_text("{ this is not json")


def no_ingredients(dest):
    shutil.rmtree(dest / "ingredients")


def ingredients_is_file(dest):
    shutil.rmtree(dest / "ingredients")
    (dest / "ingredients").write_text("not a directory")


def unexpected_content(dest):
    (dest / "stray.txt").write_text("unexpected")


def metadata_missing_format(dest):
    metadata_path = dest / "metadata.json"
    metadata = json.loads(metadata_path.read_text())
    del metadata["format"]
    metadata_path.write_text(json.dumps(metadata, indent=2))


DEFECTS = [
    no_metadata,
    metadata_not_json,
    no_ingredients,
    ingredients_is_file,
    unexpected_content,
    metadata_missing_format,
]


def main():
    if OUTPUT.exists():
        shutil.rmtree(OUTPUT)
    for defect in DEFECTS:
        dest = OUTPUT / defect.__name__
        # The _git directory is not needed, and would be renamed to .git by tests
        shutil.copytree(SOURCE, dest, ignore=shutil.ignore_patterns("_git"))
        defect(dest)
    print(f"Generated {len(DEFECTS)} burritos in {OUTPUT}")


if __name__ == "__main__":
    main()
