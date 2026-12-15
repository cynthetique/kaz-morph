mod verb_stems;

pub use verb_stems::Transitivity;
pub(crate) use verb_stems::StemUse;
use std::{borrow::Cow, collections::HashMap, sync::LazyLock};
use verb_stems::VerbStems;

use crate::types::Pos;

static PACKAGED_VERBS: LazyLock<VerbStems> = LazyLock::new(|| {
    let mut stems = VerbStems::default();
    stems.extend(include_str!("../data/verb_stems.tsv"));
    stems
});

pub(crate) const CARDINALS: &[&str] = &[
    "нөл", "бір", "екі", "үш", "төрт", "бес", "алты", "жеті", "сегіз", "тоғыз",
    "он", "жиырма", "отыз", "қырық", "елу", "алпыс", "жетпіс", "сексен", "тоқсан",
    "жүз", "мың",
];

/// A single entry in the lexicon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexEntry {
    pub lemma: String,
    pub pos: Pos,
}

/// In-memory lexicon of Kazakh stems and their possible parts of speech.
#[derive(Debug, Clone)]
pub struct Lexicon {
    entries: HashMap<String, Vec<LexEntry>>,
    verb_stems: Cow<'static, VerbStems>,
    full_verb_inventory: bool,
}

impl Lexicon {
    /// Create an empty lexicon.
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            verb_stems: Cow::Owned(VerbStems::default()),
            full_verb_inventory: false,
        }
    }

    /// Insert a root into the lexicon.
    pub fn insert(&mut self, stem: &str, pos: Pos) {
        self.entries
            .entry(stem.to_string())
            .or_default()
            .push(LexEntry {
                lemma: stem.to_string(),
                pos,
            });
    }

    /// Look up all entries for a given stem.
    pub fn lookup(&self, stem: &str) -> Option<&[LexEntry]> {
        self.entries.get(stem).map(Vec::as_slice)
    }

    /// Annotate verb entries with lemma, surface stem and continuation class, separated by tabs.
    /// A `V-TV-PASS` stem supplies a passive reading. A `before-vowel` spelling is used only
    /// before a vowel, and `causative` licenses a lexical causative. The lemma/POS TSV stays valid.
    pub fn add_verb_stems(&mut self, data: &str) {
        self.verb_stems.to_mut().extend(data);
    }

    /// A verb can occur in both transitive and intransitive senses.
    pub fn transitivity(&self, lemma: &str) -> Option<Transitivity> {
        let info = self.verb_stems.classes.get(lemma)?;
        (self.full_verb_inventory || self.has_verb(lemma)).then_some(info.transitivity)
    }

    pub(crate) fn has_verb(&self, lemma: &str) -> bool {
        self.lookup(lemma).is_some_and(|entries| entries.iter().any(|e| e.pos == Pos::Verb))
    }

    pub(crate) fn verb_variants(&self, surface: &str, kind: StemUse) -> impl Iterator<Item = &str> {
        // The old two-column dictionary already supported де → делін.
        let fallback = (kind == StemUse::Passive && surface == "делін" && self.has_verb("де"))
            .then_some("де");
        self.verb_stems.variants(surface, kind)
            .filter(move |&lemma| Some(lemma) != fallback && (self.full_verb_inventory || self.has_verb(lemma)))
            .chain(fallback)
    }

    fn include_full_verb_inventory(&mut self) {
        for (lemma, class) in &PACKAGED_VERBS.classes {
            if class.has_lexical_stem && !self.has_verb(lemma) {
                self.insert(lemma, Pos::Verb);
            }
        }
        self.full_verb_inventory = true;
    }

    pub(crate) fn regular_passive(&self, lemma: &str) -> Option<bool> {
        let info = self.verb_stems.classes.get(lemma)?;
        (info.transitivity != Transitivity::Intransitive).then_some(info.regular_passive)
    }

    pub(crate) fn causative_stem(&self, stem: &str) -> bool {
        self.verb_stems.classes.get(stem).is_some_and(|info| info.causative)
    }

    /// Number of unique stem forms.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub(crate) fn full() -> Self {
        let mut lexicon = Self::from_tsv(include_str!("../data/lexicon.tsv"));
        lexicon.add_supplement();
        lexicon.include_full_verb_inventory();
        lexicon
    }

    /// Build the small dictionary used by `Analyzer::small()`.
    pub fn built_in() -> Self {
        let mut lex = Self::new();

        // -- Nouns
        let nouns = [
            "адам",   // человек
            "ағаш",   // дерево
            "алма",   // яблоко
            "ана",    // мать
            "ата",    // дед, предок
            "әке",    // отец
            "бала",   // ребёнок
            "балық",  // рыба
            "бас",    // голова
            "жау",    // враг
            "жер",    // земля
            "жол",    // дорога
            "жұмыс",  // работа
            "жүрек",  // сердце
            "кітап",  // книга
            "көз",    // глаз
            "қала",   // город
            "қол",    // рука
            "қап",    // мешок
            "кеп",    // облик
            "сап",    // строй
            "мектеп", // школа
            "су",     // вода
            "тау",    // гора
            "тауық",  // курица
            "үй",    // дом
            "үстел",  // стол
            "ән",     // песня
        ];
        for stem in nouns {
            lex.insert(stem, Pos::Noun);
        }

        // Nouns with vowel drop (Yiner rule 14):
        // ауыз, мойын, мұрын — stem vowel drops
        // instead of suffix vowel.
        let nouns_vowel_drop = [
            "ауыз",  // рот
            "мойын", // шея
            "мұрын", // нос
        ];
        for stem in nouns_vowel_drop {
            lex.insert(stem, Pos::Noun);
        }

        // -- Verbs
        let verbs = [
            "ал",    // брать
            "айт",   // говорить
            "бар",   // идти
            "бер",   // давать
            "біл",   // знать
            "же",    // есть
            "жаз",   // писать
            "жүр",   // ходить
            "іш",    // пить
            "кел",   // приходить
            "көр",   // видеть
            "оқы",   // читать
            "отыр",  // сидеть
            "тұр",   // стоять
            "жат",   // лежать
            "бол", "жап", "жау", "кеп", "істе", "қал", "қап", "қорық", "қыл",
            "сал", "сеп", "сөйле", "тан", "таны", "тап", "теп", "шап", "жу",
        ];
        for stem in verbs {
            lex.insert(stem, Pos::Verb);
        }

        // Adjectives
        let adjectives = [
            "үлкен", // большой
            "кіші",  // маленький
            "жақсы", // хороший
            "жаман", // плохой
            "жылы",  // тёплый
        ];
        for stem in adjectives {
            lex.insert(stem, Pos::Adjective);
        }

        // -- Adverbs 
        let adverbs = [
            "тез",    // быстро
            "баяу",   // медленно
            "жылдам", // быстро
            "ерте",   // рано
            "бүгін",  // сегодня
            "ертең",  // завтра
        ];
        for stem in adverbs {
            lex.insert(stem, Pos::Adverb);
        }

        lex.add_supplement();
        lex
    }

    fn add_supplement(&mut self) {
        self.verb_stems = Cow::Borrowed(&PACKAGED_VERBS);
        for (lemma, pos) in [
            ("кеш", Pos::Adverb),
            ("кеше", Pos::Adverb),
            ("мен", Pos::Pronoun),
            ("сен", Pos::Pronoun),
            ("ол", Pos::Pronoun),
            ("біз", Pos::Pronoun),
            ("сіз", Pos::Pronoun),
            ("олар", Pos::Pronoun),
            ("де", Pos::Verb),
            ("оп", Pos::Verb),
            ("өп", Pos::Verb),
            ("үрік", Pos::Verb),
            ("қап", Pos::Interjection),
            ("бұл", Pos::Pronoun),
            ("сол", Pos::Pronoun),
            ("осы", Pos::Pronoun),
            ("мына", Pos::Pronoun),
            ("ана", Pos::Pronoun),
            ("мынау", Pos::Pronoun),
            ("анау", Pos::Pronoun),
            ("кім", Pos::Pronoun),
            ("ешкім", Pos::Pronoun),
            ("әркім", Pos::Pronoun),
            ("не", Pos::Conjunction),
            ("не", Pos::Pronoun),
            ("өз", Pos::Pronoun),
            ("және", Pos::Conjunction),
            ("бірақ", Pos::Conjunction),
            ("немесе", Pos::Conjunction),
            ("үшін", Pos::Postposition),
            ("соң", Pos::Noun),
            ("соң", Pos::Postposition),
            ("мен", Pos::Conjunction),
            ("мен", Pos::Postposition),
        ]
        .into_iter()
        .chain(CARDINALS.iter().map(|&lemma| (lemma, Pos::Numeral)))
        {
            let known = self
                .lookup(lemma)
                .is_some_and(|entries| entries.iter().any(|entry| entry.pos == pos));
            if !known {
                self.insert(lemma, pos);
            }
        }
    }

    /// load lexicon from a TSV file (lemma\tPos).
    ///
    /// format: one entry per line, tab-separated:
    ///   алма\tNoun
    ///   бар\tVerb
    pub fn from_tsv(data: &str) -> Self {
        let mut lex = Self::new();

        for line in data.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let Some((lemma, pos_str)) = line.split_once('\t') else {
                continue;
            };

            let pos = match pos_str {
                "Noun" => Pos::Noun,
                "Verb" => Pos::Verb,
                "Adjective" => Pos::Adjective,
                "Adverb" => Pos::Adverb,
                "Pronoun" => Pos::Pronoun,
                "Numeral" => Pos::Numeral,
                "Conjunction" => Pos::Conjunction,
                "Postposition" => Pos::Postposition,
                "Particle" => Pos::Particle,
                "Interjection" => Pos::Interjection,
                _ => continue,
            };

            lex.insert(lemma, pos);
        }

        lex
    }
}

impl Default for Lexicon {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_dictionary_includes_every_small_dictionary_entry() {
        let full = Lexicon::full();
        for (stem, entries) in Lexicon::built_in().entries {
            for entry in entries {
                assert!(
                    full.lookup(&stem).is_some_and(|es| es.contains(&entry)),
                    "{entry:?}"
                );
            }
        }
    }

    #[test]
    fn lookup_existing() {
        let lex = Lexicon::built_in();
        let results = lex.lookup("мектеп").unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].pos, Pos::Noun);
    }

    #[test]
    fn lookup_missing() {
        let lex = Lexicon::built_in();
        assert!(lex.lookup("xxxxxx").is_none());
    }

    #[test]
    fn lookup_verb() {
        let lex = Lexicon::built_in();
        let results = lex.lookup("бар").unwrap();
        assert_eq!(results[0].pos, Pos::Verb);
    }

    #[test]
    fn multiple_pos() {
        let mut lex = Lexicon::new();
        // жүз — и существительное (лицо), и числительное (сто)
        lex.insert("жүз", Pos::Noun);
        lex.insert("жүз", Pos::Numeral);
        let results = lex.lookup("жүз").unwrap();
        assert_eq!(results.len(), 2);
    }

    #[test]
    fn built_in_size() {
        let lex = Lexicon::built_in();
        assert!(lex.len() >= 30);
    }
}
