use eframe::egui;
use eframe::egui::viewport::WindowLevel;
use serde::Deserialize;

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

struct SparxApp {
    status: String,
    detected_url: String,
    is_running: bool,
    solved_count: u32,
}

impl Default for SparxApp {
    fn default() -> Self {
        Self {
            status: "Esperando Chrome... Inicia Chrome con: --remote-debugging-port=9222".to_string(),
            detected_url: "Ninguna pestaña detectada".to_string(),
            is_running: false,
            solved_count: 0,
        }
    }
}

impl eframe::App for SparxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Always-on-top: usar egui::ViewportCommand
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(WindowLevel::AlwaysOnTop));

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading("🚀 Sparx Solver");
                ui.add_space(20.0);

                // Estado
                ui.label(format!("📊 {}", self.status));
                if self.detected_url != "Ninguna pestaña detectada" {
                    ui.label(format!("🔗 {}", self.detected_url));
                }

                ui.add_space(10.0);
                ui.separator();

                // Contador
                ui.label(format!("✅ Resueltos: {}", self.solved_count));

                ui.add_space(20.0);

                // Botones
                let btn_running = if self.is_running { "⏹️ PARAR" } else { "▶️ ACTIVAR" };
                if ui
                    .add_sized([180.0, 45.0], egui::Button::new(btn_running))
                    .clicked()
                {
                    self.is_running = !self.is_running;
                    if self.is_running {
                        self.status = "Buscando Chrome activo...".to_string();
                    } else {
                        self.status = "Detenido por el usuario".to_string();
                    }
                }

                if ui
                    .add_sized([180.0, 45.0], egui::Button::new("🔎 DETECTAR CHROME"))
                    .clicked()
                {
                    match check_chrome_tabs() {
                        Ok(tabs) => {
                            if let Some(tab) = tabs.iter().find(|t| t.url.contains("sparx")) {
                                self.detected_url = tab.url.clone();
                                self.status = "¡Sparx detectado!".to_string();
                            } else if let Some(tab) = tabs.first() {
                                self.detected_url = tab.url.clone();
                                self.status = "Chrome conectado".to_string();
                            } else {
                                self.status = "Sin pestañas detectables".to_string();
                            }
                        }
                        Err(e) => {
                            self.status = format!("Error: {}", e);
                        }
                    }
                }

                ui.add_space(30.0);

                // Instrucciones
                egui::CollapsingHeader::new("ℹ️ Instrucciones")
                    .show(ui, |ui| {
                        ui.label("1. Abre Chrome con:");
                        ui.code("chrome.exe --remote-debugging-port=9222");
                        ui.label("2. Ve a Sparx Maths.");
                        ui.label("3. Haz clic en ACTIVAR.");
                    });
            });
        });

        // Auto-refresh cuando está activo
        if self.is_running {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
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

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([400.0, 420.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Sparx Resolver",
        options,
        Box::new(|_cc| Ok(Box::<SparxApp>::default())),
    )
}