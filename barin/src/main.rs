struct NeuronParams {
    resting_mv: f32,
    threshold_mv: f32,
    reset_mv: f32,
    resistance_mohm: f32,
    tau_ms: f32,
    refractory_ms: f32,
}

struct Neuron {
    params: NeuronParams,
    voltage_mv: f32,
    refractory_remaining_ms: f32,
}

impl Neuron {
    fn new(params: NeuronParams) -> Self {
        Self {
            voltage_mv: params.resting_mv,
            params,
            refractory_remaining_ms: 0.0,
        }
    }

    fn step(&mut self, current_na: f32, dt_ms: f32) -> bool {
        assert!(dt_ms.is_finite() && dt_ms > 0.0);

        let refractory_time = self.refractory_remaining_ms.min(dt_ms);
        self.refractory_remaining_ms -= refractory_time;
        let active_time = dt_ms - refractory_time;
        if active_time == 0.0 {
            return false;
        }

        // Integrate the voltage assuming constant current during this tick.
        let target_mv = self.params.resting_mv + self.params.resistance_mohm * current_na;
        let fraction = -(-active_time / self.params.tau_ms).exp_m1();
        self.voltage_mv += (target_mv - self.voltage_mv) * fraction;

        if self.voltage_mv >= self.params.threshold_mv {
            self.voltage_mv = self.params.reset_mv;
            self.refractory_remaining_ms = self.params.refractory_ms;
            return true;
        }

        false
    }

    fn voltage(&self) -> f32 {
        self.voltage_mv
    }
}

fn main() {
    let mut neuron = Neuron::new(NeuronParams {
        resting_mv: -65.0,
        threshold_mv: -50.0,
        reset_mv: -65.0,
        resistance_mohm: 100.0,
        tau_ms: 10.0,
        refractory_ms: 3.0,
    });

    println!("time_ms,current_na,voltage_mv,spike");
    for tick in 0..40 {
        let current_na = if (5..25).contains(&tick) { 0.3 } else { 0.0 };
        let fired = neuron.step(current_na, 1.0);
        println!(
            "{},{current_na:.2},{:.2},{fired}",
            tick + 1,
            neuron.voltage()
        );
    }
}
