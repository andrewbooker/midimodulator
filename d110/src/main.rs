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
    sync::{Mutex, mpsc},
    rc::Rc,
    net::TcpListener,
    io::{BufReader, BufRead, Write}
};
use regex::Regex;


fn random_between(min: u64, max: u64) -> u64 {
    min + (0.5 + ((max - min) as f32 * rand::random::<f32>())) as u64
}


fn sometimes() -> bool {
    rand::random::<f32>() > 0.5
}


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
    number: u8,
    pub interval: FixedEquivalentMillisInterval
}

impl PartSender {
    fn new(number: u8) -> PartSender {
        PartSender {
            number: number,
            interval: FixedEquivalentMillisInterval::new(random_between(100, 1000).try_into().unwrap())
        }
    }

    fn init(&self, d110_midi_out: &mut MidiOut) {
        println!("sending timbre {}", self.number);
        d110_midi_out.send_sys_ex(&init_timbre(self.number).to_send());
    }

    fn modulate(&self, d110_midi_out: &mut MidiOut, updater: &mut PairedUpdater) {
        let tone: &mut D110SysEx = &mut set_up_tone(self.number);

        let prefixes = ["A_1", "B_3", "C_2", "D_4"];
        for p in prefixes {
            updater.update(tone, &PARTIAL_SPEC, Some(&*format!("tone{}_partial{}", self.number - 1, p)));
        }

        updater.sweep_alternator();
        d110_midi_out.send_sys_ex(&tone.to_send());
    }
}


fn main() {
    let d110_number = MidiOutDevices::index_of("USB MIDI").unwrap();
    println!("D110 port {}", d110_number);
    
    let d110_midi_out = Mutex::new(MidiOut::using_device(d110_number));
    let d110_init = init_d110();
    d110_midi_out.lock().unwrap().send_sys_ex(&d110_init.to_send());

    let senders: [Rc<PartSender>; NUM_D110_PARTS] = [
        Rc::new(PartSender::new(1)),
        Rc::new(PartSender::new(2)),
        Rc::new(PartSender::new(3)),
        Rc::new(PartSender::new(4)),
        Rc::new(PartSender::new(5)),
        Rc::new(PartSender::new(6))
    ];

    let mut updaters: [PairedUpdater; NUM_D110_PARTS] = [
        PairedUpdater::new(&senders[0].interval),
        PairedUpdater::new(&senders[1].interval),
        PairedUpdater::new(&senders[2].interval),
        PairedUpdater::new(&senders[3].interval),
        PairedUpdater::new(&senders[4].interval),
        PairedUpdater::new(&senders[5].interval)
    ];

    for i in 0..NUM_D110_PARTS {
        let s = &senders[i];
        s.init(&mut d110_midi_out.lock().unwrap());
        s.modulate(&mut d110_midi_out.lock().unwrap(), &mut updaters[i]);
    }

    let (cmd_note_on_tx, cmd_note_on_rx) = mpsc::channel();
    let (cmd_note_off_tx, cmd_note_off_rx) = mpsc::channel();

    thread::spawn(move || {
        let port = 9916;
        let host = format!("0.0.0.0:{port}");
        let listener = TcpListener::bind(host).unwrap();
        println!("tcp listener started on port {}", port);
        
        let mut part: u8 = 0;
        let channels: u8 = NUM_D110_PARTS.try_into().unwrap();
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let buf_reader = BufReader::new(&mut stream);
            let http_request: Vec<_> = buf_reader
                .lines()
                .map(|result| result.unwrap())
                .take_while(|line| !line.is_empty())
                .collect();

            let re = Regex::new(r"^([A-Z]+) /[\?]?([a-z]+)=?([0-9]*)").unwrap();
            for (_, [_, _, value]) in re.captures_iter(&http_request[0]).map(|c| c.extract()) {
                let note = value.parse::<u8>().unwrap() - if sometimes() { 12 } else { 0 };
                let dur_millis = random_between(4000, 8000);
                println!("Playing {} for {}ms", note, dur_millis);
                let note_on = cmd_note_on_tx.clone();
                note_on.send((part, note)).unwrap();
                let status_line = "HTTP/1.1 200 OK";
                let length = 0;
                let response = format!("{status_line}\r\nContent-Type: application/octet-stream\r\nContent-Length: {length}\r\n\r\n");
                stream.write_all(response.as_bytes()).unwrap();
                let note_off = cmd_note_off_tx.clone();
                thread::spawn(move || {
                    thread::sleep(Duration::from_millis(dur_millis));
                    note_off.send((part, note)).unwrap();
                });
            }
            part = (part + 1) % channels;
        }
    });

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
                for i in 0..NUM_D110_PARTS {
                    let channel: u8 = i.try_into().unwrap();
                    let off = MidiMessage::all_off(channel);
                    d110_midi_out.lock().unwrap().send(&off);
                }
                break;
            },
            _ => {}
        }
        match cmd_note_on_rx.try_recv() {
            Ok((channel, note)) => {
                println!("Modulating {}", channel + 1);
                let s = &senders[channel as usize];
                s.modulate(&mut d110_midi_out.lock().unwrap(), &mut updaters[channel as usize]);
                println!("Sending {} on to {}", note, channel + 1);
                let on = MidiMessage::note_on(channel, note, 100);
                d110_midi_out.lock().unwrap().send(&on);
            },
            _ => {}
        }
        match cmd_note_off_rx.try_recv() {
            Ok((channel, note)) => {
                println!("Sending {} off to {}", note, channel + 1);
                let off = MidiMessage::note_off(channel, note);
                d110_midi_out.lock().unwrap().send(&off);
            },
            _ => {}
        }
    }
}
