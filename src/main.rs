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

#[derive(Clone, Debug)]
struct Task {
    name: String,
    url: String,
    description: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct AppSettings {
    region_x: i32,
    region_y: i32,
    region_w: i32,
    region_h: i32,
    always_on_top: bool,
    selected_task_index: usize,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            region_x: 100,
            region_y: 100,
            region_w: 800,
            region_h: 300,
            always_on_top: true,
            selected_task_index: 0,
        }
    }
}

#[derive(PartialEq)]
enum AppTab {
    Home,
    Settings,
}

struct SparxApp {
    status: String,
    detected_url: String,
    is_running: bool,
    last_solution: Option<MathProblem>,
    #[allow(dead_code)]
    last_error: String,
    iteration_count: u32,
    settings: AppSettings,
    current_tab: AppTab,
    tasks: Vec<Task>,
    show_task_selector: bool,
}

impl Default for SparxApp {
    fn default() -> Self {
        let mut tasks = Vec::new();
        tasks.push(Task {
            name: "Google".to_string(),
            url: "https://www.google.com".to_string(),
            description: "Búsqueda general".to_string(),
        });
        tasks.push(Task {
            name: "Sparx Maths".to_string(),
            url: "https://www.sparxmaths.uk".to_string(),
            description: "Plataforma de matemáticas".to_string(),
        });

        Self {
            status: "Esperando Chrome...".to_string(),
            detected_url: "Ninguna pestaña detectada".to_string(),
            is_running: false,
            last_solution: None,
            last_error: String::new(),
            iteration_count: 0,
            settings: AppSettings::default(),
            current_tab: AppTab::Home,
            tasks,
            show_task_selector: false,
        }
    }
}

impl eframe::App for SparxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.settings.always_on_top {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));
        } else {
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(WindowLevel::Normal));
        }

        // Modern dark style
        let mut visuals = egui::Visuals::dark();
        visuals.widgets.noninteractive.rounding = 8.0.into();
        visuals.widgets.inactive.rounding = 8.0.into();
        visuals.widgets.hovered.rounding = 8.0.into();
        visuals.widgets.active.rounding = 8.0.into();
        ctx.set_visuals(visuals);

        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.current_tab, AppTab::Home, "🏠 Inicio");
                ui.selectable_value(&mut self.current_tab, AppTab::Settings, "⚙️ Ajustes");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("v1.1").small().color(egui::Color32::GRAY));
                });
            });
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            match self.current_tab {
                AppTab::Home => self.ui_home(ui),
                AppTab::Settings => self.ui_settings(ui),
            }
        });

        if self.is_running {
            ctx.request_repaint_after(Duration::from_millis(1000));
            self.iteration_count += 1;
        }
    }
}

impl SparxApp {
    fn ui_home(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("🚀 Sparx Resolver").size(24.0).strong());
            ui.add_space(16.0);

            // Status Card
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    let status_color = if self.status.contains("Error") || self.status.contains("❌") {
                        egui::Color32::from_rgb(255, 100, 100)
                    } else if self.status.contains("✅") {
                        egui::Color32::from_rgb(100, 255, 100)
                    } else {
                        egui::Color32::from_rgb(200, 200, 200)
                    };
                    ui.label("Estado:");
                    ui.label(egui::RichText::new(&self.status).color(status_color).strong());
                });
                if self.detected_url != "Ninguna pestaña detectada" {
                    ui.small(format!("URL: {}", self.detected_url));
                }
            });

            ui.add_space(16.0);

            // Main Action
            let btn_text = if self.is_running { "⏹️ DETENER AUTO" } else { "▶️ INICIAR AUTO" };
            let btn_color = if self.is_running {
                egui::Color32::from_rgb(200, 50, 50)
            } else {
                egui::Color32::from_rgb(50, 150, 50)
            };

            if ui.add_sized([ui.available_width(), 48.0], egui::Button::new(egui::RichText::new(btn_text).size(18.0).color(egui::Color32::WHITE)).fill(btn_color)).clicked() {
                self.is_running = !self.is_running;
                if self.is_running {
                    self.show_task_selector = true;
                    self.open_chrome_tabs();
                } else {
                    self.status = "Detenido".to_string();
                }
            }

            // Task Selector (shown when starting auto)
            if self.show_task_selector {
                ui.add_space(8.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("📋 Selecciona el deber a resolver:").strong());
                        ui.add_space(4.0);
                        egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                            for (idx, task) in self.tasks.iter().enumerate() {
                                let is_selected = idx == self.settings.selected_task_index;
                                let resp = ui.selectable_label(is_selected, format!("{} - {}", task.name, task.description));
                                if resp.clicked() {
                                    self.settings.selected_task_index = idx;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            if ui.button("✅ Confirmar y resolver").clicked() {
                                self.show_task_selector = false;
                                self.start_auto_solve();
                            }
                            if ui.button("❌ Cancelar").clicked() {
                                self.show_task_selector = false;
                                self.is_running = false;
                                self.status = "Cancelado".to_string();
                            }
                        });
                    });
                });
            }

            ui.add_space(8.0);

            ui.horizontal(|ui| {
                if ui.add_sized([ui.available_width()/2.0 - 4.0, 40.0], egui::Button::new("🔎 DETECTAR CHROME")).clicked() {
                    self.detect_chrome();
                }
                if ui.add_sized([ui.available_width()/2.0 - 4.0, 40.0], egui::Button::new("📸 MANUAL SOLVE")).clicked() {
                    self.manual_solve();
                }
            });

            ui.add_space(16.0);

            // Result Display
            if let Some(ref sol) = self.last_solution {
                egui::Frame::canvas(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.vertical(|ui| {
                        ui.label(egui::RichText::new("Última Solución:").strong());
                        ui.separator();
                        ui.label(egui::RichText::new(&sol.equation).color(egui::Color32::LIGHT_BLUE).monospace());
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(&sol.solution).size(20.0).color(egui::Color32::GREEN).strong());
                        ui.small(format!("Hace {}", format_timestamp(sol.timestamp)));
                    });
                });
            }
        });
    }

    fn ui_settings(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            ui.add_space(8.0);
            ui.heading("⚙️ Configuración");
            ui.separator();
            ui.add_space(12.0);

            ui.group(|ui| {
                ui.label(egui::RichText::new("Región de Captura").strong());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label("X:"); ui.add(egui::DragValue::new(&mut self.settings.region_x));
                    ui.label("Y:"); ui.add(egui::DragValue::new(&mut self.settings.region_y));
                });
                ui.horizontal(|ui| {
                    ui.label("W:"); ui.add(egui::DragValue::new(&mut self.settings.region_w));
                    ui.label("H:"); ui.add(egui::DragValue::new(&mut self.settings.region_h));
                });
                ui.small("Ajusta estos valores para que la captura cubra la ecuación.");
            });

            ui.add_space(12.0);

            ui.checkbox(&mut self.settings.always_on_top, "Mantener siempre al frente");

            ui.add_space(20.0);
            if ui.button("Restablecer Valores").clicked() {
                self.settings = AppSettings::default();
            }
        });
    }

    fn detect_chrome(&mut self) {
        match check_chrome_tabs() {
            Ok(tabs) => {
                if let Some(tab) = tabs.iter().find(|t| t.url.contains("sparx")) {
                    self.detected_url = tab.url.clone();
                    self.status = "✅ Sparx detectado!".to_string();
                } else if let Some(tab) = tabs.first() {
                    self.detected_url = tab.url.clone();
                    self.status = "Chrome conectado".to_string();
                } else {
                    self.status = "Chrome abierto (sin pestañas)".to_string();
                }
            }
            Err(e) => {
                self.status = format!("Error detect: {}", e);
            }
        }
    }

    fn manual_solve(&mut self) {
        self.status = "Capturando...".to_string();
        if let Some(problem) = run_ocr_solve(&self.settings) {
            self.last_solution = Some(problem);
            self.status = "✅ Solución lista".to_string();
        } else {
            self.status = "❌ Falló captura/OCR".to_string();
        }
    }

    fn open_chrome_tabs(&mut self) {
        self.status = "Abriendo Chrome...".to_string();

        let username = std::env::var("USERNAME").unwrap_or_default();
        let chrome_paths = [
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            &format!(r"C:\Users\{}\AppData\Local\Google\Chrome\Application\chrome.exe", username),
        ];

        if let Some(exe) = chrome_paths.iter().find(|p| std::path::Path::new(p).exists()) {
            // Open Google and Sparx Maths
            let urls = vec!["https://www.google.com", "https://www.sparxmaths.uk"];

            for url in urls {
                let _ = Command::new(exe)
                    .arg("--remote-debugging-port=9222")
                    .arg("--new-window")
                    .arg(url)
                    .spawn();
                std::thread::sleep(Duration::from_millis(500));
            }

            self.status = "✅ Chrome abierto con Google y Sparx Maths".to_string();
        } else {
            self.status = "❌ Chrome no encontrado en rutas estándar".to_string();
        }
    }

    fn start_auto_solve(&mut self) {
        if self.tasks.is_empty() {
            self.status = "❌ No hay tareas configuradas".to_string();
            self.is_running = false;
            return;
        }

        let task_name = self.tasks[self.settings.selected_task_index].name.clone();
        self.status = format!("🔄 Resolviendo: {}...", task_name);

        // Navigate to the task URL if it's a specific Sparx assignment
        let task_url = self.tasks[self.settings.selected_task_index].url.clone();
        if task_url.contains("sparx") && task_url != "https://www.sparxmaths.uk" {
            self.navigate_to_url(&task_url);
        }

        // Run the OCR solve
        if let Some(problem) = run_ocr_solve(&self.settings) {
            self.last_solution = Some(problem);
            self.status = "✅ Solución lista".to_string();
        } else {
            self.status = "❌ Falló captura/OCR".to_string();
        }
    }

    fn navigate_to_url(&mut self, url: &str) {
        if let Ok(tabs) = check_chrome_tabs() {
            for tab in tabs {
                if tab.url.contains("sparx") || tab.url.contains("google") {
                    // Try to navigate this tab via CDP
                    if let Some(ws_url) = tab.web_socket_debugger_url {
                        let _ = Command::new("python")
                            .arg("-c")
                            .arg(format!(r#"
import asyncio, json, websockets

async def navigate():
    try:
        async with websockets.connect("{}") as ws:
            await ws.send(json.dumps({{
                "id": 1,
                "method": "Page.navigate",
                "params": {{"url": "{}"}}
            }}))
            await ws.recv()
    except:
        pass

asyncio.run(navigate())
"#, ws_url, url))
                            .output();
                        return;
                    }
                }
            }
        }
        // Fallback: open new tab
        let chrome_paths = [
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            &format!(r"C:\Users\{}\AppData\Local\Google\Chrome\Application\chrome.exe", std::env::var("USERNAME").unwrap_or_default()),
        ];
        if let Some(exe) = chrome_paths.iter().find(|p| std::path::Path::new(p).exists()) {
            let _ = Command::new(exe).arg("--remote-debugging-port=9222").arg(url).spawn();
        }
    }
}

fn check_chrome_tabs() -> Result<Vec<ChromeTab>, Box<dyn std::error::Error>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(1))
        .build()?;
    let res = client.get("http://localhost:9222/json").send()?;
    let tabs: Vec<ChromeTab> = res.json()?;
    Ok(tabs)
}

fn run_ocr_solve(settings: &AppSettings) -> Option<MathProblem> {
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(Duration::from_secs(0))
        .as_secs();

    let image_path = format!("capture_{}.png", timestamp);

    // Run capture script with region
    let capture_result = Command::new("python")
        .arg("screenshot_capture.py")
        .arg(&image_path)
        .arg(settings.region_x.to_string())
        .arg(settings.region_y.to_string())
        .arg(settings.region_w.to_string())
        .arg(settings.region_h.to_string())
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
        return None;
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
            .with_inner_size([400.0, 500.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Sparx Resolver",
        options,
        Box::new(|_cc| Ok(Box::<SparxApp>::default())),
    )
}