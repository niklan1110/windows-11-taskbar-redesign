//! Table-driven unit conversion: length, mass, temperature, data.
//! Everything converts through a per-dimension base unit (metre, kilogram,
//! kelvin, byte). Hand-rolled — no `uom`/`meval` (scaffold constraint).

use regex::Regex;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum UnitError {
    #[error("unknown unit '{0}'")]
    UnknownUnit(String),
    #[error("cannot convert between different dimensions")]
    IncompatibleDimensions,
    #[error("not a unit conversion query")]
    NotConversion,
}

/// How a unit relates to its dimension's base unit.
#[derive(Debug, Clone, Copy)]
enum Shape {
    /// `value * factor` to the base unit.
    Linear(f64),
    /// `value * 1000^exp` to the byte (SI data units).
    Decimal(i32),
    /// `value * 1024^exp` to the byte (IEC data units).
    Binary(i32),
    /// Affine temperature offsets to kelvin.
    Celsius,
    Fahrenheit,
    Kelvin,
}

#[derive(Debug, Clone, Copy)]
struct UnitDef {
    names: &'static [&'static str],
    dimension: &'static str,
    shape: Shape,
}

const fn lin(names: &'static [&'static str], dimension: &'static str, factor: f64) -> UnitDef {
    UnitDef {
        names,
        dimension,
        shape: Shape::Linear(factor),
    }
}

const fn dec(names: &'static [&'static str], exp: i32) -> UnitDef {
    UnitDef {
        names,
        dimension: "data",
        shape: Shape::Decimal(exp),
    }
}

const fn bin(names: &'static [&'static str], exp: i32) -> UnitDef {
    UnitDef {
        names,
        dimension: "data",
        shape: Shape::Binary(exp),
    }
}

fn to_base(def: &UnitDef, v: f64) -> f64 {
    match def.shape {
        Shape::Linear(f) => v * f,
        Shape::Decimal(e) => v * 1000f64.powi(e),
        Shape::Binary(e) => v * 1024f64.powi(e),
        Shape::Celsius => v + 273.15,
        Shape::Fahrenheit => (v - 32.0) * 5.0 / 9.0 + 273.15,
        Shape::Kelvin => v,
    }
}

fn from_base(def: &UnitDef, v: f64) -> f64 {
    match def.shape {
        Shape::Linear(f) => v / f,
        Shape::Decimal(e) => v / 1000f64.powi(e),
        Shape::Binary(e) => v / 1024f64.powi(e),
        Shape::Celsius => v - 273.15,
        Shape::Fahrenheit => (v - 273.15) * 9.0 / 5.0 + 32.0,
        Shape::Kelvin => v,
    }
}

/// The unit table. Names are matched case-insensitively; the first entry
/// that lists the name wins.
static UNITS: &[UnitDef] = &[
    // length — base: metre
    lin(&["mm", "millimeter", "millimetre"], "length", 1e-3),
    lin(&["cm", "centimeter", "centimetre"], "length", 1e-2),
    lin(&["m", "meter", "metre"], "length", 1.0),
    lin(&["km", "kilometer", "kilometre"], "length", 1e3),
    lin(&["in", "inch", "inches"], "length", 0.0254),
    lin(&["ft", "feet", "foot"], "length", 0.3048),
    lin(&["yd", "yard"], "length", 0.9144),
    lin(&["mi", "mile", "miles"], "length", 1609.344),
    // mass — base: kilogram
    lin(&["mg", "milligram"], "mass", 1e-6),
    lin(&["g", "gram", "grams"], "mass", 1e-3),
    lin(&["kg", "kilogram", "kilograms"], "mass", 1.0),
    lin(&["t", "tonne", "tonnes"], "mass", 1e3),
    lin(&["oz", "ounce", "ounces"], "mass", 0.028349523125),
    lin(&["lb", "lbs", "pound", "pounds"], "mass", 0.45359237),
    // data — base: byte (decimal SI prefixes vs binary IEC prefixes)
    dec(&["b", "byte", "bytes"], 0),
    dec(&["kb", "kilobyte"], 1),
    dec(&["mb", "megabyte"], 2),
    dec(&["gb", "gigabyte"], 3),
    dec(&["tb", "terabyte"], 4),
    bin(&["kib", "kibibyte"], 1),
    bin(&["mib", "mebibyte"], 2),
    bin(&["gib", "gibibyte"], 3),
    bin(&["tib", "tebibyte"], 4),
    // temperature — base: kelvin (affine)
    UnitDef {
        names: &["c", "celsius", "centigrade"],
        dimension: "temperature",
        shape: Shape::Celsius,
    },
    UnitDef {
        names: &["f", "fahrenheit"],
        dimension: "temperature",
        shape: Shape::Fahrenheit,
    },
    UnitDef {
        names: &["k", "kelvin"],
        dimension: "temperature",
        shape: Shape::Kelvin,
    },
];

fn find_unit(name: &str) -> Option<&'static UnitDef> {
    let needle = name.trim().to_ascii_lowercase();
    UNITS
        .iter()
        .find(|def| def.names.iter().any(|n| *n == needle))
}

/// Convert `value` from unit `from` to unit `to` (case-insensitive names).
pub fn convert(value: f64, from: &str, to: &str) -> Result<f64, UnitError> {
    let src = find_unit(from).ok_or_else(|| UnitError::UnknownUnit(from.to_string()))?;
    let dst = find_unit(to).ok_or_else(|| UnitError::UnknownUnit(to.to_string()))?;
    if src.dimension != dst.dimension {
        return Err(UnitError::IncompatibleDimensions);
    }
    Ok(from_base(dst, to_base(src, value)))
}

/// Recognize a `"<number> <unit> to <unit>"` query (also `->` / `→`).
/// Returns `None` when the query is not a conversion; `Some(Err(..))` when
/// it parses as one but the units are unknown/incompatible.
pub fn eval_expression(query: &str) -> Option<Result<f64, UnitError>> {
    let re = Regex::new(
        r"^\s*([+-]?\d+(?:\.\d+)?)\s*([A-Za-z]+)\s*(?:to|->|\u{2192})\s*([A-Za-z]+)\s*$",
    )
    .ok()?;
    let caps = re.captures(query)?;
    let value: f64 = caps.get(1)?.as_str().parse().ok()?;
    Some(convert(value, caps.get(2)?.as_str(), caps.get(3)?.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length() {
        assert!((convert(10.0, "km", "mi").unwrap() - 6.2137119223733395).abs() < 1e-9);
        assert!((convert(1.0, "mi", "ft").unwrap() - 5280.0).abs() < 1e-6);
        assert!((convert(12.0, "in", "ft").unwrap() - 1.0).abs() < 1e-12);
    }

    #[test]
    fn mass() {
        assert!((convert(1.0, "kg", "lb").unwrap() - 2.2046226218).abs() < 1e-8);
        assert!((convert(16.0, "oz", "lb").unwrap() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn temperature_is_affine() {
        assert!((convert(100.0, "c", "f").unwrap() - 212.0).abs() < 1e-9);
        assert!((convert(0.0, "c", "k").unwrap() - 273.15).abs() < 1e-9);
        assert!((convert(98.6, "f", "c").unwrap() - 37.0).abs() < 1e-9);
    }

    #[test]
    fn data_decimal_vs_binary() {
        assert!((convert(1.0, "GB", "MB").unwrap() - 1000.0).abs() < 1e-9);
        assert!((convert(1.0, "GiB", "MiB").unwrap() - 1024.0).abs() < 1e-9);
        assert!((convert(1.0, "GiB", "b").unwrap() - 1073741824.0).abs() < 1.0);
    }

    #[test]
    fn errors() {
        assert_eq!(
            convert(1.0, "km", "kg"),
            Err(UnitError::IncompatibleDimensions)
        );
        assert_eq!(
            convert(1.0, "km", "bogus"),
            Err(UnitError::UnknownUnit("bogus".into()))
        );
    }

    #[test]
    fn query_parsing() {
        assert!((unit_query("10 km to mi") - 6.2137119223733395).abs() < 1e-9);
        assert!((unit_query("10km->mi") - 6.2137119223733395).abs() < 1e-9);
        assert!((unit_query("1.5 KG to LB") - 3.3069339328).abs() < 1e-8);
        assert!(eval_expression("chrome").is_none());
        assert!(eval_expression("10 km to nowhere").unwrap().is_err());
        assert!(eval_expression("10 km to kg")
            .unwrap()
            .is_err_and(|e| e == UnitError::IncompatibleDimensions));
    }

    fn unit_query(q: &str) -> f64 {
        eval_expression(q).unwrap().unwrap()
    }
}
