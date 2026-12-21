#!/usr/bin/env python3
"""
Captura de pantalla para extraer problemas matemáticos.
Requiere: pip install pyautogui pillow
"""
import pyautogui
import time
from pathlib import Path

def capture_math_problem(output_path="math_problem.png",
                         x=100, y=100, width=800, height=300):
    """
    Captura una región específica de la pantalla donde está el problema.
    """
    print(f"Capturando pantalla en {time.time():.0f}...")
    time.sleep(1)

    screenshot = pyautogui.screenshot(region=(x, y, width, height))
    screenshot.save(output_path)
    print(f"Guardado: {output_path}")
    return Path(output_path)

if __name__ == "__main__":
    print("Módulo de captura listo.")
