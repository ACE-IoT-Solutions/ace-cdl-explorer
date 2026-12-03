use cdl_model::{Assignment, BlockClass, DataType, Instance, Meta, Value};

pub fn instance(class: &BlockClass) -> Instance {
    let mut instance = Instance::new("probe", class.id.clone());
    for parameter in &class.parameters {
        let name = parameter.name.as_str();
        let value = match name {
            "nin" | "nout" => Some(Value::Integer(3)),
            "nRow" => Some(Value::Integer(2)),
            "nCol" => Some(Value::Integer(3)),
            "table" => Some(Value::Array(vec![
                Value::Array(vec![Value::Real(0.0), Value::Real(0.0)]),
                Value::Array(vec![Value::Real(5.0), Value::Real(1.0)]),
                Value::Array(vec![Value::Real(9.0), Value::Real(0.0)]),
            ])),
            "zerTim" => Some(Value::Expr("CDL.Types.ZeroTime.NY2016".into())),
            "period" => Some(Value::Real(10.0)),
            "lat" => Some(Value::Real(0.7)),
            "lon" => Some(Value::Real(-1.0)),
            "timZon" => Some(Value::Real(-18000.0)),
            _ if parameter.default.is_none() => Some(match parameter.data_type {
                DataType::Boolean => Value::Boolean(false),
                DataType::Integer => Value::Integer(1),
                DataType::String => Value::String("test assertion".into()),
                _ => Value::Real(1.0),
            }),
            _ => None,
        };
        if let Some(value) = value {
            instance.assignments.push(Assignment {
                name: name.into(),
                value,
                meta: Meta::default(),
            });
        }
    }
    instance
}
