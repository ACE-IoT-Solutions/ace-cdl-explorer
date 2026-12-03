use cdl_blocks::Registry;
use cdl_exec::{Program, Scalar};
use serde_json::{json, Value};
fn graph() -> Value {
    json!({
        "name":"sequence","block_type":"Composite","category":"composite",
        "inputs":[{"name":"u","type":"Real","dimensions":[3]}],"outputs":[{"name":"y","type":"Real"}],
        "blocks":[
            {"name":"abs","block_type":"Buildings.Controls.OBC.CDL.Reals.Abs","inputs":[{"name":"u","type":"Real"}],"outputs":[{"name":"y","type":"Real"}]},
            {"name":"sum","block_type":"Buildings.Controls.OBC.CDL.Reals.MultiSum","inputs":[{"name":"u","type":"Real"}],"outputs":[{"name":"y","type":"Real"}],"parameters":[{"name":"nin","value":3},{"name":"k","value":[1,2,3]}]}
        ],
        "connections":[{"from":"u[1]","to":"abs.u"},{"from":"abs.y","to":"sum.u[1]"},{"from":"u[2]","to":"sum.u[2]"},{"from":"u[3]","to":"sum.u[3]"},{"from":"sum.y","to":"y"}]
    })
}
fn compile(graph: &Value) -> Result<Program, String> {
    let doc = cdl_compat::from_value(graph, Default::default()).map_err(|e| format!("{e:?}"))?;
    Program::compile(&doc, &Registry::new(doc.library.clone())).map_err(|e| e.to_string())
}
#[test]
fn indexed_multiblock_sequences_execute_and_roundtrip_through_cxf() {
    let doc = cdl_compat::from_value(&graph(), Default::default()).unwrap();
    let exported = cxf::to_value(&doc).unwrap();
    assert!(!exported.to_string().contains("cxf#MultiSum"));
    let imported = cxf::from_value(&exported, &cxf::core_library()).unwrap();
    let root_class = &imported.library.classes[&imported.root.class];
    let sum = root_class
        .body
        .as_ref()
        .unwrap()
        .instances
        .iter()
        .find(|i| i.name == "sum")
        .unwrap();
    assert_eq!(
        sum.class.0,
        "http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.MultiSum"
    );
    for document in [&doc, &imported] {
        let p = Program::compile(document, &Registry::new(document.library.clone())).unwrap();
        let mut s = p.instantiate();
        let u = p.input("u").unwrap();
        assert_eq!(u.dimensions(), &[3]);
        s.set_values(
            &u,
            &[Scalar::Real(-4.0), Scalar::Real(-2.0), Scalar::Real(7.0)],
        )
        .unwrap();
        s.step(0.0).unwrap();
        assert_eq!(s.output("y").unwrap(), Scalar::Real(21.0));
    }
}
#[test]
fn indexed_assignments_require_every_element_and_reject_invalid_bulk_writes_atomically() {
    let p = compile(&graph()).unwrap();
    let mut s = p.instantiate();
    let u = p.input("u").unwrap();
    s.set_input("u[1]", Scalar::Real(-4.0)).unwrap();
    assert!(s.step(0.0).is_err());
    assert!(s.set_values(&u, &[Scalar::Real(1.0)]).is_err());
    assert!(s
        .set_values(
            &u,
            &[Scalar::Real(1.0), Scalar::Real(f64::NAN), Scalar::Real(3.0)]
        )
        .is_err());
    assert_eq!(
        s.get_values(&u).unwrap(),
        vec![Scalar::Real(-4.0), Scalar::Real(0.0), Scalar::Real(0.0)]
    );
    s.set_input("u[2]", Scalar::Real(-2.0)).unwrap();
    s.set_input("u[3]", Scalar::Real(7.0)).unwrap();
    s.step(0.0).unwrap();
    assert_eq!(s.output("y").unwrap(), Scalar::Real(21.0));
}
#[test]
fn incomplete_duplicate_and_out_of_range_array_wiring_is_rejected() {
    let mut incomplete = graph();
    incomplete["connections"].as_array_mut().unwrap().remove(3);
    assert!(compile(&incomplete).err().unwrap().contains("sum.u[3]"));
    let mut duplicate = graph();
    duplicate["connections"]
        .as_array_mut()
        .unwrap()
        .push(json!({"from":"u","to":"sum.u"}));
    assert!(compile(&duplicate).err().unwrap().contains("driver"));
    let mut invalid = graph();
    invalid["connections"][3]["to"] = json!("sum.u[4]");
    assert!(compile(&invalid).is_err());
}
#[test]
fn vector_shape_mismatch_is_diagnosed_after_parameter_resolution() {
    let mut mismatched = graph();
    mismatched["connections"] =
        json!([{"from":"u","to":"sum.u"},{"from":"sum.y","to":"abs.u"},{"from":"abs.y","to":"y"}]);
    mismatched["blocks"][1]["parameters"][0]["value"] = json!(2);
    mismatched["blocks"][1]["parameters"][1]["value"] = json!([1, 2]);
    assert!(compile(&mismatched)
        .err()
        .unwrap()
        .contains("array sizes differ"));
}

#[test]
fn equal_element_counts_do_not_hide_transposed_matrix_shapes() {
    let graph = json!({
        "name":"matrix", "block_type":"Composite", "category":"composite",
        "inputs":[{"name":"u","type":"Real","dimensions":[2,3]}],
        "outputs":[{"name":"y","type":"Real","dimensions":[3]}],
        "blocks":[{"name":"reduce", "block_type":"Buildings.Controls.OBC.CDL.Reals.MatrixMax",
            "inputs":[{"name":"u","type":"Real"}], "outputs":[{"name":"y","type":"Real"}],
            "parameters":[{"name":"nRow","value":3},{"name":"nCol","value":2},{"name":"rowMax","value":true}]}],
        "connections":[{"from":"u","to":"reduce.u"},{"from":"reduce.y","to":"y"}]
    });
    assert!(compile(&graph)
        .err()
        .unwrap()
        .contains("array sizes differ"));
}
