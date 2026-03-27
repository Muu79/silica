use prometheus::{Gauge, GaugeVec, Opts, Registry};

#[derive(Debug)]
pub struct Metrics {
    pub registry: Registry,
    pub engine_busy: GaugeVec,
    pub engine_sema: GaugeVec,
    pub engine_wait: GaugeVec,
    pub frequency_requested: Gauge,
    pub frequency_actual: Gauge,
    pub power_gpu: Gauge,
    pub power_package: Gauge,
    pub rc6: Gauge,
    pub client_engine_busy: GaugeVec,
    pub client_memory_resident: GaugeVec,
    pub client_memory_total: GaugeVec,
}

impl Metrics {
    pub fn new() -> Result<Self, prometheus::Error> {
        let registry = Registry::new();

        let engine_busy = GaugeVec::new(
            Opts::new("igpu_engine_busy_percent", "Engine busy percentage"),
            &["engine"]
        )?;

        let engine_sema = GaugeVec::new(
            Opts::new("igpu_engine_sema_percent", "Engine sema percentage"),
            &["engine"]
        )?;

        let engine_wait = GaugeVec::new(
            Opts::new("igpu_engine_wait_percent", "Engine wait percentage"),
            &["engine"]
        )?;

        let frequency_requested = Gauge::with_opts(
            Opts::new("igpu_frequency_requested_mhz", "Requested GPU frequency in MHz"),
        )?;

        let frequency_actual = Gauge::with_opts(
            Opts::new("igpu_frequency_actual_mhz", "Actual GPU frequency in MHz"),
        )?;

        let power_gpu = Gauge::with_opts(
            Opts::new("igpu_power_gpu_watts", "GPU power consumption in watts"),
        )?;

        let power_package = Gauge::with_opts(
            Opts::new("igpu_power_package_watts", "Package power consumption in watts"),
        )?;

        let rc6 = Gauge::with_opts(
            Opts::new("igpu_rc6_percent", "RC6 residency percentage"),
        )?;

        let client_engine_busy = GaugeVec::new(
            Opts::new("igpu_client_engine_busy_percent", "Client engine busy percentage"),
            &["pid", "name", "lxc", "engine"]
        )?;

        let client_memory_resident = GaugeVec::new(
            Opts::new("igpu_client_memory_resident_bytes", "Client resident memory in bytes"),
            &["pid", "name", "lxc"]
        )?;

        let client_memory_total = GaugeVec::new(
            Opts::new("igpu_client_memory_total_bytes", "Client total memory in bytes"),
            &["pid", "name", "lxc"]
        )?;

        registry.register(Box::new(engine_busy.clone()))?;
        registry.register(Box::new(engine_sema.clone()))?;
        registry.register(Box::new(engine_wait.clone()))?;
        registry.register(Box::new(frequency_requested.clone()))?;
        registry.register(Box::new(frequency_actual.clone()))?;
        registry.register(Box::new(power_gpu.clone()))?;
        registry.register(Box::new(power_package.clone()))?;
        registry.register(Box::new(rc6.clone()))?;
        registry.register(Box::new(client_engine_busy.clone()))?;
        registry.register(Box::new(client_memory_resident.clone()))?;
        registry.register(Box::new(client_memory_total.clone()))?;

        Ok(Self {
            registry,
            engine_busy,
            engine_sema,
            engine_wait,
            frequency_requested,
            frequency_actual,
            power_gpu,
            power_package,
            rc6,
            client_engine_busy,
            client_memory_resident,
            client_memory_total,
        })
    }

    pub fn reset_client_metrics(&self) {
        self.client_engine_busy.reset();
        self.client_memory_resident.reset();
        self.client_memory_total.reset();
    }
}