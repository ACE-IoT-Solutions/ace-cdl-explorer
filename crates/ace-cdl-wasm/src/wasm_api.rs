use ace_building_sim::CompiledExecutor;
use cdl_model::{Diagnostic, DiagnosticCode};
use serde_json::Value;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn validate_json(graph_json: &str) -> String {
    let errors = match crate::format_api::document(graph_json) {
        Ok(document) => {
            let errors = cdl_model::validate(&document);
            if !errors.is_empty() {
                errors
            } else {
                match cdl_exec::Program::compile(
                    &document,
                    &cdl_blocks::Registry::new(document.library.clone()),
                ) {
                    Ok(_) => Vec::new(),
                    Err(cdl_exec::Error::Diagnostics(errors)) => errors,
                    Err(error) => vec![Diagnostic::new(
                        "",
                        DiagnosticCode::InvalidValue,
                        error.to_string(),
                    )],
                }
            }
        }
        Err(errors) => errors,
    };
    serde_json::to_string(&errors).expect("serializable diagnostics")
}

#[wasm_bindgen]
pub fn execute_json(graph_json: &str, inputs_json: &str, dt: f64) -> Result<String, JsValue> {
    let document = crate::format_api::document(graph_json).map_err(|errors| {
        JsValue::from_str(
            &errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
        )
    })?;
    let inputs: HashMap<String, Value> =
        serde_json::from_str(inputs_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let mut executor =
        CompiledExecutor::from_document(&document).map_err(|e| JsValue::from_str(&e))?;
    let result = executor
        .execute(&inputs, dt, false)
        .map_err(|e| JsValue::from_str(&e))?
        .0;
    for (path, message) in executor.take_warnings() {
        emit_warning(&format!("{path}: {message}"));
    }
    serde_json::to_string(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace=console,js_name=warn)]
    fn console_warning(message: &str);
}
fn emit_warning(message: &str) {
    #[cfg(target_arch = "wasm32")]
    console_warning(message);
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("CDL warning: {message}");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quick_execution_preserves_array_shapes_and_returns_json_arrays() {
        let graph = r#"{"name":"replicate","block_type":"Buildings.Controls.OBC.CDL.Routing.RealVectorReplicator","inputs":[{"name":"u","type":"Real"}],"outputs":[{"name":"y","type":"Real"}],"parameters":[{"name":"nin","value":2},{"name":"nout","value":3}]}"#;
        assert_eq!(validate_json(graph), "[]");
        let output = execute_json(graph, r#"{"u":[2,4]}"#, 0.0).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&output).unwrap(),
            serde_json::json!({"y":[[2.0,4.0],[2.0,4.0],[2.0,4.0]]})
        );
    }
}
