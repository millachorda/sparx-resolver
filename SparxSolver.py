#!/usr/bin/env python3
"""Sparx Resolver - Auto solve Sparx Mathematics exercises."""

import sys
import os
import time
import random
import logging
from pathlib import Path

# Configurar logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(levelname)s - %(message)s',
    handlers=[
        logging.FileHandler('sparx_resolver.log'),
        logging.StreamHandler(sys.stdout)
    ]
)
logger = logging.getLogger(__name__)

# Añadir paths para PyInstaller
def resource_path(relative_path):
    """ Get absolute path to resource, works for dev and for PyInstaller """
    try:
        base_path = sys._MEIPASS
    except Exception:
        base_path = os.path.abspath(os.path.dirname(__file__))
    return os.path.join(base_path, relative_path)

def main():
    """Punto de entrada principal."""
    logger.info("=== Sparx Resolver iniciado ===")
    logger.info(f"Modo: {'Compilado (.exe)' if getattr(sys, 'frozen', False) else 'Script Python'}")

    try:
        # Mostrar información de bienvenida
        print("""
╔═══════════════════════════════════════════════════════════════╗
║         SPARX RESOLVER - Auto Solver v1.0                     ║
║         Plataforma: Sparx Mathematics                         ║
╚═══════════════════════════════════════════════════════════════╝
""")

        # Verificar Chrome disponible
        if not chrome_available():
            logger.warning("Chrome no detectado - algunas funciones limitarán")

        # Bucle principal
        while True:
            print("\n1. Capturar problema actual")
            print("2. Resolver con SymPy")
            print("3. Auto-solve (bucle continuo)")
            print("4. Salir")

            choice = input("\nSelecciona opción: ").strip()

            if choice == "1":
                capture_problem()
            elif choice == "2":
                solve_with_sympy()
            elif choice == "3":
                auto_solve_loop()
            elif choice == "4":
                logger.info("Saliendo...")
                break
            else:
                print("Opción no válida")

    except KeyboardInterrupt:
        logger.info("Interrumpido por usuario")
    except Exception as e:
        logger.error(f"Error fatal: {e}", exc_info=True)
        print(f"\nError: {e}")

def chrome_available():
    """Verificar si Chrome está disponible."""
    try:
        import subprocess
        result = subprocess.run(['where', 'chrome'], capture_output=True, text=True)
        return result.returncode == 0
    except:
        return False

def capture_problem():
    """Capturar problema actual de la pantalla."""
    try:
        import pyautogui
        print("📸 Capturando pantalla...")
        # Capturar región donde suele aparecer el problema
        screenshot = pyautogui.screenshot(region=(100, 100, 800, 600))

        # Guardar captura
        timestamp = int(time.time())
        filename = f"capture_{timestamp}.png"
        screenshot.save(filename)

        print(f"✅ Captura guardada: {filename}")
        logger.info(f"Captura guardada: {filename}")

        # Intentar OCR
        try:
            import pytesseract
            text = pytesseract.image_to_string(filename)
            if text.strip():
                print("\n📝 Texto detectado:")
                print(text[:500])
                logger.info(f"Texto OCR: {text[:200]}")
            else:
                print("⚠️ No se detectó texto legible")
        except Exception as e:
            logger.warning(f"OCR error: {e}")
            print("⚠️ OCR no disponible")

    except Exception as e:
        logger.error(f"Error en captura: {e}", exc_info=True)
        print(f"❌ Error capturando: {e}")

def solve_with_sympy():
    """Resolver problema con SymPy."""
    try:
        import sympy as sp

        print("⚙️ Motor SymPy activado")
        print("Ingresa la ecuación o problema (o escribe 'exit' para cancelar):")

        equation = input("> ").strip()

        if equation.lower() == 'exit':
            return

        # Intentar parsear como expresión SymPy
        x = sp.Symbol('x')

        # Limpieza básica
        equation = equation.replace('^', '**')
        equation = equation.replace('√', 'sqrt')

        try:
            # Parsear la ecuación
            expr = sp.sympify(equation)
            print(f"\n📊 Ecuación detectada: {expr}")

            # Resolver si es ecuación = 0
            if '=' in equation.lower():
                # Separa LHS y RHS
                parts = equation.lower().split('=')
                lhs = sp.sympify(parts[0])
                rhs = sp.sympify(parts[1])
                solution = sp.solve(lhs - rhs, x)
                print(f"🔍 Solución: {solution}")
            else:
                # Simple expansión/factorización
                print(f"🔍 Expansión: {sp.expand(expr)}")
                print(f"🔍 Factorización: {sp.factor(expr)}")

            # Mostrar pasos
            print("\n📝 Pasos sugeridos:")
            print(f"  1. Identificar tipo de ecuación")
            print(f"  2. Aplicar operaciones algebraicas")
            print(f"  3. Aislar la variable")
            print(f"  4. Verificar solución")

        except sympy.SympifyError:
            print("⚠️ No pude parsear la ecuación. Intenta con formato estándar:")
            print("   - x+5=3")
            print("   - x**2 - 9")
            print("   - sqrt(x) + 2")
        except Exception as e:
            logger.error(f"Error SymPy: {e}", exc_info=True)
            print(f"❌ Error: {e}")

    except ImportError:
        print("❌ SymPy no instalado. Ejecuta: pip install sympy")
    except Exception as e:
        logger.error(f"Error en solver: {e}", exc_info=True)
        print(f"❌ Error: {e}")

def auto_solve_loop():
    """Bucle automático continuo."""
    print("🔄 Iniciando bucle auto-solve...")
    print("Presiona Ctrl+C para detener")

    try:
        while True:
            # Capturar problema
            capture_problem()

            # Pequeña espera
            time.sleep(2)

            # Verificar si hay nueva pregunta (heurística simple)
            print("⏳ Esperando siguiente pregunta...")
            time.sleep(3)

    except KeyboardInterrupt:
        print("\n⏹️ Bucle detenido por usuario")

if __name__ == "__main__":
    main()