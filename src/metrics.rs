use sysinfo::{MemoryRefreshKind, System};

const GIB: f64 = (1_u64 << 30) as f64;

pub(super) struct Reading {
    pub(super) cpu_percent: Option<f64>,
    pub(super) memory: Option<MemoryReading>,
}

pub(super) struct MemoryReading {
    pub(super) percent: f64,
    pub(super) amount: String,
}

pub(super) struct MetricsSampler {
    system: System,
}

impl MetricsSampler {
    pub(super) fn start() -> (Self, Reading) {
        let mut sampler = Self {
            system: System::new(),
        };
        // CPU usage is calculated from the change between two samples.
        sampler.system.refresh_cpu_usage();
        let initial_reading = Reading {
            cpu_percent: None,
            memory: sampler.sample_memory(),
        };
        (sampler, initial_reading)
    }

    pub(super) fn sample(&mut self) -> Reading {
        self.system.refresh_cpu_usage();
        let cpu_percent = f64::from(self.system.global_cpu_usage()).clamp(0.0, 100.0);
        Reading {
            cpu_percent: Some(cpu_percent),
            memory: self.sample_memory(),
        }
    }

    fn sample_memory(&mut self) -> Option<MemoryReading> {
        self.system
            .refresh_memory_specifics(MemoryRefreshKind::new().with_ram());
        memory_reading(self.system.used_memory(), self.system.total_memory())
    }
}

fn memory_reading(used: u64, total: u64) -> Option<MemoryReading> {
    if total == 0 {
        return None;
    }

    let used = used.min(total) as f64;
    let total = total as f64;
    Some(MemoryReading {
        percent: 100.0 * used / total,
        amount: format!("{:.1} / {:.1} GiB", used / GIB, total / GIB),
    })
}

#[cfg(test)]
mod tests {
    use super::memory_reading;

    const BYTES_PER_GIB: u64 = 1 << 30;

    #[test]
    fn reports_memory_percentage_and_amount_in_gib() {
        let used = BYTES_PER_GIB + BYTES_PER_GIB / 2;
        let reading = memory_reading(used, 4 * BYTES_PER_GIB).unwrap();

        assert_eq!(reading.percent, 37.5);
        assert_eq!(reading.amount, "1.5 / 4.0 GiB");
    }

    #[test]
    fn omits_memory_reading_when_total_is_unavailable() {
        assert!(memory_reading(BYTES_PER_GIB, 0).is_none());
    }

    #[test]
    fn caps_reported_memory_usage_at_total_capacity() {
        let reading = memory_reading(5 * BYTES_PER_GIB, 4 * BYTES_PER_GIB).unwrap();

        assert_eq!(reading.percent, 100.0);
        assert_eq!(reading.amount, "4.0 / 4.0 GiB");
    }
}
