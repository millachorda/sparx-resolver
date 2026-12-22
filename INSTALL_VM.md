# Instalación y Prueba en VM

## Requisitos previos

### 1. Instalar Tesseract OCR
```powershell
choco install tesseract -y
```
O descargar de: https://github.com/UB-Mannheim/tesseract/wiki

### 2. Instalar Python y dependencias
```powershell
pip install pytesseract pillow pyautogui sympy eframe
```

## Archivos entregados

### Ejecutable principal
- `target/release/sparx_resolver_rust.exe` (6.6MB) - HUD principal

### Scripts Python auxiliares
- `ocr_sympy.py` - OCR y resolución con SymPy
- `screenshot_capture.py` - Captura de pantalla
- `solve_sympy.py` - Solución directa de ecuaciones

## Configuración Chrome para detección

Inicia Chrome con modo debug:
```cmd
"C:\Program Files\Google\Chrome\Application\chrome.exe" --remote-debugging-port=9222 --user-data-dir="%TEMP%\chrome_debug"
```

## Uso normal

1. Ejecutar `sparx_resolver_rust.exe`
2. Verificar que Chrome está conectado (botón "DETECTAR CHROME")
3. Navegar a Sparx Mathematics en la pestaña de Chrome
4. Usar "CAPTURAR Y SOLUCIONAR" para resolver problemas

## Solución de problemas

### Chrome no detectado
- Asegurar que Chrome está abierto antes de usar el HUD
- Verificar puerto 9222 está disponible
- Reiniciar Chrome con el flag correcto

### OCR fallido
- Verificar tesseract está en PATH
- Ejecutar manualmente: `python ocr_sympy.py capture_test.png`

### Captura de pantalla vacía
- Ajustar coordenadas en `screenshot_capture.py`
- Region actual: (100, 100, 800, 300)