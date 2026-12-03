//! Time sources and numerical helpers translated from the pinned CDL equations.
use super::{KernelError, StandardKernel};
use std::{collections::BTreeMap, f64::consts::PI};

impl StandardKernel {
    pub(super) fn time_outputs(
        &mut self,
        t: f64,
        initial: bool,
    ) -> Result<BTreeMap<String, Vec<f64>>, KernelError> {
        let mut outputs = BTreeMap::new();
        let value = match self.kind {
            "Reals.Sources.CivilTime" => Some(t),
            "Reals.Sources.Ramp" => {
                let start = self.number("startTime", 0.0);
                let duration = self.number("duration", 1.0);
                Some(
                    self.number("offset", 0.0)
                        + self.number("height", 1.0)
                            * if t < start {
                                0.0
                            } else if duration == 0.0 {
                                1.0
                            } else {
                                ((t - start) / duration).clamp(0.0, 1.0)
                            },
                )
            }
            "Reals.Sources.Sin" => {
                let start = self.number("startTime", 0.0);
                Some(
                    self.number("offset", 0.0)
                        + if t < start {
                            0.0
                        } else {
                            self.number("amplitude", 1.0)
                                * (2.0 * PI * self.number("freqHz", 1.0) * (t - start)
                                    + self.number("phase", 0.0))
                                .sin()
                        },
                )
            }
            "Reals.Sources.Pulse" | "Integers.Sources.Pulse" | "Logical.Sources.Pulse" => {
                let period = self.number("period", 1.0);
                let shift = self.number("shift", 0.0);
                let high = (t - shift).rem_euclid(period) < self.number("width", 0.5) * period;
                Some(if self.kind.starts_with("Logical") {
                    if high {
                        1.0
                    } else {
                        0.0
                    }
                } else {
                    self.number("offset", 0.0)
                        + if high {
                            self.number("amplitude", 1.0)
                        } else {
                            0.0
                        }
                })
            }
            "Reals.Sources.TimeTable"
            | "Integers.Sources.TimeTable"
            | "Logical.Sources.TimeTable" => {
                let cols = self.outputs["y"].len() + 1;
                let table = self.array("table");
                let scale = self.number("timeScale", 1.0);
                let rows: Vec<_> = table.chunks(cols).collect();
                let last = rows.len() - 1;
                let first_time = rows[0][0] * scale;
                let last_time = rows[last][0] * scale;
                let real = self.kind == "Reals.Sources.TimeTable";
                let mut x = t;
                if !real {
                    x = t.rem_euclid(self.number("period", 1.0));
                } else if self.text("extrapolation") == "Periodic" && last_time > first_time {
                    x = first_time + (t - first_time).rem_euclid(last_time - first_time);
                }
                let mut lower = rows.iter().rposition(|r| x >= r[0] * scale).unwrap_or(0);
                let mut upper = (lower + 1).min(last);
                if x < first_time {
                    lower = 0;
                    upper = if last > 0 { 1 } else { 0 };
                }
                if x > last_time {
                    lower = last.saturating_sub(1);
                    upper = last;
                }
                let mut values = Vec::new();
                let offsets = if real {
                    self.array("offset")
                } else {
                    vec![0.0; cols - 1]
                };
                for c in 1..cols {
                    let y = if !real || self.text("smoothness") == "ConstantSegments" {
                        rows[rows.iter().rposition(|r| x >= r[0] * scale).unwrap_or(0)][c]
                    } else if x < first_time && self.text("extrapolation") == "HoldLastPoint" {
                        rows[0][c]
                    } else if x > last_time && self.text("extrapolation") == "HoldLastPoint" {
                        rows[last][c]
                    } else if lower == upper || rows[upper][0] == rows[lower][0] {
                        rows[lower][c]
                    } else {
                        let f = (x / scale - rows[lower][0]) / (rows[upper][0] - rows[lower][0]);
                        rows[lower][c] + f * (rows[upper][c] - rows[lower][c])
                    };
                    values.push(y + offsets[c - 1]);
                }
                outputs.insert("y".into(), values);
                None
            }
            "Reals.Sources.CalendarTime" => {
                let mode = self.text("zerTim");
                let year = if mode == "Custom" {
                    self.number("yearRef", 2016.0) as i64
                } else if let Some(y) = mode.strip_prefix("NY") {
                    y.parse::<i64>()
                        .map_err(|_| KernelError("invalid zerTim year".into()))?
                } else {
                    1970
                };
                let seconds =
                    t + self.number("offset", 0.0) + days_from_civil(year, 1, 1) as f64 * 86400.0;
                let day_index = (seconds / 86400.0).floor() as i64;
                let (_, _, day) = civil_from_days(day_index);
                let daytime = seconds.rem_euclid(86400.0);
                outputs.insert("day".into(), vec![day as f64]);
                outputs.insert("hour".into(), vec![(daytime / 3600.0).floor()]);
                outputs.insert("minute".into(), vec![daytime.rem_euclid(3600.0) / 60.0]);
                outputs.insert(
                    "weekDay".into(),
                    vec![(day_index + 3).rem_euclid(7) as f64 + 1.0],
                );
                None
            }
            "Utilities.SunRiseSet" => {
                let lat = self.number("lat", 0.0);
                let difference =
                    self.number("lon", 0.0) * 43200.0 / PI - self.number("timZon", 0.0);
                if initial {
                    self.memory.values[0] = sun_event(-86400.0, 0.0, lat, difference, true)?;
                    self.memory.values[1] = sun_event(-86400.0, 0.0, lat, difference, false)?;
                    let cos_hour = solar(0.0, lat, difference).0;
                    if cos_hour < -1.0 {
                        self.memory.values[1] -= 86400.0;
                    }
                }
                while t >= self.memory.values[0] {
                    self.memory.values[0] =
                        sun_event(self.memory.values[0], 0.0, lat, difference, true)?;
                }
                while t >= self.memory.values[1] {
                    self.memory.values[1] =
                        sun_event(self.memory.values[1], 0.0, lat, difference, false)?;
                }
                outputs.insert("nextSunRise".into(), vec![self.memory.values[0]]);
                outputs.insert("nextSunSet".into(), vec![self.memory.values[1]]);
                outputs.insert(
                    "sunUp".into(),
                    vec![if self.memory.values[1] < self.memory.values[0] {
                        1.0
                    } else {
                        0.0
                    }],
                );
                None
            }
            _ => return Err("unknown time source".into()),
        };
        if let Some(value) = value {
            outputs.insert("y".into(), vec![value]);
        }
        Ok(outputs)
    }
}
pub(super) fn saturation_pressure(t: f64) -> f64 {
    let liquid = 611.657 * (17.2799 - 4102.99 / (t - 35.719)).exp();
    let r = t / 273.16;
    let ice = 611.657
        * (-13.928169 + 13.928169 * r.powf(-1.5) + 34.7078238 - 34.7078238 * r.powf(-1.25)).exp();
    let x = t - 273.16;
    if x > 1.0 {
        liquid
    } else if x < -1.0 {
        ice
    } else {
        (liquid - ice) * (x * (x * x - 3.0) * (-0.25)) + 0.5 * (liquid + ice)
    }
}
pub(super) fn slew(old: f64, target: f64, dt: f64, rise: f64, fall: f64, tau: f64) -> f64 {
    let delta = target - old;
    let rate = if delta >= 0.0 { rise } else { -fall };
    let linear_time = ((delta.abs() - rate * tau) / rate).max(0.0);
    let linear = dt.min(linear_time);
    let value = old + delta.signum() * rate * linear;
    target + (value - target) * (-(dt - linear) / tau).exp()
}
fn solar(t: f64, lat: f64, difference: f64) -> (f64, f64) {
    let b = PI * ((t + 86400.0) / 86400.0 - 81.0) / 182.0;
    let equation = 60.0 * (9.87 * (2.0 * b).sin() - 7.53 * b.cos() - 1.5 * b.sin());
    let declination = (-((23.45_f64).to_radians()).sin()
        * ((t / 86400.0 + 10.0) * 2.0 * PI / 365.25).cos())
    .asin();
    (-lat.tan() * declination.tan(), equation + difference)
}
fn sun_event(
    t: f64,
    start: f64,
    lat: f64,
    difference: f64,
    rise: bool,
) -> Result<f64, KernelError> {
    for day in 1..=370 {
        let next = t + day as f64 * 86400.0;
        let (cosine, correction) = solar(next, lat, difference);
        if cosine.abs() <= 1.0 {
            let hour = cosine.acos();
            let event = (12.0
                + if rise {
                    -hour * 12.0 / PI
                } else {
                    hour * 12.0 / PI
                })
                * 3600.0
                - correction
                + (next / 86400.0).floor() * 86400.0;
            return Ok(if start > event {
                event + 86400.0
            } else {
                event
            });
        }
    }
    Err("no solar horizon crossing found within 370 days".into())
}
// Proleptic Gregorian civil-date conversions, with days measured from 1970-01-01.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = year - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let y = year - era * 400;
    let m = month + if month > 2 { -3 } else { 9 };
    let doy = (153 * m + 2) / 5 + day - 1;
    era * 146097 + y * 365 + y / 4 - y / 100 + doy - 719468
}
fn civil_from_days(day: i64) -> (i64, i64, i64) {
    let z = day + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let y = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut year = y + era * 400;
    let doy = doe - (365 * y + y / 4 - y / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = mp + if mp < 10 { 3 } else { -9 };
    year += i64::from(m <= 2);
    (year, m, d)
}

impl StandardKernel {
    pub(super) fn variable_pulse(&mut self, width: f64, t: f64, initial: bool) -> f64 {
        let width = width.clamp(0.0, 1.0);
        let hold = self.number("minTruFalHol", 0.01);
        let period = self.number("period", 1.0).max(2.02 * hold);
        if initial {
            self.memory.values[0] = width;
            self.memory.values[1] = 0.0;
            self.memory.values[2] = if width > 0.0 { 1.0 } else { 0.0 };
            self.memory.values[3] = 0.0;
            self.memory.values[4] = width;
        }
        let old_width = self.memory.values[4];
        let origin = self.memory.values[1];
        let mut cursor = self.memory.clock;
        let eps = period * 1e-10;
        let raw = |time: f64, w: f64| {
            let mut phase = (time - origin).rem_euclid(period);
            if period - phase < eps {
                phase = 0.0;
            }
            phase + eps * w.min(1.0 - w) < w * period
        };
        // A constant-width cycle settles after at most two periods. Jump over
        // complete cycles before processing the final events and hold deadlines.
        if t - cursor > 3.0 * period {
            cursor = t - 2.0 * period;
            let phase = (cursor - origin).rem_euclid(period);
            let start = cursor - phase;
            if old_width <= 0.0 || old_width >= 1.0 {
                self.memory.values[2] = old_width;
                self.memory.values[3] = origin;
            } else {
                let delay = (hold - period * (1.0 - old_width)).max(0.0);
                let end = (old_width * period).max(hold);
                let high = phase >= delay && phase < end;
                self.memory.values[2] = if high { 1.0 } else { 0.0 };
                self.memory.values[3] = if high {
                    start + delay
                } else if phase >= end {
                    start + end
                } else {
                    start - period + end
                };
            }
        }
        while cursor < t {
            let cycle = ((cursor - origin) / period + 1e-10).floor();
            let rise = origin + (cycle + 1.0) * period;
            let mut fall = origin + cycle * period + old_width * period;
            if fall <= cursor + eps {
                fall += period;
            }
            let boundary = if old_width > 0.0 && old_width < 1.0 {
                rise.min(fall)
            } else {
                f64::INFINITY
            };
            let pending = raw(cursor, old_width) != (self.memory.values[2] != 0.0);
            let deadline = self.memory.values[3] + hold;
            let next = t.min(boundary).min(if pending && deadline > cursor + eps {
                deadline
            } else {
                f64::INFINITY
            });
            let target = raw(next, old_width);
            if target != (self.memory.values[2] != 0.0)
                && next - self.memory.values[3] + eps >= hold
            {
                self.memory.values[2] = if target { 1.0 } else { 0.0 };
                self.memory.values[3] = next;
            }
            if next <= cursor {
                break;
            }
            cursor = next;
        }
        if (width - self.memory.values[0]).abs() > self.number("deltaU", 0.01) {
            self.memory.values[0] = width;
            self.memory.values[1] = t;
        }
        let mut phase = (t - self.memory.values[1]).rem_euclid(period);
        if period - phase < eps {
            phase = 0.0;
        }
        let target = phase + eps * width.min(1.0 - width) < width * period;
        if target != (self.memory.values[2] != 0.0) && t - self.memory.values[3] + eps >= hold {
            self.memory.values[2] = if target { 1.0 } else { 0.0 };
            self.memory.values[3] = t;
        }
        self.memory.values[4] = width;
        self.memory.values[2]
    }
}
