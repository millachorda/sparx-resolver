#!/usr/bin/env python3
"""
Resolución de ecuaciones matemáticas con SymPy.
"""
import sympy as sp
from sympy.parsing.sympy_parser import parse_expr

def solve_equation(expr_str):
    """Resuelve una ecuación simbólica paso a paso."""
    print(f"\n--- Resolviendo: {expr_str} ---")

    if '=' in expr_str:
        left, right = expr_str.split('=')
        eq = sp.Eq(parse_expr(left.strip()), parse_expr(right.strip()))
        symbols = eq.free_symbols
        if symbols:
            var = list(symbols)[0]
            solutions = sp.solve(eq, var)
            print(f"Variable principal: {var}")
            print(f"Soluciones: {solutions}")
            return solutions
    else:
        expr = parse_expr(expr_str)
        simplified = sp.simplify(expr)
        expanded = sp.expand(expr)
        factored = sp.factor(expr)

        print(f"Simplificado: {simplified}")
        print(f"Expandido: {expanded}")
        print(f"Factorizado: {factored}")
        return simplified

if __name__ == "__main__":
    solve_equation("x**2 - 9 = 0")
    solve_equation("2*x + 4 = 10")
    solve_equation("(x + 2)*(x - 3)")
