use std::sync::mpsc;
use std::thread;

pub const SAMPLE_RATE: u32 = 48000;
pub const CHANNELS: u16 = 2;
pub const BITS_PER_SAMPLE: u16 = 16;
pub const FRAMES_PER_CHUNK: usize = 960;
pub const BYTES_PER_FRAME: usize = 4;
pub const CHUNK_BYTES: usize = FRAMES_PER_CHUNK * BYTES_PER_FRAME;

pub struct AudioCapture {
    running: bool,
}

impl AudioCapture {
    pub fn new() -> Self {
        Self { running: false }
    }

    pub fn start(&mut self, tx: mpsc::Sender<Vec<u8>>) -> Result<(), String> {
        if self.running {
            return Ok(());
        }
        self.running = true;

        thread::spawn(move || {
            if let Err(e) = capture_loop(tx) {
                eprintln!("Audio capture error: {}", e);
            }
        });

        Ok(())
    }

    pub fn stop(&mut self) {
        self.running = false;
    }
}

#[cfg(target_os = "windows")]
fn capture_loop(tx: mpsc::Sender<Vec<u8>>) -> Result<(), String> {
    use wasapi::*;

    initialize_mta().map_err(|e| format!("COM init failed: {}", e))?;

    // Get the default render device (speakers) — loopback captures what it plays
    let device = get_default_device(&Direction::Render)
        .map_err(|e| format!("No default render device: {}", e))?;

    let mut audio_client = device
        .get_iaudioclient()
        .map_err(|e| format!("AudioClient failed: {}", e))?;

    // Request 48kHz 16-bit stereo PCM; convert=true lets WASAPI auto-convert
    let wave_format = WaveFormat::new(16, 16, &wasapi::SampleType::Int, 48000, 2, None);

    audio_client
        .initialize_client(&wave_format, 0, &Direction::Capture, &ShareMode::Shared, true)
        .map_err(|e| format!("Initialize client failed: {}", e))?;

    let capture_client = audio_client
        .get_audiocaptureclient()
        .map_err(|e| format!("Capture client failed: {}", e))?;

    audio_client
        .start_stream()
        .map_err(|e| format!("Start stream failed: {}", e))?;

    let mut buffer = Vec::with_capacity(CHUNK_BYTES * 2);
    let mut tmp = vec![0u8; CHUNK_BYTES * 4];

    loop {
        // Wait briefly for data
        thread::sleep(std::time::Duration::from_millis(10));

        match capture_client.get_next_nbr_frames() {
            Ok(Some(0)) => continue,
            Ok(Some(_)) => {}
            Ok(None) => continue,
            Err(_) => continue,
        }

        match capture_client.read_from_device(BYTES_PER_FRAME, &mut tmp) {
            Ok((frames, _flags)) => {
                if frames == 0 {
                    continue;
                }
                let bytes = frames as usize * BYTES_PER_FRAME;
                buffer.extend_from_slice(&tmp[..bytes]);
                while buffer.len() >= CHUNK_BYTES {
                    let chunk: Vec<u8> = buffer.drain(..CHUNK_BYTES).collect();
                    if tx.send(chunk).is_err() {
                        return Ok(());
                    }
                }
            }
            Err(_) => continue,
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn capture_loop(_tx: mpsc::Sender<Vec<u8>>) -> Result<(), String> {
    Err("System audio capture is only supported on Windows".to_string())
}
