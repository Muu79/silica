use serde::Deserialize;
use std::collections::HashMap;
use super::serde_converters::*;

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct GpuSample {
    pub period: Period,
    pub frequency: Frequency,
    pub interrupts: Interrupts,
    pub rc6: Rc6,
    pub power: Power,
    pub engines: HashMap<String, Engine>,
    pub clients: Option<Clients>
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Period {
    pub duration: f64,
    #[serde(skip_deserializing)]
    pub unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Frequency {
    pub requested: f64,
    pub actual: f64,
    pub unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Interrupts {
    pub count: f64,
    pub unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Rc6 {
    pub value: f64,
    pub unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Power {
    #[serde(rename = "GPU")]
    pub gpu: f64,
    #[serde(rename = "Package")]
    pub package: f64,
    pub unit: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Engine {
    pub busy: f64,
    pub sema: f64,
    pub wait: f64,
    pub unit: String,
}


#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct MemorySample {
    pub system: SysMemSample
}


#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct SysMemSample {
    #[serde(deserialize_with = "deserialize_string_as_number")]
    pub total: u64,
    #[serde(deserialize_with = "deserialize_string_as_number")]
    pub shared: u64,
    #[serde(deserialize_with = "deserialize_string_as_number")]
    pub resident: u64,
    #[serde(deserialize_with = "deserialize_string_as_number")]
    pub purgeable: u64,
    #[serde(deserialize_with = "deserialize_string_as_number")]
    pub active: u64,
}


#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct ClientEngine {
    #[serde(deserialize_with = "deserialize_string_as_number")]
    pub busy: f64,
    #[serde(default, skip_deserializing)]
    pub unit: String,
}


#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct Client {
    pub name: String,
    pub pid: String,
    pub memory: MemorySample,
    #[serde(rename = "engine-classes")]
    pub engine: Option<HashMap<String, ClientEngine>>,
}

pub type Clients = HashMap<String, Client>;