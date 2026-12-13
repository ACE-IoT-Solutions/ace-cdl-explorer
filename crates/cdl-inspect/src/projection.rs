use cdl_blocks::{ConfiguredInstance, Registry, SlotAlloc};
use cdl_model::{Assignment, Diagnostic, Document, Instance, Meta};
pub fn import_project(json: &str) -> Result<String, Vec<Diagnostic>> {
    let mut document = cxf::from_json(json, &cxf::core_library())?;
    apply_defaults(&mut document);
    cdl_compat::to_json(&document)
}
pub(crate) fn apply_defaults(document: &mut Document) {
    // The simplified editor format has bindings rather than inherited defaults.
    // Reify supported defaults through the actual kernel builder, so aliases such
    // as falseHoldDuration=trueHoldDuration do not become unsupported string
    // bindings. Canonical CXF I/O still retains the declaration expressions.
    // Unsupported classes/configurations remain inspectable, with expressions intact.
    let registry = Registry::new(document.library.clone());
    effective_defaults(&mut document.root, &registry);
    for class in document.library.classes.values_mut() {
        if let Some(body) = &mut class.body {
            for instance in &mut body.instances {
                effective_defaults(instance, &registry);
            }
        }
    }
}
fn effective_defaults(instance: &mut Instance, registry: &Registry) {
    let Some(class) = registry.library().classes.get(&instance.class) else {
        return;
    };
    let config = ConfiguredInstance::new(instance, class, &instance.name);
    let Ok((io, _)) = SlotAlloc::for_instance(&config) else {
        return;
    };
    if registry.build(&config, &io).is_err() {
        return;
    }
    let values = config.effective_parameters();
    for (name, value) in values {
        if !instance.assignments.iter().any(|a| a.name == name) {
            instance.assignments.push(Assignment {
                name,
                value,
                meta: Meta::default(),
            });
        }
    }
}
