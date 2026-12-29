use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
    waveOutWrite, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_FORMAT_PCM, WAVE_MAPPER,
};

pub struct SpeakerAudio {
    freq_bits: Arc<AtomicU32>,
    muted: Arc<AtomicBool>,
    shutdown: Arc<AtomicBool>,
}

impl Default for SpeakerAudio {
    fn default() -> Self {
        Self::new()
    }
}

impl SpeakerAudio {
    pub fn new() -> Self {
        let freq_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
        let muted = Arc::new(AtomicBool::new(false));
        let shutdown = Arc::new(AtomicBool::new(false));

        let fb = Arc::clone(&freq_bits);
        let mt = Arc::clone(&muted);
        let sd = Arc::clone(&shutdown);

        thread::spawn(move || {
            run_audio_loop(fb, mt, sd);
        });

        Self {
            freq_bits,
            muted,
            shutdown,
        }
    }

    pub fn update(&self, freq_hz: f32, muted: bool) {
        self.freq_bits.store(freq_hz.to_bits(), Ordering::Relaxed);
        self.muted.store(muted, Ordering::Relaxed);
    }

    pub fn shutdown(&self) {
        self.muted.store(true, Ordering::Relaxed);
        self.freq_bits.store(0.0f32.to_bits(), Ordering::Relaxed);
        self.shutdown.store(true, Ordering::Relaxed);
    }
}

impl Drop for SpeakerAudio {
    fn drop(&mut self) {
        self.shutdown();
    }
}

fn run_audio_loop(freq_bits: Arc<AtomicU32>, muted: Arc<AtomicBool>, shutdown: Arc<AtomicBool>) {
    const SAMPLE_RATE: u32 = 22050;
    const CHUNK_SAMPLES: usize = 512; // ~23ms

    let fmt = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 1,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * 2,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };

    let mut hwo = HWAVEOUT::default();
    let open_res = unsafe { waveOutOpen(Some(&mut hwo), WAVE_MAPPER, &fmt, 0, 0, Default::default()) };
    if open_res != 0 {
        // Silent graceful fallback if no Windows audio device is available
        while !shutdown.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));
        }
        return;
    }

    let mut bufs: [Vec<i16>; 2] = [vec![0i16; CHUNK_SAMPLES], vec![0i16; CHUNK_SAMPLES]];
    let mut hdrs: [WAVEHDR; 2] = unsafe { [std::mem::zeroed(), std::mem::zeroed()] };
    let mut phase: f32 = 0.0;
    let mut idx = 0usize;

    while !shutdown.load(Ordering::Relaxed) {
        let freq = f32::from_bits(freq_bits.load(Ordering::Relaxed));
        let is_muted = muted.load(Ordering::Relaxed);

        if is_muted || freq < 60.0 {
            thread::sleep(Duration::from_millis(25));
            continue;
        }

        // Wait until the next buffer is done (bit 0 = WHDR_DONE) or unqueued
        if (hdrs[idx].dwFlags & 0x0000_0001) == 0 && (hdrs[idx].dwFlags & 0x0000_0002) != 0 {
            thread::sleep(Duration::from_millis(8));
            continue;
        }

        unsafe {
            if (hdrs[idx].dwFlags & 0x0000_0002) != 0 {
                let _ = waveOutUnprepareHeader(hwo, &mut hdrs[idx], std::mem::size_of::<WAVEHDR>() as u32);
            }
        }

        let step = freq / (SAMPLE_RATE as f32);
        for s in bufs[idx].iter_mut() {
            phase = (phase + step).fract();
            *s = if phase < 0.5 { 1800 } else { -1800 };
        }

        hdrs[idx] = WAVEHDR {
            lpData: windows::core::PSTR(bufs[idx].as_mut_ptr() as *mut u8),
            dwBufferLength: (CHUNK_SAMPLES * 2) as u32,
            ..Default::default()
        };

        unsafe {
            let sz = std::mem::size_of::<WAVEHDR>() as u32;
            if waveOutPrepareHeader(hwo, &mut hdrs[idx], sz) == 0 {
                let _ = waveOutWrite(hwo, &mut hdrs[idx], sz);
            }
        }

        idx = (idx + 1) % 2;
        thread::sleep(Duration::from_millis(12));
    }

    unsafe {
        // Stop all queued playback and unprepare headers before closing so waveOutClose
        // never fails with WAVERR_STILLPLAYING or blocks during application exit.
        let _ = waveOutReset(hwo);
        for hdr in &mut hdrs {
            if (hdr.dwFlags & 0x0000_0002) != 0 {
                let _ = waveOutUnprepareHeader(
                    hwo,
                    hdr,
                    std::mem::size_of::<WAVEHDR>() as u32,
                );
            }
        }
        let _ = waveOutClose(hwo);
    }
}
