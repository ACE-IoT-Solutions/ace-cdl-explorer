//! Additional pinned CDL kernels. Equations follow modelica-buildings
//! d3d8e6f76514dfbc7d65574c6b5a777b686fe1b7; see THIRD_PARTY_NOTICES.md.
use crate::{ConfiguredInstance, KernelError, SlotAlloc};
use cdl_model::{BlockClass, DataType, Diagnostic, DiagnosticCode, Value};
use std::collections::{BTreeMap, VecDeque};
#[path = "standard_time.rs"]
mod time;

pub(crate) const FAMILIES: &[&str] = &[
    "Abs",
    "Acos",
    "Asin",
    "Assert",
    "Atan",
    "Atan2",
    "Average",
    "BooleanExtractSignal",
    "BooleanExtractor",
    "BooleanScalarReplicator",
    "BooleanVectorFilter",
    "BooleanVectorReplicator",
    "CalendarTime",
    "Change",
    "CivilTime",
    "Cos",
    "Derivative",
    "DewPoint_TDryBulPhi",
    "Exp",
    "FirstOrderHold",
    "GreaterEqual",
    "GreaterEqualThreshold",
    "IntegerExtractSignal",
    "IntegerExtractor",
    "IntegerScalarReplicator",
    "IntegerVectorFilter",
    "IntegerVectorReplicator",
    "IntegratorWithReset",
    "LessEqual",
    "LessEqualThreshold",
    "LimitSlewRate",
    "Log",
    "Log10",
    "MatrixGain",
    "MatrixMax",
    "MatrixMin",
    "Modulo",
    "MovingAverage",
    "MultiAnd",
    "MultiMax",
    "MultiMin",
    "MultiOr",
    "MultiSum",
    "Nand",
    "Nor",
    "OnCounter",
    "Proof",
    "Pulse",
    "Ramp",
    "RealExtractSignal",
    "RealExtractor",
    "RealScalarReplicator",
    "RealVectorFilter",
    "RealVectorReplicator",
    "Round",
    "Sin",
    "Sort",
    "SpecificEnthalpy_TDryBulPhi",
    "Sqrt",
    "Stage",
    "SunRiseSet",
    "Tan",
    "TimeTable",
    "TimerAccumulating",
    "Toggle",
    "TriggeredMax",
    "VariablePulse",
    "WetBulb_TDryBulPhi",
    "Xor",
    "ZeroOrderHold",
];
pub(crate) fn local(class: &BlockClass) -> Option<&'static str> {
    let id = class
        .id
        .0
        .strip_prefix("http://data.ashrae.org/S231#Buildings.Controls.OBC.CDL.")?;
    match id {
        "Discrete.FirstOrderHold" => Some("Discrete.FirstOrderHold"),
        "Discrete.TriggeredMax" => Some("Discrete.TriggeredMax"),
        "Discrete.ZeroOrderHold" => Some("Discrete.ZeroOrderHold"),
        "Integers.Abs" => Some("Integers.Abs"),
        "Integers.Change" => Some("Integers.Change"),
        "Integers.GreaterEqual" => Some("Integers.GreaterEqual"),
        "Integers.GreaterEqualThreshold" => Some("Integers.GreaterEqualThreshold"),
        "Integers.LessEqual" => Some("Integers.LessEqual"),
        "Integers.LessEqualThreshold" => Some("Integers.LessEqualThreshold"),
        "Integers.MultiSum" => Some("Integers.MultiSum"),
        "Integers.OnCounter" => Some("Integers.OnCounter"),
        "Integers.Sources.Pulse" => Some("Integers.Sources.Pulse"),
        "Integers.Sources.TimeTable" => Some("Integers.Sources.TimeTable"),
        "Integers.Stage" => Some("Integers.Stage"),
        "Logical.Change" => Some("Logical.Change"),
        "Logical.MultiAnd" => Some("Logical.MultiAnd"),
        "Logical.MultiOr" => Some("Logical.MultiOr"),
        "Logical.Nand" => Some("Logical.Nand"),
        "Logical.Nor" => Some("Logical.Nor"),
        "Logical.Proof" => Some("Logical.Proof"),
        "Logical.Sources.Pulse" => Some("Logical.Sources.Pulse"),
        "Logical.Sources.TimeTable" => Some("Logical.Sources.TimeTable"),
        "Logical.TimerAccumulating" => Some("Logical.TimerAccumulating"),
        "Logical.Toggle" => Some("Logical.Toggle"),
        "Logical.VariablePulse" => Some("Logical.VariablePulse"),
        "Logical.Xor" => Some("Logical.Xor"),
        "Psychrometrics.DewPoint_TDryBulPhi" => Some("Psychrometrics.DewPoint_TDryBulPhi"),
        "Psychrometrics.SpecificEnthalpy_TDryBulPhi" => {
            Some("Psychrometrics.SpecificEnthalpy_TDryBulPhi")
        }
        "Psychrometrics.WetBulb_TDryBulPhi" => Some("Psychrometrics.WetBulb_TDryBulPhi"),
        "Reals.Abs" => Some("Reals.Abs"),
        "Reals.Acos" => Some("Reals.Acos"),
        "Reals.Asin" => Some("Reals.Asin"),
        "Reals.Atan" => Some("Reals.Atan"),
        "Reals.Atan2" => Some("Reals.Atan2"),
        "Reals.Average" => Some("Reals.Average"),
        "Reals.Cos" => Some("Reals.Cos"),
        "Reals.Derivative" => Some("Reals.Derivative"),
        "Reals.Exp" => Some("Reals.Exp"),
        "Reals.IntegratorWithReset" => Some("Reals.IntegratorWithReset"),
        "Reals.LimitSlewRate" => Some("Reals.LimitSlewRate"),
        "Reals.Log" => Some("Reals.Log"),
        "Reals.Log10" => Some("Reals.Log10"),
        "Reals.MatrixGain" => Some("Reals.MatrixGain"),
        "Reals.MatrixMax" => Some("Reals.MatrixMax"),
        "Reals.MatrixMin" => Some("Reals.MatrixMin"),
        "Reals.Modulo" => Some("Reals.Modulo"),
        "Reals.MovingAverage" => Some("Reals.MovingAverage"),
        "Reals.MultiMax" => Some("Reals.MultiMax"),
        "Reals.MultiMin" => Some("Reals.MultiMin"),
        "Reals.MultiSum" => Some("Reals.MultiSum"),
        "Reals.Ramp" => Some("Reals.Ramp"),
        "Reals.Round" => Some("Reals.Round"),
        "Reals.Sin" => Some("Reals.Sin"),
        "Reals.Sort" => Some("Reals.Sort"),
        "Reals.Sources.CalendarTime" => Some("Reals.Sources.CalendarTime"),
        "Reals.Sources.CivilTime" => Some("Reals.Sources.CivilTime"),
        "Reals.Sources.Pulse" => Some("Reals.Sources.Pulse"),
        "Reals.Sources.Ramp" => Some("Reals.Sources.Ramp"),
        "Reals.Sources.Sin" => Some("Reals.Sources.Sin"),
        "Reals.Sources.TimeTable" => Some("Reals.Sources.TimeTable"),
        "Reals.Sqrt" => Some("Reals.Sqrt"),
        "Reals.Tan" => Some("Reals.Tan"),
        "Routing.BooleanExtractSignal" => Some("Routing.BooleanExtractSignal"),
        "Routing.BooleanExtractor" => Some("Routing.BooleanExtractor"),
        "Routing.BooleanScalarReplicator" => Some("Routing.BooleanScalarReplicator"),
        "Routing.BooleanVectorFilter" => Some("Routing.BooleanVectorFilter"),
        "Routing.BooleanVectorReplicator" => Some("Routing.BooleanVectorReplicator"),
        "Routing.IntegerExtractSignal" => Some("Routing.IntegerExtractSignal"),
        "Routing.IntegerExtractor" => Some("Routing.IntegerExtractor"),
        "Routing.IntegerScalarReplicator" => Some("Routing.IntegerScalarReplicator"),
        "Routing.IntegerVectorFilter" => Some("Routing.IntegerVectorFilter"),
        "Routing.IntegerVectorReplicator" => Some("Routing.IntegerVectorReplicator"),
        "Routing.RealExtractSignal" => Some("Routing.RealExtractSignal"),
        "Routing.RealExtractor" => Some("Routing.RealExtractor"),
        "Routing.RealScalarReplicator" => Some("Routing.RealScalarReplicator"),
        "Routing.RealVectorFilter" => Some("Routing.RealVectorFilter"),
        "Routing.RealVectorReplicator" => Some("Routing.RealVectorReplicator"),
        "Utilities.Assert" => Some("Utilities.Assert"),
        "Utilities.SunRiseSet" => Some("Utilities.SunRiseSet"),
        _ => None,
    }
}
pub(crate) fn supported(class: &BlockClass) -> bool {
    let Some(name) = local(class) else {
        return false;
    };
    type Signature<'a> = &'a [(&'a str, DataType, usize)];
    let (inputs, outputs): (Signature<'_>, Signature<'_>) = match name {
        "Discrete.FirstOrderHold" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Discrete.TriggeredMax" => (
            &[("trigger", DataType::Boolean, 0), ("u", DataType::Real, 0)],
            &[("y", DataType::Real, 0)],
        ),
        "Discrete.ZeroOrderHold" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Integers.Abs" => (
            &[("u", DataType::Integer, 0)],
            &[("y", DataType::Integer, 0)],
        ),
        "Integers.Change" => (
            &[("u", DataType::Integer, 0)],
            &[
                ("down", DataType::Boolean, 0),
                ("up", DataType::Boolean, 0),
                ("y", DataType::Boolean, 0),
            ],
        ),
        "Integers.GreaterEqual" => (
            &[("u1", DataType::Integer, 0), ("u2", DataType::Integer, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Integers.GreaterEqualThreshold" => (
            &[("u", DataType::Integer, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Integers.LessEqual" => (
            &[("u1", DataType::Integer, 0), ("u2", DataType::Integer, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Integers.LessEqualThreshold" => (
            &[("u", DataType::Integer, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Integers.MultiSum" => (
            &[("u", DataType::Integer, 1)],
            &[("y", DataType::Integer, 0)],
        ),
        "Integers.OnCounter" => (
            &[
                ("reset", DataType::Boolean, 0),
                ("trigger", DataType::Boolean, 0),
            ],
            &[("y", DataType::Integer, 0)],
        ),
        "Integers.Sources.Pulse" => (&[], &[("y", DataType::Integer, 0)]),
        "Integers.Sources.TimeTable" => (&[], &[("y", DataType::Integer, 1)]),
        "Integers.Stage" => (&[("u", DataType::Real, 0)], &[("y", DataType::Integer, 0)]),
        "Logical.Change" => (
            &[("u", DataType::Boolean, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Logical.MultiAnd" => (
            &[("u", DataType::Boolean, 1)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Logical.MultiOr" => (
            &[("u", DataType::Boolean, 1)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Logical.Nand" => (
            &[("u1", DataType::Boolean, 0), ("u2", DataType::Boolean, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Logical.Nor" => (
            &[("u1", DataType::Boolean, 0), ("u2", DataType::Boolean, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Logical.Proof" => (
            &[("u_m", DataType::Boolean, 0), ("u_s", DataType::Boolean, 0)],
            &[
                ("yLocFal", DataType::Boolean, 0),
                ("yLocTru", DataType::Boolean, 0),
            ],
        ),
        "Logical.Sources.Pulse" => (&[], &[("y", DataType::Boolean, 0)]),
        "Logical.Sources.TimeTable" => (&[], &[("y", DataType::Boolean, 1)]),
        "Logical.TimerAccumulating" => (
            &[("reset", DataType::Boolean, 0), ("u", DataType::Boolean, 0)],
            &[("passed", DataType::Boolean, 0), ("y", DataType::Real, 0)],
        ),
        "Logical.Toggle" => (
            &[("clr", DataType::Boolean, 0), ("u", DataType::Boolean, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Logical.VariablePulse" => (&[("u", DataType::Real, 0)], &[("y", DataType::Boolean, 0)]),
        "Logical.Xor" => (
            &[("u1", DataType::Boolean, 0), ("u2", DataType::Boolean, 0)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Psychrometrics.DewPoint_TDryBulPhi" => (
            &[("phi", DataType::Real, 0), ("TDryBul", DataType::Real, 0)],
            &[("TDewPoi", DataType::Real, 0)],
        ),
        "Psychrometrics.SpecificEnthalpy_TDryBulPhi" => (
            &[("phi", DataType::Real, 0), ("TDryBul", DataType::Real, 0)],
            &[("h", DataType::Real, 0)],
        ),
        "Psychrometrics.WetBulb_TDryBulPhi" => (
            &[("phi", DataType::Real, 0), ("TDryBul", DataType::Real, 0)],
            &[("TWetBul", DataType::Real, 0)],
        ),
        "Reals.Abs" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Acos" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Asin" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Atan" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Atan2" => (
            &[("u1", DataType::Real, 0), ("u2", DataType::Real, 0)],
            &[("y", DataType::Real, 0)],
        ),
        "Reals.Average" => (
            &[("u1", DataType::Real, 0), ("u2", DataType::Real, 0)],
            &[("y", DataType::Real, 0)],
        ),
        "Reals.Cos" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Derivative" => (
            &[
                ("k", DataType::Real, 0),
                ("T", DataType::Real, 0),
                ("u", DataType::Real, 0),
            ],
            &[("y", DataType::Real, 0)],
        ),
        "Reals.Exp" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.IntegratorWithReset" => (
            &[
                ("trigger", DataType::Boolean, 0),
                ("u", DataType::Real, 0),
                ("y_reset_in", DataType::Real, 0),
            ],
            &[("y", DataType::Real, 0)],
        ),
        "Reals.LimitSlewRate" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Log" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Log10" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.MatrixGain" => (&[("u", DataType::Real, 1)], &[("y", DataType::Real, 1)]),
        "Reals.MatrixMax" => (&[("u", DataType::Real, 2)], &[("y", DataType::Real, 1)]),
        "Reals.MatrixMin" => (&[("u", DataType::Real, 2)], &[("y", DataType::Real, 1)]),
        "Reals.Modulo" => (
            &[("u1", DataType::Real, 0), ("u2", DataType::Real, 0)],
            &[("y", DataType::Real, 0)],
        ),
        "Reals.MovingAverage" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.MultiMax" => (&[("u", DataType::Real, 1)], &[("y", DataType::Real, 0)]),
        "Reals.MultiMin" => (&[("u", DataType::Real, 1)], &[("y", DataType::Real, 0)]),
        "Reals.MultiSum" => (&[("u", DataType::Real, 1)], &[("y", DataType::Real, 0)]),
        "Reals.Ramp" => (
            &[("active", DataType::Boolean, 0), ("u", DataType::Real, 0)],
            &[("y", DataType::Real, 0)],
        ),
        "Reals.Round" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Sin" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Sort" => (
            &[("u", DataType::Real, 1)],
            &[("y", DataType::Real, 1), ("yIdx", DataType::Integer, 1)],
        ),
        "Reals.Sources.CalendarTime" => (
            &[],
            &[
                ("day", DataType::Integer, 0),
                ("hour", DataType::Integer, 0),
                ("minute", DataType::Real, 0),
                ("weekDay", DataType::Integer, 0),
            ],
        ),
        "Reals.Sources.CivilTime" => (&[], &[("y", DataType::Real, 0)]),
        "Reals.Sources.Pulse" => (&[], &[("y", DataType::Real, 0)]),
        "Reals.Sources.Ramp" => (&[], &[("y", DataType::Real, 0)]),
        "Reals.Sources.Sin" => (&[], &[("y", DataType::Real, 0)]),
        "Reals.Sources.TimeTable" => (&[], &[("y", DataType::Real, 1)]),
        "Reals.Sqrt" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Reals.Tan" => (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 0)]),
        "Routing.BooleanExtractSignal" => (
            &[("u", DataType::Boolean, 1)],
            &[("y", DataType::Boolean, 1)],
        ),
        "Routing.BooleanExtractor" => (
            &[("index", DataType::Integer, 0), ("u", DataType::Boolean, 1)],
            &[("y", DataType::Boolean, 0)],
        ),
        "Routing.BooleanScalarReplicator" => (
            &[("u", DataType::Boolean, 0)],
            &[("y", DataType::Boolean, 1)],
        ),
        "Routing.BooleanVectorFilter" => (
            &[("u", DataType::Boolean, 1)],
            &[("y", DataType::Boolean, 1)],
        ),
        "Routing.BooleanVectorReplicator" => (
            &[("u", DataType::Boolean, 1)],
            &[("y", DataType::Boolean, 2)],
        ),
        "Routing.IntegerExtractSignal" => (
            &[("u", DataType::Integer, 1)],
            &[("y", DataType::Integer, 1)],
        ),
        "Routing.IntegerExtractor" => (
            &[("index", DataType::Integer, 0), ("u", DataType::Integer, 1)],
            &[("y", DataType::Integer, 0)],
        ),
        "Routing.IntegerScalarReplicator" => (
            &[("u", DataType::Integer, 0)],
            &[("y", DataType::Integer, 1)],
        ),
        "Routing.IntegerVectorFilter" => (
            &[("u", DataType::Integer, 1)],
            &[("y", DataType::Integer, 1)],
        ),
        "Routing.IntegerVectorReplicator" => (
            &[("u", DataType::Integer, 1)],
            &[("y", DataType::Integer, 2)],
        ),
        "Routing.RealExtractSignal" => (&[("u", DataType::Real, 1)], &[("y", DataType::Real, 1)]),
        "Routing.RealExtractor" => (
            &[("index", DataType::Integer, 0), ("u", DataType::Real, 1)],
            &[("y", DataType::Real, 0)],
        ),
        "Routing.RealScalarReplicator" => {
            (&[("u", DataType::Real, 0)], &[("y", DataType::Real, 1)])
        }
        "Routing.RealVectorFilter" => (&[("u", DataType::Real, 1)], &[("y", DataType::Real, 1)]),
        "Routing.RealVectorReplicator" => {
            (&[("u", DataType::Real, 1)], &[("y", DataType::Real, 2)])
        }
        "Utilities.Assert" => (&[("u", DataType::Boolean, 0)], &[]),
        "Utilities.SunRiseSet" => (
            &[],
            &[
                ("nextSunRise", DataType::Real, 0),
                ("nextSunSet", DataType::Real, 0),
                ("sunUp", DataType::Boolean, 0),
            ],
        ),
        _ => return false,
    };
    let matches = |actual: &[cdl_model::Connector], expected: &[(&str, DataType, usize)]| {
        actual.len() == expected.len()
            && expected.iter().all(|(name, kind, rank)| {
                actual
                    .iter()
                    .any(|p| &p.name == name && &p.data_type == kind && p.dimensions.len() == *rank)
            })
    };
    matches(&class.inputs, inputs) && matches(&class.outputs, outputs)
}

/// Dynamic memory for the additional standard kernels; independent of slot addresses.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct StandardMemory {
    /// Elapsed simulation time in seconds.
    #[cfg_attr(feature = "serde", serde(with = "crate::kernel::state::wire::number"))]
    pub clock: f64,
    /// Whether the kernel has observed its initial inputs.
    pub initialized: bool,
    /// Fixed-size family-specific numeric memory, encoded losslessly in checkpoints.
    #[cfg_attr(feature = "serde", serde(with = "crate::kernel::state::wire::queue"))]
    pub values: VecDeque<f64>,
    /// Piecewise constant moving-average history as (start, end, value) triples.
    #[cfg_attr(feature = "serde", serde(with = "crate::kernel::state::wire::queue"))]
    pub history: VecDeque<f64>,
}
impl StandardMemory {
    pub(crate) fn valid(&self) -> bool {
        self.clock.is_finite()
            && self.clock >= 0.0
            && self.values.len() == 16
            && self
                .values
                .iter()
                .chain(&self.history)
                .all(|v| v.is_finite())
            && self.history.len() % 3 == 0
    }
}
#[derive(Clone)]
pub(crate) struct StandardKernel {
    kind: &'static str,
    inputs: BTreeMap<String, Vec<usize>>,
    outputs: BTreeMap<String, Vec<usize>>,
    shapes: BTreeMap<String, Vec<usize>>,
    parameters: BTreeMap<String, Value>,
    pub(crate) memory: StandardMemory,
    pub(crate) warnings: Vec<String>,
}
fn invalid(config: &ConfiguredInstance<'_>, message: impl Into<String>) -> Diagnostic {
    Diagnostic::new(config.path, DiagnosticCode::InvalidValue, message)
}
fn flatten(value: &Value) -> Result<Vec<f64>, String> {
    match value {
        Value::Array(items) => items
            .iter()
            .map(flatten)
            .collect::<Result<Vec<_>, _>>()
            .map(|v| v.into_iter().flatten().collect()),
        Value::Boolean(v) => Ok(vec![if *v { 1.0 } else { 0.0 }]),
        v => crate::parameters::number(v).map(|v| vec![v]),
    }
}
impl StandardKernel {
    pub(crate) fn build(
        config: &ConfiguredInstance<'_>,
        io: &SlotAlloc,
    ) -> Result<Self, Diagnostic> {
        let kind =
            local(config.class).ok_or_else(|| invalid(config, "unsupported standard class"))?;
        for name in parameter_names(kind) {
            if !config.class.parameters.iter().any(|p| p.name == *name) {
                return Err(Diagnostic::new(
                    config.path,
                    DiagnosticCode::InvalidClass,
                    format!("implementation reads undeclared parameter {name}"),
                ));
            }
        }
        let mut parameters = BTreeMap::new();
        for p in &config.class.parameters {
            let value = config
                .resolved_parameter(&p.name)
                .map_err(|e| invalid(config, e))?;
            parameters.insert(p.name.clone(), value);
        }
        let mut inputs = BTreeMap::new();
        let mut outputs = BTreeMap::new();
        let mut shapes = BTreeMap::new();
        for declaration in config.class.inputs.iter().chain(&config.class.outputs) {
            let port = config.connector(&declaration.name).unwrap();
            let shape = config
                .connector_shape(port)
                .map_err(|e| invalid(config, e))?;
            let expected = config
                .connector_shape(declaration)
                .map_err(|e| invalid(config, e))?;
            if shape != expected {
                return Err(invalid(
                    config,
                    format!(
                        "{} dimensions differ from its parameterized declaration",
                        port.name
                    ),
                ));
            }
            let slots = if port.direction == cdl_model::Direction::Input {
                io.input_slots(&port.name, config.path)?
            } else {
                io.output_slots(&port.name, config.path)?
            };
            if slots.len() != shape.iter().product::<usize>() {
                return Err(invalid(
                    config,
                    format!("{} shape does not match its bound slots", port.name),
                ));
            }
            shapes.insert(port.name.clone(), shape);
            if port.direction == cdl_model::Direction::Input {
                inputs.insert(port.name.clone(), slots);
            } else {
                outputs.insert(port.name.clone(), slots);
            }
        }
        let mut kernel = Self {
            kind,
            inputs,
            outputs,
            shapes,
            parameters,
            warnings: Vec::new(),
            memory: StandardMemory {
                clock: 0.0,
                initialized: false,
                values: vec![0.0; 16].into(),
                history: VecDeque::new(),
            },
        };
        kernel.validate().map_err(|e| invalid(config, e))?;
        kernel.memory.values[0] =
            if let Some(Value::Boolean(v)) = kernel.parameters.get("pre_u_start") {
                if *v {
                    1.0
                } else {
                    0.0
                }
            } else {
                kernel.number(
                    "y_start",
                    kernel.number("pre_y_start", kernel.number("pre_u_start", 0.0)),
                )
            };
        if kind == "Logical.VariablePulse"
            && kernel.number("period", 1.0) < 2.0 * kernel.number("minTruFalHol", 0.01)
        {
            kernel.warnings.push(
                "pulse period is smaller than twice minTruFalHol; using the adjusted period".into(),
            );
        }
        if kind == "Logical.Proof"
            && kernel.number("feedbackDelay", 0.0) < kernel.number("debounce", 0.0)
        {
            kernel
                .warnings
                .push("Proof requires feedbackDelay >= debounce".into());
        }
        Ok(kernel)
    }
    fn number(&self, name: &str, default: f64) -> f64 {
        self.parameters
            .get(name)
            .and_then(|v| crate::parameters::number(v).ok())
            .unwrap_or(default)
    }
    fn flag(&self, name: &str, default: bool) -> bool {
        self.parameters
            .get(name)
            .and_then(|v| {
                if let Value::Boolean(v) = v {
                    Some(*v)
                } else {
                    None
                }
            })
            .unwrap_or(default)
    }
    fn text(&self, name: &str) -> &str {
        match self.parameters.get(name) {
            Some(Value::String(s) | Value::Enum(s) | Value::Expr(s)) => {
                s.rsplit('.').next().unwrap_or(s)
            }
            _ => "",
        }
    }
    fn array(&self, name: &str) -> Vec<f64> {
        self.parameters
            .get(name)
            .and_then(|v| flatten(v).ok())
            .unwrap_or_default()
    }
    pub(crate) fn restore(&mut self, memory: &StandardMemory) -> Result<(), KernelError> {
        if !memory.valid() {
            return Err("invalid standard kernel memory".into());
        }
        if self.kind != "Reals.MovingAverage" && !memory.history.is_empty() {
            return Err("unexpected history for this kernel".into());
        }
        let history: Vec<_> = memory.history.iter().copied().collect();
        let mut last = 0.0;
        for segment in history.chunks_exact(3) {
            if segment[0] < last || segment[1] < segment[0] || segment[1] > memory.clock {
                return Err("invalid moving-average history interval".into());
            }
            last = segment[1];
        }
        self.memory = memory.clone();
        Ok(())
    }
    pub(crate) fn configuration(&self) -> String {
        format!(
            "Standard:{}:{:?}:{:?}",
            self.kind, self.parameters, self.shapes
        )
    }
    pub(crate) fn stateful(&self) -> bool {
        matches!(
            self.kind,
            "Discrete.FirstOrderHold"
                | "Discrete.ZeroOrderHold"
                | "Discrete.TriggeredMax"
                | "Integers.Change"
                | "Integers.OnCounter"
                | "Integers.Stage"
                | "Logical.Change"
                | "Logical.Proof"
                | "Logical.TimerAccumulating"
                | "Logical.Toggle"
                | "Logical.VariablePulse"
                | "Reals.Derivative"
                | "Reals.IntegratorWithReset"
                | "Reals.LimitSlewRate"
                | "Reals.Ramp"
                | "Reals.MovingAverage"
                | "Utilities.SunRiseSet"
                | "Utilities.Assert"
        ) || self.kind.contains(".Sources.")
            || self.kind.ends_with("Extractor")
    }
    fn validate(&self) -> Result<(), String> {
        // Check numerical declarations before constructing executable state.
        for (name, value) in &self.parameters {
            let boolean = matches!(name.as_str(), "enable" | "ascending" | "rowMax" | "rowMin")
                || name == "pre_u_start" && self.kind == "Logical.Change";
            let enumeration = matches!(name.as_str(), "zerTim" | "smoothness" | "extrapolation");
            if boolean && !matches!(value, Value::Boolean(_))
                || enumeration
                    && !matches!(value, Value::Enum(_) | Value::Expr(_) | Value::String(_))
                || name == "message" && !matches!(value, Value::String(_))
            {
                return Err(format!("invalid parameter type {name}"));
            }
            if !boolean
                && !enumeration
                && name != "message"
                && name != "msk"
                && flatten(value).is_err()
            {
                return Err(format!("{name} must be numeric"));
            }
        }

        for (name, value) in &self.parameters {
            match value {
                Value::Real(v) if !v.is_finite() => return Err(format!("{name} must be finite")),
                Value::Array(_) => {
                    flatten(value).map_err(|e| format!("{name}: {e}"))?;
                }
                _ => {}
            }
        }
        for name in [
            "samplePeriod",
            "period",
            "delta",
            "timeScale",
            "raisingSlewRate",
            "Td",
        ] {
            if self.parameters.contains_key(name) && self.number(name, 0.0) <= 0.0 {
                return Err(format!("{name} must be positive"));
            }
        }
        for name in [
            "duration",
            "debounce",
            "feedbackDelay",
            "holdDuration",
            "minTruFalHol",
            "t",
        ] {
            if self.parameters.contains_key(name) && self.number(name, 0.0) < 0.0 {
                return Err(format!("{name} must be nonnegative"));
            }
        }
        if self.parameters.contains_key("fallingSlewRate")
            && self.number("fallingSlewRate", 0.0) >= 0.0
        {
            return Err("fallingSlewRate must be negative".into());
        }
        if self.parameters.contains_key("width")
            && !(0.0 < self.number("width", 0.0) && self.number("width", 0.0) <= 1.0)
        {
            return Err("width must be in (0,1]".into());
        }
        for name in ["nin", "nout", "nRow", "nCol"] {
            if let Some(value) = self.parameters.get(name) {
                crate::parameters::extent(value).map_err(|e| format!("{name}: {e}"))?;
            }
        }
        if self.kind == "Integers.Stage"
            && (self.number("n", 0.0) < 1.0 || self.number("n", 0.0).fract() != 0.0)
        {
            return Err("n must be a positive integer".into());
        }
        if self.kind == "Reals.Round" && self.number("n", 0.0).fract() != 0.0 {
            return Err("n must be an integer".into());
        }
        if self.kind == "Logical.VariablePulse"
            && !(0.001..=0.5).contains(&self.number("deltaU", 0.01))
        {
            return Err("deltaU must be in [0.001,0.5]".into());
        }
        if self.kind.ends_with(".MultiSum") && self.array("k").len() != self.inputs["u"].len() {
            return Err("k must have one entry per input".into());
        }
        if self.kind.ends_with("Extractor") && self.inputs["u"].is_empty() {
            return Err("nin must be positive for an extractor".into());
        }
        if self.kind.ends_with("VectorFilter") && self.array("msk").len() != self.inputs["u"].len()
        {
            return Err("msk must have one entry per input".into());
        }
        if self.kind.ends_with("VectorFilter")
            && self.array("msk").iter().filter(|v| **v != 0.0).count() != self.outputs["y"].len()
        {
            return Err("nout must match the number of true msk entries".into());
        }
        if self.kind.ends_with("ExtractSignal") {
            let extract = self.array("extract");
            if extract.len() != self.outputs["y"].len()
                || extract
                    .iter()
                    .any(|v| v.fract() != 0.0 || *v < 1.0 || *v > self.inputs["u"].len() as f64)
            {
                return Err("extract must contain nout valid one-based indices".into());
            }
        }
        if self.kind == "Reals.MatrixGain" {
            let Value::Array(rows) = &self.parameters["K"] else {
                return Err("K must be a matrix".into());
            };
            if rows.is_empty()
                || rows
                    .iter()
                    .any(|r| !matches!(r,Value::Array(v) if v.len()==self.inputs["u"].len()))
                || rows.len() != self.outputs["y"].len()
            {
                return Err("K must be a rectangular nout by nin matrix".into());
            }
        }
        if self.kind.ends_with(".TimeTable") {
            self.validate_table()?;
        }
        if self.kind == "Reals.Sources.CalendarTime" {
            let mode = self.text("zerTim");
            if !matches!(mode, "UnixTimeStamp" | "UnixTimeStampGMT" | "Custom")
                && !mode
                    .strip_prefix("NY")
                    .is_some_and(|s| s.parse::<i32>().is_ok_and(|y| (2010..=2050).contains(&y)))
            {
                return Err("invalid zerTim".into());
            }
        }
        if self.kind == "Utilities.SunRiseSet"
            && self.number("lat", 0.0).abs() > std::f64::consts::FRAC_PI_2
        {
            return Err("lat must be in [-pi/2,pi/2]".into());
        }
        Ok(())
    }
    fn validate_table(&self) -> Result<(), String> {
        let Value::Array(rows) = &self.parameters["table"] else {
            return Err("table must be a matrix".into());
        };
        let cols = self.outputs["y"].len() + 1;
        if rows.is_empty()
            || cols < 2
            || rows
                .iter()
                .any(|r| !matches!(r,Value::Array(v) if v.len()==cols))
        {
            return Err("table must contain time and at least one output column".into());
        }
        let data = self.array("table");
        if data
            .chunks(cols)
            .map(|r| r[0])
            .collect::<Vec<_>>()
            .windows(2)
            .any(|w| w[0] > w[1])
        {
            return Err("table timestamps must be nondecreasing".into());
        }
        if self.kind != "Reals.Sources.TimeTable" {
            if data[0] != 0.0
                || data[data.len() - cols] * self.number("timeScale", 1.0)
                    >= self.number("period", 0.0)
            {
                return Err("table must start at zero and end before period".into());
            }
            if data.chunks(cols).any(|r| {
                r[1..].iter().any(|v| {
                    v.fract() != 0.0
                        || self.kind == "Logical.Sources.TimeTable" && *v != 0.0 && *v != 1.0
                })
            }) {
                return Err("table entries must match the output type".into());
            }
        } else {
            if !matches!(
                self.text("smoothness"),
                "LinearSegments" | "ConstantSegments"
            ) {
                return Err("unsupported smoothness".into());
            }
            if !matches!(
                self.text("extrapolation"),
                "HoldLastPoint" | "LastTwoPoints" | "Periodic"
            ) {
                return Err("unsupported extrapolation".into());
            }
            if self.array("offset").len() != cols - 1 {
                return Err("offset must have nout entries".into());
            }
        }
        Ok(())
    }
    pub(crate) fn step(&mut self, slots: &mut [f64], dt: f64) -> Result<(), KernelError> {
        let get = |name: &str| -> f64 { slots[self.inputs[name][0]] };
        let u = if self.inputs.get("u").is_some_and(|v| v.len() == 1) {
            get("u")
        } else {
            0.0
        };
        let binary = || (get("u1"), get("u2"));
        let truth = |v: bool| if v { 1.0 } else { 0.0 };
        let t = self.memory.clock + dt;
        if !t.is_finite() {
            return Err("simulation time overflow".into());
        }
        let initial = !self.memory.initialized;
        let mut result: BTreeMap<String, Vec<f64>> = BTreeMap::new();
        let mut scalar = None;
        match self.kind {
            "Reals.Abs" | "Integers.Abs" => scalar = Some(u.abs()),
            "Reals.Acos" => scalar = Some(u.acos()),
            "Reals.Asin" => scalar = Some(u.asin()),
            "Reals.Atan" => scalar = Some(u.atan()),
            "Reals.Cos" => scalar = Some(u.cos()),
            "Reals.Sin" => scalar = Some(u.sin()),
            "Reals.Tan" => scalar = Some(u.tan()),
            "Reals.Exp" => scalar = Some(u.exp()),
            "Reals.Log" => scalar = Some(u.ln()),
            "Reals.Log10" => scalar = Some(u.log10()),
            "Reals.Sqrt" => scalar = Some(u.sqrt()),
            "Reals.Round" => {
                let factor = 10f64.powf(self.number("n", 0.0));
                scalar = Some(if u > 0.0 {
                    (u * factor + 0.5).floor() / factor
                } else {
                    (u * factor - 0.5).ceil() / factor
                });
            }
            "Reals.Atan2" => {
                let (a, b) = binary();
                scalar = Some(a.atan2(b));
            }
            "Reals.Average" => {
                let (a, b) = binary();
                scalar = Some((a + b) / 2.0);
            }
            "Reals.Modulo" => {
                let (a, b) = binary();
                scalar = Some(a - b * (a / b).floor());
            }
            "Integers.GreaterEqual" => {
                let (a, b) = binary();
                scalar = Some(truth(a >= b));
            }
            "Integers.LessEqual" => {
                let (a, b) = binary();
                scalar = Some(truth(a <= b));
            }
            "Integers.GreaterEqualThreshold" => scalar = Some(truth(u >= self.number("t", 0.0))),
            "Integers.LessEqualThreshold" => scalar = Some(truth(u <= self.number("t", 0.0))),
            "Logical.Nand" => {
                let (a, b) = binary();
                scalar = Some(truth(!(a != 0.0 && b != 0.0)));
            }
            "Logical.Nor" => {
                let (a, b) = binary();
                scalar = Some(truth(a == 0.0 && b == 0.0));
            }
            "Logical.Xor" => {
                let (a, b) = binary();
                scalar = Some(truth((a != 0.0) ^ (b != 0.0)));
            }
            "Logical.MultiAnd" => {
                scalar = Some(truth(
                    !self.inputs["u"].is_empty()
                        && self.inputs["u"].iter().all(|s| slots[*s] != 0.0),
                ))
            }
            "Logical.MultiOr" => {
                scalar = Some(truth(self.inputs["u"].iter().any(|s| slots[*s] != 0.0)))
            }
            "Reals.MultiMax" => {
                scalar = Some(
                    self.inputs["u"]
                        .iter()
                        .map(|s| slots[*s])
                        .fold(-f64::MAX, f64::max),
                )
            }
            "Reals.MultiMin" => {
                scalar = Some(
                    self.inputs["u"]
                        .iter()
                        .map(|s| slots[*s])
                        .fold(f64::MAX, f64::min),
                )
            }
            "Reals.MultiSum" | "Integers.MultiSum" => {
                scalar = Some(
                    self.inputs["u"]
                        .iter()
                        .zip(self.array("k"))
                        .map(|(s, k)| slots[*s] * k)
                        .sum(),
                )
            }
            "Reals.MatrixGain" => {
                let width = self.inputs["u"].len();
                let k = self.array("K");
                let y = if width == 0 {
                    vec![0.0; self.outputs["y"].len()]
                } else {
                    k.chunks(width)
                        .map(|row| {
                            row.iter()
                                .zip(&self.inputs["u"])
                                .map(|(k, s)| k * slots[*s])
                                .sum()
                        })
                        .collect()
                };
                result.insert("y".into(), y);
            }
            "Reals.MatrixMax" | "Reals.MatrixMin" => {
                let rows = self.number("nRow", 0.0) as usize;
                let cols = self.number("nCol", 0.0) as usize;
                let rowwise = self.flag(
                    if self.kind.ends_with("Max") {
                        "rowMax"
                    } else {
                        "rowMin"
                    },
                    true,
                );
                let max = self.kind.ends_with("Max");
                let mut y =
                    vec![if max { -f64::MAX } else { f64::MAX }; if rowwise { rows } else { cols }];
                for r in 0..rows {
                    for c in 0..cols {
                        let index = if rowwise { r } else { c };
                        let v = slots[self.inputs["u"][r * cols + c]];
                        y[index] = if max {
                            y[index].max(v)
                        } else {
                            y[index].min(v)
                        };
                    }
                }
                result.insert("y".into(), y);
            }
            "Reals.Sort" => {
                let mut pairs: Vec<_> = self.inputs["u"]
                    .iter()
                    .enumerate()
                    .map(|(i, s)| (slots[*s], i + 1))
                    .collect();
                let ascending = self.flag("ascending", true);
                pairs.sort_by(|a, b| {
                    if ascending {
                        a.0.total_cmp(&b.0)
                    } else {
                        b.0.total_cmp(&a.0)
                    }
                });
                result.insert("y".into(), pairs.iter().map(|p| p.0).collect());
                result.insert("yIdx".into(), pairs.iter().map(|p| p.1 as f64).collect());
            }
            k if k.starts_with("Routing.") => {
                let inputs = &self.inputs["u"];
                let outputs = &self.outputs["y"];
                let y = if k.ends_with("ExtractSignal") {
                    self.array("extract")
                        .iter()
                        .map(|i| slots[inputs[*i as usize - 1]])
                        .collect()
                } else if k.ends_with("Extractor") {
                    let i = get("index");
                    let invalid = i < 1.0 || i > inputs.len() as f64;
                    if invalid && (initial || self.memory.values[15] == 0.0) {
                        self.warnings.push(
                            "extract index is out of range; clamping to the input vector".into(),
                        );
                    }
                    self.memory.values[15] = truth(invalid);
                    vec![slots[inputs[i.clamp(1.0, inputs.len() as f64) as usize - 1]]]
                } else if k.ends_with("ScalarReplicator") {
                    vec![u; outputs.len()]
                } else if k.ends_with("VectorFilter") {
                    inputs
                        .iter()
                        .zip(self.array("msk"))
                        .filter(|(_, v)| *v != 0.0)
                        .map(|(s, _)| slots[*s])
                        .collect()
                } else {
                    (0..outputs.len())
                        .map(|i| slots[inputs[i % inputs.len()]])
                        .collect()
                };
                result.insert("y".into(), y);
            }
            "Psychrometrics.DewPoint_TDryBulPhi"
            | "Psychrometrics.SpecificEnthalpy_TDryBulPhi"
            | "Psychrometrics.WetBulb_TDryBulPhi" => {
                let temp = get("TDryBul");
                let phi = get("phi");
                if phi < 0.0 || temp <= 0.0 {
                    return Err("psychrometric inputs require positive Kelvin temperature and nonnegative phi".into());
                }
                let c = temp - 273.15;
                let vapor = phi * time::saturation_pressure(temp);
                let (name, value) = match self.kind {
                    "Psychrometrics.DewPoint_TDryBulPhi" => {
                        let a = (vapor / 1000.0).ln();
                        (
                            "TDewPoi",
                            273.15
                                + 6.54
                                + 14.526 * a
                                + 0.7389 * a * a
                                + 0.09486 * a * a * a
                                + 0.4569 * (vapor / 1000.0).powf(0.1984),
                        )
                    }
                    "Psychrometrics.SpecificEnthalpy_TDryBulPhi" => {
                        let p = self.number("pAtm", 101325.0);
                        if p <= vapor {
                            return Err("pAtm must exceed vapor pressure".into());
                        }
                        (
                            "h",
                            1006.0 * c
                                + 0.6219647130774989 * vapor / (p - vapor)
                                    * (2501014.5 + 1860.0 * c),
                        )
                    }
                    _ => {
                        let rh = 100.0 * phi;
                        (
                            "TWetBul",
                            273.15
                                + c * (0.151977 * (rh + 8.313659).sqrt()).atan()
                                + (c + rh).atan()
                                - (rh - 1.676331).atan()
                                + 0.00391838 * rh.powf(1.5) * (0.023101 * rh).atan()
                                - 4.686035,
                        )
                    }
                };
                result.insert(name.into(), vec![value]);
            }
            "Logical.Change" | "Integers.Change" => {
                scalar = Some(truth(u != self.memory.values[0]));
                if self.kind == "Integers.Change" {
                    result.insert("up".into(), vec![truth(u > self.memory.values[0])]);
                    result.insert("down".into(), vec![truth(u < self.memory.values[0])]);
                }
                self.memory.values[0] = u;
            }
            "Integers.OnCounter" => {
                let trigger = get("trigger") != 0.0;
                let reset = get("reset") != 0.0;
                if trigger && self.memory.values[1] == 0.0 || reset && self.memory.values[2] == 0.0
                {
                    self.memory.values[0] = if reset {
                        self.number("y_start", 0.0)
                    } else {
                        self.memory.values[0] + 1.0
                    };
                }
                self.memory.values[1] = truth(trigger);
                self.memory.values[2] = truth(reset);
                scalar = Some(self.memory.values[0]);
            }
            "Logical.Toggle" => {
                if get("clr") != 0.0 {
                    self.memory.values[0] = 0.0;
                } else if u != 0.0 && self.memory.values[1] == 0.0 {
                    self.memory.values[0] = 1.0 - self.memory.values[0];
                }
                self.memory.values[1] = u;
                scalar = Some(self.memory.values[0]);
            }
            "Logical.TimerAccumulating" => {
                let active = u != 0.0;
                let reset = get("reset") != 0.0;
                if reset && self.memory.values[2] == 0.0 {
                    self.memory.values[0] = 0.0;
                    self.memory.values[3] = truth(self.number("t", 0.0) <= 0.0);
                } else if self.memory.values[1] != 0.0 {
                    self.memory.values[0] += dt;
                }
                if active && self.memory.values[0] >= self.number("t", 0.0) {
                    self.memory.values[3] = 1.0;
                }
                self.memory.values[1] = u;
                self.memory.values[2] = truth(reset);
                scalar = Some(self.memory.values[0]);
                result.insert("passed".into(), vec![self.memory.values[3]]);
            }
            "Discrete.TriggeredMax" => {
                let trigger = get("trigger") != 0.0;
                if initial {
                    self.memory.values[0] = u;
                }
                if trigger && self.memory.values[1] == 0.0 {
                    self.memory.values[0] = self.memory.values[0].max(u.abs());
                }
                self.memory.values[1] = truth(trigger);
                scalar = Some(self.memory.values[0]);
            }
            "Reals.IntegratorWithReset" => {
                let trigger = get("trigger") != 0.0;
                if trigger && self.memory.values[1] == 0.0 {
                    self.memory.values[0] = get("y_reset_in");
                } else {
                    self.memory.values[0] += self.number("k", 1.0) * u * dt;
                }
                self.memory.values[1] = truth(trigger);
                scalar = Some(self.memory.values[0]);
            }
            "Reals.Derivative" => {
                let gain = get("k");
                let tau = get("T").max(1e-13);
                if initial {
                    self.memory.values[0] = if gain.abs() < 1e-15 {
                        u
                    } else {
                        u - tau * self.number("y_start", 0.0) / gain
                    };
                }
                self.memory.values[0] = u + (self.memory.values[0] - u) * (-dt / tau).exp();
                scalar = Some(gain / tau * (u - self.memory.values[0]));
            }
            "Reals.LimitSlewRate" | "Reals.Ramp" => {
                let active = if self.kind == "Reals.Ramp" {
                    get("active") != 0.0
                } else {
                    self.flag("enable", true)
                };
                if initial
                    || !active
                    || self.kind == "Reals.Ramp" && active && self.memory.values[1] == 0.0
                {
                    self.memory.values[0] = u;
                }
                if active {
                    self.memory.values[0] = time::slew(
                        self.memory.values[0],
                        u,
                        dt,
                        self.number("raisingSlewRate", 1.0),
                        self.number("fallingSlewRate", -1.0),
                        self.number("Td", 0.001),
                    );
                }
                self.memory.values[1] = truth(active);
                scalar = Some(if active { self.memory.values[0] } else { u });
            }
            "Reals.MovingAverage" => {
                if dt > 0.0 {
                    self.memory.history.extend([self.memory.clock, t, u]);
                }
                let window = self.number("delta", 1.0);
                let start = (t - window).max(0.0);
                while self.memory.history.len() >= 3 && self.memory.history[1] <= start {
                    for _ in 0..3 {
                        self.memory.history.pop_front();
                    }
                }
                let area = self.memory.history.as_slices();
                let history: Vec<_> = area.0.iter().chain(area.1).copied().collect();
                let integral: f64 = history
                    .chunks_exact(3)
                    .map(|s| (s[1] - s[0].max(start)).max(0.0) * s[2])
                    .sum();
                scalar = Some(integral / if t >= window { window } else { t + 0.001 });
            }
            "Discrete.ZeroOrderHold" | "Discrete.FirstOrderHold" => {
                let period = self.number("samplePeriod", 1.0);
                if initial {
                    self.memory.values[0] = u;
                    self.memory.values[1] = u;
                    self.memory.values[2] = 0.0;
                }
                let sample = (t / period + 1e-10).floor() * period;
                if sample > self.memory.values[2] + 1e-9 {
                    let old = if sample - self.memory.values[2] >= 2.0 * period - 1e-9 {
                        u
                    } else {
                        self.memory.values[0]
                    };
                    self.memory.values[1] = old;
                    self.memory.values[0] = u;
                    self.memory.values[3] = (u - old) / period;
                    self.memory.values[2] = sample;
                }
                scalar = Some(if self.kind == "Discrete.ZeroOrderHold" {
                    self.memory.values[0]
                } else {
                    self.memory.values[1] + self.memory.values[3] * (t - self.memory.values[2])
                });
            }
            "Logical.Proof" => {
                let set = get("u_s");
                let measured = get("u_m");
                let debounce = self.number("debounce", 0.0);
                let delay = self.number("feedbackDelay", 0.0) + debounce;
                // The four TrueDelay blocks use delayOnInit=false: initial
                // inputs are valid immediately, subsequent changes are delayed.
                if initial {
                    self.memory.values[2] = t - delay;
                    self.memory.values[3] = t - debounce;
                    self.memory.values[7] = 1.0;
                } else {
                    if set != self.memory.values[0] {
                        self.memory.values[2] = t;
                    }
                    if measured != self.memory.values[1] {
                        self.memory.values[3] = t;
                    }
                }
                let stable = t - self.memory.values[3] >= debounce;
                if !stable && self.memory.values[7] != 0.0 {
                    self.memory.values[6] = t;
                }
                let invalid = !stable && t - self.memory.values[6] >= delay;
                let check = stable || t - self.memory.values[2] >= delay;
                if stable && set == measured {
                    self.memory.values[4] = 0.0;
                    self.memory.values[5] = 0.0;
                } else {
                    let valid_true = stable && measured != 0.0;
                    let valid_false = stable && measured == 0.0;
                    if invalid || (check && set != 0.0 && !valid_true) {
                        self.memory.values[4] = 1.0;
                    }
                    if invalid || (check && set == 0.0 && !valid_false) {
                        self.memory.values[5] = 1.0;
                    }
                }
                self.memory.values[7] = f64::from(stable);
                self.memory.values[0] = set;
                self.memory.values[1] = measured;
                result.insert("yLocFal".into(), vec![self.memory.values[4]]);
                result.insert("yLocTru".into(), vec![self.memory.values[5]]);
            }
            "Integers.Stage" => {
                let n = self.number("n", 1.0);
                let h = self.number("h", 0.02 / n);
                let hold = self.number("holdDuration", 0.0);
                if initial {
                    self.memory.values[3] = hold;
                    self.memory.values[5] = 1.0;
                }
                let upper = if self.memory.values[4] != 0.0 {
                    u >= self.memory.values[1] - h
                } else {
                    u > self.memory.values[1] + h
                };
                let lower = if self.memory.values[5] != 0.0 {
                    u >= self.memory.values[2] - h
                } else {
                    u > self.memory.values[2] + h
                };
                if t >= self.memory.values[3] && (upper || !lower) {
                    let stage = if u >= (n - 1.0) / n {
                        n
                    } else if u >= 0.0 {
                        (u * n).floor() + 1.0
                    } else {
                        0.0
                    };
                    self.memory.values[0] = stage;
                    self.memory.values[1] = if stage >= n { (n - 1.0) / n } else { stage / n };
                    if stage > 0.0 {
                        self.memory.values[2] = (stage - 1.0) / n;
                    }
                    self.memory.values[3] = t + hold;
                }
                self.memory.values[4] = truth(upper);
                self.memory.values[5] = truth(lower);
                scalar = Some(self.memory.values[0]);
            }
            "Logical.VariablePulse" => scalar = Some(self.variable_pulse(u, t, initial)),
            "Utilities.Assert" => {
                if u == 0.0 && (initial || self.memory.values[0] != 0.0) {
                    if let Some(Value::String(message)) = self.parameters.get("message") {
                        self.warnings.push(message.clone());
                    }
                }
                self.memory.values[0] = u;
            }
            k if k.contains(".Sources.") || k == "Utilities.SunRiseSet" => {
                result = self.time_outputs(t, initial)?;
            }
            _ => {
                return Err(format!("unimplemented standard kernel {}", self.kind)
                    .as_str()
                    .into())
            }
        }
        if let Some(value) = scalar {
            result.insert("y".into(), vec![value]);
        }
        for (name, values) in &result {
            if values.len() != self.outputs[name].len() {
                return Err(format!("invalid output shape {name}").as_str().into());
            }
            if values.iter().any(|v| !v.is_finite()) {
                return Err(format!(
                    "{} produced a nonfinite output (input outside its mathematical domain)",
                    self.kind
                )
                .as_str()
                .into());
            }
        }
        for (name, values) in result {
            for (slot, value) in self.outputs[&name].iter().zip(values) {
                slots[*slot] = value;
            }
        }
        if self.stateful() {
            self.memory.clock = t;
            self.memory.initialized = true;
        }
        Ok(())
    }
}

pub(crate) fn event_periods(config: &ConfiguredInstance<'_>) -> Vec<f64> {
    let number = |name: &str| {
        config
            .resolved_parameter(name)
            .and_then(|v| crate::parameters::number(&v))
            .unwrap_or(f64::NAN)
    };
    match local(config.class).unwrap_or("") {
        "Discrete.FirstOrderHold" | "Discrete.ZeroOrderHold" => vec![number("samplePeriod")],
        "Reals.Sources.Pulse" | "Integers.Sources.Pulse" | "Logical.Sources.Pulse" => vec![
            number("period"),
            number("width") * number("period"),
            number("shift").abs(),
        ],
        "Logical.VariablePulse" => vec![number("period"), number("minTruFalHol")],
        "Reals.Sources.Ramp" => vec![number("duration"), number("startTime").abs()],
        "Reals.MovingAverage" => vec![number("delta")],
        "Logical.Proof" => vec![number("debounce"), number("feedbackDelay")],
        "Integers.Stage" => vec![number("holdDuration")],
        "Logical.TimerAccumulating" => vec![number("t")],
        "Reals.Sources.TimeTable" | "Integers.Sources.TimeTable" | "Logical.Sources.TimeTable" => {
            let table = config.resolved_parameter("table").ok();
            let Some(Value::Array(rows)) = table else {
                return vec![f64::NAN];
            };
            let scale = number("timeScale");
            let mut periods = Vec::new();
            if config.class.parameters.iter().any(|p| p.name == "period") {
                periods.push(number("period"));
            }
            for row in rows {
                if let Value::Array(values) = row {
                    periods.push(
                        values
                            .first()
                            .and_then(|v| crate::parameters::number(v).ok())
                            .unwrap_or(f64::NAN)
                            .abs()
                            * scale,
                    );
                }
            }
            periods
        }
        _ => vec![],
    }
}

fn parameter_names(kind: &str) -> &'static [&'static str] {
    match kind {
        "Discrete.FirstOrderHold" => &["samplePeriod"],
        "Discrete.ZeroOrderHold" => &["samplePeriod"],
        "Integers.Change" => &["pre_u_start"],
        "Integers.GreaterEqualThreshold" => &["t"],
        "Integers.LessEqualThreshold" => &["t"],
        "Integers.MultiSum" => &["k", "nin"],
        "Integers.OnCounter" => &["y_start"],
        "Integers.Sources.Pulse" => &["amplitude", "offset", "period", "shift", "width"],
        "Integers.Sources.TimeTable" => &["period", "table", "timeScale"],
        "Integers.Stage" => &["h", "holdDuration", "n", "pre_y_start"],
        "Logical.Change" => &["pre_u_start"],
        "Logical.MultiAnd" => &["nin"],
        "Logical.MultiOr" => &["nin"],
        "Logical.Proof" => &["debounce", "feedbackDelay"],
        "Logical.Sources.Pulse" => &["period", "shift", "width"],
        "Logical.Sources.TimeTable" => &["period", "table", "timeScale"],
        "Logical.TimerAccumulating" => &["t"],
        "Logical.VariablePulse" => &["deltaU", "minTruFalHol", "period"],
        "Psychrometrics.SpecificEnthalpy_TDryBulPhi" => &["pAtm"],
        "Reals.Derivative" => &["y_start"],
        "Reals.IntegratorWithReset" => &["k", "y_start"],
        "Reals.LimitSlewRate" => &["enable", "fallingSlewRate", "raisingSlewRate", "Td"],
        "Reals.MatrixGain" => &["K"],
        "Reals.MatrixMax" => &["nCol", "nRow", "rowMax"],
        "Reals.MatrixMin" => &["nCol", "nRow", "rowMin"],
        "Reals.MovingAverage" => &["delta"],
        "Reals.MultiMax" => &["nin"],
        "Reals.MultiMin" => &["nin"],
        "Reals.MultiSum" => &["k", "nin"],
        "Reals.Ramp" => &["fallingSlewRate", "raisingSlewRate", "Td"],
        "Reals.Round" => &["n"],
        "Reals.Sort" => &["ascending", "nin"],
        "Reals.Sources.CalendarTime" => &["offset", "yearRef", "zerTim"],
        "Reals.Sources.Pulse" => &["amplitude", "offset", "period", "shift", "width"],
        "Reals.Sources.Ramp" => &["duration", "height", "offset", "startTime"],
        "Reals.Sources.Sin" => &["amplitude", "freqHz", "offset", "phase", "startTime"],
        "Reals.Sources.TimeTable" => &[
            "extrapolation",
            "offset",
            "smoothness",
            "table",
            "timeScale",
        ],
        "Routing.BooleanExtractSignal" => &["extract", "nin", "nout"],
        "Routing.BooleanExtractor" => &["nin"],
        "Routing.BooleanScalarReplicator" => &["nout"],
        "Routing.BooleanVectorFilter" => &["msk", "nin", "nout"],
        "Routing.BooleanVectorReplicator" => &["nin", "nout"],
        "Routing.IntegerExtractSignal" => &["extract", "nin", "nout"],
        "Routing.IntegerExtractor" => &["nin"],
        "Routing.IntegerScalarReplicator" => &["nout"],
        "Routing.IntegerVectorFilter" => &["msk", "nin", "nout"],
        "Routing.IntegerVectorReplicator" => &["nin", "nout"],
        "Routing.RealExtractSignal" => &["extract", "nin", "nout"],
        "Routing.RealExtractor" => &["nin"],
        "Routing.RealScalarReplicator" => &["nout"],
        "Routing.RealVectorFilter" => &["msk", "nin", "nout"],
        "Routing.RealVectorReplicator" => &["nin", "nout"],
        "Utilities.Assert" => &["message"],
        "Utilities.SunRiseSet" => &["lat", "lon", "timZon"],
        _ => &[],
    }
}
