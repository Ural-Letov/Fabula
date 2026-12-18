use fabula::{Diagnostic, DiagnosticKind, Value, compile};

#[test]
fn inserting_dialogue_and_reordering_lines_and_options_preserves_translation_keys() {
    use fabula::story::Op;
    use std::collections::BTreeMap;

    fn catalog(source: &str) -> BTreeMap<String, String> {
        let story = compile("catalog", source).unwrap();
        let mut lines = BTreeMap::new();
        for op in &story.scenes()[0].body {
            match &op.value {
                Op::Say { id, text, .. } => {
                    lines.insert(id.clone(), text.clone());
                }
                Op::Choice { options, .. } => {
                    for option in options {
                        lines.insert(option.id.clone(), option.label.clone());
                    }
                }
                _ => {}
            }
        }
        lines
    }

    let before = catalog(
        r#"scene @s {
        say @a p "A" say @b p "B"
        choice @c {option @x "X" {} option @y "Y" {}} end
    }"#,
    );
    let after = catalog(
        r#"scene @s {
        say @new p "A" say @b p "B" say @a p "A"
        choice @c {option @y "Y" {} option @x "X" {}} end
    }"#,
    );
    assert_eq!(before.len(), 4);
    for (id, text) in before {
        assert_eq!(after[&id], text);
    }
}

fn reject(source: &str, expected: &str) -> Diagnostic {
    let err = compile("invalid.txt", source).unwrap_err();
    assert_eq!(err.kind, DiagnosticKind::Validation, "{source}: {err}");
    assert!(err.message.contains(expected), "{source}: {err}");
    assert_eq!(&*err.span.source_id, "invalid.txt");
    err
}

#[test]
fn missing_ids_point_just_after_the_keyword() {
    for (source, keyword) in [
        ("scene {end}", "scene"),
        (r#"scene @s {say a "?" end}"#, "say"),
        (
            r#"scene @s {choice {option @a "1" {} option @b "2" {}} end}"#,
            "choice",
        ),
        (
            r#"scene @s {choice @c {option "1" {} option @b "2" {}} end}"#,
            "option",
        ),
    ] {
        let err = reject(source, "missing stable ID");
        let at = source.find(keyword).unwrap() + keyword.len();
        assert_eq!((err.span.start, err.span.end), (at, at));
    }
}

#[test]
fn one_namespace_across_kinds_and_scenes() {
    for source in [
        "scene @s {end} scene @s {end}",
        r#"scene @s {say @l a "a" end} scene @t {say @l b "b" end}"#,
        r#"scene @s {choice @c {option @a "1" {} option @b "2" {}} choice @c {option @d "3" {} option @e "4" {}} end}"#,
        r#"scene @s {choice @c {option @a "1" {} option @a "2" {}} end}"#,
        r#"scene @s {say @id a "a" choice @id {option @a "1" {} option @b "2" {}} end}"#,
    ] {
        let err = reject(source, "first declared at");
        let duplicate = &source[err.span.start..err.span.end];
        assert!(source[..err.span.start].contains(duplicate));
    }
}

#[test]
fn only_scene_ids_are_valid_targets_even_in_unselected_options() {
    let source = r#"scene @first {say @other.line a "a" choice @c {option @a "1" {} option @b "2" {goto @next}} end} scene @next {end}"#;
    compile("ok", source).unwrap();
    for target in ["@missing", "@other.line", "@c", "@a", "@NEXT"] {
        let bad = source.replace("goto @next", &format!("goto {target}"));
        let err = reject(&bad, "not a declared scene");
        assert_eq!(&bad[err.span.start..err.span.end], target);
    }
}

#[test]
fn validation_covers_declarations_and_all_reads_and_writes() {
    let prefix = "var x: int = 0 var b: bool = true ";
    for (body, reason) in [
        ("var x: bool = false scene @s {end}", "duplicate"),
        ("var y: int = true scene @s {end}", "expected Int"),
        ("scene @s {set y = 1 end}", "undeclared"),
        ("scene @s {if y > 0 {end} else {end}}", "undeclared"),
        ("scene @s {set x = true end}", "expected Int"),
        (
            "scene @s {if b > false {end} else {end}}",
            "requires two integers",
        ),
        ("scene @s {if x == true {end} else {end}}", "expected Int"),
        (
            "scene @s {if b == true {end} else {set b = 1 end}}",
            "expected Bool",
        ),
        (
            "scene @s {end} scene @dead {set typo = false end}",
            "undeclared",
        ),
    ] {
        reject(&format!("{prefix}{body}"), reason);
    }
}

#[test]
fn i64_bounds_include_the_negative_sign() {
    for n in [i64::MAX, i64::MIN] {
        let src =
            format!("var x:int={n} scene @s {{ set x={n} if x == {n} {{end}} else {{end}} }}");
        let s = compile("ok", &src).unwrap();
        assert_eq!(s.initial_state()["x"], Value::Int(n));
    }
    for n in ["9223372036854775808", "-9223372036854775809"] {
        for source in [
            format!("var x:int={n} scene @s {{end}}"),
            format!("var x:int=1 scene @s {{set x={n} end}}"),
            format!("var x:int=1 scene @s {{if x > {n} {{end}} else {{end}}}}"),
        ] {
            let err = reject(&source, "outside i64");
            assert_eq!(&source[err.span.start..err.span.end], n);
        }
    }
}

#[test]
fn diagnostic_in_nested_option_keeps_byte_span_and_character_column() {
    for newline in ["\n", "\r\n"] {
        let prefix = "  option @b \"Нет 🚆\" {set ";
        let text = format!(
            "scene @s {{ choice @c {{ option @a \"Да\" {{}} // вопрос{newline}{prefix}typo = true}} }} end }}"
        );
        let err = reject(&text, "undeclared");
        assert_eq!((err.line, err.column), (2, prefix.chars().count() + 1));
        assert_eq!(&text[err.span.start..err.span.end], "typo");
    }
}
