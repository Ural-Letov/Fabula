use fabula::{
    DiagnosticKind,
    syntax::{Instruction, parse},
};

#[test]
fn station_includes_a_comment_a_quoted_name_and_a_choice() {
    let script = parse("station", include_str!("../examples/station.txt")).unwrap();
    let scene = &script.scenes[0].value;
    assert_eq!(script.scenes.len(), 3);
    assert_eq!(scene.id.as_ref().unwrap().value, "@station");
    let Instruction::Say { id, text, .. } = &scene.body[0].value else {
        panic!()
    };
    assert_eq!(id.as_ref().unwrap().value, "@radio.last_call");
    assert_eq!(text, "Поезд \"Север\" отправляется через минуту.");
    assert!(matches!(scene.body[2].value, Instruction::Choice { .. }));
    assert!(matches!(scene.body[3].value, Instruction::Branch { .. }));
}

#[test]
fn absent_ids_survive_parsing_for_validation() {
    let script = parse(
        "demo",
        r#"scene { say a "?" choice { option "1" {} option "2" {} } end }"#,
    )
    .unwrap();
    let scene = &script.scenes[0].value;
    assert!(scene.id.is_none());
    assert!(matches!(
        scene.body[0].value,
        Instruction::Say { id: None, .. }
    ));
    let Instruction::Choice { id, options } = &scene.body[1].value else {
        panic!()
    };
    assert!(id.is_none() && options.iter().all(|o| o.value.id.is_none()));
}

#[test]
fn utf8_spans_precede_unescaping_and_keep_original_newlines() {
    for newline in ["\n", "\r\n"] {
        let line = r#"say @l a "🚆 // Да\t\"\\\r\n""#;
        let input = format!("scene @s {{ // начало{newline} {line} end }}// конец");
        let script = parse("story", &input).unwrap();
        let say = &script.scenes[0].value.body[0];
        assert_eq!(&input[say.span.start..say.span.end], line);
        let Instruction::Say { text, .. } = &say.value else {
            panic!()
        };
        assert_eq!(text, "🚆 // Да\t\"\\\r\n");
        let broken = input.replace(" end", " invalid");
        let error = parse("story", &broken).unwrap_err();
        assert_eq!((error.line, error.column), (2, 3 + line.chars().count()));
        assert_eq!(&broken[error.span.start..error.span.end], "invalid");
    }
}

#[test]
fn invalid_syntax_points_into_the_original_source() {
    for input in [
        "",
        "scene @s {}",
        "scene @s { end",
        "scene @s { goto }",
        "scene @s { end } extra",
        "scene @s { if x > 0 goto @x else goto @y }",
        "scene @s { if x > 0 {end} }",
        "scene @s { if x > 0 {} else {end} }",
        "scene @s { set x = 1end }",
        "scene @s { set x = 1 + 1 end }",
        "scene @s { set end = 0 end }",
        "scene @1 { end }",
        "scene @s { say a \"foo\\",
        "scene @s { say a \"one\ntwo\" end }",
        r#"scene @s { say a "bad\ф" end }"#,
        r#"scene @s { say a "bad }"#,
        r#"scene @s { choice @c { option @o "one" {} } end }"#,
    ] {
        let err = parse("invalid", input).unwrap_err();
        assert_eq!(err.kind, DiagnosticKind::Syntax, "{input}");
        assert!(input.get(err.span.start..err.span.end).is_some());
    }
}
