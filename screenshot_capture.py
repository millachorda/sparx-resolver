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
    if len(sys.argv) < 6:
        output_path = sys.argv[1] if len(sys.argv) > 1 else f"capture_{int(time.time())}.png"
        region = (100, 100, 800, 300)
    else:
        output_path = sys.argv[1]
        region = (int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]))

    # Pequeño delay para que el usuario pueda cambiar de ventana
    time.sleep(0.1)

    screenshot = pyautogui.screenshot(region=region)
    screenshot.save(output_path)
    print(f"CAPTURED:{output_path}")


if __name__ == "__main__":
    main()
