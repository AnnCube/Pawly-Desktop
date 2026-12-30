//! A quiet bed of sound, separate from one-shot effects so waking never cuts off a meow.
use super::*;
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Arc,
};

const WAV: &[u8] = include_bytes!("../assets/sleep-purr.wav");
#[cfg(any(test, not(target_os = "macos")))]
const RATE: usize = 24000;
#[cfg(any(test, not(target_os = "macos")))]
const BLOCK: usize = RATE / 40;

pub fn enabled(cfg: &Value) -> bool {
    cfg["sleepPurr"] != false
}

fn level(cfg: &Value, sleeping: bool, preview: bool) -> f32 {
    if yes(cfg, "sounds") && (preview || (sleeping && enabled(cfg))) {
        num(cfg, "soundVolume", 0.5).clamp(0., 1.) as f32 * 0.65
    } else {
        0.
    }
}

#[derive(Default)]
pub struct Player {
    target: Option<Arc<AtomicU32>>,
}
impl Player {
    pub fn update(&mut self, cfg: &Value, sleeping: bool, preview: bool) {
        let gain = level(cfg, sleeping, preview);
        if gain == 0. {
            if let Some(t) = self.target.take() {
                t.store(0, Ordering::Relaxed);
            }
        } else if let Some(t) = &self.target {
            t.store(gain.to_bits(), Ordering::Relaxed);
        } else {
            let t = Arc::new(AtomicU32::new(gain.to_bits()));
            self.target = Some(t.clone());
            std::thread::spawn(move || stream(t));
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        if let Some(t) = self.target.take() {
            t.store(0, Ordering::Relaxed);
        }
    }
}

#[cfg(any(test, not(target_os = "macos")))]
#[derive(Default)]
struct Loop {
    offset: usize,
    gain: f32,
}
#[cfg(any(test, not(target_os = "macos")))]
impl Loop {
    fn fill(&mut self, out: &mut [i16], target: f32) -> bool {
        if target == 0. && self.gain == 0. {
            return false;
        }
        let pcm = &WAV[44..];
        let end = if target == 0. {
            (self.gain - 0.07).max(0.)
        } else {
            self.gain + (target - self.gain) * 0.08
        };
        let step = (end - self.gain) / out.len() as f32;
        for (i, sample) in out.iter_mut().enumerate() {
            let raw = i16::from_le_bytes([pcm[self.offset], pcm[self.offset + 1]]);
            *sample = (raw as f32 * (self.gain + step * (i + 1) as f32)) as i16;
            self.offset = (self.offset + 2) % pcm.len();
        }
        self.gain = end;
        true
    }
}

#[cfg(windows)]
fn stream(target: Arc<AtomicU32>) {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Media::Audio::*;
    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 1,
        nSamplesPerSec: RATE as u32,
        nAvgBytesPerSec: (RATE * 2) as u32,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    let mut device = std::ptr::null_mut();
    let size = size_of::<WAVEHDR>() as u32;
    let mut audio = Loop::default();
    // Keep the three blocks and headers at stable addresses until the driver
    // returns each header. A queued block is never mutated or reused.
    unsafe {
        if waveOutOpen(&mut device, WAVE_MAPPER, &format, 0, 0, 0) != 0 {
            return;
        }
        let mut headers: [WAVEHDR; 3] = zeroed();
        let mut buffers = [[0i16; BLOCK]; 3];
        let mut queued = [false; 3];
        let mut i = 0;
        loop {
            let header = std::ptr::addr_of_mut!(headers[i]);
            if queued[i] {
                match waveOutUnprepareHeader(device, header, size) {
                    WAVERR_STILLPLAYING => {
                        std::thread::sleep(Duration::from_millis(5));
                        continue;
                    }
                    0 => queued[i] = false,
                    _ => break,
                }
            }
            if !audio.fill(
                &mut buffers[i],
                f32::from_bits(target.load(Ordering::Relaxed)),
            ) {
                break;
            }
            *header = zeroed();
            (*header).lpData = buffers[i].as_mut_ptr().cast();
            (*header).dwBufferLength = (BLOCK * 2) as u32;
            if waveOutPrepareHeader(device, header, size) != 0 {
                break;
            }
            queued[i] = true;
            if waveOutWrite(device, header, size) != 0 {
                break;
            }
            i = (i + 1) % 3;
        }
        for i in 0..3 {
            if queued[i] {
                while waveOutUnprepareHeader(device, std::ptr::addr_of_mut!(headers[i]), size)
                    == WAVERR_STILLPLAYING
                {
                    std::thread::sleep(Duration::from_millis(5));
                }
            }
        }
        waveOutClose(device);
    }
}

#[cfg(target_os = "macos")]
fn stream(target: Arc<AtomicU32>) {
    objc2::rc::autoreleasepool(|_| {
        let Some(sound) = unix::mac::sound(WAV) else {
            return;
        };
        sound.setLoops(true);
        sound.setVolume(0.);
        if !sound.play() {
            return;
        }
        let mut gain = 0.;
        loop {
            let goal = f32::from_bits(target.load(Ordering::Relaxed));
            gain += (goal - gain) * if goal == 0. { 0.45 } else { 0.08 };
            if goal == 0. && gain < 0.001 {
                break;
            }
            sound.setVolume(gain);
            std::thread::sleep(Duration::from_millis(25));
        }
        sound.stop();
    });
}

#[cfg(target_os = "linux")]
fn stream(target: Arc<AtomicU32>) {
    let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
        return;
    };
    let Ok(sink) = rodio::Sink::try_new(&handle) else {
        return;
    };
    let mut audio = Loop::default();
    let mut samples = [0; BLOCK];
    while audio.fill(&mut samples, f32::from_bits(target.load(Ordering::Relaxed))) {
        sink.append(rodio::buffer::SamplesBuffer::new(
            1,
            RATE as u32,
            samples.to_vec(),
        ));
        while sink.len() >= 3 {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    sink.sleep_until_end();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn purr_only_during_sleep_or_preview() {
        let mut cfg = json!({"sounds":true});
        assert_eq!(level(&cfg, false, false), 0.);
        assert!(level(&cfg, true, false) > 0.);
        cfg["sleepPurr"] = false.into();
        assert_eq!(level(&cfg, true, false), 0.);
        assert!(level(&cfg, false, true) > 0.);
        cfg["sounds"] = false.into();
        assert_eq!(level(&cfg, true, true), 0.);
    }
    #[test]
    #[ignore = "requires an audio device"]
    fn device_stream_starts_and_stops() {
        let target = Arc::new(AtomicU32::new(0.000001_f32.to_bits()));
        let t = target.clone();
        let handle = std::thread::spawn(move || stream(t));
        std::thread::sleep(Duration::from_millis(600));
        assert!(!handle.is_finished(), "no working audio stream");
        target.store(0, Ordering::Relaxed);
        for _ in 0..40 {
            if handle.is_finished() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        assert!(handle.is_finished());
        handle.join().unwrap();
    }
    #[test]
    fn seamless_loop_and_fade() {
        assert_eq!(&WAV[24..28], &(RATE as u32).to_le_bytes());
        assert_eq!(&WAV[36..40], b"data");
        let mut audio = Loop::default();
        let mut block = [0; BLOCK];
        for _ in 0..(WAV.len() - 44) / (2 * BLOCK) {
            assert!(audio.fill(&mut block, 0.5));
        }
        assert_eq!(audio.offset, 0);
        let last = block[BLOCK - 1];
        audio.fill(&mut block, 0.5);
        assert!(last.abs_diff(block[0]) < 100);
        for _ in 0..12 {
            audio.fill(&mut block, 0.);
        }
        assert!(!audio.fill(&mut block, 0.));
        assert_eq!(block[BLOCK - 1], 0);
    }
}
