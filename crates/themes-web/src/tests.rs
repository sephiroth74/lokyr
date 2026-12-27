use serde_json::{Value, json};

use super::*;

/// What a call answered, as its caller reads it.
fn answered(length: usize) -> Value {
    // SAFETY: the answer is of the length that the call returned, and no
    // call came since on this thread.
    let bytes = unsafe { std::slice::from_raw_parts(lokyr_answer(), length) };
    serde_json::from_slice(bytes).unwrap()
}

/// A room that holds `bytes`, as a caller passes it.
fn passed(bytes: &[u8]) -> (*mut u8, usize) {
    let at = lokyr_room(bytes.len());
    // SAFETY: the room is of the bytes' length, and overlaps nothing.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), at, bytes.len()) };
    (at, bytes.len())
}

fn resolve(text: &[u8], bases: &str) -> Value {
    let (text, bases) = (passed(text), passed(bases.as_bytes()));
    // SAFETY: both rooms are of their lengths, passed once.
    answered(unsafe { lokyr_resolve(text.0, text.1, bases.0, bases.1) })
}

fn set(text: &str, name: &str, value: &str) -> Value {
    let (text, base) = (passed(text.as_bytes()), passed(b""));
    let (name, value) = (passed(name.as_bytes()), passed(value.as_bytes()));
    // SAFETY: the rooms are of their lengths, each passed once.
    answered(unsafe {
        lokyr_set(
            text.0, text.1, base.0, base.1, name.0, name.1, value.0, value.1,
        )
    })
}

fn unset(text: &str, name: &str) -> Value {
    let (text, base, name) = (
        passed(text.as_bytes()),
        passed(b""),
        passed(name.as_bytes()),
    );
    // SAFETY: the rooms are of their lengths, each passed once.
    answered(unsafe { lokyr_unset(text.0, text.1, base.0, base.1, name.0, name.1) })
}

#[test]
fn a_built_in_theme_s_text_resolves_as_the_theme() {
    let list = answered(lokyr_builtins());
    for (at, theme) in builtins().into_iter().enumerate() {
        assert_eq!(list[at]["name"], theme.name);
        let shown = resolve(list[at]["text"].as_str().unwrap().as_bytes(), "");
        assert_eq!(shown["name"], theme.name);
        assert_eq!(shown["variant"], json!(theme.variant));
        assert_eq!(shown["terminal"], json!(theme.terminal));
        assert_eq!(shown["problems"], json!([]));
        let tokens = rules::resolve(&theme.terminal, &theme.tokens);
        assert_eq!(shown["tokens"].as_object().unwrap().len(), tokens.len());
        assert!(rules::tokens().all(|token| shown["tokens"][token].is_string()));
    }
}

#[test]
fn a_theme_extends_a_built_in_one_or_the_texts_that_its_caller_gives() {
    let shown = resolve(
        b"[theme]\nname = \"Mine\"\nextends = \"Lokyr Dark\"\n[terminal]\nbackground = \"#000000\"\n",
        "",
    );
    assert_eq!(shown["name"], "Mine");
    assert_eq!(shown["terminal"]["background"], "#000000");
    // One that extends another, of its own.
    let bases = json!({
        "Other": "[theme]\nextends = \"First\"\n[terminal]\ncursor = \"#010203\"\n",
        "First": native(&builtin::light(), Credits::default()),
    })
    .to_string();
    let text = "[theme]\nextends = \"Other\"\n[tabs]\nbar.bg = \"#abcdef80\"\n";
    let shown = resolve(text.as_bytes(), &bases);
    // Its own name is told by none of its text.
    assert_eq!(shown["name"], "Untitled");
    assert_eq!(shown["variant"], "light");
    assert_eq!(shown["tokens"]["tabs.bar.bg"], "#abcdef80");
    assert_eq!(shown["terminal"]["cursor"], "#010203");
    let told = {
        let (at, length) = passed(text.as_bytes());
        // SAFETY: the room is of its length, passed once.
        answered(unsafe { lokyr_extended(at, length) })
    };
    assert_eq!(told, "Other");
    let error = &resolve(text.as_bytes(), "[]")["error"];
    assert!(error["message"].is_string(), "{error}");
    // Of no text of it, what the page then tells.
    let error = &resolve(text.as_bytes(), "")["error"];
    assert!(
        error["message"]
            .as_str()
            .unwrap()
            .contains("there is no theme `Other`"),
        "{error}"
    );
}

#[test]
fn a_text_s_errors_and_problems_tell_their_places() {
    let error = &resolve(b"[terminal]\nbackground = \"red\"\n", "")["error"];
    assert_eq!((&error["line"], &error["column"]), (&json!(2), &json!(14)));
    let error = &resolve(b"\xff\xfe", "")["error"];
    assert_eq!(*error, json!({"message": "it is no UTF-8 text"}));
    let shown = resolve(
        b"[theme]\nextends = \"Lokyr Dark\"\n[tabs]\nbar.bg = \"nowhere / 40%\"\n",
        "",
    );
    assert_eq!(shown["problems"][0]["line"], 4);
    let long = vec![b'#'; MOST_THEME_BYTES as usize + 1];
    let error = &resolve(&long, "")["error"];
    assert!(error["message"].as_str().unwrap().contains("1024 KiB"));
}

#[test]
fn a_key_is_set_and_taken_away_in_the_text() {
    let text = native(&builtin::dark(), Credits::default());
    let written = set(&text, "accent", "mix(red, blue, 50%)");
    let written = written.as_str().unwrap();
    assert!(
        written.contains("accent\" = \"mix(red, blue, 50%)\""),
        "{written}"
    );
    let shown = resolve(written.as_bytes(), "");
    assert_ne!(
        shown["tokens"]["accent"],
        resolve(text.as_bytes(), "")["tokens"]["accent"]
    );
    let taken = unset(written, "accent");
    assert!(!taken.as_str().unwrap().contains("accent\" ="));
    // What the theme gives, as it writes it, beside what it comes to.
    assert_eq!(shown["values"]["accent"], "mix(red, blue, 50%)");
    assert_eq!(shown["values"]["focus.ring"], Value::Null);
    // Refused of a color of no expression, and of names of no color or that
    // name each other, which the text would only tell once written.
    let told = |name: &str, value: &str| {
        let error = set(written, name, value);
        error["error"]["message"]
            .as_str()
            .unwrap_or_else(|| panic!("{name} of {value}: {error}"))
            .to_owned()
    };
    assert_eq!(
        told("background", "mix(red"),
        "`mix(red` is no color: one is `#rrggbb` or `#rrggbbaa`"
    );
    assert!(told("tabs.bar.bg", "nowhere / 40%").starts_with("`nowhere` names no color"));
    assert!(told("accent", "accent / 40%").contains("name each other"));
}

#[test]
fn a_text_s_name_and_variant_are_set() {
    let call = |text: &str, name: &str| {
        let (text, name) = (passed(text.as_bytes()), passed(name.as_bytes()));
        // SAFETY: both rooms are of their lengths, passed once.
        answered(unsafe { lokyr_name(text.0, text.1, name.0, name.1) })
    };
    let vary = |text: &str, variant: &str| {
        let (text, variant) = (passed(text.as_bytes()), passed(variant.as_bytes()));
        // SAFETY: both rooms are of their lengths, passed once.
        answered(unsafe { lokyr_variant(text.0, text.1, variant.0, variant.1) })
    };
    let text = native(&builtin::dark(), Credits::default());
    let mine = call(&text, "Harbor \"2\"");
    let light = vary(mine.as_str().unwrap(), "light");
    let shown = resolve(light.as_str().unwrap().as_bytes(), "");
    assert_eq!(shown["name"], "Harbor \"2\"");
    assert_eq!(shown["variant"], "light");
    // Its rules' follow its colors, dark ones still.
    assert_eq!(shown["dark"], true);
    for name in ["", "a/b", "a\\b", ".hidden"] {
        let told = call(&text, name)["error"]["message"].to_string();
        assert!(told.contains("a theme's name"), "{name}: {told}");
    }
    assert!(vary(&text, "dim")["error"]["message"].is_string());
}

#[test]
fn every_token_tells_what_it_colors_and_its_rule() {
    let list = answered(lokyr_tokens());
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), rules::tokens().count());
    for token in list {
        for key in ["about", "light", "dark"] {
            let told = token[key].as_str().unwrap();
            assert!(!told.is_empty() && !told.contains('·'), "{token}");
        }
    }
    let ring = list.iter().find(|token| token["name"] == "focus.ring");
    assert_eq!(
        *ring.unwrap(),
        json!({
            "name": "focus.ring",
            "about": "The ring of the keyboard's focus",
            "light": "accent / 50%",
            "dark": "accent / 60%",
        })
    );
}

#[test]
fn an_itermcolors_file_becomes_a_text() {
    let read = |bytes: &[u8]| {
        let (file, name) = (passed(bytes), passed("Mine".as_bytes()));
        // SAFETY: both rooms are of their lengths, passed once.
        answered(unsafe { lokyr_itermcolors(file.0, file.1, name.0, name.1) })
    };
    let color = |gray: f64| {
        format!(
            "<dict><key>Red Component</key><real>{gray}</real><key>Green Component</key>\
             <real>{gray}</real><key>Blue Component</key><real>{gray}</real>\
             <key>Color Space</key><string>sRGB</string></dict>"
        )
    };
    let mut file = String::from("<plist version=\"1.0\"><dict>");
    for at in 0..16 {
        file += &format!("<key>Ansi {at} Color</key>{}", color(0.5));
    }
    file += &format!("<key>Background Color</key>{}", color(0.0));
    file += &format!("<key>Foreground Color</key>{}", color(1.0));
    file += "</dict></plist>";
    let themes = read(file.as_bytes());
    assert_eq!(themes[0]["name"], "Mine");
    let shown = resolve(themes[0]["text"].as_str().unwrap().as_bytes(), "");
    assert_eq!(shown["terminal"]["background"], "#000000");
    assert_eq!(shown["terminal"]["foreground"], "#ffffff");
    assert!(read(b"no list")["error"]["message"].is_string());
    let long = vec![b' '; MOST_THEME_BYTES as usize + 1];
    let error = &read(&long)["error"];
    assert!(error["message"].as_str().unwrap().contains("1024 KiB"));
}
