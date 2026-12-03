use crate::instruction::Instruction;
use crate::{Data, Error, PortHandle, Program};
use cdl_blocks::{BlockImpl, ConfiguredInstance, Registry, SlotAlloc, Step};
use cdl_model::{
    BlockClass, DataType, Diagnostic, DiagnosticCode, Direction, Document, Endpoint, Instance,
};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

fn key(path: &str, end: &Endpoint) -> String {
    match &end.instance {
        Some(child) => format!("{path}.{child}.{}", end.connector),
        None => format!("{path}.{}", end.connector),
    }
}
fn root(parents: &mut [usize], index: usize) -> usize {
    if parents[index] != index {
        parents[index] = root(parents, parents[index]);
    }
    parents[index]
}
impl Program {
    /// Validate and compile a document using the authoritative registry.
    /// Unsupported classes fail here; there is no fallback execution engine.
    pub fn compile(document: &Document, registry: &Registry) -> Result<Self, Error> {
        let errors = cdl_model::validate(document);
        if !errors.is_empty() {
            return Err(Error::Diagnostics(errors));
        }
        let flat = document.instances().map_err(Error::Diagnostics)?;
        let mut ports: HashMap<String, (usize, DataType)> = HashMap::new();
        let mut group_types = HashMap::new();
        let mut directions = HashMap::new();
        let mut groups: HashMap<String, (Vec<String>, Vec<usize>)> = HashMap::new();
        for item in &flat {
            let item_path = item.path.to_string();
            let config = ConfiguredInstance::new(item.instance, item.class, &item_path);
            for declaration in item.class.inputs.iter().chain(&item.class.outputs) {
                let port = config.connector(&declaration.name).unwrap();
                if !matches!(
                    port.data_type,
                    DataType::Real | DataType::Integer | DataType::Boolean
                ) {
                    return Err(Error::Diagnostics(vec![Diagnostic::new(
                        item.path.to_string(),
                        DiagnosticCode::TypeMismatch,
                        "executor requires Real, Integer or Boolean connectors",
                    )]));
                }
                let shape = config.connector_shape(port).map_err(|e| {
                    Error::Diagnostics(vec![Diagnostic::new(
                        item.path.to_string(),
                        DiagnosticCode::InvalidValue,
                        e,
                    )])
                })?;
                if shape
                    .iter()
                    .try_fold(1usize, |a, b| a.checked_mul(*b))
                    .is_none_or(|n| n > 1_000_000)
                {
                    return Err(Error::Diagnostics(vec![Diagnostic::new(
                        item.path.to_string(),
                        DiagnosticCode::InvalidValue,
                        "connector has too many elements",
                    )]));
                }
                let base = format!("{}.{}", item.path, port.name);
                let elements = cdl_blocks::element_names(&base, &shape);
                for name in &elements {
                    let index = ports.len();
                    ports.insert(name.clone(), (index, port.data_type.clone()));
                }
                directions.insert(base.clone(), port.direction);
                group_types.insert(base.clone(), port.data_type.clone());
                groups.insert(base, (elements, shape));
            }
        }
        let mut driven = HashSet::new();
        let mut parents: Vec<_> = (0..ports.len()).collect();
        for item in &flat {
            if let Some(body) = &item.class.body {
                let path = item.path.to_string();
                for wire in &body.connections {
                    let a_key = key(&path, &wire.a);
                    let b_key = key(&path, &wire.b);
                    let elements = |key: &str| -> Result<Vec<String>, Error> {
                        if let Some((names, _)) = groups.get(key) {
                            Ok(names.clone())
                        } else if ports.contains_key(key) {
                            Ok(vec![key.into()])
                        } else {
                            Err(Error::UnknownPort(key.into()))
                        }
                    };
                    let (a, b) = (elements(&a_key)?, elements(&b_key)?);
                    let shape = |key: &str| {
                        groups
                            .get(key)
                            .map_or(&[][..], |(_, shape)| shape.as_slice())
                    };
                    if shape(&a_key) != shape(&b_key) {
                        return Err(Error::Diagnostics(vec![Diagnostic::new(
                            &path,
                            DiagnosticCode::TypeMismatch,
                            format!("array sizes differ: {a_key} -- {b_key}"),
                        )]));
                    }
                    let a_base = a_key.split('[').next().unwrap();
                    let a_is_source = if wire.a.instance.is_some() {
                        directions[a_base] == Direction::Output
                    } else {
                        directions[a_base] == Direction::Input
                    };
                    for target in if a_is_source { &b } else { &a } {
                        if !driven.insert(target.clone()) {
                            return Err(Error::Diagnostics(vec![Diagnostic::new(
                                &path,
                                DiagnosticCode::MultipleDrivers,
                                format!("multiple drivers for {target}"),
                            )]));
                        }
                    }
                    for (a, b) in a.iter().zip(&b) {
                        let a = root(&mut parents, ports[a].0);
                        let b = root(&mut parents, ports[b].0);
                        parents[b] = a;
                    }
                }
            }
        }
        for item in &flat {
            for port in item.class.inputs.iter().chain(&item.class.outputs) {
                let requires_driver = port.required
                    && (port.direction == Direction::Input
                        && item.path.to_string() != document.root.name
                        || port.direction == Direction::Output && item.class.body.is_some());
                if requires_driver {
                    for name in &groups[&format!("{}.{}", item.path, port.name)].0 {
                        if !driven.contains(name) {
                            return Err(Error::Diagnostics(vec![Diagnostic::new(
                                item.path.to_string(),
                                DiagnosticCode::UndrivenInput,
                                format!("missing input or output driver {name}"),
                            )]));
                        }
                    }
                }
            }
        }
        let mut slots = HashMap::new();
        for (index, _) in ports.values_mut() {
            let representative = root(&mut parents, *index);
            let next = slots.len();
            *index = *slots.entry(representative).or_insert(next);
        }
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let handle = |path: &str| {
            let (elements, shape) = groups
                .get(path)
                .cloned()
                .unwrap_or_else(|| (vec![path.into()], vec![]));
            let element_slots: Vec<_> = elements.iter().map(|p| ports[p].0).collect();
            let data_type = elements
                .first()
                .map(|p| ports[p].1.clone())
                .unwrap_or_else(|| group_types[path].clone());
            PortHandle {
                program: id,
                slot: element_slots.first().copied().unwrap_or(0),
                slots: element_slots,
                shape,
                data_type,
                input: None,
                input_indices: vec![],
                writable: false,
            }
        };
        let mut data = Data {
            id,
            #[cfg(feature = "serde")]
            constant_slots: Vec::new(),
            #[cfg(feature = "serde")]
            fingerprint: crate::snapshot::fingerprint(document)?,
            #[cfg(feature = "serde")]
            signal_paths: ports
                .iter()
                .map(|(path, (slot, _))| (path.clone(), *slot))
                .collect(),
            slots: vec![0.0; slots.len()],
            kernels: vec![],
            paths: vec![],
            stateful: vec![],
            breakers: vec![],
            previous: vec![],
            periods: vec![],
            inputs: HashMap::new(),
            outputs: HashMap::new(),
            traces: HashMap::new(),
        };
        let mut next_input = 0;
        for port in &flat[0].class.inputs {
            let base = format!("{}.{}", document.root.name, port.name);
            let (elements, shape) = &groups[&base];
            let mut h = handle(&base);
            for element in elements {
                let mut scalar = handle(element);
                scalar.writable = true;
                scalar.input = Some(next_input);
                scalar.input_indices = vec![next_input];
                h.input_indices.push(next_input);
                next_input += 1;
                if !shape.is_empty() {
                    data.inputs.insert(
                        element
                            .strip_prefix(&format!("{}.", document.root.name))
                            .unwrap()
                            .into(),
                        scalar,
                    );
                }
            }
            h.writable = true;
            h.input = h.input_indices.first().copied();
            data.inputs.insert(port.name.clone(), h);
        }
        for port in &flat[0].class.outputs {
            data.outputs.insert(
                port.name.clone(),
                handle(&format!("{}.{}", document.root.name, port.name)),
            );
        }
        for port in &flat[0].class.outputs {
            for element in &groups[&format!("{}.{}", document.root.name, port.name)].0 {
                data.outputs.insert(
                    element
                        .strip_prefix(&format!("{}.", document.root.name))
                        .unwrap()
                        .into(),
                    handle(element),
                );
            }
        }
        for path in groups.keys() {
            data.traces.insert(path.clone(), handle(path));
        }
        for path in ports.keys() {
            data.traces.insert(path.clone(), handle(path));
        }
        for item in &flat {
            if let Some(body) = &item.class.body {
                let path = item.path.to_string();
                for port in &item.class.inputs {
                    data.traces.insert(
                        format!("{path}|{}", port.name),
                        handle(&format!("{path}.{}", port.name)),
                    );
                }
                for port in &item.class.outputs {
                    data.traces.insert(
                        format!("{path}|output.{}", port.name),
                        handle(&format!("{path}.{}", port.name)),
                    );
                }
                for child in &body.instances {
                    for port in &document.library.classes[&child.class].outputs {
                        data.traces.insert(
                            format!("{path}|{}.{}", child.name, port.name),
                            handle(&format!("{path}.{}.{}", child.name, port.name)),
                        );
                    }
                }
                for (index, wire) in body.connections.iter().enumerate() {
                    data.traces
                        .insert(format!("{path}|edge.{index}"), handle(&key(&path, &wire.a)));
                }
            }
        }
        // Expand composites in the model's stable topological order. Cycle
        // breakers have allocated slots before any leaf is built.
        let mut pending: Vec<(&Instance, &BlockClass, String)> =
            vec![(&document.root, flat[0].class, document.root.name.clone())];
        while let Some((instance, class, path)) = pending.pop() {
            if let Some(body) = &class.body {
                for index in cdl_model::evaluation_order(class, &document.library)
                    .map_err(|e| Error::Diagnostics(vec![e]))?
                    .into_iter()
                    .rev()
                {
                    let child = &body.instances[index];
                    pending.push((
                        child,
                        &document.library.classes[&child.class],
                        format!("{path}.{}", child.name),
                    ));
                }
                continue;
            }
            let mut io = SlotAlloc::default();
            for port in class.inputs.iter().chain(&class.outputs) {
                let (elements, shape) = &groups[&format!("{path}.{}", port.name)];
                let slots: Vec<_> = elements.iter().map(|name| ports[name].0).collect();
                match (port.direction, shape.is_empty()) {
                    (Direction::Input, true) => io.bind_input(&port.name, slots[0]),
                    (Direction::Output, true) => io.bind_output(&port.name, slots[0]),
                    (Direction::Input, false) => io.bind_input_array(&port.name, slots),
                    (Direction::Output, false) => io.bind_output_array(&port.name, slots),
                }
            }
            let config = ConfiguredInstance::new(instance, class, &path);
            if let Some(definition) = registry.get(&class.id) {
                data.periods.extend(definition.event_periods(&config));
            }
            let equations = instance
                .meta
                .annotations
                .get("ace:equations")
                .or_else(|| class.meta.annotations.get("ace:equations"));
            let equations = match equations {
                Some(cdl_model::Annotation::Array(e)) if !e.is_empty() => Some(e.as_slice()),
                _ => None,
            };
            #[cfg(not(feature = "equations"))]
            if equations.is_some() {
                return Err(Error::Diagnostics(vec![Diagnostic::new(
                    &path,
                    DiagnosticCode::InvalidClass,
                    "equation blocks require the equations Cargo feature",
                )]));
            }
            #[cfg(feature = "equations")]
            let equation_kernel = if let Some(equations) = equations {
                // Known builtins retain the original executors' precedence over
                // their documentary equations; free-form extensions evaluate.
                if registry.get(&class.id).is_none() {
                    Some(Instruction::Equations(
                        crate::equations::Equations::build(&config, &io, equations)
                            .map_err(|e| Error::Diagnostics(vec![e]))?,
                    ))
                } else {
                    None
                }
            } else {
                None
            };
            #[cfg(not(feature = "equations"))]
            let equation_kernel: Option<Instruction> = None;
            let kernel = match equation_kernel {
                Some(kernel) => kernel,
                None => Instruction::Builtin(
                    registry
                        .build(&config, &io)
                        .map_err(|e| Error::Diagnostics(vec![e]))?,
                ),
            };
            kernel.initialize(&mut data.slots);
            if kernel.is_constant() {
                #[cfg(feature = "serde")]
                for port in &class.outputs {
                    data.constant_slots
                        .push(ports[&format!("{path}.{}", port.name)].0);
                }
                continue;
            }
            let index = data.kernels.len();
            if kernel.is_stateful() {
                data.stateful.push(index);
            }
            if registry
                .get(&class.id)
                .is_some_and(|d| d.breaks_algebraic_loop())
            {
                data.breakers.push(index);
            }
            if kernel.event_state().is_some() {
                data.previous.push(index);
            }
            data.kernels.push(kernel);
            data.paths.push(path);
        }
        Ok(Self {
            data: Arc::new(data),
        })
    }
}
