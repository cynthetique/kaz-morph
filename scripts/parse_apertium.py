#!/usr/bin/env python3
#Parse apertium-kaz lexc file and extract stems with POS tags

import argparse
import re
import sys
from collections import Counter

# Map continuation classes to our POS
CLASS_TO_POS = {
    # Nouns
    "N1": "Noun", "N5": "Noun", "N6": "Noun",
    "N1-ABBR": "Noun",
    # Verbs
    "V-TV": "Verb", "V-IV": "Verb",
    # Adjectives
    "A1": "Adjective", "A2": "Adjective", "A4": "Adjective",
    # Adverbs
    "ADV": "Adverb",
    "CC": "Conjunction", "CC-SOYED": "Conjunction", "CC-PROTIV": "Conjunction",
    "CC-RAZDEL": "Conjunction", "CS": "Conjunction",
    "POST": "Postposition", "POST-NOM": "Postposition", "POST-NOM-GEN": "Postposition",
    "POST-DAT": "Postposition", "POST-ABL": "Postposition", "POST-INS": "Postposition",
    # Proper nouns (skip for now)
    # "NP": "ProperNoun",
}

def parse_lexc(path):
    """Extract (lemma, pos) pairs from a .lexc file."""
    entries = []
    seen = set()

    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.strip()

            # skip comments and empty lines
            if not line or line.startswith("!"):
                continue

            # match pattern: lemma:surface CLASS ;
            # or: lemma CLASS ;
            m = re.match(
                r'^([а-яәғқңөұүһіА-ЯӘҒҚҢӨҰҮҺІ][а-яәғқңөұүһі]*)'
                r'(?::([^\s]+))?\s+'
                r'([A-Z][A-Z0-9\-]*)\s*;',
                line
            )
            if not m:
                continue

            lemma = m.group(1)
            cont_class = m.group(3)

            if cont_class not in CLASS_TO_POS:
                continue

            pos = CLASS_TO_POS[cont_class]
            if pos in {"Conjunction", "Postposition"}:
                # The TSV represents one spelling per lemma.
                if not lemma.islower() or m.group(2) not in (None, lemma):
                    continue
                if "Use/MT" in line or "Err/Orth" in line:
                    continue
            key = (lemma, pos)

            if key not in seen:
                seen.add(key)
                entries.append((lemma, pos))

    return entries

def verb_stems(path):
    """Return classified stems for the analyzer, in addition to the two-column vocabulary."""
    word = r"[а-яёәғқңөұүһі]+"
    entry = re.compile(rf"^({word})(?::(\S+))?\s+(V-(?:TV|IV)(?:-(?:NOPASS|PASS|CAUS|REFL|COOP))?)\s*;")
    rows = set()
    with open(path, encoding="utf-8") as source:
        for line in source:
            match = entry.match(line.strip())
            if not match or any(tag in line for tag in ("Use/MT", "Err/Orth", "Dir/LR", "Dir/RL")):
                continue
            lemma, surface, cls = match.groups()
            surface = surface or lemma
            flags = []
            if cls == "V-TV-PASS":
                if not re.fullmatch(word, surface):
                    continue
            elif "%{y%}" in surface and lemma in (surface.replace("%{y%}", "ы"), surface.replace("%{y%}", "і")):
                surface = surface.replace("%{y%}", "")
                flags.append("before-vowel")
            else:
                # Other lexc spellings can contain transducer symbols or unverified variants.
                # Record the class without admitting them as independent surface words.
                surface = lemma
            if (cls.endswith("-CAUS") or re.search(r"\bDer/Caus(?:\s|$)", line)) and not any(
                tag in line for tag in ("FIXME", "CHECK", "Der/Pass")
            ):
                flags.append("causative")
            rows.add((lemma, surface, cls, *flags))
    return sorted(rows)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path")
    parser.add_argument("--verb-stems", action="store_true", help="output stem spellings and verb classes")
    args = parser.parse_args()
    if args.verb_stems:
        for row in verb_stems(args.path):
            print("\t".join(row))
        return

    entries = parse_lexc(args.path)

    # count by POS
    counts = Counter(pos for _, pos in entries)
    print(f"# Parsed {len(entries)} entries:", file=sys.stderr)
    for pos, count in counts.most_common():
        print(f"#   {pos}: {count}", file=sys.stderr)

    # output as TSV: lemma\tpos
    for lemma, pos in sorted(entries):
        print(f"{lemma}\t{pos}")

if __name__ == "__main__":
    main()
