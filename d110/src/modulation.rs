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
        let params = json::parse(r#"
            {"envFilterDepth": 0.95}
        "#).unwrap();
        for u in updaters {
            match u {
                Updater::Const(c) => {
                    sys_ex.data(*c);
                },
                Updater::Sweep(key, min, max) => {
                    if params.has_key(*key) {
                        let coeff: f32 = params[*key].as_f32().unwrap();
                        let new_val: f32 = ((*min as f32) * (1.0 - coeff)) + (coeff * (*max as f32));
                        sys_ex.data((new_val + 0.5) as i8);
                        println!("setting {} to {} using coeff {} in range {} to {}", key, new_val, coeff, min, max);
                    } else {
                        let new_val = random_between(min, max);
                        sys_ex.data(new_val);
                    }
                }
            }
        }
    }
}
