use std::f32;


pub enum Updater<'a> {
    Const(i8),
    Sweep(&'a str, i8, i8)
}


pub trait SysExComposer {
    fn data(&mut self, d: i8);
}


pub struct PairedUpdater {}


fn random_between(min: &i8, max: &i8) -> i8 {
    min + (0.5 + ((max - min) as f32 * rand::random::<f32>())) as i8
}


impl PairedUpdater {
    pub fn update<'a, S: SysExComposer>(&mut self, sys_ex: &mut S, updaters: &'a [Updater]) {
        for u in updaters {
            match u {
                Updater::Const(c) => {
                    sys_ex.data(*c);
                },
                Updater::Sweep(_key, min, max) => {
                    let new_val = random_between(min, max);
                    sys_ex.data(new_val);
                }
            }
        }
    }
}
