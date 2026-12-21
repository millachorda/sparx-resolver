#!/usr/bin/env python3
"""
Generador de pasos de solución detallados para problemas matemáticos.
Integra SymPy, OCR y estructura de respuestas.
"""
import sympy as sp
from sympy.parsing.sympy_parser import parse_expr
import re

def generate_step_by_step_solution(problem_str):
    """
    Genera una solución paso a paso para un problema matemático dado.
    """
    print("=" * 60)
    print("SOLUCIÓN DETALLADA PASO A PASO")
    print("=" * 60)
    print(f"Problema: {problem_str}\n")

    # Detectar si es ecuación o expresión
    if '=' in problem_str:
        print("1. IDENTIFICACIÓN: Se detectó una ecuación con '='\n")

        # Separar ambos lados
        left_str, right_str = problem_str.split('=')
        left_expr = parse_expr(left_str.strip())
        right_expr = parse_expr(right_str.strip())

        print("2. REORGANIZACIÓN: Mover todos los términos al un lado")
        print(f"   Ecuación original: {left_expr} = {right_expr}")
        print(f"   Ecuación reorganizada: {left_expr} - {right_expr} = 0\n")

        # Crear ecuación simbólica
        eq = sp.Eq(left_expr, right_expr)

        print("3. RESOLUCIÓN: Encontrar la variable desconocida")
        symbols = eq.free_symbols
        if symbols:
            var = sorted(symbols, key=str)[0]
            print(f"   Variable principal: {var}")
            print(f"   Todos los símbolos: {symbols}\n")

            print("4. CÁLCULO DE SOLUCIONES:")
            solutions = sp.solve(eq, var)
            print(f"   {var} = {solutions}\n")

            print("5. VERIFICACIÓN:")
            for i, sol in enumerate(solutions, 1):
                # Sustituir y verificar
                verification = eq.subs(var, sol)
                print(f"   Sustituir x={sol}: {left_expr} - {right_expr} = {sp.simplify(verification)}")

        print("6. RESULTADO FINAL:")
        print(f"   x ∈ {solutions}\n")

    else:
        print("1. ENTRADA: Expresión algebraica (sin ecuación)\n")
        expr = parse_expr(problem_str)

        print("2. SIMPLIFICACIÓN:")
        simplified = sp.simplify(expr)
        print(f"   {problem_str} → {simplified}\n")

        print("3. EXPANSIÓN:")
        expanded = sp.expand(expr)
        print(f"   {problem_str} → {expanded}\n")

        print("4. FACTORIZACIÓN:")
        factored = sp.factor(expr)
        print(f"   {problem_str} → {factored}\n")

        print("5. RESULTADO FINAL:")
        print(f"   Forma simplificada: {simplified}")
        print(f"   Forma factorizada: {factored}")

    print("=" * 60)

if __name__ == "__main__":
    # Ejemplos típicos de problemas escolares
    examples = [
        "x**2 - 9 = 0",
        "2*x + 4 = 10",
        "x**2 + 5*x + 6 = 0",
        "(x + 2)*(x - 3)",
        "sin(x)**2 + cos(x)**2",
        "3*x - 7 = 2*x + 5"
    ]

    for ex in examples:
        print(f"\n{'─'*40}")
        print(f"Ejemplo: {ex}")
        print(f"{'─'*40}")
        generate_step_by_step_solution(ex)
        print()
