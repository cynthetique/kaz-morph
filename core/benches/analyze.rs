use criterion::{criterion_group, criterion_main, Criterion};
use kaz_morph::Analyzer;
use std::hint::black_box;

fn bench_single_word(c: &mut Criterion) {
    let a = Analyzer::new();
    c.bench_function("bare noun", |b| {
        b.iter(|| a.analyze(black_box("мектеп")));
    });
}

fn bench_suffixed_noun(c: &mut Criterion) {
    let a = Analyzer::new();
    c.bench_function("noun full chain", |b| {
        b.iter(|| a.analyze(black_box("мектептерімізде")));
    });
}

fn bench_verb(c: &mut Criterion) {
    let a = Analyzer::new();
    c.bench_function("verb past definite", |b| {
        b.iter(|| a.analyze(black_box("бармадым")));
    });
}

fn bench_shared_analyzer(c: &mut Criterion) {
    let _ = Analyzer::full();
    c.bench_function("analyzer with a warm dictionary", |b| {
        b.iter(Analyzer::full);
    });
}

fn bench_context(c: &mut Criterion) {
    let a = Analyzer::new();
    let tokens = ["2007", "жылы", "мен", "мектепке", "бардым", "."];
    c.bench_function("sentence with contextual ranking", |b| {
        b.iter(|| a.analyze_tokens(black_box(&tokens)));
    });
}

fn bench_batch(c: &mut Criterion) {
    let a = Analyzer::new();
    let words = vec![
        "мектеп",
        "мектепте",
        "мектептерімізде",
        "барды",
        "бармады",
        "келген",
        "жақсы",
        "жақсылар",
        "маған",
        "бүгін",
    ];
    c.bench_function("batch 10 words", |b| {
        b.iter(|| {
            for w in &words {
                black_box(a.analyze(w));
            }
        });
    });
}

criterion_group!(
    benches,
    bench_single_word,
    bench_suffixed_noun,
    bench_verb,
    bench_shared_analyzer,
    bench_context,
    bench_batch,
);
criterion_main!(benches);
