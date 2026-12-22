#!/usr/bin/env python3
"""
OCR de ecuaciones matemáticas y resolución con SymPy.
Uso: python ocr_sympy.py <image_path>
Salida: EQUATION:<expression>, SOLUTION:<result>
"""
import sys
import sympy as sp
from sympy.parsing.sympy_parser import parse_expr
from PIL import Image
import pytesseract
import re


def ocr_equation_from_image(image_path):
    """
    Extrae una ecuación matemática de una imagen usando OCR.
    """
    try:
        img = Image.open(image_path)
        custom_config = r'--oem 3 --psm 6'
        raw_text = pytesseract.image_to_string(img, config=custom_config)

        # Limpiar texto para expresiones matemáticas
        clean_text = re.sub(r'[^\w\s\^\(\)\-\+=\.\/xyn]', '', raw_text)

        # Intentar parsear como expresión SymPy
        try:
            expr = parse_expr(clean_text)
            simplified = sp.simplify(expr)
            return str(simplified)
        except Exception:
            # Intentar como ecuación
            if '=' in clean_text:
                try:
                    parts = clean_text.split('=')
                    left = parse_expr(parts[0].strip())
                    right = parse_expr(parts[1].strip())
                    eq = sp.Eq(left, right)
                    return str(eq)
                except Exception:
                    return None
            return None
    except Exception as e:
        print(f"Error OCR: {e}", file=sys.stderr)
        return None


def solve_equation(expr_str):
    """Resuelve una expresión o ecuación."""
    try:
        if '=' in expr_str and 'Eq' not in expr_str:
            left, right = expr_str.split('=')
            left = left.strip()
            right = right.strip()
            var_matches = re.findall(r'[a-zA-Z]', left + right)
            if var_matches:
                var_name = var_matches[0]
                var = sp.Symbol(var_name)
                eq = sp.Eq(parse_expr(left), parse_expr(right))
                solutions = sp.solve(eq, var)
                return str(solutions)
        else:
            expr = parse_expr(expr_str)
            results = []
            if expr.is_number:
                return str(expr)
            for sol in sp.solve(expr):
                results.append(str(sol))
            return ', '.join(results) if results else str(expr)
    except Exception as e:
        print(f"Error al resolver: {e}", file=sys.stderr)
        return "Error de resolución"


def main():
    if len(sys.argv) < 2:
        print("Usage: python ocr_sympy.py <image_path>", file=sys.stderr)
        sys.exit(1)

    image_path = sys.argv[1]

    # OCR de la imagen
    expr = ocr_equation_from_image(image_path)
    if expr:
        print(f"EQUATION:{expr}")
        solution = solve_equation(expr)
        print(f"SOLUTION:{solution}")
    else:
        print("EQUATION:None")
        print("SOLUTION:None")


if __name__ == "__main__":
    main()
