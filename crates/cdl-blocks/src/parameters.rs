//! Closed parameter-expression evaluation for the bundled elementary interfaces.
//! Expressions are resolved from the instance; no ambient or parent scope is guessed.
use crate::ConfiguredInstance;
use cdl_model::{Connector, Dimension, Value};

impl ConfiguredInstance<'_> {
    /// Resolve a literal or a supported parameter-only expression.
    pub fn resolved_parameter(&self, name: &str) -> Result<Value, String> {
        let mut value = self.resolve_parameter(name, &mut Vec::new())?;
        if let Some(declaration) = self.class.parameters.iter().find(|p| p.name == name) {
            value = coerce(value, &declaration.data_type)?;
        }
        self.remember(name, value.clone(), crate::ParameterAccess::Inspect);
        Ok(value)
    }
    fn resolve_parameter(&self, name: &str, active: &mut Vec<String>) -> Result<Value, String> {
        if active.len() > 64 {
            return Err("parameter expression nesting exceeds 64 levels".into());
        }
        if active.iter().any(|v| v == name) {
            return Err(format!("cyclic parameter expression {name}"));
        }
        active.push(name.into());
        let declared = self.class.parameters.iter().any(|p| p.name == name)
            || self.instance.assignments.iter().any(|p| p.name == name);
        let result = match declared.then(|| self.value(name)).flatten() {
            Some(v)
                if self.class.parameters.iter().any(|p| {
                    p.name == name && matches!(p.data_type, cdl_model::DataType::Enumeration(_))
                }) && matches!(v.0, Value::Expr(_) | Value::String(_)) =>
            {
                let text = match v.0 {
                    Value::Expr(s) | Value::String(s) => s,
                    _ => unreachable!(),
                };
                Ok(Value::Enum(text.rsplit('.').next().unwrap().into()))
            }
            Some(v) => self.resolve_value(v.0, active),
            None if self
                .class
                .parameters
                .iter()
                .any(|p| p.name == name && p.default.is_some()) =>
            {
                self.resolve_value(
                    self.class
                        .parameters
                        .iter()
                        .find(|p| p.name == name)
                        .unwrap()
                        .default
                        .as_ref()
                        .unwrap(),
                    active,
                )
            }
            None => self.derived_parameter(name, active),
        };
        active.pop();
        result.map_err(|e| format!("{name}: {e}"))
    }
    fn derived_parameter(&self, name: &str, active: &mut Vec<String>) -> Result<Value, String> {
        let local = self.class.id.0.as_str();
        if local.ends_with(".MatrixGain") && matches!(name, "nin" | "nout") {
            let k = self.resolve_parameter("K", active)?;
            let Value::Array(rows) = k else {
                return Err("K must be a matrix".into());
            };
            let size = if name == "nout" {
                rows.len()
            } else {
                match rows.first() {
                    Some(Value::Array(row)) => row.len(),
                    _ => return Err("K must be a nonempty matrix".into()),
                }
            };
            return Ok(Value::Integer(size as i64));
        }
        if local.ends_with(".TimeTable") && name == "nout" {
            let Value::Array(rows) = self.resolve_parameter("table", active)? else {
                return Err("table must be a matrix".into());
            };
            let Some(Value::Array(row)) = rows.first() else {
                return Err("table must have a row".into());
            };
            return Ok(Value::Integer(
                row.len()
                    .checked_sub(1)
                    .ok_or("table requires a time column")? as i64,
            ));
        }
        Err("missing parameter".into())
    }
    fn resolve_value(&self, value: &Value, active: &mut Vec<String>) -> Result<Value, String> {
        match value {
            Value::Expr(expression) => self.expression(expression, active),
            Value::Array(items) => items
                .iter()
                .map(|v| self.resolve_value(v, active))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array),
            _ => Ok(value.clone()),
        }
    }
    fn expression(&self, expression: &str, active: &mut Vec<String>) -> Result<Value, String> {
        if expression.len() > 16384 || active.len() > 64 {
            return Err("parameter expression is too large or deeply nested".into());
        }
        active.push("#expression".into());
        let value = self.expression_inner(expression, active);
        active.pop();
        value
    }
    fn expression_inner(
        &self,
        expression: &str,
        active: &mut Vec<String>,
    ) -> Result<Value, String> {
        let s = expression.trim();
        if let Ok(v) = s.parse::<f64>() {
            return if v.is_finite() {
                Ok(Value::Real(v))
            } else {
                Err("nonfinite value".into())
            };
        }
        if s == "true" || s == "false" {
            return Ok(Value::Boolean(s == "true"));
        }
        if s.contains(".Types.") {
            return Ok(Value::Expr(s.into()));
        }
        if s == "Constants.eps" {
            return Ok(Value::Real(1e-15));
        }
        if s == "Constants.small" {
            return Ok(Value::Real(1e-37));
        }
        if s == "Constants.pi" {
            return Ok(Value::Real(std::f64::consts::PI));
        }
        if let Some(rest) = s.strip_prefix("if ") {
            let (condition, branches) = rest.split_once(" then ").ok_or("expected then")?;
            let (yes, no) = branches.split_once(" else ").ok_or("expected else")?;
            let flag = self.expression(condition, active)?;
            return self.expression(
                if flag == Value::Boolean(true) {
                    yes
                } else if flag == Value::Boolean(false) {
                    no
                } else {
                    return Err("condition must be Boolean".into());
                },
                active,
            );
        }
        for operators in ["+-", "*/"] {
            let mut depth = 0i32;
            for (index, c) in s.char_indices().rev() {
                match c {
                    ')' | ']' | '}' => depth += 1,
                    '(' | '[' | '{' => depth -= 1,
                    _ => {}
                }
                if depth == 0 && index > 0 && operators.contains(c) {
                    let previous = s[..index].trim_end().chars().last().unwrap_or(' ');
                    if "+-*/(".contains(previous)
                        || matches!(c, '+' | '-')
                            && matches!(previous, 'e' | 'E')
                            && s[..index - 1]
                                .chars()
                                .last()
                                .is_some_and(|c| c.is_ascii_digit())
                    {
                        continue;
                    }
                    let a = self.expression(&s[..index], active)?;
                    let b = self.expression(&s[index + 1..], active)?;
                    let (a, b) = (number(&a)?, number(&b)?);
                    let result = match c {
                        '+' => a + b,
                        '-' => a - b,
                        '*' => a * b,
                        '/' => a / b,
                        _ => unreachable!(),
                    };
                    return if result.is_finite() {
                        Ok(Value::Real(result))
                    } else {
                        Err("nonfinite arithmetic".into())
                    };
                }
            }
        }
        if let Some(rest) = s.strip_prefix('-') {
            return Ok(Value::Real(-number(&self.expression(rest, active)?)?));
        }
        if s.starts_with('(') && s.ends_with(')') {
            return self.expression(&s[1..s.len() - 1], active);
        }
        if (s.starts_with('{') && s.ends_with('}')) || (s.starts_with('[') && s.ends_with(']')) {
            let inner = &s[1..s.len() - 1];
            let rows = split(inner, ';');
            if rows.len() > 1 || s.starts_with('[') {
                return rows
                    .iter()
                    .map(|row| {
                        split(row, ',')
                            .iter()
                            .filter(|s| !s.trim().is_empty())
                            .map(|s| self.expression(s, active))
                            .collect::<Result<Vec<_>, _>>()
                            .map(Value::Array)
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map(Value::Array);
            }
            return split(inner, ',')
                .iter()
                .filter(|s| !s.trim().is_empty())
                .map(|s| self.expression(s, active))
                .collect::<Result<Vec<_>, _>>()
                .map(Value::Array);
        }
        if let Some((a, b)) = s.split_once(':') {
            let a = extent(&self.expression(a, active)?)?;
            let b = extent(&self.expression(b, active)?)?;
            return Ok(Value::Array(
                (a..=b).map(|v| Value::Integer(v as i64)).collect(),
            ));
        }
        if let Some((function, arguments)) = s.split_once('(').filter(|_| s.ends_with(')')) {
            let args = split(&arguments[..arguments.len() - 1], ',');
            match function.trim() {
                "fill" => {
                    if args.len() < 2 {
                        return Err("fill needs a value and dimensions".into());
                    }
                    let dimensions = args[1..]
                        .iter()
                        .map(|d| self.expression(d, active).and_then(|v| extent(&v)))
                        .collect::<Result<Vec<_>, _>>()?;
                    dimensions
                        .iter()
                        .try_fold(1usize, |n, d| n.checked_mul(*d))
                        .filter(|n| *n <= 1_000_000)
                        .ok_or("fill creates too many elements")?;
                    let mut value = self.expression(args[0], active)?;
                    for n in dimensions.into_iter().rev() {
                        value = Value::Array(vec![value; n]);
                    }
                    return Ok(value);
                }
                "size" if args.len() == 2 => {
                    let dimension = extent(&self.expression(args[1], active)?)?;
                    if args[0].trim() == "u" {
                        let p = if dimension == 1 { "nRow" } else { "nCol" };
                        return self.resolve_parameter(p, active);
                    }
                    let dimensions = args[1..]
                        .iter()
                        .map(|d| self.expression(d, active).and_then(|v| extent(&v)))
                        .collect::<Result<Vec<_>, _>>()?;
                    dimensions
                        .iter()
                        .try_fold(1usize, |n, d| n.checked_mul(*d))
                        .filter(|n| *n <= 1_000_000)
                        .ok_or("fill creates too many elements")?;
                    let mut value = self.expression(args[0], active)?;
                    for _ in 1..dimension {
                        value = match value {
                            Value::Array(v) => v.first().cloned().ok_or("empty array")?,
                            _ => return Err("size requires an array".into()),
                        };
                    }
                    return match value {
                        Value::Array(v) => Ok(Value::Integer(v.len() as i64)),
                        _ => Err("size requires an array".into()),
                    };
                }
                _ => return Err(format!("unsupported parameter function {function}")),
            }
        }
        self.resolve_parameter(s, active)
    }
    /// Resolve the instantiated dimensions of a connector, including protected sizes.
    pub fn connector_shape(&self, port: &Connector) -> Result<Vec<usize>, String> {
        port.dimensions
            .iter()
            .map(|d| match d {
                Dimension::Size(n) => usize::try_from(*n).map_err(|_| "dimension too large".into()),
                Dimension::Expr(s) => extent(&self.expression(s, &mut Vec::new())?),
            })
            .collect()
    }
}
pub(crate) fn number(v: &Value) -> Result<f64, String> {
    match v {
        Value::Real(v) if v.is_finite() => Ok(*v),
        Value::Integer(v) => Ok(*v as f64),
        _ => Err("expected a finite number".into()),
    }
}
pub(crate) fn extent(v: &Value) -> Result<usize, String> {
    let n = number(v)?;
    if n.fract() != 0.0 || !(0.0..=1_000_000.0).contains(&n) {
        return Err("expected a dimension between zero and one million".into());
    }
    Ok(n as usize)
}
fn split(s: &str, separator: char) -> Vec<&str> {
    let mut depth = 0i32;
    let mut start = 0;
    let mut result = Vec::new();
    for (i, c) in s.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if c == separator && depth == 0 {
            result.push(&s[start..i]);
            start = i + 1;
        }
    }
    result.push(&s[start..]);
    result
}

fn coerce(value: Value, kind: &cdl_model::DataType) -> Result<Value, String> {
    if let Value::Array(values) = value {
        return values
            .into_iter()
            .map(|v| coerce(v, kind))
            .collect::<Result<Vec<_>, _>>()
            .map(Value::Array);
    }
    match (value, kind) {
        (Value::Real(v), cdl_model::DataType::Integer)
            if v.fract() == 0.0 && v >= i64::MIN as f64 && v < i64::MAX as f64 =>
        {
            Ok(Value::Integer(v as i64))
        }
        (Value::String(v), cdl_model::DataType::Enumeration(_)) => {
            Ok(Value::Enum(v.rsplit('.').next().unwrap().into()))
        }
        (v, _) => Ok(v),
    }
}
