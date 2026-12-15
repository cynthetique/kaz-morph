# kaz-morph

Rule-based morphological analyzer for Kazakh: written in Rust, with bindings for Python and WASM.

[![crates.io](https://img.shields.io/crates/v/kaz-morph?label=crates.io&logo=rust&logoColor=white)](https://crates.io/crates/kaz-morph)
[![PyPI](https://img.shields.io/pypi/v/kaz-morph?label=PyPI&logo=pypi&logoColor=white&color=3775a9)](https://pypi.org/project/kaz-morph/)
[![npm](https://img.shields.io/npm/v/kaz-morph-wasm?label=npm&logo=npm&logoColor=white&color=cb3837)](https://www.npmjs.com/package/kaz-morph-wasm)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE)

## The problem

Kazakh is agglutinative. Grammar is encoded as chains of suffixes on a single root:

```
жүректерімізде
  жүрек  +  тер  +  іміз  +  де
  heart     PL      our      in
  // "in our hearts"
```

For a computer, `жүрек` and `жүректерімізде` are unrelated strings, and a spellchecker can't tell whether a five-suffix chain follows vowel harmony or breaks it. On top of that, an NLP pipeline has no idea that `барды`, `бармады`, and `барғандар` are all forms of `бару`.

I guess without structural understanding of words, every downstream tool for Kazakh is either broken or faking it.

Existing tools either need a full FST toolchain (Apertium) or are unmaintained research code (KazNLP). kaz-morph is a library you actually install and use.

## Quick start

The default analyzer in 0.3 uses the full dictionary. The first instance loads it
from the package. Later instances in the same process or WASM module share it.
Use `Analyzer::small()` in Rust or `Analyzer.small()` in Python and JavaScript for
the previous, smaller vocabulary. The explicit `full()` constructor still works.

### Rust

```sh
cargo add kaz-morph
```

```rust
use kaz_morph::Analyzer;

let analyzer = Analyzer::new();
let results = analyzer.analyze("мұғалімдерімізге");
assert_eq!(results[0].lemma, "мұғалім");

let sentence = analyzer.analyze_tokens(&["2007", "жылы", "мен", "мектепке", "бардым"]);
assert_eq!(sentence[1][0].lemma, "жыл");
```

### Reading the results

`analyze` returns the possible readings of one word, or an empty list for an
unknown word. For a sentence, pass one token per element to `analyze_tokens`
(`analyzeTokens` in JavaScript). Keep punctuation in separate elements.
Each input token gets a list, including punctuation and unknown words.

The first reading is preferred. In `күн мен түн`, the conjunction reading
of `мен` moves ahead of the pronoun. The word-level `score` stays with each
reading, so sorting by score again would undo the contextual choice.

| Word | What to look for |
|---|---|
| `жұмыссыздықтың` | Lemma `жұмыссыздық`, genitive case, and the steps `жұмыс + сыз + дық` |
| `жаздырылды` | A passive reading of `жаздыр` and a causative followed by a passive reading of `жаз` |
| `сүтті` | Both the adjective and the accusative of `сүт` |

Use `derivation_steps()` and `features.voices()` in Rust, or the `derivation_steps`
and `voices` arrays in Python and JavaScript. Both sequences start at the root.
The `derivation` and `voice` fields give the outermost step.

## Features

- Noun cases, plural and possessive endings, including alternations such as `кітап → кітабы`
- Verb tense, mood, person, number, negation and voice chains
- Participles, converbs and verbal nouns, including `келетін` and `келудің`
- Substantivized adjectives, pronouns and cardinal numerals
- Derivations with `-шы/-ші`, `-лы/-лі`, `-сыз/-сіз`, `-лық/-лік` and their variants
- Dictionary lookup for adverbs, conjunctions and postpositions, with 22,698 stem and part-of-speech entries from Apertium-kaz

The definite past and conditional share short personal endings. For example, `бардыңыз` and `барсаңыз` both carry polite second-person singular agreement. The first has `tense = PastDefinite` and the second has `mood = Conditional`. The zero ending in `барды` and `барса` leaves person and number unspecified in the API.

## Accuracy and performance

On the [UD Kazakh-KTB test split](https://github.com/UniversalDependencies/UD_Kazakh-KTB/blob/c850e5334a50befaf35a0907df766c4de89f68a1/kk_ktb-ud-test.conllu),
the full analyzer matched the annotated lemma and part of speech on **5,264 of
6,736 tokens (78.15%)** in the first reading and **5,886 (87.38%)** anywhere
in the list. This evaluation uses tokenized sentences and counts single Cyrillic
words with a reference lemma and a supported part of speech. We used this
corpus during development.

On one Apple Silicon Mac, the optimized Rust core processed the same sentences
in about 1.8 µs per token after warm-up. The first full analyzer took about
5 ms to construct. Run `cargo bench -p kaz-morph` for local microbenchmarks.

## Python

Install the Python package from [PyPI](https://pypi.org/project/kaz-morph/).

```sh
python -m pip install kaz-morph
```

```python
from kaz_morph import Analyzer

a = Analyzer()
results = a.analyze("жаным")
print(results[0].lemma)       # жан
print(results[0].possession)  # P1Sg

word = a.analyze("жұмыссыздықтың")[0]
print([step.suffix for step in word.derivation_steps])  # ['сыз', 'дық']
```

## JavaScript and WebAssembly

Install the JavaScript package from [npm](https://www.npmjs.com/package/kaz-morph-wasm).

```sh
npm install kaz-morph-wasm
```

### Node.js

```javascript
import { Analyzer } from 'kaz-morph-wasm';

const analyzer = new Analyzer();
const [, readings] = analyzer.analyzeTokens(['жазып', 'алды']);
console.log(readings[0].lemma); // ал
analyzer.free();
```

### Browser

Use a bundler that resolves npm imports and serves the accompanying WASM file.

```javascript
import init, { Analyzer } from 'kaz-morph-wasm/web';

await init();
const analyzer = new Analyzer();
const [word] = analyzer.analyze('бармадым');
console.log(word.lemma, word.tense, word.negation); // бар PastDefinite true
analyzer.free();
```

## CLI

Run from the repository root. Add `--tokens` for one tokenized sentence.

```sh
cargo run -p kaz-morph-cli -- мектептерімізде жаным барды
cargo run -p kaz-morph-cli -- --tokens күн мен түн
```

## Upgrading to 0.3

The larger default dictionary can add readings or change their order. Call
`small()` to retain the previous dictionary. Python requires 3.10 or later.
The Rust library requires Rust 1.85 or later.

For Rust struct literals, include `MorphAnalysis::derivation` and use
`..Features::default()` for unspecified features. A single derivation step
has `parent: None`. Exhaustive matches on `VerbForm` should handle
`HabitualParticiple` and `VerbalNoun`.

## Architecture

```
kaz-morph/
├── core/              # Rust library
│   ├── data/          # Packaged stems and verb classes
│   └── src/
│       ├── analyzer/  # Noun, verb, adjective analysis
│       ├── phonology  # Vowel/consonant harmony
│       ├── lexicon    # 22k word lexicon
│       ├── irregular  # Pronoun declension tables
│       └── types      # POS, Case, Tense, etc.
├── cli/               # Command-line tool
├── bindings/
│   ├── python/        # PyO3 bindings
│   └── wasm/          # wasm-bindgen bindings
└── scripts/           # Lexicon import and npm packaging
```

## Academic References

Based on research from:

- Kessikbayeva & Cicekli (2014) — Rule-based morphological analyzer
- Washington et al. (2014) — Finite-state transducers for Kipchak languages
- Yiner & Kurt (2021) — Two-level Kazakh morphology
- Makhambetov et al. (2015) — Data-driven analysis and disambiguation

## License

The code is licensed under [MIT](https://github.com/cynthetique/kaz-morph/blob/main/LICENSE).
The packaged dictionary includes data from [Apertium-kaz](https://github.com/cynthetique/kaz-morph/blob/main/core/data/SOURCES.md).
The packages include [the upstream license text](https://github.com/cynthetique/kaz-morph/blob/main/core/data/COPYING.apertium).
