# Sparx Resolver - Auto Solver

**⚠️ AVISO LEGAL:** Este proyecto es solo con fines educativos. Usar esta herramienta para evitar el aprendizaje genuino viola los Términos de Servicio de Sparx y las normas académicas.

## Descripción
Aplicación .exe que automatiza la detección de pestañas Chrome con Sparx Mathematics usando el DevTools Protocol de Chrome.

## Características
- **HUD minimalista** con modo always-on-top
- **Detección automática** de pestañas Chrome (CDP port 9222)
- **Interfaz en español** con emojis modernos
- **Todo en un .exe** - sin instalación adicional
- **Sin Selenium/ChromeDriver** - uso directo de CDP

## Requisitos previos
1. Google Chrome instalado
2. Iniciar Chrome con: `chrome.exe --remote-debugging-port=9222`
3. Navegar a Sparx Mathematics en la pestaña

## Uso
1. Ejecutar `sparx_resolver_rust.exe`
2. Verificar que Chrome está conectado (verde)
3. Hacer clic en "🔎 DETECTAR CHROME"
4. Clic en "▶️ ACTIVAR" para modo automático

## Estructura del proyecto
```
Sparx-resolver/
├── src/              # Código fuente Rust
├── Cargo.toml        # Dependencias Rust
├── target/           # Build artifacts (exe incluido)
└── README.md
```

## Tecnología
- **Rust** + **eframe/egui 0.28.1** (GUI moderna)
- **reqwest** para llamadas HTTP a Chrome DevTools Protocol
- **serde_json** para parsing JSON
- **Windows-only** (build MSVC)

## Building from source
```bash
cargo build --release
# Output: target/release/sparx_resolver_rust.exe
```

## GitHub Releases
Binarios pre-compilados disponibles en: https://github.com/millachorda/sparx-resolver/releases

## ⚠️ Limitaciones
- Solo detecta URL de pestañas Chrome (no automatiza resolución)
- Requiere Chrome abierto con modo debug
- No almacena cookies ni credenciales

## License
Educational use only - MIT License

## Changelog
### v1.0.0
- HUD más natural y minimalista
- Corregidos warnings del compilador
- Actualización egui 0.28.1
- Botones con emojis modernos