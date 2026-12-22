use eframe::egui;
use eframe::egui::viewport::WindowLevel;
use serde::Deserialize;
use std::process::Command;
use std::time::{Duration, SystemTime};

#[derive(Deserialize, Debug)]
struct ChromeTab {
    #[allow(dead_code)]
    id: String,
    #[allow(dead_code)]
    title: String,
    url: String,
    #[serde(rename = "webSocketDebuggerUrl")]
    #[allow(dead_code)]
    web_socket_debugger_url: Option<String>,
}

#[derive(Clone, Debug)]
struct MathProblem {
    #[allow(dead_code)]
    image_path: String,
    equation: String,
    solution: String,
    timestamp: u64,
}

struct SparxApp {
    status: String,
    detected_url: String,
    is_running: bool,
    last_solution: Option<MathProblem>,
    last_error: String,
    iteration_count: u32,
}

impl Default for SparxApp {
    fn default() -> Self {
        Self {
            status: "Esperando Chrome... Inicia Chrome con: --remote-debugging-port=9222".to_string(),
            detected_url: "Ninguna pestaña detectada".to_string(),
            is_running: false,
            last_solution: None,
            last_error: String::new(),
            iteration_count: 0,
        }
    }
}

impl eframe::App for SparxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Always-on-top
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical(|ui| {
                // Header
                ui.add_space(12.0);
                ui.label(egui::RichText::new("🚀 Sparx").size(20.0));
                ui.label(egui::RichText::new("Resolver v1.0").size(16.0).italics());
                ui.add_space(20.0);

                // Status background
                ui.add_space(8.0);
                let status_color = if self.status.contains("Error") || self.status.contains("Falló") || self.status.contains("❌") {
                    egui::Color32::LIGHT_RED
                } else if self.status.contains("✅") || self.status.contains("detectado") {
                    egui::Color32::LIGHT_GREEN
                } else {
                    egui::Color32::LIGHT_GRAY
                };

                // Estado con fondo
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("📊 Estado:").strong());
                    ui.label(egui::RichText::new(&self.status).color(status_color));
                });

                ui.add_space(8.0);

                if self.detected_url != "Ninguna pestaña detectada" {
                    ui.label(egui::RichText::new(format!("🔗 {}", self.detected_url)).color(egui::Color32::BLUE));
                }

                ui.add_space(16.0);

                // Last solution card
                if let Some(ref sol) = self.last_solution {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("📝 Última ecuación:").strong());
                    });
                    ui.label(egui::RichText::new(format!("   {}", sol.equation)).color(egui::Color32::YELLOW));
                    ui.label(egui::RichText::new(format!("   Solución: {}", sol.solution)).color(egui::Color32::GREEN));
                    ui.label(egui::RichText::new(format!("   Tiempo: {}", format_timestamp(sol.timestamp))).color(egui::Color32::GRAY));
                    ui.add_space(12.0);
                }

                // Buttons
                let running_color = if self.is_running {
                    egui::Color32::RED
                } else {
                    egui::Color32::GREEN
                };

                if ui
                    .add_sized(
                        [180.0, 44.0],
                        egui::Button::new(if self.is_running {
                            egui::RichText::new("⏹️ PARAR").color(running_color)
                        } else {
                            egui::RichText::new("▶️ ACTIVAR").color(running_color)
                        }),
                    )
                    .clicked()
                {
                    self.is_running = !self.is_running;
                    if self.is_running {
                        self.status = "Auto-resolviendo...".to_string();
                        self.iteration_count = 0;
                    } else {
                        self.status = "Detenido".to_string();
                    }
                }

                ui.add_space(12.0);

                if ui
                    .add_sized(
                        [180.0, 44.0],
                        egui::Button::new(egui::RichText::new("🔎 DETECTAR CHROME").color(egui::Color32::BLUE)),
                    )
                    .clicked()
                {
                    match check_chrome_tabs() {
                        Ok(tabs) => {
                            if let Some(tab) = tabs.iter().find(|t| t.url.contains("sparx")) {
                                self.detected_url = tab.url.clone();
                                self.status = "✅ Sparx detectado!".to_string();
                            } else if let Some(tab) = tabs.first() {
                                self.detected_url = tab.url.clone();
                                self.status = "Chrome conectado".to_string();
                            } else {
                                self.status = "Pestañas detectables".to_string();
                            }
                        }
                        Err(e) => {
                            self.status = format!("Error: {}", e);
                            self.last_error = e.to_string();
                        }
                    }
                }

                ui.add_space(12.0);

                // Manual solve button
                if ui
                    .add_sized(
                        [180.0, 44.0],
                        egui::Button::new(egui::RichText::new("📸 CAPTURAR Y SOLUCIONAR").color(egui::Color32::from_rgb(255, 165, 0))),
                    )
                    .clicked()
                {
                    if let Some(problem) = run_ocr_solve() {
                        self.last_solution = Some(problem);
                        self.status = "✅ Solución generada".to_string();
                    } else {
                        self.status = "❌ Falló OCR".to_string();
                    }
                }

                ui.add_space(12.0);

                // Mode indicator with badge
                let mode_color = if self.is_running {
                    egui::Color32::GREEN
                } else {
                    egui::Color32::YELLOW
                };
                ui.label(egui::RichText::new(format!(
                    "🔧 Modo: {}",
                    if self.is_running { "⚡ Automático" } else { "🛑 Manual" }
                )).color(mode_color));

                ui.label(egui::RichText::new(format!("🔢 Iteraciones: {}", self.iteration_count)).color(egui::Color32::GRAY));

                ui.add_space(25.0);

                // Instructions
                egui::CollapsingHeader::new("ℹ️ Instrucciones")
                    .default_open(false)
                    .show(ui, |ui| {
                        ui.label("1. Inicia Chrome con modo debug:");
                        ui.code("chrome.exe --remote-debugging-port=9222");
                        ui.label("2. Navega a Sparx Mathematics.");
                        ui.label("3. ACTIVAR hará resolución automática");
                        ui.label("4. CAPTURAR solucionará la ecuación actual");
                    });

                // Error display
                if !self.last_error.is_empty() {
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new(format!("⚠️ Error: {}", self.last_error)).color(egui::Color32::RED));
                    self.last_error = String::new();
                }
            });
        });

        // Auto-refresh cuando está activo
        if self.is_running {
            ctx.request_repaint_after(std::time::Duration::from_millis(1000));

            // Increment iteration counter for display
            self.iteration_count += 1;
        }
    }
}

fn check_chrome_tabs() -> Result<Vec<ChromeTab>, Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(2))
        .build()?;
    let res = client.get("http://localhost:9222/json").send()?;
    let tabs: Vec<ChromeTab> = res.json()?;
    Ok(tabs)
}

fn run_ocr_solve() -> Option<MathProblem> {
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(Duration::from_secs(0))
        .as_secs();

    let image_path = format!("capture_{}.png", timestamp);

    // Run capture script first
    let capture_result = Command::new("python")
        .arg("screenshot_capture.py")
        .arg(&image_path)
        .output();

    if capture_result.is_err() {
        return None;
    }

    // Run OCR and solve script
    let ocr_output = Command::new("python")
        .arg("ocr_sympy.py")
        .arg(&image_path)
        .output();

    let output_str = match ocr_output {
        Ok(o) => String::from_utf8_lossy(&o.stdout).to_string(),
        Err(_) => return None,
    };

    let mut equation = "No se pudo extraer".to_string();
    let mut solution = "Sin resolver".to_string();

    for line in output_str.lines() {
        if line.starts_with("EQUATION:") {
            equation = line.trim_start_matches("EQUATION:").to_string();
        } else if line.starts_with("SOLUTION:") {
            solution = line.trim_start_matches("SOLUTION:").to_string();
        }
    }

    if equation == "None" || equation.is_empty() {
        equation = "No se pudo extraer".to_string();
        solution = "OCR fallido".to_string();
    }

    Some(MathProblem {
        image_path,
        equation,
        solution,
        timestamp,
    })
}

fn format_timestamp(ts: u64) -> String {
    let dt = chrono::DateTime::from_timestamp(ts as i64, 0);
    dt.map(|d| d.format("%H:%M:%S").to_string())
        .unwrap_or_else(|| format!("{:?}", ts))
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([480.0, 520.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "Sparx Resolver",
        options,
        Box::new(|_cc| Ok(Box::<SparxApp>::default())),
    )
}