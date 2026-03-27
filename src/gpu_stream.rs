use std::{collections::HashMap, io::Error, process::Stdio, sync::Arc};

use tokio::{io::{AsyncBufReadExt as _, BufReader}, process::{Child, ChildStdout, Command}};

use crate::types::{GpuSample, Metrics};

pub async fn handle_intel_stream(metric : Arc<Metrics>) -> Result<(), Error> {
    let (mut child, stdout) = get_stream()?;
    // Run the processing loop and wait for it to finish.
    // If it finishes for any reason, we will clean up the child process and exit
    process_loop(stdout, metric.clone()).await?;
    // Make sure we clean up the child process if we exit the loop for any reason
    child.kill().await?;
    drop(child);
    Ok(())
}

async fn process_loop(stdout: ChildStdout, metric: Arc<Metrics>) -> Result<(), Error> {
    let reader = BufReader::new(stdout);
    let mut lines = reader.lines();

    // Skip first line which is "["
    lines.next_line().await?;

    let mut buffered_json = String::new();
    while let Some(line) = lines.next_line().await? {
        // If we somehow reach the end of the stream, break out of the loop
        if line.trim_end() == "]" {
            break;
        } 
        // If we reach the end of a JSON object, parse it and reset the buffer
        else if line.starts_with("},") {
            buffered_json.push_str("}\n");
            let gpu_sample: GpuSample = serde_json::from_str(&buffered_json)?;
            set_metrics_from_sample(gpu_sample, metric.clone());
            buffered_json.clear();
        } else {
            buffered_json.push_str(&format!("{}\n", line));
        }
    }
    Ok(())
}

fn set_metrics_from_sample(sample: GpuSample, metric: Arc<Metrics>) {
    metric.reset_client_metrics();
    sample.engines.iter().for_each(|(engine_name, engine)| {
        metric.engine_busy.with_label_values(&[engine_name]).set(engine.busy as f64);
        metric.engine_sema.with_label_values(&[engine_name]).set(engine.sema as f64);
        metric.engine_wait.with_label_values(&[engine_name]).set(engine.wait as f64);
    });

    if let Some(clients) = sample.clients {
        clients.iter().for_each(|(_client_id, client)| {
            let lxc_hostname = map_pid_to_lxc_id_and_hostname(&client.pid)
                .map(|(_lxc_id, hostname)| hostname)
                .unwrap_or_else(|| "unknown".to_string());
            client.engine.as_ref().unwrap_or(&HashMap::new()).iter().for_each(|(engine_name, engine)| {
                metric.client_engine_busy.with_label_values(&[&client.pid, &client.name, &lxc_hostname, engine_name]).set(engine.busy as f64);
            });
            metric.client_memory_resident
                .with_label_values(&[&client.pid, &client.name, &lxc_hostname])
                .set(client.memory.system.resident as f64);
            metric.client_memory_total
                .with_label_values(&[&client.pid, &client.name, &lxc_hostname])
                .set(client.memory.system.total as f64);
        });
    }

    metric.frequency_requested.set(sample.frequency.requested as f64);
    metric.frequency_actual.set(sample.frequency.actual as f64);
    metric.power_gpu.set(sample.power.gpu as f64);
    metric.power_package.set(sample.power.package as f64);
    metric.rc6.set(sample.rc6.value as f64);
}

fn get_stream() -> Result<(Child, ChildStdout), Error> {
    let mut child = Command::new("intel_gpu_top")
        .args(&["-J", "-s", "5000"])
        .stdout(Stdio::piped())
        .spawn()?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| Error::new(std::io::ErrorKind::Other, "Failed to capture stdout"))?;
    Ok((child, stdout))
}

fn map_pid_to_lxc_id_and_hostname(pid: &str) -> Option<(String, String)> {
    let cgroup_path = format!("/proc/{}/cgroup", pid);
    if let Ok(contents) = std::fs::read_to_string(cgroup_path) {
        let lxc_id = contents.lines()
            .find(|l| l.starts_with("0::"))?
            .split('/')
            .nth(2)?
            .to_string();
        let lxc_config_path = format!("/etc/pve/lxc/{}.conf", lxc_id);
        if let Ok(config) = std::fs::read_to_string(lxc_config_path) {
            let hostname = config.lines()
                .find(|l| l.starts_with("hostname:"))?
                .split(':')
                .nth(1)?
                .trim()
                .to_string();
            return Some((lxc_id, hostname));
        } else {
            return Some((lxc_id, "unknown".to_string()));
        }
    }
    None
}
