use kaz_morph_core::MorphAnalysis;
use pyo3::prelude::*;

#[pyclass(frozen, from_py_object)]
#[derive(Clone)]
struct Derivation {
    #[pyo3(get)]
    base: String,
    #[pyo3(get)]
    suffix: &'static str,
}

impl From<&kaz_morph_core::Derivation> for Derivation {
    fn from(step: &kaz_morph_core::Derivation) -> Self {
        Self {
            base: step.base.clone(),
            suffix: step.suffix,
        }
    }
}

/// Python wrapper for MorphAnalysis result.
#[pyclass(from_py_object)]
#[derive(Clone)]
struct MorphResult {
    #[pyo3(get)]
    lemma: String,
    #[pyo3(get)]
    pos: String,
    /// Word-level ranking weight before contextual reordering.
    #[pyo3(get)]
    score: f32,
    #[pyo3(get)]
    case: Option<String>,
    #[pyo3(get)]
    number: Option<String>,
    #[pyo3(get)]
    possession: Option<String>,
    #[pyo3(get)]
    tense: Option<String>,
    #[pyo3(get)]
    verb_form: Option<String>,
    #[pyo3(get)]
    mood: Option<String>,
    #[pyo3(get)]
    voice: Option<String>,
    #[pyo3(get)]
    voices: Vec<String>,
    #[pyo3(get)]
    person: Option<String>,
    #[pyo3(get)]
    negation: bool,
    #[pyo3(get)]
    derivation: Option<Derivation>,
    /// Word-forming steps from the root towards the lemma.
    #[pyo3(get)]
    derivation_steps: Vec<Derivation>,
}

fn morph_results(readings: Vec<MorphAnalysis>) -> Vec<MorphResult> {
    readings
        .into_iter()
        .map(|r| MorphResult {
            derivation_steps: r.derivation_steps().map(Derivation::from).collect(),
            lemma: r.lemma,
            pos: format!("{:?}", r.pos),
            score: r.score,
            case: r.features.case.map(|c| format!("{c:?}")),
            number: r.features.number.map(|n| format!("{n:?}")),
            possession: r.features.possession.map(|p| format!("{p:?}")),
            tense: r.features.tense.map(|t| format!("{t:?}")),
            verb_form: r.features.verb_form.map(|f| format!("{f:?}")),
            mood: r.features.mood.map(|m| format!("{m:?}")),
            voice: r.features.voice.map(|v| format!("{v:?}")),
            voices: r.features.voices().map(|v| format!("{v:?}")).collect(),
            person: r.features.person.map(|p| format!("{p:?}")),
            negation: r.features.negation,
            derivation: r.derivation.map(|d| Derivation {
                base: d.base,
                suffix: d.suffix,
            }),
        })
        .collect()
}

#[pymethods]
impl MorphResult {
    fn __repr__(&self) -> String {
        format!(
            "MorphResult(lemma='{}', pos='{}')",
            self.lemma, self.pos
        )
    }
}

/// Analyze Kazakh words with the full packaged dictionary by default.
#[pyclass]
struct Analyzer {
    inner: kaz_morph_core::Analyzer,
}

#[pymethods]
impl Analyzer {
    #[new]
    fn new() -> Self {
        Self {
            inner: kaz_morph_core::Analyzer::new(),
        }
    }

    /// Create an analyzer using the full packaged lexicon.
    #[staticmethod]
    fn full() -> Self {
        Self {
            inner: kaz_morph_core::Analyzer::full(),
        }
    }

    /// Select the small dictionary used by the 0.2 constructor.
    #[staticmethod]
    fn small() -> Self {
        Self {
            inner: kaz_morph_core::Analyzer::small(),
        }
    }

    /// Analyze a word, returning a list of possible analyses.
    fn analyze(&self, word: &str) -> Vec<MorphResult> {
        morph_results(self.inner.analyze(word))
    }

    /// Analyze one tokenized sentence, returning one list of readings per token.
    /// Pass punctuation as separate tokens. The first reading is preferred in context.
    fn analyze_tokens(&self, tokens: Vec<String>) -> Vec<Vec<MorphResult>> {
        let tokens: Vec<_> = tokens.iter().map(String::as_str).collect();
        self.inner
            .analyze_tokens(&tokens)
            .into_iter()
            .map(morph_results)
            .collect()
    }
}

/// kaz_morph Python module
#[pymodule]
fn kaz_morph(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Analyzer>()?;
    m.add_class::<MorphResult>()?;
    m.add_class::<Derivation>()?;
    Ok(())
}
