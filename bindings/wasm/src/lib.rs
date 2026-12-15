use js_sys::{Array, TypeError};
use kaz_morph_core::MorphAnalysis;
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const MORPH_RESULT_TYPE: &str = r#"
export interface DerivationStep { base: string; suffix: string; }
export interface MorphResult {
    lemma: string;
    pos: string;
    /** Word-level ranking weight before contextual reordering. */
    score: number;
    case: string | undefined;
    number: string | undefined;
    possession: string | undefined;
    tense: string | undefined;
    verb_form: string | undefined;
    mood: string | undefined;
    voice: string | undefined;
    /** Voice markers from the lexical stem outwards. */
    voices: string[];
    person: string | undefined;
    negation: boolean;
    derivation?: DerivationStep;
    /** Word-forming steps from the root towards the lemma. */
    derivation_steps: DerivationStep[];
}
"#;

#[derive(Serialize)]
struct MorphResult {
    lemma: String,
    pos: String,
    score: f32,
    case: Option<String>,
    number: Option<String>,
    possession: Option<String>,
    tense: Option<String>,
    verb_form: Option<String>,
    mood: Option<String>,
    voice: Option<String>,
    voices: Vec<String>,
    person: Option<String>,
    negation: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    derivation: Option<Derivation>,
    derivation_steps: Vec<Derivation>,
}

#[derive(Serialize)]
struct Derivation {
    base: String,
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

fn word_results(readings: Vec<MorphAnalysis>) -> Vec<MorphResult> {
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

#[wasm_bindgen]
pub struct Analyzer {
    inner: kaz_morph_core::Analyzer,
}

#[wasm_bindgen]
impl Analyzer {
    /// Build an analyzer with the full dictionary.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            inner: kaz_morph_core::Analyzer::new(),
        }
    }

    /// Build an analyzer with the full dictionary.
    pub fn full() -> Self {
        Self {
            inner: kaz_morph_core::Analyzer::full(),
        }
    }

    /// Select the small dictionary used by the 0.2 constructor.
    pub fn small() -> Self {
        Self {
            inner: kaz_morph_core::Analyzer::small(),
        }
    }

    #[wasm_bindgen(unchecked_return_type = "MorphResult[]")]
    pub fn analyze(&self, word: &str) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(&word_results(self.inner.analyze(word))).map_err(Into::into)
    }

    /// Analyze one tokenized sentence. Pass punctuation as separate tokens.
    /// Each input position gets a list of readings in context order.
    #[wasm_bindgen(js_name = analyzeTokens, unchecked_return_type = "MorphResult[][]")]
    pub fn analyze_tokens(
        &self,
        #[wasm_bindgen(unchecked_param_type = "readonly string[]")] tokens: JsValue,
    ) -> Result<JsValue, JsValue> {
        let array = tokens
            .dyn_into::<Array>()
            .map_err(|_| TypeError::new("tokens must be an array of strings"))?;
        let words: Vec<String> = array
            .iter()
            .map(|token| {
                token
                    .as_string()
                    .ok_or_else(|| TypeError::new("each token must be a string"))
            })
            .collect::<Result<_, _>>()?;
        let tokens: Vec<&str> = words.iter().map(String::as_str).collect();
        let results: Vec<_> = self
            .inner
            .analyze_tokens(&tokens)
            .into_iter()
            .map(word_results)
            .collect();
        serde_wasm_bindgen::to_value(&results).map_err(Into::into)
    }
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}
