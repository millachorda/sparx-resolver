#!/usr/bin/env python3
"""
Resolución completa: OCR de ecuaciones matemáticas con SymPy.
Requiere: pip install pytesseract pillow tesseract-ocr (instalar tesseract en el sistema)
"""
import sympy as sp
from sympy.parsing.sympy_parser import parse_expr
from PIL import Image
import pytesseract
import re

def ocr_equation_from_image(image_path):
    """
    Extrae una ecuación matemática de una imagen usando OCR.
    Ideal para capturas de problemas de libros, pantallas, etc.
    """
    print(f"\n--- OCR de imagen: {image_path} ---")

    # Configurar pytesseract para reconocer ecuaciones
    # --psm 6 asume bloque de texto, --oem 3 es LSTM
    custom_config = r'--oem 3 --psm 6'

    # Leer imagen y preprocesar para mejor OCR
    img = Image.open(image_path)

    # OCR principal
    raw_text = pytesseract.image_to_string(img, config=custom_config)
    print(f"Texto OCR crudo: {raw_text}")

    # Limpiar y normalizar el texto para expresiones matemáticas
    # Eliminar caracteres no matemáticos excesivos
    clean_text = re.sub(r'[^\w\s\^\(\)\-\+=\.\/xyn]', '', raw_text)
    print(f"Texto limpio: {clean_text}")

    # Intentar parsear como expresión SymPy
    try:
        expr = parse_expr(clean_text)
        simplified = sp.simplify(expr)
        print(f"Expresión Simplificada: {simplified}")
        return simplified
    except Exception as e:
        print(f"Error al parsear: {e}")
        print("Texto no pudo convertirse a expresión simbólica.")
        # Intentar extraer la variable principal
        var_match = re.search(r'[a-zA-Z]', clean_text)
        if var_match:
            var = sp.Symbol(var_match.group())
            try:
                # Parse solo números si hay = sign
                if '=' in clean_text:
                    parts = clean_text.split('=')
                    left = parse_expr(parts[0].strip())
                    right = parse_expr(parts[1].strip())
                    eq = sp.Eq(left, right)
                    solutions = sp.solve(eq, var)
                    print(f"Soluciones para {var}: {solutions}")
                    return solutions
            except:
                pass
        return None

def solve_extracted_equation(expr_str):
    """Resuelve una expresión después de extraerla del OCR."""
    print(f"\n--- Resolviendo expresión extraída: {expr_str} ---")
    try:
        if '=' in expr_str:
            left, right = expr_str.split('=')
            eq = sp.Eq(parse_expr(left.strip()), parse_expr(right.strip()))
            symbols = eq.free_symbols
            if symbols:
                var = list(symbols)[0]
                solutions = sp.solve(eq, var)
                print(f"Variable: {var}, Soluciones: {solutions}")
                return solutions
        else:
            # Simplificar si no es ecuación
            expr = parse_expr(expr_str)
            simplified = sp.simplify(expr)
            expanded = sp.expand(expr)
            print(f"Simplificado: {simplified}")
            print(f"Expandido: {expanded}")
            return simplified
    except Exception as e:
        print(f"Error: {e}")
        return None

if __name__ == "__main__":
    # Ejemplo directo con SymPy (no requiere OCR ni tesseract instalado)
    print("=== Ejemplos de SymPy ===")
    solve_extracted_equation("x**2 - 9 = 0")
    solve_extracted_equation("2*x + 4 = 10")
    solve_extracted_equation("x**2 + 5*x + 6")

    print("\n=== NOTA SOBRE OCR ===")
    print("Para usar OCR real, instala tesseract-ocr en tu sistema:")
    print("  Windows: choco install tesseract o descarga del installer")
    print("  macOS: brew install tesseract")
    print("  Linux: apt-get install tesseract-ocr")
    print("Luego: pip install pytesseract")
    print("Ejemplo OCR: ocr_equation_from_image('problem.png')")
