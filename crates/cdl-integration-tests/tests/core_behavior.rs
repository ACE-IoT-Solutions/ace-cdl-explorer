#[path = "support/core.rs"]
mod core;
use cdl_blocks::Registry;
use cdl_exec::{Program, Scalar, State};
use cdl_model::{Assignment, DataType, Document, Meta, Value};

fn program(name: &str, parameters: &[(&str, Value)]) -> Program {
    let library = cxf::core_library();
    let id: cdl_model::ClassId =
        format!("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.{name}").into();
    let mut root = core::instance(&library.classes[&id]);
    for (name, value) in parameters {
        root.assignments.retain(|p| p.name != *name);
        root.assignments.push(Assignment {
            name: (*name).into(),
            value: value.clone(),
            meta: Meta::default(),
        });
    }
    let document = Document { library, root };
    Program::compile(&document, &Registry::new(document.library.clone()))
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}
fn real(value: f64) -> Value {
    Value::Real(value)
}
fn integer(value: i64) -> Value {
    Value::Integer(value)
}
fn array(values: &[f64]) -> Value {
    Value::Array(values.iter().copied().map(real).collect())
}
fn boolean_array(values: &[bool]) -> Value {
    Value::Array(values.iter().copied().map(Value::Boolean).collect())
}
fn matrix(values: &[&[f64]]) -> Value {
    Value::Array(values.iter().map(|v| array(v)).collect())
}
fn set(state: &mut State, p: &Program, name: &str, values: &[f64]) {
    let handle = p.input(name).unwrap();
    let values: Vec<_> = values
        .iter()
        .map(|v| match handle.data_type() {
            DataType::Boolean => Scalar::Boolean(*v != 0.0),
            DataType::Integer => Scalar::Integer(*v as i64),
            _ => Scalar::Real(*v),
        })
        .collect();
    state.set_values(&handle, &values).unwrap();
}
fn output(state: &State, p: &Program, name: &str) -> Vec<f64> {
    state
        .get_values(&p.output(name).unwrap())
        .unwrap()
        .iter()
        .map(|v| match v {
            Scalar::Real(v) => *v,
            Scalar::Integer(v) => *v as f64,
            Scalar::Boolean(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
        })
        .collect()
}
fn expect(state: &State, p: &Program, name: &str, expected: &[f64]) {
    let actual = output(state, p, name);
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert!(
            (a - b).abs() <= 1e-10 * b.abs().max(1.0),
            "{name}: {actual:?} != {expected:?}"
        );
    }
}
#[test]
fn scalar_math_and_inclusive_integer_comparisons_have_numeric_oracles() {
    for (name, inputs, expected) in [
        ("Reals.Abs", vec![("u", -3.0)], 3.0),
        ("Integers.Abs", vec![("u", -3.0)], 3.0),
        ("Reals.Acos", vec![("u", 0.0)], std::f64::consts::FRAC_PI_2),
        ("Reals.Asin", vec![("u", 0.0)], 0.0),
        ("Reals.Atan", vec![("u", 1.0)], std::f64::consts::FRAC_PI_4),
        (
            "Reals.Atan2",
            vec![("u1", 1.0), ("u2", 0.0)],
            std::f64::consts::FRAC_PI_2,
        ),
        ("Reals.Average", vec![("u1", 1.0), ("u2", 3.0)], 2.0),
        ("Reals.Cos", vec![("u", 0.0)], 1.0),
        ("Reals.Sin", vec![("u", std::f64::consts::FRAC_PI_2)], 1.0),
        ("Reals.Tan", vec![("u", std::f64::consts::FRAC_PI_4)], 1.0),
        ("Reals.Exp", vec![("u", 0.0)], 1.0),
        ("Reals.Log", vec![("u", std::f64::consts::E)], 1.0),
        ("Reals.Log10", vec![("u", 100.0)], 2.0),
        ("Reals.Sqrt", vec![("u", 4.0)], 2.0),
        ("Reals.Modulo", vec![("u1", -7.0), ("u2", 3.0)], 2.0),
        ("Integers.GreaterEqual", vec![("u1", 2.0), ("u2", 2.0)], 1.0),
        ("Integers.LessEqual", vec![("u1", 2.0), ("u2", 2.0)], 1.0),
        ("Integers.GreaterEqualThreshold", vec![("u", 0.0)], 1.0),
        ("Integers.LessEqualThreshold", vec![("u", 0.0)], 1.0),
    ] {
        let p = program(name, &[]);
        let mut s = p.instantiate();
        for (name, value) in inputs {
            set(&mut s, &p, name, &[value]);
        }
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[expected]);
    }
    let p = program("Reals.Round", &[("n", integer(2))]);
    let mut s = p.instantiate();
    for (value, expected) in [
        (1.235, 1.24),
        (-1.235, -1.24),
        (1.234, 1.23),
        (-1.234, -1.23),
    ] {
        set(&mut s, &p, "u", &[value]);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[expected]);
    }
}
#[test]
fn boolean_truth_tables_and_empty_reductions_match_cdl() {
    for name in ["Logical.Xor", "Logical.Nand", "Logical.Nor"] {
        let p = program(name, &[]);
        let mut s = p.instantiate();
        for a in [false, true] {
            for b in [false, true] {
                set(&mut s, &p, "u1", &[u8::from(a) as f64]);
                set(&mut s, &p, "u2", &[u8::from(b) as f64]);
                s.step(0.0).unwrap();
                let expected = match name {
                    "Logical.Xor" => a ^ b,
                    "Logical.Nand" => !(a && b),
                    _ => !(a || b),
                };
                expect(&s, &p, "y", &[u8::from(expected) as f64]);
            }
        }
    }
    for name in [
        "Logical.MultiAnd",
        "Logical.MultiOr",
        "Reals.MultiSum",
        "Integers.MultiSum",
    ] {
        let p = program(name, &[("nin", integer(0))]);
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &[]);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[0.0]);
    }
}
#[test]
fn reductions_matrices_and_sorting_have_independent_results() {
    for (name, expected) in [
        ("Reals.MultiMax", 7.0),
        ("Reals.MultiMin", -2.0),
        ("Reals.MultiSum", 9.0),
    ] {
        let p = program(name, &[]);
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &[4.0, -2.0, 7.0]);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[expected]);
    }
    for (name, k) in [
        ("Reals.MultiSum", array(&[1.0, 2.0, 3.0])),
        (
            "Integers.MultiSum",
            Value::Array(vec![integer(1), integer(2), integer(3)]),
        ),
    ] {
        let p = program(name, &[("k", k)]);
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &[4.0, -2.0, 7.0]);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[21.0]);
    }
    let p = program(
        "Reals.MatrixGain",
        &[("K", matrix(&[&[1.0, 2.0], &[3.0, 4.0]]))],
    );
    let mut s = p.instantiate();
    set(&mut s, &p, "u", &[2.0, 3.0]);
    s.step(0.0).unwrap();
    expect(&s, &p, "y", &[8.0, 18.0]);
    for (name, flag, rowwise, expected) in [
        ("Reals.MatrixMax", "rowMax", true, vec![8.0, 7.0]),
        ("Reals.MatrixMax", "rowMax", false, vec![7.0, 8.0, 5.0]),
        ("Reals.MatrixMin", "rowMin", true, vec![1.0, 2.0]),
        ("Reals.MatrixMin", "rowMin", false, vec![1.0, 2.0, 3.0]),
    ] {
        let p = program(name, &[(flag, Value::Boolean(rowwise))]);
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &[1.0, 8.0, 3.0, 7.0, 2.0, 5.0]);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &expected);
    }
    let p = program("Reals.Sort", &[]);
    let mut s = p.instantiate();
    set(&mut s, &p, "u", &[3.0, 1.0, 3.0]);
    s.step(0.0).unwrap();
    expect(&s, &p, "y", &[1.0, 3.0, 3.0]);
    expect(&s, &p, "yIdx", &[2.0, 1.0, 3.0]);
}
#[test]
fn all_fifteen_routing_classes_preserve_types_shapes_and_one_based_indices() {
    for kind in ["Real", "Integer", "Boolean"] {
        let input = if kind == "Boolean" {
            vec![0.0, 1.0, 1.0]
        } else {
            vec![-2.0, 4.0, 8.0]
        };
        let p = program(
            &format!("Routing.{kind}ExtractSignal"),
            &[
                ("nout", integer(2)),
                ("extract", Value::Array(vec![integer(3), integer(1)])),
            ],
        );
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &input);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[input[2], input[0]]);
        let p = program(&format!("Routing.{kind}Extractor"), &[]);
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &input);
        for (index, expected) in [(2.0, input[1]), (0.0, input[0]), (9.0, input[2])] {
            set(&mut s, &p, "index", &[index]);
            s.step(0.0).unwrap();
            expect(&s, &p, "y", &[expected]);
        }
        assert!(!s.take_warnings().is_empty());
        let p = program(&format!("Routing.{kind}ScalarReplicator"), &[]);
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &[input[1]]);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[input[1]; 3]);
        let p = program(
            &format!("Routing.{kind}VectorFilter"),
            &[
                ("nout", integer(2)),
                ("msk", boolean_array(&[true, false, true])),
            ],
        );
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &input);
        s.step(0.0).unwrap();
        expect(&s, &p, "y", &[input[0], input[2]]);
        let p = program(&format!("Routing.{kind}VectorReplicator"), &[]);
        let mut s = p.instantiate();
        set(&mut s, &p, "u", &input);
        s.step(0.0).unwrap();
        assert_eq!(p.output("y").unwrap().dimensions(), &[3, 3]);
        expect(&s, &p, "y", &input.repeat(3));
    }
}
#[test]
fn pulse_ramp_sine_and_civil_time_sources_follow_absolute_simulation_time() {
    for (name, boolean) in [
        ("Reals.Sources.Pulse", false),
        ("Integers.Sources.Pulse", false),
        ("Logical.Sources.Pulse", true),
    ] {
        let mut parameters = vec![
            ("period", real(4.0)),
            ("width", real(0.25)),
            ("shift", real(1.0)),
        ];
        if !boolean {
            parameters.extend([
                (
                    "amplitude",
                    if name.starts_with("Integers") {
                        integer(2)
                    } else {
                        real(2.0)
                    },
                ),
                (
                    "offset",
                    if name.starts_with("Integers") {
                        integer(-1)
                    } else {
                        real(-1.0)
                    },
                ),
            ]);
        }
        let p = program(name, &parameters);
        let mut s = p.instantiate();
        for (dt, high) in [(0.0, false), (1.0, true), (1.0, false), (3.0, true)] {
            s.step(dt).unwrap();
            expect(
                &s,
                &p,
                "y",
                &[if boolean {
                    u8::from(high) as f64
                } else if high {
                    1.0
                } else {
                    -1.0
                }],
            );
        }
    }
    let p = program(
        "Reals.Sources.Ramp",
        &[
            ("duration", real(4.0)),
            ("startTime", real(2.0)),
            ("height", real(8.0)),
            ("offset", real(1.0)),
        ],
    );
    let mut s = p.instantiate();
    for (dt, y) in [(0.0, 1.0), (1.0, 1.0), (1.0, 1.0), (2.0, 5.0), (2.0, 9.0)] {
        s.step(dt).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program(
        "Reals.Sources.Sin",
        &[
            ("freqHz", real(0.25)),
            ("startTime", real(1.0)),
            ("amplitude", real(2.0)),
            ("offset", real(3.0)),
            ("phase", real(std::f64::consts::FRAC_PI_2)),
        ],
    );
    let mut s = p.instantiate();
    for (dt, y) in [(0.0, 3.0), (1.0, 5.0), (1.0, 3.0), (1.0, 1.0)] {
        s.step(dt).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program("Reals.Sources.CivilTime", &[]);
    let mut s = p.instantiate();
    s.step(0.0).unwrap();
    expect(&s, &p, "y", &[0.0]);
    s.step(3.5).unwrap();
    expect(&s, &p, "y", &[3.5]);
}
#[test]
fn calendar_handles_leap_day_midnight_and_negative_offsets() {
    let p = program(
        "Reals.Sources.CalendarTime",
        &[("zerTim", Value::Enum("NY2020".into()))],
    );
    let mut s = p.instantiate();
    s.step(0.0).unwrap();
    expect(&s, &p, "day", &[1.0]);
    expect(&s, &p, "weekDay", &[3.0]);
    s.step(59.0 * 86400.0).unwrap();
    expect(&s, &p, "day", &[29.0]);
    expect(&s, &p, "weekDay", &[6.0]);
    let p = program(
        "Reals.Sources.CalendarTime",
        &[
            ("zerTim", Value::Enum("UnixTimeStampGMT".into())),
            ("offset", real(-60.0)),
        ],
    );
    let mut s = p.instantiate();
    s.step(0.0).unwrap();
    expect(&s, &p, "day", &[31.0]);
    expect(&s, &p, "hour", &[23.0]);
    expect(&s, &p, "minute", &[59.0]);
    expect(&s, &p, "weekDay", &[3.0]);
}
#[test]
fn time_tables_interpolate_hold_extrapolate_and_repeat() {
    let table = matrix(&[&[0.0, 0.0], &[2.0, 4.0], &[4.0, 0.0]]);
    for (mode, expected) in [
        ("LastTwoPoints", vec![1.0, 3.0, 5.0, 3.0, 1.0, -1.0]),
        ("HoldLastPoint", vec![1.0, 3.0, 5.0, 3.0, 1.0, 1.0]),
        ("Periodic", vec![1.0, 3.0, 5.0, 3.0, 1.0, 3.0]),
    ] {
        let p = program(
            "Reals.Sources.TimeTable",
            &[
                ("table", table.clone()),
                ("offset", array(&[1.0])),
                ("extrapolation", Value::Enum(mode.into())),
            ],
        );
        let mut s = p.instantiate();
        for (i, y) in expected.iter().enumerate() {
            s.step(if i == 0 { 0.0 } else { 1.0 }).unwrap();
            expect(&s, &p, "y", &[*y]);
        }
    }
    for name in ["Integers.Sources.TimeTable", "Logical.Sources.TimeTable"] {
        let p = program(
            name,
            &[
                ("table", matrix(&[&[0.0, 0.0], &[2.0, 1.0], &[4.0, 0.0]])),
                ("period", real(6.0)),
            ],
        );
        let mut s = p.instantiate();
        for (dt, y) in [(0.0, 0.0), (2.0, 1.0), (3.0, 0.0), (1.0, 0.0)] {
            s.step(dt).unwrap();
            expect(&s, &p, "y", &[y]);
        }
    }
}
#[test]
fn moving_average_uses_time_weighted_partial_windows() {
    let p = program("Reals.MovingAverage", &[("delta", real(2.0))]);
    let mut s = p.instantiate();
    for (u, dt, y) in [
        (1.0, 0.0, 0.0),
        (2.0, 1.0, 2.0 / 1.001),
        (4.0, 1.0, 3.0),
        (0.0, 1.0, 2.0),
        (6.0, 0.5, 2.5),
    ] {
        set(&mut s, &p, "u", &[u]);
        s.step(dt).unwrap();
        expect(&s, &p, "y", &[y]);
    }
}
#[test]
fn derivative_integrator_and_slew_follow_their_state_equations() {
    let p = program("Reals.Derivative", &[("y_start", real(3.0))]);
    let mut s = p.instantiate();
    set(&mut s, &p, "u", &[0.0]);
    set(&mut s, &p, "k", &[2.0]);
    set(&mut s, &p, "T", &[1.0]);
    s.step(0.0).unwrap();
    expect(&s, &p, "y", &[3.0]);
    set(&mut s, &p, "u", &[1.0]);
    s.step(1.0).unwrap();
    expect(&s, &p, "y", &[5.0 / std::f64::consts::E]);
    let p = program(
        "Reals.IntegratorWithReset",
        &[("k", real(2.0)), ("y_start", real(0.1))],
    );
    let mut s = p.instantiate();
    for (dt, trigger, reset, y) in [
        (0.0, 0.0, 0.0, 0.1),
        (0.5, 0.0, 0.0, 1.1),
        (0.0, 1.0, 4.0, 4.0),
        (0.5, 1.0, 4.0, 5.0),
        (0.25, 0.0, 0.0, 5.5),
        (0.0, 1.0, -2.0, -2.0),
    ] {
        set(&mut s, &p, "u", &[1.0]);
        set(&mut s, &p, "trigger", &[trigger]);
        set(&mut s, &p, "y_reset_in", &[reset]);
        s.step(dt).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program(
        "Reals.LimitSlewRate",
        &[
            ("raisingSlewRate", real(1.0)),
            ("fallingSlewRate", real(-2.0)),
            ("Td", real(0.1)),
        ],
    );
    let mut s = p.instantiate();
    set(&mut s, &p, "u", &[0.0]);
    s.step(0.0).unwrap();
    set(&mut s, &p, "u", &[10.0]);
    s.step(1.0).unwrap();
    expect(&s, &p, "y", &[1.0]);
    set(&mut s, &p, "u", &[-10.0]);
    s.step(1.0).unwrap();
    expect(&s, &p, "y", &[-1.0]);
}
#[test]
fn holds_counter_toggle_and_accumulating_timer_cover_transitions() {
    for (name, expected) in [
        ("Discrete.ZeroOrderHold", vec![1.0, 1.0, 3.0, 3.0, 5.0]),
        ("Discrete.FirstOrderHold", vec![1.0, 1.0, 1.0, 2.0, 3.0]),
    ] {
        let p = program(name, &[("samplePeriod", real(2.0))]);
        let mut s = p.instantiate();
        for (i, (u, y)) in [1.0, 3.0, 3.0, 5.0, 5.0].iter().zip(expected).enumerate() {
            set(&mut s, &p, "u", &[*u]);
            s.step(if i == 0 { 0.0 } else { 1.0 }).unwrap();
            expect(&s, &p, "y", &[y]);
        }
    }
    let p = program("Integers.OnCounter", &[("y_start", integer(2))]);
    let mut s = p.instantiate();
    for (trigger, reset, y) in [
        (0.0, 0.0, 2.0),
        (1.0, 0.0, 3.0),
        (1.0, 0.0, 3.0),
        (0.0, 0.0, 3.0),
        (1.0, 1.0, 2.0),
        (0.0, 1.0, 2.0),
        (1.0, 1.0, 2.0),
    ] {
        set(&mut s, &p, "trigger", &[trigger]);
        set(&mut s, &p, "reset", &[reset]);
        s.step(0.1).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program("Logical.Toggle", &[]);
    let mut s = p.instantiate();
    for (u, clr, y) in [
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 1.0),
        (1.0, 0.0, 1.0),
        (0.0, 0.0, 1.0),
        (1.0, 0.0, 0.0),
        (0.0, 0.0, 0.0),
        (1.0, 1.0, 0.0),
    ] {
        set(&mut s, &p, "u", &[u]);
        set(&mut s, &p, "clr", &[clr]);
        s.step(0.1).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program("Logical.TimerAccumulating", &[("t", real(2.0))]);
    let mut s = p.instantiate();
    for (dt, u, reset, y, passed) in [
        (0.0, 0.0, 0.0, 0.0, 0.0),
        (2.0, 1.0, 0.0, 0.0, 0.0),
        (3.0, 1.0, 0.0, 3.0, 1.0),
        (1.0, 0.0, 0.0, 4.0, 1.0),
        (1.0, 0.0, 1.0, 0.0, 0.0),
    ] {
        set(&mut s, &p, "u", &[u]);
        set(&mut s, &p, "reset", &[reset]);
        s.step(dt).unwrap();
        expect(&s, &p, "y", &[y]);
        expect(&s, &p, "passed", &[passed]);
    }
}
#[test]
fn warning_assertions_do_not_stop_execution() {
    let p = program(
        "Utilities.Assert",
        &[(
            "message",
            Value::String("Equipment failed. Check proof.".into()),
        )],
    );
    let mut s = p.instantiate();
    set(&mut s, &p, "u", &[0.0]);
    s.step(0.0).unwrap();
    let warnings = s.take_warnings();
    assert_eq!(warnings[0].1, "Equipment failed. Check proof.");
    s.step(1.0).unwrap();
    assert!(s.take_warnings().is_empty());
}
#[test]
fn psychrometric_outputs_replay_pinned_dymola_reference_results() {
    use std::collections::HashMap;
    let parse = |source: &str| -> HashMap<String, Vec<f64>> {
        source
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once("=[")?;
                Some((
                    key.into(),
                    serde_json::from_str(&format!("[{value}")).unwrap(),
                ))
            })
            .collect()
    };
    let cases=[
        ("Psychrometrics.DewPoint_TDryBulPhi",include_str!("../../../verification/core-reference/Psychrometrics_Validation_DewPoint_TDryBulPhi.txt"),vec![("dewBulPhi","TDewPoi"),("dewBulPhi1","TDewPoi")]),
        ("Psychrometrics.WetBulb_TDryBulPhi",include_str!("../../../verification/core-reference/Psychrometrics_Validation_WetBulb_TDryBulPhi.txt"),vec![("wetBulPhi","TWetBul"),("wetBulPhi1","TWetBul")]),
        ("Psychrometrics.SpecificEnthalpy_TDryBulPhi",include_str!("../../../verification/core-reference/Psychrometrics_Validation_SpecificEnthalpy_TDryBulPhi.txt"),vec![("hBulPhi","h")]),
    ];
    for (name, source, signals) in cases {
        let reference = parse(source);
        for (prefix, out) in signals {
            let p = program(name, &[]);
            let mut s = p.instantiate();
            let expected = &reference[&format!("{prefix}.{out}")];
            for (index, y) in expected.iter().enumerate() {
                let fraction = index as f64 / (expected.len() - 1) as f64;
                let get = |signal: &str| {
                    let values = &reference[&format!("{prefix}.{signal}")];
                    if values.len() == 2 {
                        values[0] + fraction * (values[1] - values[0])
                    } else {
                        values[index]
                    }
                };
                let temp = if prefix == "hBulPhi" {
                    302.55
                } else {
                    get("TDryBul")
                };
                let phi = if prefix == "hBulPhi" {
                    reference["phi.y"][index]
                } else {
                    get("phi")
                };
                set(&mut s, &p, "TDryBul", &[temp]);
                set(&mut s, &p, "phi", &[phi]);
                s.step(0.0).unwrap();
                let actual = output(&s, &p, out)[0];
                assert!(
                    (actual - y).abs() < 2e-6 * y.abs().max(1.0),
                    "{prefix}.{out} {index}: {actual} vs Dymola {y}"
                );
            }
        }
    }
}
#[test]
fn sunrise_and_sunset_replay_polar_and_nonpolar_upstream_traces() {
    use std::collections::HashMap;
    let reference: HashMap<String, Vec<f64>> =
        include_str!("../../../verification/core-reference/Utilities_Validation_SunRiseSet.txt")
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once("=[")?;
                Some((
                    key.into(),
                    serde_json::from_str(&format!("[{value}")).unwrap(),
                ))
            })
            .collect();
    for (prefix, lat, lon, zone) in [
        (
            "sunRiseSetArctic",
            1.2566370614359,
            -1.2566370614359,
            -18000.0,
        ),
        ("sunRiseSetSf", 0.6457718232379, -2.1293016874331, -28800.0),
        (
            "sunRiseSetAntarctic",
            -1.3089969389957,
            0.99483767363677,
            14400.0,
        ),
        ("sunRiseSetSyd", -0.59341194567807, 2.6354471705114, 36000.0),
    ] {
        let p = program(
            "Utilities.SunRiseSet",
            &[
                ("lat", real(lat)),
                ("lon", real(lon)),
                ("timZon", real(zone)),
            ],
        );
        let mut s = p.instantiate();
        let count = reference[&format!("{prefix}.sunUp")].len();
        for index in 0..count {
            s.step(if index == 0 {
                0.0
            } else {
                31536000.0 / (count - 1) as f64
            })
            .unwrap();
            for signal in ["nextSunRise", "nextSunSet", "sunUp"] {
                let expected = reference[&format!("{prefix}.{signal}")][index];
                let actual = output(&s, &p, signal)[0];
                let tolerance = if signal == "sunUp" { 0.0 } else { 4.0 };
                assert!(
                    (expected - actual).abs() <= tolerance,
                    "{prefix}.{signal} sample {index}: {actual} vs Dymola {expected}"
                );
            }
        }
    }
}
#[test]
fn changed_inputs_triggered_max_staging_and_proof_preserve_event_memory() {
    let p = program("Logical.Change", &[("pre_u_start", Value::Boolean(true))]);
    let mut s = p.instantiate();
    for (u, y) in [(1.0, 0.0), (0.0, 1.0), (0.0, 0.0), (1.0, 1.0)] {
        set(&mut s, &p, "u", &[u]);
        s.step(0.1).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program("Integers.Change", &[("pre_u_start", integer(2))]);
    let mut s = p.instantiate();
    for (u, y, up, down) in [
        (2.0, 0.0, 0.0, 0.0),
        (4.0, 1.0, 1.0, 0.0),
        (4.0, 0.0, 0.0, 0.0),
        (1.0, 1.0, 0.0, 1.0),
    ] {
        set(&mut s, &p, "u", &[u]);
        s.step(0.1).unwrap();
        expect(&s, &p, "y", &[y]);
        expect(&s, &p, "up", &[up]);
        expect(&s, &p, "down", &[down]);
    }
    let p = program("Discrete.TriggeredMax", &[]);
    let mut s = p.instantiate();
    for (u, trigger, y) in [
        (-3.0, 0.0, -3.0),
        (-2.0, 1.0, 2.0),
        (9.0, 1.0, 2.0),
        (8.0, 0.0, 2.0),
        (-4.0, 1.0, 4.0),
    ] {
        set(&mut s, &p, "u", &[u]);
        set(&mut s, &p, "trigger", &[trigger]);
        s.step(0.1).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program(
        "Integers.Stage",
        &[
            ("n", integer(3)),
            ("h", real(0.01)),
            ("holdDuration", real(2.0)),
        ],
    );
    let mut s = p.instantiate();
    for (dt, u, y) in [
        (0.0, 0.0, 0.0),
        (1.0, 0.8, 0.0),
        (1.0, 0.8, 3.0),
        (1.0, 0.1, 3.0),
        (1.0, 0.1, 1.0),
    ] {
        set(&mut s, &p, "u", &[u]);
        s.step(dt).unwrap();
        expect(&s, &p, "y", &[y]);
    }
    let p = program(
        "Logical.Proof",
        &[("debounce", real(1.0)), ("feedbackDelay", real(3.0))],
    );
    let mut s = p.instantiate();
    for (dt, setpoint, measured, fal, tru) in [
        (0.0, 1.0, 0.0, 1.0, 0.0),
        (1.0, 1.0, 0.0, 1.0, 0.0),
        (2.0, 1.0, 0.0, 1.0, 0.0),
        (0.0, 1.0, 1.0, 1.0, 0.0),
        (1.0, 1.0, 1.0, 0.0, 0.0),
    ] {
        set(&mut s, &p, "u_s", &[setpoint]);
        set(&mut s, &p, "u_m", &[measured]);
        s.step(dt).unwrap();
        expect(&s, &p, "yLocFal", &[fal]);
        expect(&s, &p, "yLocTru", &[tru]);
    }
}
#[test]
fn variable_pulse_enforces_holds_even_when_steps_skip_complete_cycles() {
    let p = program(
        "Logical.VariablePulse",
        &[("period", real(4.0)), ("minTruFalHol", real(0.5))],
    );
    let mut s = p.instantiate();
    set(&mut s, &p, "u", &[0.01]);
    let mut time = 0.0;
    for (dt, y) in [
        (0.0, 1.0),
        (4.0, 1.0),
        (0.1, 1.0),
        (0.5, 0.0),
        (19.4, 1.0),
        (0.1, 1.0),
        (0.5, 0.0),
    ] {
        time += dt;
        s.step(dt).unwrap();
        assert_eq!(output(&s, &p, "y"), vec![y], "variable pulse at {time}");
    }
    let p = program(
        "Reals.Ramp",
        &[
            ("raisingSlewRate", real(1.0)),
            ("fallingSlewRate", real(-1.0)),
            ("Td", real(0.1)),
        ],
    );
    let mut s = p.instantiate();
    set(&mut s, &p, "active", &[1.0]);
    set(&mut s, &p, "u", &[0.0]);
    s.step(0.0).unwrap();
    set(&mut s, &p, "u", &[10.0]);
    s.step(1.0).unwrap();
    expect(&s, &p, "y", &[1.0]);
    set(&mut s, &p, "active", &[0.0]);
    s.step(1.0).unwrap();
    expect(&s, &p, "y", &[10.0]);
    set(&mut s, &p, "active", &[1.0]);
    set(&mut s, &p, "u", &[3.0]);
    s.step(0.0).unwrap();
    expect(&s, &p, "y", &[3.0]);
}
#[test]
fn invalid_array_parameters_tables_and_recursive_expressions_fail_compilation() {
    for (name, parameters) in [
        ("Reals.MultiSum", vec![("k", array(&[1.0, 2.0]))]),
        (
            "Routing.RealVectorFilter",
            vec![("msk", boolean_array(&[true, false, true]))],
        ),
        ("Reals.Sources.Pulse", vec![("period", real(0.0))]),
        ("Reals.MovingAverage", vec![("delta", real(-1.0))]),
        (
            "Reals.Sources.TimeTable",
            vec![("table", matrix(&[&[1.0, 0.0], &[0.0, 1.0]]))],
        ),
        (
            "Reals.MultiSum",
            vec![("k", Value::Expr("fill(1,1000000,1000000)".into()))],
        ),
        (
            "Reals.LimitSlewRate",
            vec![
                ("raisingSlewRate", Value::Expr("fallingSlewRate".into())),
                ("fallingSlewRate", Value::Expr("raisingSlewRate".into())),
            ],
        ),
    ] {
        let library = cxf::core_library();
        let id: cdl_model::ClassId =
            format!("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.{name}").into();
        let mut root = core::instance(&library.classes[&id]);
        for (name, value) in parameters {
            root.assignments.retain(|p| p.name != name);
            root.assignments.push(Assignment {
                name: name.into(),
                value,
                meta: Meta::default(),
            });
        }
        let doc = Document { library, root };
        assert!(
            Program::compile(&doc, &Registry::new(doc.library.clone())).is_err(),
            "{name} accepted invalid parameters"
        );
    }
}

#[test]
fn proof_latches_replay_all_six_pinned_upstream_scenarios() {
    use std::collections::HashMap;
    let reference: HashMap<String, Vec<f64>> =
        include_str!("../../../verification/core-reference/Logical_Validation_Proof.txt")
            .lines()
            .filter_map(|line| {
                let (key, value) = line.split_once("=[")?;
                Some((
                    key.into(),
                    serde_json::from_str(&format!("[{value}")).unwrap(),
                ))
            })
            .collect();
    let pulse = |t: f64, width: f64, period: f64, shift: f64| {
        f64::from(t >= shift && (t - shift).rem_euclid(period) < width * period)
    };
    for (prefix, debounce, feedback, command_width, measured_width) in [
        ("pro", 0.5, 0.75, 0.2, 0.2),
        ("pro1", 0.5, 0.75, 0.1, 0.2),
        ("pro2", 0.5, 0.75, 0.2, 0.1),
        ("pro3", 0.5, 0.5, 0.2, 0.1),
        ("pro4", 0.5, 0.5, 0.1, 0.2),
        ("pro5", 2.0, 2.0, 0.9, 0.5),
    ] {
        let p = program(
            "Logical.Proof",
            &[
                ("debounce", real(debounce)),
                ("feedbackDelay", real(feedback)),
            ],
        );
        let mut state = p.instantiate();
        let mut previous = 0.0;
        for tick in 0..=1000 {
            // Dymola's sampled traces contain the left limit at event times.
            let t = (tick as f64 * 0.01 - 1e-7).max(0.0);
            let (command, measured) = if prefix == "pro5" {
                (
                    pulse(t, command_width, 12.0, 0.5),
                    pulse(t, measured_width, 2.0, 1.0),
                )
            } else {
                (
                    pulse(t, command_width, 10.0, 1.0),
                    pulse(t, measured_width, 10.0, 1.0),
                )
            };
            set(&mut state, &p, "u_s", &[command]);
            set(&mut state, &p, "u_m", &[measured]);
            state.step(t - previous).unwrap();
            previous = t;
            if tick % 10 == 0 {
                for signal in ["yLocFal", "yLocTru"] {
                    assert_eq!(
                        output(&state, &p, signal)[0],
                        reference[&format!("{prefix}.{signal}")][tick / 10],
                        "{prefix}.{signal} at {t}"
                    );
                }
            }
        }
    }
}
