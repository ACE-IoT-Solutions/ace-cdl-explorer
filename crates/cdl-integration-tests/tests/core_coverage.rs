#[path = "support/core.rs"]
mod core;
use cdl_blocks::Registry;
use cdl_exec::{Program, Scalar};
use cdl_model::{DataType, Document};

#[test]
fn every_core_class_compiles_and_executes_with_its_declared_interface() {
    let library = cxf::core_library();
    let registry = Registry::new(library.clone());
    let mut count = 0;
    for class in library.classes.values() {
        assert!(
            registry.get(&class.id).is_some(),
            "unregistered {}",
            class.id
        );
        let doc = Document {
            library: library.clone(),
            root: core::instance(class),
        };
        let exported =
            cxf::to_value(&doc).unwrap_or_else(|e| panic!("{} CXF export: {e:?}", class.id));
        let imported = cxf::from_value(&exported, &library)
            .unwrap_or_else(|e| panic!("{} CXF import: {e:?}", class.id));
        assert_eq!(
            imported.root.class, doc.root.class,
            "{} must retain its standard identity",
            class.id
        );
        Program::compile(&imported, &Registry::new(imported.library.clone()))
            .unwrap_or_else(|e| panic!("{} CXF execution: {e}", class.id));
        let p = Program::compile(&doc, &registry).unwrap_or_else(|e| panic!("{}: {e}", class.id));
        let mut state = p.instantiate();
        #[cfg(feature = "checkpoints")]
        let mut resumed: Option<(Program, cdl_exec::State)> = None;
        for step in 0..4 {
            for port in &class.inputs {
                let handle = p.input(&port.name).unwrap();
                let count = handle.dimensions().iter().product();
                let value = match port.data_type {
                    DataType::Boolean => Scalar::Boolean(true),
                    DataType::Integer => Scalar::Integer(1),
                    _ => Scalar::Real(match port.name.as_str() {
                        "TDryBul" => 293.15,
                        "phi" => 0.5,
                        "x2" => 2.0,
                        "x1" => 0.0,
                        _ => 0.3,
                    }),
                };
                state.set_values(&handle, &vec![value; count]).unwrap();
            }
            #[cfg(feature = "checkpoints")]
            if step == 2 {
                let snapshot = serde_json::from_str::<cdl_exec::StateSnapshot>(
                    &serde_json::to_string(&state.snapshot().unwrap()).unwrap(),
                )
                .unwrap();
                let mut reordered = doc.clone();
                reordered.library.classes = reordered.library.classes.into_iter().rev().collect();
                let q = Program::compile(&reordered, &Registry::new(reordered.library.clone()))
                    .unwrap();
                let mut restored = q.instantiate();
                restored
                    .restore(&snapshot)
                    .unwrap_or_else(|e| panic!("{} checkpoint: {e}", class.id));
                resumed = Some((q, restored));
            }
            state
                .step(if step == 0 { 0.0 } else { 0.1 })
                .unwrap_or_else(|e| panic!("{} step {step}: {e}", class.id));
            #[cfg(feature = "checkpoints")]
            if let Some((q, restored)) = &mut resumed {
                restored.step(if step == 0 { 0.0 } else { 0.1 }).unwrap();
                for port in &class.outputs {
                    assert_eq!(
                        state.get_values(&p.output(&port.name).unwrap()).unwrap(),
                        restored.get_values(&q.output(&port.name).unwrap()).unwrap(),
                        "{} checkpoint continuation",
                        class.id
                    );
                }
            }
            for port in &class.outputs {
                let handle = p.output(&port.name).unwrap();
                let values = state.get_values(&handle).unwrap();
                assert!(
                    values
                        .iter()
                        .all(|v| !matches!(v,Scalar::Real(v) if !v.is_finite())),
                    "{}",
                    class.id
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, 132);
}
