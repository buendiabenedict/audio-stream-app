use std::sync::mpsc;
use std::thread;
use std::collections::VecDeque;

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

    // Default render device (speakers) + init as Capture => loopback
    let device = get_default_device(&Direction::Render)
        .map_err(|e| format!("No default render device: {}", e))?;

    let mut audio_client = device
        .get_iaudioclient()
        .map_err(|e| format!("AudioClient failed: {}", e))?;

    let desired_format = WaveFormat::new(16, 16, &wasapi::SampleType::Int, 48000, 2, None);
    let blockalign = desired_format.get_blockalign() as usize;

    let (_def_time, min_time) = audio_client
        .get_periods()
        .map_err(|e| format!("Get periods failed: {}", e))?;

    audio_client
        .initialize_client(&desired_format, min_time as i64, &Direction::Capture, &ShareMode::Shared, true)
        .map_err(|e| format!("Initialize client failed: {}", e))?;

    let h_event = audio_client
        .set_get_eventhandle()
        .map_err(|e| format!("Event handle failed: {}", e))?;

    let capture_client = audio_client
        .get_audiocaptureclient()
        .map_err(|e| format!("Capture client failed: {}", e))?;

    audio_client
        .start_stream()
        .map_err(|e| format!("Start stream failed: {}", e))?;

    let mut sample_queue: VecDeque<u8> = VecDeque::with_capacity(CHUNK_BYTES * 4);

    loop {
        while sample_queue.len() >= CHUNK_BYTES {
            let mut chunk = vec![0u8; CHUNK_BYTES];
            for element in chunk.iter_mut() {
                *element = sample_queue.pop_front().unwrap();
            }
            if tx.send(chunk).is_err() {
                let _ = audio_client.stop_stream();
                return Ok(());
            }
        }

        if let Err(_) = capture_client.read_from_device_to_deque(blockalign, &mut sample_queue) {
            // ignore read errors, retry
        }

        if h_event.wait_for_event(1000).is_err() {
            // timeout, continue polling
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn capture_loop(_tx: mpsc::Sender<Vec<u8>>) -> Result<(), String> {
    Err("System audio capture is only supported on Windows".to_string())
}
