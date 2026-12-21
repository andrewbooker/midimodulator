use std::f32;
use std::collections::HashMap;


pub enum Updater<'a> {
    Const(i8),
    Sweep(&'a str, i8, i8)
}


pub trait SysExComposer {
    fn data(&mut self, d: i8);
}


pub struct SweepState {
    pub val: i8, // public so the app can print it
    prev_val: i8,
    freq_hz: f32
}

impl SweepState {
    fn from(val: i8, freq_hz: f32) -> SweepState {
        SweepState {
            val, prev_val: val, freq_hz
        }
    }

    fn updated_from(previous: &SweepState, val: i8) -> SweepState {
        SweepState {
            val, prev_val: previous.val, freq_hz: previous.freq_hz
        }
    }
}

impl Clone for SweepState {
    fn clone(&self) -> Self {
        SweepState { val: self.val, prev_val: self.prev_val, freq_hz: self.freq_hz }
    }
}


pub trait StepInterval {
    fn interval(&self) -> f32;
}

pub struct PairedUpdater<'a> {
    pub sweep_state: HashMap::<String, SweepState>,
    interval: &'a dyn StepInterval
}

fn random_between(min: u64, max: u64) -> u64 {
    min + (0.5 + ((max - min) as f32 * rand::random::<f32>())) as u64
}

impl PairedUpdater<'_> {
    const ALTERNATOR: &'static str = "alternator";
    const ALTERNATOR_MAX: i8 = 99;

    fn random_frequency() -> f32 {
        let r = rand::random::<f64>();
        0.01 + (r / 100.0) as f32
    }

    fn random_between(min: i8, max: i8) -> i8 {
        min + (0.5 + ((max - min) as f32 * rand::random::<f32>())) as i8
    }

    fn next_val_from(interval: &dyn StepInterval, freq_hz: f32, min: i8, max: i8) -> i8 {
        let dt = interval.interval();
        let ang_freq = freq_hz * 2.0 * f32::consts::PI as f32;
        (min as f32 + ((max as f32 - min as f32) * 0.5 * (1.0 + (dt * 0.001 * ang_freq).cos()))).round() as i8
    }

    pub fn new(interval: &dyn StepInterval) -> PairedUpdater<'_> {
        let mut p = PairedUpdater {
            sweep_state: HashMap::<String, SweepState>::new(),
            interval
        };
        p.sweep_state.insert(PairedUpdater::ALTERNATOR.to_string(), SweepState::from(PairedUpdater::random_between(0, PairedUpdater::ALTERNATOR_MAX), PairedUpdater::random_frequency()));
        p
    }

    pub fn sweep_alternator(&mut self) {
        let v = self.sweep_state.get_mut(&PairedUpdater::ALTERNATOR.to_string()).unwrap();
        let nv = PairedUpdater::next_val_from(&*self.interval, v.freq_hz, 0, PairedUpdater::ALTERNATOR_MAX);
        *v = SweepState::updated_from(&v, nv);
    }

    pub fn update<'a, S: SysExComposer>(
        &mut self,
        sys_ex: &mut S,
        updaters: &'a [Updater],
        prefix: Option<&str>)
    {
        for u in updaters {
            match u {
                Updater::Const(c) => {
                    sys_ex.data(*c);
                },
                Updater::Sweep(key, min, max) => {
                    let s = if prefix.is_none() { String::from(*key) } else { [prefix.unwrap(), *key].join("_") };

                    let state_val = self.sweep_state.entry(s).or_insert(SweepState::from(*max, PairedUpdater::random_frequency()));
                    //let new_val = PairedUpdater::next_val_from(&*self.interval, state_val.freq_hz, *min, *max);
                    //*state_val = SweepState::updated_from(&state_val, new_val);

                    let new_val = random_between(*min as u64, *max as u64);
                    sys_ex.data(new_val.try_into().unwrap());
                }
            }
        }
    }
}
