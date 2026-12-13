#!/usr/bin/env python3
"""Genera CONTEXT.md: mapa compacto y actualizado del workspace Maca Connect."""
import os
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run_git(args):
    try:
        return subprocess.check_output(["git", *args], cwd=ROOT, text=True, stderr=subprocess.DEVNULL).strip()
    except Exception:
        return ""


def scan_rust_tauri():
    out = []
    app_src = ROOT / "crates/maca-connect-app/src"
    for p in sorted(app_src.glob("*.rs")):
        lines = p.read_text(encoding="utf-8", errors="replace").splitlines()
        cmds = []
        for i, line in enumerate(lines, 1):
            if "#[tauri::command]" in line and i < len(lines):
                sig = lines[i].strip().rstrip("{").strip()
                cmds.append(f"  - L{i+1}: `{sig}`")
            elif re.match(r"^\s*pub\s+(async\s+)?fn\s+", line):
                sig = line.strip().rstrip("{").strip()
                cmds.append(f"  - L{i}: `{sig}`")
        if cmds:
            out.append(f"### `{p.relative_to(ROOT)}` ({len(lines)} líneas)\n" + "\n".join(cmds))
    return "\n\n".join(out)


def scan_daemon_routes():
    p = ROOT / "crates/maca-connectd/src/main.rs"
    if not p.exists():
        return "_No encontrado_"
    lines = p.read_text(encoding="utf-8", errors="replace").splitlines()
    routes = []
    for i, line in enumerate(lines, 1):
        m = re.search(r'\.route\(\s*"([^"]+)"\s*,\s*([^)]+)\)', line)
        if m:
            routes.append(f"- L{i}: `{m.group(1)}` -> `{m.group(2).strip()}`")
    return "\n".join(routes) if routes else "_Sin rutas detectadas_"


def scan_proto():
    proto_dir = ROOT / "crates/maca-connect-proto/src"
    items = []
    for p in sorted(proto_dir.glob("*.rs")):
        lines = p.read_text(encoding="utf-8", errors="replace").splitlines()
        defs = [
            f"  - L{i}: `{l.strip().rstrip('{').strip()}`"
            for i, l in enumerate(lines, 1)
            if re.match(r"^\s*pub\s+(struct|enum)\s+", l)
        ]
        if defs:
            items.append(f"### `{p.relative_to(ROOT)}`\n" + "\n".join(defs))
    return "\n\n".join(items)


def scan_ui_and_android():
    ui_files = []
    ui_dir = ROOT / "crates/maca-connect-app/ui"
    if ui_dir.exists():
        for p in sorted(ui_dir.rglob("*")):
            if p.is_file() and ".bak" not in p.name:
                n = len(p.read_text(encoding="utf-8", errors="replace").splitlines())
                ui_files.append(f"- `{p.relative_to(ROOT)}` ({n} líneas)")
    kt_files = []
    android_src = ROOT / "android/app/src/main/java"
    if android_src.exists():
        for p in sorted(android_src.rglob("*.kt")):
            n = len(p.read_text(encoding="utf-8", errors="replace").splitlines())
            kt_files.append(f"- `{p.relative_to(ROOT)}` ({n} líneas)")
    return "\n".join(ui_files), "\n".join(kt_files)


def main():
    branch = run_git(["rev-parse", "--abbrev-ref", "HEAD"]) or "main"
    commit = run_git(["rev-parse", "--short", "HEAD"]) or "unknown"
    ui_list, kt_list = scan_ui_and_android()

    md = f"""# Maca Connect — Contexto & Mapa del Repositorio

> Generado automáticamente por `python3 scripts/repo-map.py` (rama `{branch}` @ `{commit}`).
> Pega este archivo al iniciar un chat nuevo para restaurar memoria exacta del proyecto.

## 1. Arquitectura del Workspace
- `crates/maca-connect-proto`: tipos compartidos de red/estado.
- `crates/maca-connectd`: daemon systemd (`127.0.0.1` + LAN/WS/UDP/stream pantalla/espectro audio).
- `crates/maca-connect-app`: app de escritorio Tauri 2 (`ui/` HTML/CSS/JS puro, sin Node).
- `crates/maca-connect`: CLI.
- `crates/maca-connect-mobile-core` + `android/`: core Rust JNI + app Android Jetpack Compose (`org.macaos.connect`).

## 2. Sistema Visual Aprobado (Cerámica Táctil con Color-Blocking)
- **Lienzo escritorio:** `#15171C` | **Superficie secundaria:** `#1D2028` | **Borde sutil:** `1px solid rgba(255,255,255,0.08)`
- **Módulo Música (Alabastro):** `#F1EDE6` con tinta `#16181D` y acento bermellón `#DC4E2A`
- **Módulo En Vivo / Espejo (Cobalto):** `#234DE0`
- **Telemetría (Esmeralda):** `#2FA87C`
- **Acción crítica / Pausa (Bermellón):** `#DC4E2A`
- **Reglas estrictas:** radios concéntricos (`R_ext = R_int + padding`), números tabulares (`tabular-nums`), íconos SVG propios `24x24`, cero neón, cero glassmorphism decorativo, cero tornillos falsos.

## 2.1 Reglas Nativas de Ventana y Producto (Maca OS)
- **Sin barra estilo macOS:** prohibidas las bolitas de semáforo; usar monograma nativo de Maca OS.
- **Zona segura para `maca-win-controls.py`:** reservar siempre los ~124 px superiores derechos vacíos y arrastrables para que los botones flotantes del sistema no se superpongan nunca a controles de la app (también en modo compacto).
- **Carátulas multimedia:** cargar `has_local_art` (`/local/media/art`) y también `art_url` (`https?://`), con respaldo geométrico solo si no existe portada.
- **Utilidad real en Escritorio:** no incluir "Captura PC" en el Deck de escritorio (pertenece a la app móvil); priorizar Espejo Móvil (`scrcpy`), Notificaciones + OTP en 1 clic, Portapapeles rápido, Fotos recientes, Telemetría compacta, Paleta `Ctrl+K` y Modo Compacto completo.

## 3. Contratos de `maca-connect-proto`
{scan_proto()}

## 4. Rutas HTTP / WebSocket de `maca-connectd`
{scan_daemon_routes()}

## 5. Comandos Tauri y Funciones de `maca-connect-app`
{scan_rust_tauri()}

## 6. Frontend de Escritorio (`crates/maca-connect-app/ui`)
{ui_list}

## 7. App Android (`android/app/src/main/java`)
{kt_list}
"""
    target = ROOT / "CONTEXT.md"
    target.write_text(md, encoding="utf-8")
    print(f"[OK] CONTEXT.md actualizado ({len(md.splitlines())} líneas)")


if __name__ == "__main__":
    main()
