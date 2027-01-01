#!/usr/bin/env python3
"""
Take out of the AppImage the libraries that must come from the host, and repack it.

The bundler copies every library the app links, from the build container (Ubuntu 22.04), into the AppImage's
usr/lib, and the AppImage loads those first. The host's graphics driver (its EGL library) is not bundled: it
loads from the host and links the host's Wayland client library. On a host with a newer Wayland library,
the driver needs symbols the bundled 1.20 copy lacks (wl_display_create_queue_with_name,
wl_display_dispatch_queue_timeout, wl_fixes_interface with Wayland 1.26), so the driver
fails to load, WebKit cannot create its EGL display, the web process aborts, and the window stays blank.
Without the bundled copy, the host's own library is loaded, and it always matches the host's driver.

Usage:
  drop_host_libraries.py APPIMAGE [--appimagetool PATH]   rewrite APPIMAGE without the host libraries
  drop_host_libraries.py --check APPIMAGE                 list host libraries still bundled

The repack keeps the AppImage's own runtime (the bytes before its squashfs image) and uses the
appimagetool the bundler already downloaded (`<cache>/tauri/linuxdeploy-plugin-appimage.AppImage`), so it
needs no network. Exit 0 done or clean, 1 a host library is still bundled (--check), 2 a bad input or a
failed tool.
"""

from __future__ import annotations

import argparse
import os
import shutil
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

# Libraries the host's graphics driver links: a bundled older copy shadows the host's and the driver fails.
HOST_LIBRARIES = ("libwayland-client.so.0",)

_ELF_ARCH = {62: "x86_64", 183: "aarch64"}


class InputError(Exception):
    pass


def runtime_size(head: bytes) -> int:
    """Bytes of the AppImage runtime: the end of its ELF section header table, where the squashfs starts."""
    if head[:4] != b"\x7fELF" or head[4] != 2:
        raise InputError("not a 64-bit ELF AppImage")
    endian = "<" if head[5] == 1 else ">"
    (e_shoff,) = struct.unpack_from(endian + "Q", head, 0x28)
    e_shentsize, e_shnum = struct.unpack_from(endian + "HH", head, 0x3A)
    return e_shoff + e_shentsize * e_shnum


def elf_arch(head: bytes) -> str:
    endian = "<" if head[5] == 1 else ">"
    (machine,) = struct.unpack_from(endian + "H", head, 0x12)
    if machine not in _ELF_ARCH:
        raise InputError(f"unknown ELF machine {machine}")
    return _ELF_ARCH[machine]


def bundled_host_libraries(appdir: Path) -> list[Path]:
    """Host libraries present under the AppDir's usr/lib (files or links), sorted."""
    lib = appdir / "usr" / "lib"
    if not lib.is_dir():
        return []
    return sorted(path for path in lib.rglob("*") if path.name in HOST_LIBRARIES and (path.is_symlink() or path.is_file()))


def drop(appdir: Path) -> list[Path]:
    found = bundled_host_libraries(appdir)
    for path in found:
        path.unlink()
    return found


def open_modes(appdir: Path) -> None:
    """Let everyone read the tree and enter or run what its owner may: an unpack under a strict umask
    (the build container's) leaves modes appimagetool refuses, and other users could not start the app."""
    for path in [appdir, *appdir.rglob("*")]:
        if path.is_symlink():
            continue
        mode = path.stat().st_mode & 0o7777
        path.chmod(mode | 0o444 | (0o111 if path.is_dir() or mode & 0o100 else 0))


def extract(appimage: Path, into: Path) -> Path:
    """Unpack `appimage` into `into`/squashfs-root by running it with --appimage-extract (no FUSE needed)."""
    if not appimage.is_file():
        raise InputError(f"missing AppImage: {appimage}")
    result = subprocess.run([str(appimage.resolve()), "--appimage-extract"], cwd=into, capture_output=True, text=True)
    root = into / "squashfs-root"
    if result.returncode != 0 or not root.is_dir():
        raise InputError(f"unpacking {appimage} failed: {result.stderr.strip()}")
    return root


def cache_appimagetool(work: Path) -> Path:
    """The appimagetool inside the bundler's own appimage plugin, unpacked into `work`."""
    cache = Path(os.environ.get("XDG_CACHE_HOME") or Path.home() / ".cache")
    plugin = cache / "tauri" / "linuxdeploy-plugin-appimage.AppImage"
    tool = extract(plugin, work) / "appimagetool-prefix" / "AppRun"
    if not tool.is_file():
        raise InputError(f"no appimagetool in {plugin}")
    return tool


def repack(appimage: Path, appimagetool: Path | None) -> list[Path]:
    """Rewrite `appimage` in place without the host libraries. Returns the AppDir paths dropped."""
    head = appimage.read_bytes()[:4096] if appimage.is_file() else b""
    if not head:
        raise InputError(f"missing AppImage: {appimage}")
    with tempfile.TemporaryDirectory(prefix="drop-host-libs-") as tmp:
        work = Path(tmp)
        (work / "app").mkdir()
        root = extract(appimage, work / "app")
        dropped = [path.relative_to(root) for path in drop(root)]
        if not dropped:
            return []
        open_modes(root)
        if appimagetool is None:
            (work / "tool").mkdir()
            appimagetool = cache_appimagetool(work / "tool")
        runtime = work / "runtime"
        with appimage.open("rb") as source:
            runtime.write_bytes(source.read(runtime_size(head)))
        out = work / "out.AppImage"
        env = dict(os.environ, ARCH=elf_arch(head))
        result = subprocess.run(
            [str(appimagetool), "--no-appstream", "--runtime-file", str(runtime), str(root), str(out)],
            env=env,
            capture_output=True,
            text=True,
        )
        if result.returncode != 0 or not out.is_file():
            raise InputError(f"appimagetool failed: {result.stdout.strip()} {result.stderr.strip()}")
        (work / "verify").mkdir()
        left = bundled_host_libraries(extract(out, work / "verify"))
        if left:
            raise InputError(f"the repacked AppImage still holds {[str(path) for path in left]}")
        out.chmod(0o755)
        shutil.move(str(out), str(appimage))
    return dropped


def check(appimage: Path) -> list[Path]:
    with tempfile.TemporaryDirectory(prefix="host-libs-check-") as tmp:
        root = extract(appimage, Path(tmp))
        return [path.relative_to(root) for path in bundled_host_libraries(root)]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("appimage", type=Path)
    parser.add_argument("--check", action="store_true", help="only list the host libraries still bundled")
    parser.add_argument("--appimagetool", type=Path, default=None)
    args = parser.parse_args(argv)
    try:
        if args.check:
            left = check(args.appimage)
            for path in left:
                print(f"{args.appimage.name}: bundles {path}")
            if not left:
                print(f"{args.appimage.name}: no host library bundled")
            return 1 if left else 0
        dropped = repack(args.appimage, args.appimagetool)
        for path in dropped:
            print(f"{args.appimage.name}: dropped {path}")
        if not dropped:
            print(f"{args.appimage.name}: no host library bundled, left unchanged")
    except InputError as err:
        print(f"error: {err}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
