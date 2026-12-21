use super::Input;
use serde_json::{Value, json};

fn fixture() -> Value {
    json!({
        "unit":"cm",
        "profile":{"kind":"body","preference":"regular","measurements":{"chest":96}},
        "garment":{"category":"top","stretch":"none","source":"manual","measurements":{"chest":53.5}}
    })
}

fn evaluate(value: Value) -> Value {
    let input = serde_json::from_value::<Input>(value).unwrap();
    serde_json::to_value(input.evaluate().unwrap()).unwrap()
}

#[test]
fn exact_interval_boundaries_and_width_conversion() {
    for (flat, status, verdict) in [
        (50.99, "tight", "larger"),
        (51.0, "uncertain", "uncertain"),
        (52.99, "uncertain", "uncertain"),
        (53.0, "within", "suitable"),
        (54.0, "within", "suitable"),
        (54.01, "uncertain", "uncertain"),
        (56.0, "uncertain", "uncertain"),
        (56.01, "loose", "smaller"),
    ] {
        let mut input = fixture();
        input["garment"]["measurements"]["chest"] = json!(flat);
        let fit = evaluate(input);
        let chest = &fit["zones"][0];
        assert_eq!(chest["status"], status, "{flat}");
        assert_eq!(fit["verdict"], verdict, "{flat}");
        assert_eq!(chest["actual"], flat * 2.0);
        assert_eq!(chest["baseline"], 96.0);
        assert!((chest["difference"].as_f64().unwrap() - (flat * 2.0 - 96.0)).abs() < 1e-6);
        assert_eq!(chest["uncertainty"], 2.0);
        assert_eq!(chest["target"], json!([8.0, 14.0]));
        assert_eq!(
            fit["confidence"],
            if verdict == "uncertain" {
                "low"
            } else {
                "medium"
            }
        );
    }
}

#[test]
fn reference_compares_like_widths_even_for_layered_styles() {
    let mut input = fixture();
    input["profile"] = json!({"kind":"reference","preference":"relaxed","measurements":{"chest":52.5,"length":68.4}});
    input["garment"]["category"] = json!("jacket");
    input["garment"]["measurements"]["length"] = json!(67.4);
    let fit = evaluate(input);
    let chest = &fit["zones"][0];
    assert_eq!(chest["actual"], 53.5);
    assert_eq!(chest["baseline"], 52.5);
    assert_eq!(chest["difference"], 1.0);
    assert_eq!(chest["target"], json!([-2.0, 2.0]));
    assert_eq!(chest["uncertainty"], 1.0);
    assert_eq!(fit["zones"][2]["status"], "within");
    assert_eq!(fit["verdict"], "suitable");
    assert_eq!(fit["confidence"], "high");
}

#[test]
fn body_preference_category_and_material_adjust_the_range() {
    for (pref, item, stretch, flat, target, verdict) in [
        ("slim", "top", "none", 53.5, [4., 8.], "smaller"),
        ("relaxed", "top", "none", 53.5, [14., 25.], "larger"),
        ("regular", "jacket", "none", 53.5, [12., 18.], "uncertain"),
        ("regular", "jacket", "none", 55.5, [12., 18.], "suitable"),
        ("regular", "top", "stretch", 51.5, [5., 14.], "suitable"),
        ("regular", "top", "unknown", 50., [8., 14.], "uncertain"),
        ("regular", "top", "unknown", 46., [8., 14.], "larger"),
    ] {
        let mut input = fixture();
        input["profile"]["preference"] = json!(pref);
        input["garment"]["category"] = json!(item);
        input["garment"]["stretch"] = json!(stretch);
        input["garment"]["measurements"]["chest"] = json!(flat);
        let fit = evaluate(input);
        assert_eq!(fit["zones"][0]["target"], json!(target));
        assert_eq!(fit["verdict"], verdict);
    }
}

#[test]
fn missing_and_conflicting_data_are_explained() {
    for key in ["profile", "garment"] {
        let mut input = fixture();
        input[key]["measurements"]["chest"] = Value::Null;
        let fit = evaluate(input);
        assert_eq!(fit["zones"][0]["status"], "unknown");
        assert_eq!(fit["verdict"], "uncertain");
    }
    let mut input = fixture();
    input["profile"]["measurements"]["shoulder"] = json!(42);
    input["garment"]["measurements"] = json!({"chest":47,"shoulder":49});
    let fit = evaluate(input.clone());
    assert_eq!(fit["verdict"], "skip");
    assert_eq!(fit["zones"][1]["status"], "loose");
    assert_eq!(fit["zones"][2]["status"], "unknown");
    input["garment"]["measurements"] = json!({"chest":53.5,"shoulder":42});
    assert_eq!(evaluate(input)["verdict"], "uncertain");

    let mut input = fixture();
    input["profile"]["measurements"]["sleeve"] = json!(23);
    input["garment"]["measurements"]["sleeve"] = json!(20);
    let fit = evaluate(input);
    assert_eq!(fit["verdict"], "skip");
    assert!(
        fit["zones"][3]["explanation"]
            .as_str()
            .unwrap()
            .contains("shorter")
    );
}

#[test]
fn missing_or_large_scan_error_prevents_confident_classification() {
    for source in ["scan", "mixed"] {
        let mut input = fixture();
        input["garment"]["source"] = json!(source);
        assert_eq!(evaluate(input.clone())["verdict"], "uncertain");
        input["garment"]["uncertainty"] = json!({"chest":1.1});
        let fit = evaluate(input.clone());
        assert_eq!(fit["zones"][0]["uncertainty"], 3.2);
        assert_eq!(fit["verdict"], "uncertain");
        input["garment"]["uncertainty"]["chest"] = json!(0);
        assert_eq!(evaluate(input)["zones"][0]["uncertainty"], 2.0);
    }
}

#[test]
fn refuses_ambiguous_input() {
    for (path, value) in [
        ("/unit", json!("in")),
        ("/garment/measurements/chest", json!("52")),
        ("/garment/measurements/chest", json!(true)),
        ("/garment/measurements/chest", json!(-4)),
        ("/garment/measurements/chest", json!(0)),
        ("/garment/measurements/chest", json!(151)),
        ("/profile/measurements/chest", json!(290)),
        ("/garment/measurements", json!({"shoulder":300})),
        ("/garment/measurements", json!({"unknown":"extra"})),
        ("/profile/kind", json!("photo")),
        ("/garment/category", json!("dress")),
        ("/garment/source", json!("other")),
    ] {
        let mut input = fixture();
        *input.pointer_mut(path).unwrap() = value;
        assert!(
            !serde_json::from_value::<Input>(input).is_ok_and(|v| v.evaluate().is_ok()),
            "{path}"
        );
    }
    let mut input = fixture();
    input["garment"]["uncertainty"] = json!({"length":-1});
    assert!(
        serde_json::from_value::<Input>(input)
            .unwrap()
            .evaluate()
            .is_err()
    );
}
