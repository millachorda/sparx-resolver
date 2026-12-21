# Arquitectura Interna de Sparx Resolver

## Componentes principales

### 1. Interfaz de Usuario (UI)
- Ventana minimalista con tkinter/PyQt
- Botón "Iniciar Solución"
- Estado actual (conectando, extrayendo, resolviendo, completo)
- Visualización de la solución paso a paso
- Registro de logs

### 2. Automatización del Navegador (Browser Automation)
- Se conecta a Chrome existente mediante debugging port: `--remote-debugging-port=9222`
- O abre una nueva instancia de Chrome con Selenium
- Inyecta scripts de contenido para capturar el DOM de la pregunta
- Detecta cuándo una nueva pregunta se ha cargado

### 3. Extracción de Contenido (Content Extraction)
- **Texto:** Parseo del DOM para extraer el enunciado de la pregunta
- **Fórmulas:** Detección de MathJax, KaTeX o imágenes de ecuaciones
- **Imágenes:** Captura de pantalla de diagramas y figuras
- **Opciones:** En preguntas de opción múltiple, extrae todas las respuestas

### 4. Motor de Resolución (Solving Engine)
- **Álgebra / Aritmética:** SymPy para resolución simbólica exacta
- **Geometría:** Algoritmos geométricos básicos
- **Problemas textuales:** LLM / Reglas heurísticas de parseo
- **Generación de Bookwork Codes:** Sparx a veces pide códigos de comprobación de apuntes

### 5. Inyección / Relleno de Respuestas
- Simula interacción humana (tecleo gradual, clics con delay aleatorio)
- Validación antes de enviar

## Flujo de Ejecución

```
[Usuario ejecuta .exe]
         │
         ▼
[Verificar Chrome abierto]
         │
    ┌────┴────┐
 [Sí]        [No]
    │          │
    │          ▼
    │    [Abrir Chrome]
    │          │
    └────┬─────┘
         ▼
[Detectar página de Sparx]
         │
         ▼
[Loop de Preguntas]
   ├─► Capturar pregunta (texto + imagen)
   ├─► Resolver matemáticamente
   ├─► Mostrar solución al usuario
   ├─► (Opcional) Auto-rellenar respuesta
   └─► Esperar siguiente pregunta
```
