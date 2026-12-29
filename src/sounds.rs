use std::f32::consts::PI;
use std::thread;
use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
    waveOutWrite, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_MAPPER,
};
use crate::poses::Act;
use crate::style::Animal;

pub fn play(act: Act, animal: Animal, volume: f64) {
    let kind = match act {
        Act::LeftPaw | Act::BothPaws => 1,
        Act::RightPaw => 2,
        Act::Roll => 3,
        Act::Purr => 4,
        Act::Fall => 5,
        Act::Meow => 6,
        _ => return,
    };
    let vol = volume.clamp(0.05, 1.0) as f32;
    thread::spawn(move || {
        let samples = synth(kind, animal, vol);
        play_pcm(&samples, 22050);
    });
}

fn synth(kind: u8, animal: Animal, vol: f32) -> Vec<i16> {
    let rate = 22050.0f32;
    let dur = match kind { 1 | 2 => 0.08, 3 => 0.25, 4 => 0.7, 5 => 0.55, _ => 0.36 };
    let n = (rate * dur) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / rate;
        let p = t / dur;
        let env = (p * 12.0).min(1.0) * (1.0 - p).powf(1.4);
        let s = match kind {
            1 | 2 => {
                let f = if kind == 1 { 260.0 } else { 310.0 } * (1.0 - p * 0.5);
                (2.0 * PI * f * t).sin() * env * 0.45
            }
            3 => {
                let f = 220.0 + 340.0 * (p * PI).sin();
                (2.0 * PI * f * t).sin() * env * 0.35
            }
            4 => {
                let mod_f = (2.0 * PI * 26.0 * t).sin() * 0.5 + 0.5;
                (2.0 * PI * 95.0 * t).sin() * mod_f * env * 0.45
            }
            5 => {
                let f = 520.0 * (1.0 - p * 0.75);
                (2.0 * PI * f * t).sin() * env * 0.45
            }
            _ => {
                let base = match animal {
                    Animal::Bear => 160.0,
                    Animal::Dog => 240.0,
                    Animal::Fox => 540.0,
                    Animal::Bunny => 680.0,
                    _ => 420.0,
                };
                let f = base * (0.85 + 0.35 * (p * PI).sin());
                ((2.0 * PI * f * t).sin() + 0.35 * (4.0 * PI * f * t).sin()) * env * 0.4
            }
        };
        out.push((s * vol * 28000.0).clamp(-32000.0, 32000.0) as i16);
    }
    out
}

fn play_pcm(samples: &[i16], rate: u32) {
    unsafe {
        let fmt = WAVEFORMATEX {
            wFormatTag: 1,
            nChannels: 1,
            nSamplesPerSec: rate,
            nAvgBytesPerSec: rate * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut h = HWAVEOUT::default();
        if waveOutOpen(Some(&mut h), WAVE_MAPPER, &fmt, 0, 0, windows::Win32::Media::Audio::MIDI_WAVE_OPEN_TYPE(0)) != 0 { return; }
        let mut hdr = WAVEHDR {
            lpData: windows::core::PSTR(samples.as_ptr() as *mut u8),
            dwBufferLength: (samples.len() * 2) as u32,
            ..Default::default()
        };
        let hdr_size = std::mem::size_of::<WAVEHDR>() as u32;
        if waveOutPrepareHeader(h, &mut hdr, hdr_size) == 0 && waveOutWrite(h, &mut hdr, hdr_size) == 0 {
            let ms = (samples.len() as u64 * 1000 / rate as u64) + 40;
            thread::sleep(std::time::Duration::from_millis(ms));
        }
        let _ = waveOutReset(h);
        let _ = waveOutUnprepareHeader(h, &mut hdr, hdr_size);
        let _ = waveOutClose(h);
    }
}




