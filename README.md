# Sparx Resolver - Auto Solver

**⚠️ AVISO LEGAL:** Este proyecto es solo con fines educativos. Usar esta herramienta para evitar el aprendizaje genuino viola los Términos de Servicio de Sparx y las normas académicas.

## Descripción
Aplicación .exe que automatiza la resolución de ejercicios de Sparx Mathematics abriendo Google Chrome, detectando la página de ejercicios y resolviendo problemas paso a paso.

## Características
- **Auto-login** en Sparx con tus credenciales
- **Detección automática** de problemas matemáticos
- **Resolución paso a paso** con explicaciones
- **Generación de screenshots** de soluciones
- **Todo en un .exe** - sin instalación adicional

## Requisitos previos
1. Tener cuenta en Sparx Mathematics
2. Google Chrome instalado
3. Tener cookies de sesión activas (o credenciales)

## Uso
1. Ejecutar `SparxSolver.exe`
2. Iniciar sesión si es necesario
3. Navegar a cualquier ejercicio de Sparx
4. Clic en "Resolver problema"
5. Ver solución paso a paso

## Estructura del proyecto
```
Sparx-resolver/
├── src/              # Código fuente Python
├── assets/           # Recursos (iconos, plantillas)
├── build/            # Archivos de compilación
├── requirements.txt  # Dependencias Python
├── SparxSolver.spec  # Configuración PyInstaller
└── README.md
```

## Tecnología
- **Python 3.11** + **PyInstaller** (todo en .exe)
- **Selenium WebDriver** para automatización Chrome
- **OpenCV** para detección de problemas
- **SymPy** para álgebra y cálculo simbólico
- **Tesseract OCR** + **MathOCR** para ecuaciones
- **PyTesseract** para reconocimiento de texto

## Building from source
```bash
pip install -r requirements.txt
pyinstaller SparxSolver.spec
```

## ⚠️ Limitaciones
- Algunos tipos de problemas requieren interpretación humana
- Las pruebas de razonamiento pueden no resolverse automáticamente
- Sparx puede actualizar su estructura y romper la automatización

## License
 Educational use only - MIT License