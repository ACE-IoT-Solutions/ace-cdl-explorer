use cdl_blocks::{ConfiguredInstance, Registry, SlotAlloc, Step, StepCtx};
use cdl_exec::{Program, Scalar};
use cdl_model::{Annotation, Assignment, BlockKind, ClassId, Document, Instance, Meta, Value};

fn document(family: &str, mode: &str, reverse: bool) -> Document {
    let id: ClassId =
        format!("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.Reals.{family}").into();
    let mut root = Instance::new("controller", id);
    root.assignments = [
        (
            "controllerType",
            Value::Expr(format!(
                "Buildings.Controls.OBC.CDL.Types.SimpleController.{mode}"
            )),
        ),
        ("reverseActing", Value::Boolean(reverse)),
        ("k", Value::Real(0.5)),
        ("Ti", Value::Real(2.0)),
        ("Td", Value::Real(0.4)),
        ("Nd", Value::Real(4.0)),
        ("r", Value::Real(2.0)),
        ("Ni", Value::Real(0.7)),
        ("xi_start", Value::Real(0.1)),
        ("yd_start", Value::Real(0.2)),
        ("yMin", Value::Real(-0.5)),
        ("yMax", Value::Real(0.8)),
    ]
    .into_iter()
    .map(|(name, value)| Assignment {
        name: name.into(),
        value,
        meta: Meta::default(),
    })
    .collect();
    Document {
        library: cxf::core_library(),
        root,
    }
}

#[test]
fn standard_pid_roundtrips_without_extensions_and_matches_inactive_reset() {
    for mode in ["P", "PI", "PD", "PID"] {
        for reverse in [false, true] {
            let doc = document("PID", mode, reverse);
            let registry = Registry::new(doc.library.clone());
            let class = &doc.library.classes[&doc.root.class];
            assert_eq!(class.kind, BlockKind::Elementary);
            assert!(class.connector("trigger").is_none());
            assert_eq!(
                registry.catalog().classes[&class.id].meta.annotations["ace:implemented"],
                Annotation::Boolean(true)
            );
            let exported = cxf::to_value(&doc).unwrap();
            let json = exported.to_string();
            assert!(!json.contains("editor.LimPID"));
            assert!(!json.contains("ace:blockType"));
            let imported = cxf::from_value(&exported, &cxf::core_library()).unwrap();
            assert_eq!(imported.root.class, doc.root.class);
            let p = Program::compile(&imported, &Registry::new(imported.library.clone())).unwrap();
            let reset_doc = document("PIDWithReset", mode, reverse);
            let q =
                Program::compile(&reset_doc, &Registry::new(reset_doc.library.clone())).unwrap();
            let mut pid = p.instantiate();
            let mut reset = q.instantiate();
            reset.set_input("trigger", Scalar::Boolean(false)).unwrap();
            let output = p.output("y").unwrap();
            let reset_output = q.output("y").unwrap();
            // Include initialization, saturation, windup and recovery, plus changing dt.
            for (setpoint, measured, dt) in [
                (0.0, 0.0, 0.0),
                (1.0, 0.2, 0.1),
                (8.0, 0.0, 0.5),
                (8.0, 0.0, 0.5),
                (-8.0, 0.0, 0.25),
                (0.2, 0.4, 0.1),
                (0.0, 0.0, 1.0),
            ] {
                for state in [&mut pid, &mut reset] {
                    state.set_input("u_s", Scalar::Real(setpoint)).unwrap();
                    state.set_input("u_m", Scalar::Real(measured)).unwrap();
                    state.step(dt).unwrap();
                }
                assert_eq!(
                    pid.get(&output).unwrap(),
                    reset.get(&reset_output).unwrap(),
                    "{mode}, reverse={reverse}"
                );
            }
        }
    }
}

#[test]
fn standard_pid_rejects_invalid_controller_parameters() {
    for (name, value) in [
        ("controllerType", Value::String("PX".into())),
        ("k", Value::Real(0.0)),
        ("r", Value::Real(0.0)),
        ("Ti", Value::Real(0.0)),
        ("Ni", Value::Real(0.0)),
        ("Td", Value::Real(0.0)),
        ("Nd", Value::Real(0.0)),
        ("yMin", Value::Real(0.8)),
    ] {
        let mut doc = document("PID", "PID", true);
        doc.root
            .assignments
            .iter_mut()
            .find(|p| p.name == name)
            .unwrap()
            .value = value;
        let registry = Registry::new(doc.library.clone());
        let error = Program::compile(&doc, &registry).err().expect(name);
        assert!(error.to_string().contains(name), "{name}: {error}");
    }
}

#[test]
fn standard_pid_tracks_and_resumes_without_a_trigger_slot() {
    let doc = document("PID", "PID", true);
    let registry = Registry::new(doc.library.clone());
    let config = ConfiguredInstance::new(
        &doc.root,
        &doc.library.classes[&doc.root.class],
        "controller",
    );
    let mut io = SlotAlloc::default();
    io.bind_input("u_s", 0);
    io.bind_input("u_m", 1);
    io.bind_output("y", 2);
    let mut kernel = registry.build(&config, &io).unwrap();
    let mut slots = [1.0, 0.0, 0.0];
    kernel.track_output(&mut slots, 0.3).unwrap();
    assert!((slots[2] - 0.3).abs() < 1e-12);
    let snapshot = kernel.snapshot();
    let mut resumed = registry.build(&config, &io).unwrap();
    resumed.restore(&snapshot).unwrap();
    let mut resumed_slots = slots;
    for dt in [0.0, 0.1, 0.5] {
        let ctx = StepCtx::new(dt).unwrap();
        kernel.step(&mut slots, &ctx).unwrap();
        resumed.step(&mut resumed_slots, &ctx).unwrap();
        assert_eq!(slots, resumed_slots);
    }
}
