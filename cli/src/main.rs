use kaz_morph::{Analyzer, MorphAnalysis};
use std::env;
use std::io::{self, BufRead};

fn main() {
    let mut args = env::args().skip(1).peekable();
    if args.peek().is_some_and(|arg| arg == "--help" || arg == "-h") {
        println!("Usage: kaz-morph-cli [--tokens] [WORD ...]");
        println!("  --tokens  Analyze the arguments as one tokenized sentence. Pass punctuation separately.");
        println!("  With no arguments, read one word per line (one tokenized sentence per line with --tokens).");
        return;
    }
    let contextual = args.next_if(|arg| arg == "--tokens").is_some();
    let words: Vec<String> = args.collect();
    let analyzer = Analyzer::full();

    if words.is_empty() {
        for line in io::stdin().lock().lines() {
            let line = line.expect("failed to read line");
            let input = line.trim();
            if input.is_empty() {
                continue;
            }
            if contextual {
                let tokens: Vec<_> = input.split_whitespace().collect();
                print_sentence(&analyzer, &tokens);
            } else {
                print_readings(input, &analyzer.analyze(input));
            }
        }
    } else if contextual {
        let tokens: Vec<_> = words.iter().map(String::as_str).collect();
        print_sentence(&analyzer, &tokens);
    } else {
        for word in &words {
            print_readings(word, &analyzer.analyze(word));
        }
    }
}

fn print_sentence(analyzer: &Analyzer, tokens: &[&str]) {
    for (word, readings) in tokens.iter().zip(analyzer.analyze_tokens(tokens)) {
        print_readings(word, &readings);
    }
}

fn print_readings(word: &str, results: &[MorphAnalysis]) {
    println!("  {word}");
    println!();

    if results.is_empty() {
        println!("  no analysis found");
    } else {
        for (i, r) in results.iter().enumerate() {
            println!("  {}. lemma: {}  pos: {:?}", i + 1, r.lemma, r.pos);
            let mut steps = r.derivation_steps();
            if let Some(first) = steps.next() {
                print!("     derivation: {} + {}", first.base, first.suffix);
                for step in steps {
                    print!(" + {}", step.suffix);
                }
                println!();
            }
            print_features(&r.features);
            println!();
        }
    }
}

fn print_features(f: &kaz_morph::Features) {
    if let Some(n) = &f.number     { println!("     number:     {n:?}"); }
    if let Some(c) = &f.case       { println!("     case:       {c:?}"); }
    if let Some(p) = &f.possession { println!("     possession: {p:?}"); }
    if let Some(t) = &f.tense      { println!("     tense:      {t:?}"); }
    if let Some(v) = &f.verb_form  { println!("     verb_form:  {v:?}"); }
    if let Some(m) = &f.mood       { println!("     mood:       {m:?}"); }
    if let Some(v) = f.voice       { println!("     voice:      {v:?}"); }
    if !f.inner_voices.is_empty() {
        let voices: Vec<_> = f.voices().map(|v| format!("{v:?}")).collect();
        println!("     voices:     {}", voices.join(" → "));
    }
    if let Some(p) = &f.person     { println!("     person:     {p:?}"); }
    if f.negation                   { println!("     negation:   true"); }
}
