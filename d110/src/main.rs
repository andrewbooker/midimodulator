extern crate libc;

mod midi;
mod d110;
mod utils;
mod modulation;


use crate::d110::{
    init_d110,
    init_timbre,
    set_up_tone,
    PARTIAL_SPEC,
    D110SysEx
};



use crate::modulation::{
    PairedUpdater,
    StepInterval,
};


use crate::midi::{MidiMessage, MidiOut, MidiOutDevices};
use std::{
    thread,
    time::Duration,
    sync::{mpsc, mpsc::{Sender, Receiver}}
};



struct FixedEquivalentMillisInterval {
    int: u32
}

impl FixedEquivalentMillisInterval {
    fn new(int: u32) -> FixedEquivalentMillisInterval {
        FixedEquivalentMillisInterval {
            int
        }
    }
}

impl StepInterval for FixedEquivalentMillisInterval {
    fn interval(&self) -> f32 {
        self.int as f32
    }
}



const NUM_D110_PARTS: usize = 6;


struct PartSender {
    number: u8
}

impl PartSender {
    fn init(&self, d110_midi_out: &mut MidiOut) {
        println!("sending timbre {}", self.number);
        d110_midi_out.send_sys_ex(&init_timbre(self.number).to_send());

        let tone: &mut D110SysEx = &mut set_up_tone(self.number);
        println!("intitialising part {}", self.number);
        d110_midi_out.send_sys_ex(&tone.to_send());
        println!("D110 init sent");

        let count: u32 = 1;
        let interval = FixedEquivalentMillisInterval::new(1000 * count);
        let mut updater = PairedUpdater::new(&interval);

        let prefixes = ["A_1", "B_3", "C_2", "D_4"];
        for p in prefixes {
            updater.update(tone, &PARTIAL_SPEC, Some(&*format!("tone{}_partial{}", self.number - 1, p)));
        }

        updater.sweep_alternator();
        d110_midi_out.send_sys_ex(&tone.to_send());
    }


    fn send(&self, d110_midi_out: &mut MidiOut, note: u8, durMillis: u64) {
        println!("Sending {} to {} for {}ms", note, self.number, durMillis);
        let channel = self.number - 1;
        let on = MidiMessage::note_on(channel, note, 100);
        d110_midi_out.send(&on);
        thread::sleep(Duration::from_millis(durMillis));
        let off = MidiMessage::note_off(channel, note);
        d110_midi_out.send(&off);
    }
}


fn random_between(min: u64, max: u64) -> u64 {
    min + (0.5 + ((max - min) as f32 * rand::random::<f32>())) as u64
}


fn main() {
    let d110_number = MidiOutDevices::index_of("USB MIDI").unwrap();
    println!("D110 port {}", d110_number);
    
    let mut d110_midi_out = MidiOut::using_device(d110_number);
    let d110_init = init_d110();
    d110_midi_out.send_sys_ex(&d110_init.to_send());

    let sender1 = PartSender { number: 1 };
    let sender2 = PartSender { number: 2 };
    let sender3 = PartSender { number: 3 };
    let sender4 = PartSender { number: 4 };
    let sender5 = PartSender { number: 5 };
    let sender6 = PartSender { number: 6 };
    let senders = [&sender1, &sender2, &sender3, &sender4, &sender5, &sender6];
    let notes = [69, 71, 72, 74, 76, 79];

    for s in senders {
        s.init(&mut d110_midi_out);
    }

    for i in 0..NUM_D110_PARTS {
        senders[i].send(&mut d110_midi_out, notes[i], random_between(500, 4000));
    }

    let (cmd_stop_tx, cmd_stop_rx) = mpsc::channel();

    thread::spawn(move || {
        let g = getch::Getch::new();
        loop {
            let c: u8 = g.getch().unwrap();
            match c as char {
                'q' => {
                    cmd_stop_tx.send(()).unwrap();
                    break;
                },
                _ => {}
            }
        }
    });
    loop {
        match cmd_stop_rx.try_recv() {
            Ok(_) => {
                println!("Stopping...");
                break;
            },
            _ => {}
        }
    }
}
