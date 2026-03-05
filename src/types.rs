
use serde::Deserialize;
use std::collections::HashMap;
#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct GpuSample {
    period: Period,
    frequency: Frequency,
    interrupts: Interrupts,
    rc6: Rc6,
    power: Power,
    engines: HashMap<String, Engine>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Period {
    duration: f64,
    unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Frequency {
    requested: f64,
    actual: f64,
    unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Interrupts {
    count: f64,
    unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Rc6 {
    value: f64,
    unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Power {
    #[serde(rename = "GPU")]
    gpu: f64,
    #[serde(rename = "Package")]
    package: f64,
    unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Engine {
    busy: f64,
    sema: f64,
    wait: f64,
    unit: String,
}
