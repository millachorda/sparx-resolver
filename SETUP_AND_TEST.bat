@echo off
setlocal

echo ============================================
echo Sparx Resolver - Setup y Verificacion
echo ============================================
echo.

echo 1. Verificando Tesseract OCR...
where tesseract >nul 2>&1
if errorlevel 1 (
    echo ERROR: Tesseract no encontrado. Instala desde:
    echo   https://github.com/UB-Mannheim/tesseract/wiki
    echo   O ejecuta: choco install tesseract -y
) else (
    echo OK: Tesseract encontrado
)

echo.
echo 2. Verificando Python y dependencias...
python -c "import sympy, pytesseract, PIL, pyautogui" 2>nul
if errorlevel 1 (
    echo WARNING: Algunas dependencias Python faltan
    echo Ejecuta: pip install sympy pytesseract pillow pyautogui eframe
) else (
    echo OK: Todas las dependencias Python instaladas
)

echo.
echo 3. Verificando ejecutable Rust...
if exist "target\release\sparx_resolver_rust.exe" (
    for %%A in ("target\release\sparx_resolver_rust.exe") do (
        echo OK: Executable encontrado - %%~zA bytes
    )
) else (
    echo ERROR: Ejecutable no encontrado en target\release\
    echo Ejecuta: cargo build --release
)

echo.
echo 4. Verificando Chrome DevTools...
echo Necesitas iniciar Chrome con: --remote-debugging-port=9222
echo.
echo 5. Para probar:
echo    a. Inicia Chrome con el comando arriba
echo    b. Ejecuta target\release\sparx_resolver_rust.exe
echo    c. Haz click en "DETECTAR CHROME"
echo    d. Navega a Sparx Mathematics
echo    e. Usa "CAPTURAR Y SOLUCIONAR"
echo.

echo ============================================
echo Verificacion completada
echo ============================================