mod audio;
mod qr;
mod server;

use audio::{AudioCapture, CHUNK_BYTES, SAMPLE_RATE, CHANNELS};
use eframe::egui;
use local_ip_address::local_ip;
use std::sync::mpsc;
use tokio::sync::mpsc as tokio_mpsc;
use uuid::Uuid;

struct AudioStreamApp {
    capture: AudioCapture,
    running: bool,
    port: u16,
    token: String,
    qr_data: String,
    local_ip: String,
    status: String,
    audio_tx: Option<mpsc::Sender<Vec<u8>>>,
    chunk_count: u64,
}

impl AudioStreamApp {
    fn new() -> Self {
        let token = Uuid::new_v4().to_string();
        let port = 7878u16;
        let ip = local_ip().map(|ip| ip.to_string()).unwrap_or_else(|_| "127.0.0.1".to_string());
        let qr_data = qr::generate_qr_data(&ip, port, &token);
        Self {
            capture: AudioCapture::new(),
            running: false,
            port,
            token,
            qr_data,
            local_ip: ip,
            status: "Idle".to_string(),
            audio_tx: None,
            chunk_count: 0,
        }
    }
}

impl eframe::App for AudioStreamApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Audio Stream Desktop");
            ui.label(format!("Local IP: {}", self.local_ip));
            ui.label(format!("Port: {}", self.port));
            ui.label(format!("Status: {}", self.status));
            ui.label(format!("Chunks sent: {}", self.chunk_count));

            ui.separator();
            ui.label("Scan this QR code with the iOS app:");
            // Render QR code as a grid of rectangles
            if let Ok(code) = qrcode::QrCode::new(self.qr_data.as_bytes()) {
                let colors = code.to_colors();
                let w = code.width();
                let module_size = 4.0f32;
                let quiet = 4;
                let total = (w + quiet * 2) as f32 * module_size;
                let (rect, _response) = ui.allocate_exact_size(
                    egui::vec2(total, total),
                    egui::Sense::hover(),
                );
                let painter = ui.painter_at(rect);
                // background (quiet zone)
                painter.rect_filled(rect, 0.0, egui::Color32::WHITE);
                for y in 0..w {
                    for x in 0..w {
                        let idx = y * w + x;
                        let is_dark = colors[idx] == qrcode::Color::Dark;
                        if is_dark {
                            let px = rect.min.x + (x + quiet) as f32 * module_size;
                            let py = rect.min.y + (y + quiet) as f32 * module_size;
                            painter.rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(px, py),
                                    egui::vec2(module_size, module_size),
                                ),
                                0.0,
                                egui::Color32::BLACK,
                            );
                        }
                    }
                }
            } else {
                ui.monospace(&self.qr_data);
            }

            ui.separator();
            if self.running {
                if ui.button("Stop Streaming").clicked() {
                    self.capture.stop();
                    self.running = false;
                    self.status = "Stopped".to_string();
                }
            } else {
                if ui.button("Start Streaming").clicked() {
                    let (tx, rx) = mpsc::channel::<Vec<u8>>();
                    self.audio_tx = Some(tx.clone());
                    if let Err(e) = self.capture.start(tx) {
                        self.status = format!("Capture error: {}", e);
                    } else {
                        self.running = true;
                        self.status = "Streaming".to_string();
                        // Spawn tokio server
                        let port = self.port;
                        let token = self.token.clone();
                        let (async_tx, async_rx) = tokio_mpsc::channel::<Vec<u8>>(64);
                        // Bridge std mpsc -> tokio mpsc
                        std::thread::spawn(move || {
                            while let Ok(chunk) = rx.recv() {
                                if async_tx.blocking_send(chunk).is_err() {
                                    break;
                                }
                            }
                        });
                        std::thread::spawn(move || {
                            let rt = tokio::runtime::Runtime::new().unwrap();
                            rt.block_on(async {
                                let server = server::AudioServer::new(port, token);
                                server.run(async_rx).await;
                            });
                        });
                    }
                }
            }

            ui.separator();
            ui.label(format!(
                "Format: {}Hz, {}-bit, {} ch",
                SAMPLE_RATE, 16, CHANNELS
            ));
            ui.label(format!("Chunk size: {} bytes (~20ms)", CHUNK_BYTES));
        });
        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([480.0, 600.0])
            .with_title("Audio Stream Desktop"),
        ..Default::default()
    };
    eframe::run_native(
        "Audio Stream Desktop",
        options,
        Box::new(|_cc| Ok(Box::new(AudioStreamApp::new()))),
    )
}
