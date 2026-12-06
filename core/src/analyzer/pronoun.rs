use super::Analyzer;
use crate::types::Case::{Ablative, Accusative, Dative, Genitive, Instrumental, Locative};
use crate::types::{Case, Features, MorphAnalysis, Number, Pos};

impl Analyzer {
    pub(super) fn try_demonstrative(&self, word: &str, results: &mut Vec<MorphAnalysis>) {
        let reading = if word == "бұ" {
            Some(("бұл", None, None))
        } else if let Some((lemma, case)) = singular_oblique(word) {
            Some((lemma, None, Some(case)))
        } else {
            demonstrative_plural(word).map(|(lemma, case)| (lemma, Some(Number::Plural), case))
        };
        let Some((lemma, number, case)) = reading else {
            return;
        };
        if self
            .lexicon
            .lookup(lemma)
            .is_some_and(|entries| entries.iter().any(|e| e.pos == Pos::Pronoun))
        {
            results.push(MorphAnalysis {
                lemma: lemma.to_owned(),
                pos: Pos::Pronoun,
                features: Features {
                    number,
                    case,
                    ..Features::default()
                },
                derivation: None,
                // Keep lexical readings such as осында ‘here’.
                score: 0.35,
            });
        }
    }
}

fn singular_oblique(word: &str) -> Option<(&'static str, Case)> {
    Some(match word {
        "бұның" | "мұның" => ("бұл", Genitive),
        "бұған" => ("бұл", Dative),
        "бұны" | "мұны" => ("бұл", Accusative),
        "бұнда" | "мұнда" => ("бұл", Locative),
        "бұдан" | "бұнан" | "мұнан" => ("бұл", Ablative),
        "бұнымен" | "мұнымен" | "бұныменен" | "мұныменен" => {
            ("бұл", Instrumental)
        }
        "соның" => ("сол", Genitive),
        "соған" => ("сол", Dative),
        "соны" => ("сол", Accusative),
        "сонда" => ("сол", Locative),
        "содан" | "сонан" => ("сол", Ablative),
        "сонымен" | "соныменен" => ("сол", Instrumental),
        "осының" => ("осы", Genitive),
        "осыған" => ("осы", Dative),
        "осыны" => ("осы", Accusative),
        "осында" => ("осы", Locative),
        "осыдан" | "осынан" => ("осы", Ablative),
        "осымен" | "осыменен" => ("осы", Instrumental),
        "мынаның" => ("мына", Genitive),
        "мынаған" => ("мына", Dative),
        "мынаны" => ("мына", Accusative),
        "мынада" => ("мына", Locative),
        "мынадан" => ("мына", Ablative),
        "мынамен" | "мынаменен" => ("мына", Instrumental),
        "ананың" => ("ана", Genitive),
        "анаған" => ("ана", Dative),
        "ананы" => ("ана", Accusative),
        "анада" => ("ана", Locative),
        "анадан" => ("ана", Ablative),
        "анамен" | "анаменен" => ("ана", Instrumental),
        _ => return None,
    })
}

fn demonstrative_plural(word: &str) -> Option<(&'static str, Option<Case>)> {
    let (lemma, ending) = [
        ("бұл", "бұлар"),
        ("сол", "солар"),
        ("осы", "осылар"),
        ("мына", "мыналар"),
        ("ана", "аналар"),
    ]
    .iter()
    .find_map(|&(lemma, plural)| word.strip_prefix(plural).map(|ending| (lemma, ending)))?;
    let case = match ending {
        "" => None,
        "дың" => Some(Genitive),
        "ға" => Some(Dative),
        "ды" => Some(Accusative),
        "да" => Some(Locative),
        "дан" => Some(Ablative),
        "мен" | "менен" => Some(Instrumental),
        _ => return None,
    };
    Some((lemma, case))
}
