#!/usr/bin/env python3
"""Recupera el código del lanzador desde el historial de OpenCode.

El 2026-12-01 se borró `~/VIctory-xmem/gui` sin haberlo subido a git. Las
herramientas `write`/`edit` de OpenCode guardan el contenido de cada operación
en su base de datos, así que este script reproduce esas operaciones en orden y
reconstruye los ficheros.

Uso:
    ./recover-history.py [--dry-run] [destino]

Por defecto escribe en el `gui/` del port. No sobrescribe ficheros que ya
existan salvo con --force.
"""

import json
import os
import shutil
import sqlite3
import sys
import tempfile

DB = os.path.expanduser("~/.local/share/opencode/opencode.db")
PREFIX = "/home/archi/VIctory-xmem/gui/"


def copy_db():
    """Copia la base de datos (con WAL) para leerla sin bloquear OpenCode."""
    tmp = tempfile.mkdtemp(prefix="oc-recover-")
    for suffix in ("", "-wal", "-shm"):
        src = DB + suffix
        if os.path.exists(src):
            shutil.copy2(src, os.path.join(tmp, "db" + suffix))
    return os.path.join(tmp, "db")


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("-")]
    dry = "--dry-run" in sys.argv
    force = "--force" in sys.argv
    dest = os.path.abspath(args[0]) if args else os.path.expanduser("~/VIctory-xmem/gui")

    con = sqlite3.connect("file:%s?mode=ro" % copy_db(), uri=True)
    rows = con.execute(
        """
        select time_created, json_extract(data, '$.name'),
               json_extract(data, '$.state.input.path'),
               json_extract(data, '$.state.input.content'),
               json_extract(data, '$.state.input.oldString'),
               json_extract(data, '$.state.input.newString')
        from session_part
        where json_extract(data, '$.name') in ('write', 'edit')
          and json_extract(data, '$.state.input.path') like '%/gui/%'
        order by time_created
        """
    ).fetchall()

    files = {}
    ops = {}
    fail = []

    for ts, name, path, content, old, new in rows:
        if not path or not path.startswith(PREFIX):
            continue
        rel = path[len(PREFIX):]
        if name == "write":
            files[rel] = content or ""
            ops[rel] = ops.get(rel, 0) + 1
        elif name == "edit":
            cur = files.get(rel)
            if cur is None:
                fail.append((rel, "edit sin write previo"))
                continue
            if old is None or old not in cur:
                fail.append((rel, "oldString no encontrado"))
                continue
            files[rel] = cur.replace(old, new or "", 1)
            ops[rel] = ops.get(rel, 0) + 1

    print("ficheros recuperados: %d" % len(files))
    for rel in sorted(files):
        print("  %-55s %6d B  %d op(s)" % (rel, len(files[rel]), ops[rel]))
    if fail:
        print("\noperaciones no aplicadas:")
        for rel, why in fail:
            print("  %-55s %s" % (rel, why))

    if dry:
        return

    for rel, content in files.items():
        out = os.path.join(dest, rel)
        os.makedirs(os.path.dirname(out), exist_ok=True)
        if os.path.exists(out) and not force:
            print("existe, no se toca: %s" % out)
            continue
        with open(out, "w", encoding="utf-8") as f:
            f.write(content)


if __name__ == "__main__":
    main()
