//! Check the wire shape through the same serializer calls as the browser.

use serde_json::{json, value::Serializer};

use super::reply;

#[test]
fn both_directions_honor_the_selected_spelling_and_loss_policy() {
    for (style, drop_unsupported, typst, latex) in [
        ("auto", false, "$x / y$\n", "$\\frac{x}{y}$\n"),
        ("frac", true, "$frac(sqrt(x), y)$", r"$\frac{\sqrt{x}}{y}$"),
        ("slash", false, "$(a+b) / y$", r"$\frac{a+b}{y}$"),
    ] {
        for (from, input, text) in [("typst", typst, latex), ("latex", latex, typst)] {
            assert_eq!(
                reply(from, input, style, drop_unsupported, false, Serializer).unwrap(),
                json!({"ok": true, "text": text, "warnings": []}),
            );
        }
    }
}

#[test]
fn nested_warnings_keep_their_order_and_utf16_ranges() {
    let source = "🌱 π\n$frac(a, frac(b, c))$";
    let response = reply("typst", source, "slash", false, false, Serializer).unwrap();
    assert_eq!(response["ok"], true);
    assert_eq!(response["text"], "🌱 π\n$\\frac{a}{\\frac{b}{c}}$");
    let warnings = response["warnings"].as_array().unwrap();
    assert_eq!(warnings.len(), 2);
    for (warning, (from, to)) in warnings.iter().zip([(6, 25), (14, 24)]) {
        assert_eq!(warning["code"], "W_CANONICAL");
        assert_eq!(warning["from"], from);
        assert_eq!(warning["to"], to);
    }
}

#[test]
fn malformed_latex_withholds_output_and_points_to_the_missing_argument() {
    let source = "🌱 π\n$\\frac{x}$";
    assert_eq!(
        reply("latex", source, "auto", false, false, Serializer).unwrap(),
        json!({"ok": false, "errors": [{
            "code": "E_ARITY",
            "message": "expected a nonempty braced argument",
            "help": "supply a complete group",
            "from": 14,
            "to": 15,
        }]}),
    );
}

#[test]
fn invalid_controls_are_caller_errors() {
    assert!(reply("tex", "", "auto", false, false, Serializer).is_err());
    assert!(reply("typst", "", "unknown", false, false, Serializer).is_err());
}

#[test]
fn loss_is_explicit_and_uses_the_original_utf16_interval() {
    let source = "🌱\n#for i in (1, 2) [Hello]\nTail";
    let failure = reply("typst", source, "auto", false, false, Serializer).unwrap();
    assert_eq!(failure["ok"], false);
    assert!(failure.get("text").is_none());
    let result = reply("typst", source, "auto", true, false, Serializer).unwrap();
    assert_eq!(result["text"], "🌱\n\nTail");
    let warning = &result["warnings"][0];
    assert_eq!(warning["code"], "W_DROPPED");
    assert_eq!(warning["from"], 3);
    assert_eq!(warning["to"], source.find("\nTail").unwrap() - 2);
}

/// Template syntax must never opt the editor into dropping content.
#[test]
fn macro_spelling_and_loss_are_independent() {
    let tex = r"$\abs{x}$";
    let typ = "$abs(x)$";
    for (from, input, output) in [("typst", typ, tex), ("latex", tex, typ)] {
        assert_eq!(
            reply(from, input, "auto", false, true, Serializer).unwrap(),
            json!({"ok":true,"text":output,"warnings":[]})
        );
    }
    let source = "$abs(x)$\n#for i in (1, 2) [Hello]";
    let blocked = reply("typst", source, "auto", false, true, Serializer).unwrap();
    assert_eq!(blocked["ok"], false);
    let lossy = reply("typst", source, "auto", true, true, Serializer).unwrap();
    assert_eq!(lossy["text"], format!("{tex}\n"));
    assert_eq!(lossy["warnings"][0]["code"], "W_DROPPED");
}

/// Editors index by UTF-16 code units even after an astral character.
#[test]
fn local_collisions_keep_both_editor_ranges() {
    let input = "🌱\n#let ship = [A]\n#let ship = [B]";
    let result = reply("typst", input, "auto", false, false, Serializer).unwrap();
    let error = &result["errors"][0];
    assert_eq!(error["code"], "E_NAME_COLLISION");
    assert_eq!(error["related"], json!({"from":8,"to":12}));
    assert_eq!(error["from"], 24);
    assert_eq!(error["to"], 28);
}
