#!/usr/bin/env python3
"""Sparx Resolver - Auto solve Sparx Mathematics exercises with GUI HUD."""

import sys
import os
import time
import random
import logging
import threading
import platform
from pathlib import Path

import tkinter as tk
from tkinter import scrolledtext, messagebox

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

def resource_path(relative_path):
    """ Get absolute path to resource, works for dev and for PyInstaller """
    try:
        base_path = sys._MEIPASS
    except Exception:
        base_path = os.path.abspath(os.path.dirname(__file__))
    return os.path.join(base_path, relative_path)

class SparxSolverApp:
    def __init__(self, root):
        self.root = root
        self.root.title("Sparx Solver HUD")
        self.root.geometry("500x400")
        self.root.resizable(False, False)
        self.root.attributes('-topmost', True)

        self.auto_solving = False

        # UI Elements
        self.title_label = tk.Label(root, text="Sparx Solver HUD v1.0", font=("Arial", 16, "bold"))
        self.title_label.pack(pady=10)

        self.status_label = tk.Label(root, text="Estado: Inactivo", font=("Arial", 10))
        self.status_label.pack()

        self.log_area = scrolledtext.ScrolledText(root, height=15, width=50)
        self.log_area.pack(pady=5, fill=tk.X, padx=10)

        self.btn_frame = tk.Frame(root)
        self.btn_frame.pack(pady=10)

        self.start_btn = tk.Button(self.btn_frame, text="Iniciar Auto-Solve", command=self.start_auto_solve, width=20)
        self.start_btn.pack(side=tk.LEFT, padx=5)

        self.stop_btn = tk.Button(self.btn_frame, text="Detener", command=self.stop_auto_solve, width=20, state=tk.DISABLED)
        self.stop_btn.pack(side=tk.LEFT, padx=5)

        self.solve_btn = tk.Button(root, text="Resolver Ecuación Manual", command=self.manual_solve, width=20)
        self.solve_btn.pack(pady=5)

        self.exit_btn = tk.Button(root, text="Salir", command=self.on_closing, width=20)
        self.exit_btn.pack(pady=5)

        # Protocol for window close
        self.root.protocol("WM_DELETE_WINDOW", self.on_closing)

    def log_msg(self, msg):
        """Add message to log area (thread-safe)"""
        def append():
            self.log_area.insert(tk.END, msg + "\n")
            self.log_area.see(tk.END)
        self.root.after(0, append)

    def start_auto_solve(self):
        self.auto_solving = True
        self.start_btn.config(state=tk.DISABLED)
        self.stop_btn.config(state=tk.NORMAL)
        self.status_label.config(text="Estado: Auto-solve activo")
        self.log_msg("▶ Auto-solve iniciado en hilo separado")

        # Run in separate thread so UI stays responsive
        thread = threading.Thread(target=self.auto_solve_loop, daemon=True)
        thread.start()

    def stop_auto_solve(self):
        self.auto_solving = False
        self.start_btn.config(state=tk.NORMAL)
        self.stop_btn.config(state=tk.DISABLED)
        self.status_label.config(text="Estado: Inactivo")
        self.log_msg("⏹️ Auto-solve detenido")

    def on_closing(self):
        self.auto_solving = False
        self.root.destroy()

    def auto_solve_loop(self):
        """Bucle automático continuo - runs in separate thread"""
        self.log_msg("🔄 Iniciando bucle auto-solve...")
        self.log_msg("⚠️ Captura de pantalla y OCR en progreso - Chrome abierto recomendado")

        iteration = 0
        from screenshot_capture import capture_math_problem
        from ocr_sympy import ocr_equation_from_image
        from solve_sympy import solve_equation

        while self.auto_solving:
            iteration += 1
            self.log_msg(f"--- Iteración {iteration} ---")

            # Capture screenshot of Sparx page region
            self.log_msg("📸 Capturando región de pantalla...")
            try:
                capture_path = capture_math_problem(
                    output_path=f"tmp_problem_{iteration}.png",
                    x=100, y=100, width=800, height=300
                )
                self.log_msg(f"📸 Captura guardada: {capture_path}")
            except Exception as e:
                self.log_msg(f"❌ Error al capturar: {e}")
                for _ in range(30):
                    if not self.auto_solving:
                        break
                    time.sleep(0.1)
                continue

            # OCR to extract equation
            self.log_msg("🔍 Ejecutando OCR...")
            try:
                expr = ocr_equation_from_image(capture_path)
                if expr is None:
                    self.log_msg("⚠️ OCR no pudo extraer ecuación - intentando siguiente iteración")
                    for _ in range(30):
                        if not self.auto_solving:
                            break
                        time.sleep(0.1)
                    continue
                self.log_msg(f"📝 Ecuación extraída: {expr}")
            except Exception as e:
                self.log_msg(f"❌ Error en OCR: {e}")
                for _ in range(30):
                    if not self.auto_solving:
                        break
                    time.sleep(0.1)
                continue

            # Solve with SymPy
            self.log_msg("⚙️ Resolviendo con SymPy...")
            try:
                solution = solve_equation(str(expr))
                if solution is not None:
                    self.log_msg(f"✅ Solución: {solution}")
                else:
                    self.log_msg("⚠️ No se pudo obtener solución")
            except Exception as e:
                self.log_msg(f"❌ Error al resolver: {e}")
            # Borrar captura después de resolver
            try:
                import os
                if os.path.exists(capture_path):
                    os.remove(capture_path)
                    self.log_msg("🗑️ Captura borrada después de resolver")
            except:
                pass

            # Wait before next iteration
            self.log_msg("⏳ Esperando siguiente pregunta...")
            for _ in range(30):  # ~3 seconds total
                if not self.auto_solving:
                    break
                time.sleep(0.1)

        self.root.after(0, self.stop_auto_solve)
        self.log_msg("⏹️ Bucle detenido")

    def manual_solve(self):
        """Open dialog to solve equation manually"""
        solve_win = tk.Toplevel(self.root)
        solve_win.title("Resolver Ecuación")
        solve_win.geometry("400x300")

        tk.Label(solve_win, text="Ingresa la ecuación:").pack(pady=5)

        eq_entry = tk.Text(solve_win, height=3, width=40)
        eq_entry.pack(pady=5)
        eq_entry.insert("1.0", "x**2 - 5*x + 6")  # default example

        def solve():
            equation = eq_entry.get("1.0", "end-1c").strip()
            if not equation:
                messagebox.showwarning("Advertencia", "Por favor ingresa una ecuación")
                return

            self.log_msg(f"🔢 Ecuación: {equation}")

            try:
                import sympy as sp
                x = sp.Symbol('x')
                equation = equation.replace('^', '**')
                equation = equation.replace('√', 'sqrt')

                expr = sp.sympify(equation)
                self.log_msg(f"📊 Parseado: {expr}")

                if '=' in equation.lower():
                    parts = equation.lower().split('=')
                    lhs = sp.sympify(parts[0])
                    rhs = sp.sympify(parts[1])
                    solution = sp.solve(lhs - rhs, x)
                    self.log_msg(f"🔍 Solución: {solution}")
                else:
                    self.log_msg(f"🔍 Expansión: {sp.expand(expr)}")
                    self.log_msg(f"🔍 Factorización: {sp.factor(expr)}")

            except Exception as e:
                self.log_msg(f"❌ Error: {e}")

        solve_btn = tk.Button(solve_win, text="Resolver", command=solve, bg="#4CAF50", fg="white", width=10)
        solve_btn.pack(pady=10)

    def run(self):
        self.root.mainloop()

def main():
    logger.info("=== Sparx Resolver iniciado ===")
    logger.info(f"Modo: {'Compilado (.exe)' if getattr(sys, 'frozen', False) else 'Script Python'}")

    try:
        root = tk.Tk()
        app = SparxSolverApp(root)
        app.run()
    except Exception as e:
        logger.error(f"Error fatal: {e}", exc_info=True)
        print(f"\nError: {e}")

if __name__ == "__main__":
    main()