use cdl_model::{Diagnostic, DiagnosticCode};
use std::collections::BTreeMap;
/// Numeric slot index allocated once during compilation.
pub type Slot = usize;
/// Inputs/outputs of one instance, bound to a host program's shared slots.
#[derive(Clone, Debug, Default)]
pub struct SlotAlloc {
    inputs: BTreeMap<String, Slot>,
    outputs: BTreeMap<String, Slot>,
    input_arrays: BTreeMap<String, Vec<Slot>>,
    output_arrays: BTreeMap<String, Vec<Slot>>,
}
impl SlotAlloc {
    /// Bind an input connector.
    pub fn bind_input(&mut self, name: impl Into<String>, slot: Slot) {
        self.inputs.insert(name.into(), slot);
    }
    /// Bind an output connector.
    pub fn bind_output(&mut self, name: impl Into<String>, slot: Slot) {
        self.outputs.insert(name.into(), slot);
    }
    /// Resolve an input; missing bindings are compile diagnostics.
    pub fn input(&self, name: &str, path: &str) -> Result<Slot, Diagnostic> {
        self.inputs.get(name).copied().ok_or_else(|| {
            Diagnostic::new(
                path,
                DiagnosticCode::MissingEndpoint,
                format!("missing input {name}"),
            )
        })
    }
    /// Resolve an output; missing bindings are compile diagnostics.
    pub fn output(&self, name: &str, path: &str) -> Result<Slot, Diagnostic> {
        self.outputs.get(name).copied().ok_or_else(|| {
            Diagnostic::new(
                path,
                DiagnosticCode::MissingEndpoint,
                format!("missing output {name}"),
            )
        })
    }
}

/// Scalar element names in row-major order, using CDL's one-based subscripts.
pub fn element_names(name: &str, shape: &[usize]) -> Vec<String> {
    if shape.is_empty() {
        return vec![name.into()];
    }
    let count: usize = shape.iter().product();
    (0..count)
        .map(|mut index| {
            let mut subscripts = vec![0; shape.len()];
            for (dimension, size) in shape.iter().enumerate().rev() {
                subscripts[dimension] = index % size + 1;
                index /= size;
            }
            format!(
                "{name}[{}]",
                subscripts
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            )
        })
        .collect()
}
impl SlotAlloc {
    /// Bind all elements of an input array in row-major order.
    pub fn bind_input_array(&mut self, name: impl Into<String>, slots: Vec<Slot>) {
        self.input_arrays.insert(name.into(), slots);
    }
    /// Bind all elements of an output array in row-major order.
    pub fn bind_output_array(&mut self, name: impl Into<String>, slots: Vec<Slot>) {
        self.output_arrays.insert(name.into(), slots);
    }
    /// Resolve a scalar or all elements of an input array.
    pub fn input_slots(&self, name: &str, path: &str) -> Result<Vec<Slot>, Diagnostic> {
        self.input_arrays
            .get(name)
            .cloned()
            .map(Ok)
            .unwrap_or_else(|| self.input(name, path).map(|s| vec![s]))
    }
    /// Resolve a scalar or all elements of an output array.
    pub fn output_slots(&self, name: &str, path: &str) -> Result<Vec<Slot>, Diagnostic> {
        self.output_arrays
            .get(name)
            .cloned()
            .map(Ok)
            .unwrap_or_else(|| self.output(name, path).map(|s| vec![s]))
    }
}
impl SlotAlloc {
    /// Allocate consecutive scalar slots for every instantiated connector.
    pub fn for_instance(
        config: &crate::ConfiguredInstance<'_>,
    ) -> Result<(Self, usize), Diagnostic> {
        let mut io = Self::default();
        let mut next = 0usize;
        for declaration in config.class.inputs.iter().chain(&config.class.outputs) {
            let port = config.connector(&declaration.name).unwrap();
            let shape = config
                .connector_shape(port)
                .map_err(|e| Diagnostic::new(config.path, DiagnosticCode::InvalidValue, e))?;
            let count = shape
                .iter()
                .try_fold(1usize, |n, v| n.checked_mul(*v))
                .filter(|n| *n <= 1_000_000)
                .ok_or_else(|| {
                    Diagnostic::new(
                        config.path,
                        DiagnosticCode::InvalidValue,
                        "connector has too many elements",
                    )
                })?;
            let slots = (next..next + count).collect();
            match (port.direction, shape.is_empty()) {
                (cdl_model::Direction::Input, true) => io.bind_input(&port.name, next),
                (cdl_model::Direction::Output, true) => io.bind_output(&port.name, next),
                (cdl_model::Direction::Input, false) => io.bind_input_array(&port.name, slots),
                (cdl_model::Direction::Output, false) => io.bind_output_array(&port.name, slots),
            }
            next += count;
        }
        Ok((io, next))
    }
}
