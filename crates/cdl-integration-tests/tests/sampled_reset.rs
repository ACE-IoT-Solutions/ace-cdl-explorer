//! Simultaneous periodic sampling and PID reinitialization: actual Buildings15 oracle.
use cdl_model::{
    Assignment, BlockClass, BlockKind, Connection, Connector, DataType, Direction, Document,
    Endpoint, Instance, Meta, Value,
};
#[test]
fn sampler_captures_continuous_left_limit_before_coincident_pid_reset() {
    let mut library = cxf::core_library();
    let mut root = BlockClass::new("urn:test:SampledReset", BlockKind::Composite);
    root.outputs = vec![
        Connector::new("pid", Direction::Output, DataType::Real),
        Connector::new("sampled", Direction::Output, DataType::Real),
    ];
    let child = |name: &str, class: &str, assignments: Vec<(&str, Value)>| {
        let mut child = Instance::new(
            name,
            format!("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.{class}"),
        );
        child.assignments = assignments
            .into_iter()
            .map(|(name, value)| Assignment {
                name: name.into(),
                value,
                meta: Meta::default(),
            })
            .collect();
        child
    };
    root.body.as_mut().unwrap().instances = vec![
        child(
            "pid",
            "Reals.PIDWithReset",
            vec![
                ("k", Value::Real(0.1)),
                ("Ti", Value::Real(100.)),
                ("controllerType", Value::Enum("PI".into())),
                ("y_reset", Value::Real(0.2)),
            ],
        ),
        child(
            "setpoint",
            "Reals.Sources.Constant",
            vec![("k", Value::Real(1.))],
        ),
        child(
            "measured",
            "Reals.Sources.Constant",
            vec![("k", Value::Real(0.))],
        ),
        child(
            "reset",
            "Logical.Sources.Pulse",
            vec![("period", Value::Real(10.)), ("width", Value::Real(0.5))],
        ),
        child(
            "sampler",
            "Discrete.Sampler",
            vec![("samplePeriod", Value::Real(10.))],
        ),
    ];
    for (a, b) in [
        ("setpoint.y", "pid.u_s"),
        ("measured.y", "pid.u_m"),
        ("reset.y", "pid.trigger"),
        ("pid.y", "sampler.u"),
        ("pid.y", "pid"),
        ("sampler.y", "sampled"),
    ] {
        root.body.as_mut().unwrap().connections.push(Connection {
            a: Endpoint::parse(a),
            b: Endpoint::parse(b),
            meta: Meta::default(),
        });
    }
    let id = root.id.clone();
    library.classes.insert(id.clone(), root);
    let doc = Document {
        library,
        root: Instance::new("sequence", id),
    };
    let program =
        cdl_exec::Program::compile(&doc, &cdl_blocks::Registry::new(doc.library.clone())).unwrap();
    let mut state = program.instantiate();
    // Independently executed Modelica Buildings15 SamplerReset reference:
    // at10s: PIDpostreset0.2, sample0.11; at20s: PID0.2, sample0.21.
    for tick in 0..=20 {
        state.step(if tick == 0 { 0. } else { 1. }).unwrap();
        if tick == 10 || tick == 20 {
            let cdl_exec::Scalar::Real(pid) = state.output("pid").unwrap() else {
                panic!()
            };
            let cdl_exec::Scalar::Real(sampled) = state.output("sampled").unwrap() else {
                panic!()
            };
            assert!((pid - 0.2).abs() < 1e-9, "tick{tick}:pid{pid}");
            let expected = if tick == 10 { 0.11 } else { 0.21 };
            assert!(
                (sampled - expected).abs() < 1e-9,
                "tick{tick}:sample{sampled}"
            );
        }
    }
}
