#!/usr/bin/env python3
"""
Captura de pantalla para extraer problemas matemáticos.
Requiere: pip install pyautogui pillow
Uso: python screenshot_capture.py <output_path>
"""
import sys
import pyautogui
import time
from pathlib import Path


def main():
    if len(sys.argv) < 2:
        output_path = f"capture_{int(time.time())}.png"
    else:
        output_path = sys.argv[1]

    # Pequeño delay para que el usuario pueda cambiar de ventana
    time.sleep(0.5)

    screenshot = pyautogui.screenshot(region=(100, 100, 800, 300))
    screenshot.save(output_path)
    print(f"CAPTURED:{output_path}")


if __name__ == "__main__":
    main()
