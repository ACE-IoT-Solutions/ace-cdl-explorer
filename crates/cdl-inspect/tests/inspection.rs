use serde_json::{json, Value};
fn without_provenance(mut value: Value) -> Value {
    fn visit(value: &mut Value) {
        match value {
            Value::Object(fields) => {
                fields.remove("ace:sourceId");
                for child in fields.values_mut() {
                    visit(child)
                }
            }
            Value::Array(items) => {
                for child in items {
                    visit(child)
                }
            }
            _ => {}
        }
    }
    visit(&mut value);
    value
}
fn assert_model(source: &str) {
    let result = cdl_inspect::inspect_cxf(source);
    assert_eq!(result["ok"], true, "{}", result["diagnostics"]);
    let document = cxf::from_json(source, &cxf::core_library()).unwrap();
    let flat = document.instances().unwrap();
    let instances = result["instances"].as_array().unwrap();
    assert_eq!(flat.len(), instances.len());
    for (authoritative, view) in flat.iter().zip(instances) {
        assert_eq!(view["path"], json!(authoritative.path.0));
        assert_eq!(view["classId"], json!(authoritative.class.id));
        assert_eq!(
            without_provenance(view["instance"]["assignments"].clone()),
            json!(authoritative.instance.assignments)
        );
        assert_eq!(
            without_provenance(view["class"]["parameters"].clone()),
            json!(authoritative.class.parameters)
        );
        let wire_count = authoritative
            .class
            .body
            .as_ref()
            .map_or(0, |b| b.connections.len());
        assert_eq!(view["connections"].as_array().unwrap().len(), wire_count);
        for port in authoritative
            .class
            .inputs
            .iter()
            .chain(&authoritative.class.outputs)
        {
            let actual = view["connectors"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["declaration"]["name"] == port.name)
                .unwrap();
            assert_eq!(actual["declaration"]["direction"], json!(port.direction));
            assert_eq!(actual["declaration"]["data_type"], json!(port.data_type));
            assert_eq!(
                actual["runtimePath"],
                format!("{}.{}", authoritative.path, port.name)
            );
        }
    }
}
#[test]
fn bms_012_functions_match_authoritative_model() {
    for source in [
        include_str!("fixtures/bms/ahu-1.json"),
        include_str!("fixtures/bms/vav-01.json"),
        include_str!("fixtures/bms/vav-02.json"),
        include_str!("fixtures/bms/vav-03.json"),
    ] {
        assert_model(source)
    }
}
#[test]
fn malformed_and_unknown_documents_return_diagnostics() {
    for source in [
        "{",
        "{}",
        r#"{"@graph":[{"@id":"urn:x","@type":"urn:missing"}]}"#,
    ] {
        let result = cdl_inspect::inspect_cxf(source);
        assert_eq!(result["ok"], false);
        assert_eq!(result["diagnostics"][0]["severity"], "error");
    }
}
#[test]
fn declared_expressions_are_separate_from_builder_defaults_and_source_ids() {
    let result = cdl_inspect::inspect_cxf(
        r#"{"@graph":[
      {"@id":"urn:hold","@type":"http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Logical.TrueFalseHold","S231:hasInstance":[{"@id":"urn:hold.trueHoldDuration"}]},
      {"@id":"urn:hold.trueHoldDuration","S231:value":120}
    ]}"#,
    );
    assert_eq!(result["ok"], true);
    assert_eq!(result["instances"][0]["sourceId"], "urn:hold");
    assert_eq!(
        result["instances"][0]["effectiveParameters"]["falseHoldDuration"]["value"],
        120.0
    );
    assert!(result["instances"][0]["class"]["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .any(|p| p["default"]["type"] == "expr"));
}
#[test]
fn repeated_nested_instances_of_shared_class_retain_exact_identity() {
    let simple = json!({"name":"root","block_type":"Composite","category":"composite","blocks":[
      {"name":"one","block_type":"Composite","category":"composite","blocks":[{"name":"source","block_type":"Constant","outputs":[{"name":"y","type":"Real"}],"parameters":[{"name":"k","value":0}]}]},
      {"name":"two","block_type":"Composite","category":"composite","blocks":[{"name":"source","block_type":"Constant","outputs":[{"name":"y","type":"Real"}],"parameters":[{"name":"k","value":1}]}]}
    ]});
    let mut document = cdl_compat::from_json(&simple.to_string(), Default::default()).unwrap();
    let root_class = document
        .library
        .classes
        .get_mut(&document.root.class)
        .unwrap();
    let children = &mut root_class.body.as_mut().unwrap().instances;
    children[1].class = children[0].class.clone();
    let source = cxf::to_json(&document).unwrap();
    assert_model(&source);
    let result = cdl_inspect::inspect_cxf(&source);
    let ids = result["instances"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap())
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(ids.len(), 5);
    let _: Value = serde_json::from_str(&cdl_inspect::inspect_cxf_json(&source)).unwrap();
}

#[test]
fn typed_array_elements_have_exact_one_based_runtime_mappings() {
    let simple = json!({"name":"array","block_type":"Buildings.Controls.OBC.CDL.Routing.RealScalarReplicator","inputs":[{"name":"u","type":"Real"}],"outputs":[{"name":"y","type":"Real","dimensions":[3]}],"parameters":[{"name":"nout","value":3}]});
    let document = cdl_compat::from_value(&simple, Default::default()).unwrap();
    let source = cxf::to_json(&document).unwrap();
    let view = cdl_inspect::inspect_cxf(&source);
    assert_eq!(view["ok"], true, "{}", view["diagnostics"]);
    let port = view["instances"][0]["connectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["declaration"]["name"] == "y")
        .unwrap();
    assert_eq!(port["resolvedDimensions"], json!([3]));
    assert_eq!(port["elements"][2]["runtimePath"], "array.y[3]");
    assert_eq!(
        port["elements"][2]["id"],
        json!(["array", "y[3]"]).to_string()
    );
}
#[test]
fn declared_unsupported_class_stays_visible_and_remote_context_is_a_diagnostic() {
    let view = cdl_inspect::inspect_cxf(
        r#"{"@graph":[{"@id":"urn:custom","@type":"S231:ElementaryBlock","S231:label":"custom"}]}"#,
    );
    assert_eq!(view["ok"], true, "{}", view["diagnostics"]);
    assert_eq!(view["instances"][0]["inspectable"], true);
    assert_eq!(view["instances"][0]["executableElementary"], false);
    assert_eq!(view["diagnostics"][0]["code"], "unsupported_configuration");
    let incompatible = cdl_inspect::inspect_cxf(
        r#"{"@context":"https://example.com/incompatible-v99","@graph":[]}"#,
    );
    assert_eq!(incompatible["ok"], false);
}
