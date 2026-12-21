# -*- mode: python ; coding: utf-8 -*-

block_cipher = None

a = Analysis(
    ['SparxSolver.py'],
    pathex=['C:/Users/ikerm/Desktop/Aplicaciones/Sparx resolver'],
    binaries=[],
    datas=[
        # No drivers - webdriver-manager los descarga en runtime
        # Recursos opcionales si los hay
    ],
    hiddenimports=[
        'opencv_python',
        'pyautogui',
        'pygetwindow',
        'pymsgbox',
        'pytesseract',
        'pytweening',
        'pyscreeze',
        'selenium',
        'webdriver_manager',
        'sympy',
        'sympy.core',
        'sympy.core.numbers',
        'sympy.logic',
        'sympy.parsing',
        'sympy.polys',
        'sympy.printing',
        'sympy.sets',
        'sympy.simplify',
        'sympy.solvers',
        'sympy.vector',
        'sympy.matrices',
    ],
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=[],
    win_no_prefer_redirects=False,
    win_private_assemblies=False,
    cipher=block_cipher,
    noarchive=False,
)

pyz = PYZ(a.pure, a.zipped_data, cipher=block_cipher)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.zipfiles,
    a.datas,
    [],
    name='SparxResolver',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    upx_exclude=['opencv_world*.dll', 'tesseract.dll'],
    runtime_tmpdir=None,
    console=True,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
)