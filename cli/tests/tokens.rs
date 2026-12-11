use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str], input: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_kaz-morph-cli"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn prints_word_formation_in_root_to_lemma_order() {
    let out = run(&["жұмыссыздықтың"], "");
    assert!(out.contains("lemma: жұмыссыздық"));
    assert!(out.contains("derivation: жұмыс + сыз + дық"));
    assert!(out.contains("Genitive"));
}

#[test]
fn prints_the_outer_voice_and_the_ordered_chain() {
    let output = run(&["жаздырылды"], "");
    assert!(output.contains("voice:      Passive"));
    assert!(output.contains("voices:     Causative → Passive"));
}

#[test]
fn token_mode_uses_context_only_within_a_sentence() {
    let sentence = run(&["--tokens", "жазып", "алды", "."], "");
    let isolated = run(&["алды"], "");
    assert!(sentence.contains("  алды\n\n  1. lemma: ал  pos: Verb"));
    assert!(isolated.contains("  алды\n\n  1. lemma: алды  pos: Noun"));

    let input = "жазып алды .\n\nжазып\nалды\n";
    let separate = run(&["жазып", "алды"], "");
    assert_eq!(run(&["--tokens"], input), sentence + &separate);
    assert_eq!(run(&[], "жазып\nалды\n"), separate);
}
