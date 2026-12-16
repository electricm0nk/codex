#!/usr/bin/env python3
"""
Tests for tools/release/drop_host_libraries.py.

The AppImage bundled the build container's Wayland client library; on a host with a newer Wayland
library the host's EGL driver could not load against it and the window stayed blank. The tool takes
the library out and repacks; these tests prove what it drops, that it repacks through appimagetool with
the AppImage's own runtime, that it refuses a repack that still holds the library, and that both
release workflows run it on the AppImage before anything checks or ships it.

Run: python3 -m pytest tools/release/test_drop_host_libraries.py -q
"""

from __future__ import annotations

import importlib.util
import os
import re
import shutil
import struct
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
TOOL = HERE / "drop_host_libraries.py"
REPO = HERE.parent.parent
PUBLISH = REPO / ".github/workflows/publish-tester-release.yml"
CHECK = REPO / ".github/workflows/linux-build-check.yml"

_spec = importlib.util.spec_from_file_location("drop_host_libraries", TOOL)
tool = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(tool)


def elf_head(shoff: int, shentsize: int, shnum: int, machine: int = 62) -> bytes:
    head = bytearray(64)
    head[:6] = b"\x7fELF\x02\x01"
    struct.pack_into("<H", head, 0x12, machine)
    struct.pack_into("<Q", head, 0x28, shoff)
    struct.pack_into("<HH", head, 0x3A, shentsize, shnum)
    return bytes(head)


def appdir(root: Path, libs: list[str]) -> Path:
    lib = root / "usr" / "lib"
    lib.mkdir(parents=True)
    (root / "AppRun").write_text("#!/bin/sh\n")
    for name in libs:
        (lib / name).write_bytes(b"lib")
    return root


def fake_appimage(path: Path, tree: Path, runtime: bytes) -> Path:
    """An 'AppImage': the runtime bytes, then a shell part that copies `tree` on --appimage-extract."""
    script = f'#!/bin/sh\n[ "$1" = --appimage-extract ] && cp -a "{tree}" squashfs-root\n'.encode()
    path.write_bytes(script + b"\n#" + runtime)
    path.chmod(0o755)
    return path


def test_runtime_size_is_the_end_of_the_section_header_table():
    # The 0.49.197 release: `--appimage-offset` printed 944632.
    assert tool.runtime_size(elf_head(942712, 64, 30)) == 942712 + 64 * 30
    assert tool.elf_arch(elf_head(1, 64, 1)) == "x86_64"
    assert tool.elf_arch(elf_head(1, 64, 1, machine=183)) == "aarch64"
    for bad in (b"#!/bin/sh\n" + bytes(64), elf_head(1, 64, 1)[:4] + b"\x01" + bytes(59)):
        try:
            tool.runtime_size(bad)
        except tool.InputError:
            continue
        raise AssertionError("a non-ELF64 head was sized")


def test_only_the_host_libraries_are_found_and_dropped():
    with tempfile.TemporaryDirectory() as tmp:
        root = appdir(Path(tmp) / "AppDir", ["libwayland-client.so.0", "libwayland-cursor.so.0", "libgtk-3.so.0"])
        (root / "usr/lib/sub").mkdir()
        os.symlink("../libwayland-client.so.0", root / "usr/lib/sub/libwayland-client.so.0")
        found = tool.bundled_host_libraries(root)
        assert [p.relative_to(root).as_posix() for p in found] == ["usr/lib/libwayland-client.so.0", "usr/lib/sub/libwayland-client.so.0"]
        tool.drop(root)
        assert tool.bundled_host_libraries(root) == []
        assert sorted(p.name for p in (root / "usr/lib").iterdir()) == ["libgtk-3.so.0", "libwayland-cursor.so.0", "sub"]
        assert tool.bundled_host_libraries(Path(tmp) / "missing") == []


def test_check_lists_a_bundled_host_library_and_passes_a_clean_appimage(capsys):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        dirty = fake_appimage(tmp / "dirty.AppImage", appdir(tmp / "d", ["libwayland-client.so.0"]), b"")
        clean = fake_appimage(tmp / "clean.AppImage", appdir(tmp / "c", ["libgtk-3.so.0"]), b"")
        assert tool.main(["--check", str(dirty)]) == 1
        assert "bundles usr/lib/libwayland-client.so.0" in capsys.readouterr().out
        assert tool.main(["--check", str(clean)]) == 0
        assert "no host library bundled" in capsys.readouterr().out
        assert tool.main(["--check", str(tmp / "missing.AppImage")]) == 2


def fake_appimagetool(path: Path, packed: Path) -> Path:
    """Logs its arguments, keeps the runtime it was given and the dir it packed, writes a small 'AppImage'."""
    path.write_text(
        "#!/bin/sh\n"
        f'echo "ARCH=$ARCH $*" > "{packed}.args"\n'
        f'cp "$3" "{packed}.runtime"\n'
        f'stat -c %a "$4/AppRun" "$4/usr/lib" > "{packed}.modes"\n'
        f'cp -a "$4" "{packed}"\n'
        'echo repacked > "$5"\n'
    )
    path.chmod(0o755)
    return path


def extract_from(monkeypatch, tree: Path, packed: Path) -> None:
    """The input AppImage unpacks to `tree`; the repacked one to what the fake appimagetool packed."""

    def extract(appimage: Path, into: Path) -> Path:
        source = packed if appimage.name == "out.AppImage" else tree
        return Path(shutil.copytree(source, into / "squashfs-root", symlinks=True))

    monkeypatch.setattr(tool, "extract", extract)


def test_repack_drops_the_library_keeps_the_runtime_and_replaces_the_file(monkeypatch, capsys):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        image = tmp / "Codex.AppImage"
        runtime = elf_head(0, 32, 2)  # the runtime ends at byte 64: the head is the whole runtime
        image.write_bytes(runtime + b"squashfs image")
        packed = tmp / "packed"
        tree = appdir(tmp / "tree", ["libwayland-client.so.0", "libgtk-3.so.0"])
        # Unpacked under a umask of 077, as in the build container: appimagetool refuses such modes.
        (tree / "AppRun").chmod(0o700)
        (tree / "usr/lib").chmod(0o700)
        extract_from(monkeypatch, tree, packed)
        assert tool.main([str(image), "--appimagetool", str(fake_appimagetool(tmp / "appimagetool", packed))]) == 0
        assert "dropped usr/lib/libwayland-client.so.0" in capsys.readouterr().out
        assert Path(f"{packed}.args").read_text().startswith("ARCH=x86_64 --no-appstream --runtime-file "), "args"
        assert Path(f"{packed}.runtime").read_bytes() == runtime, "the AppImage's own runtime is reused"
        assert Path(f"{packed}.modes").read_text().split() == ["755", "755"], "everyone may read and run the tree"
        assert sorted(p.name for p in (packed / "usr/lib").iterdir()) == ["libgtk-3.so.0"]
        assert image.read_text() == "repacked\n" and os.access(image, os.X_OK)


def test_an_appimage_without_the_library_is_left_unchanged(monkeypatch, capsys):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        image = tmp / "Codex.AppImage"
        image.write_bytes(elf_head(0, 32, 2) + b"squashfs image")
        extract_from(monkeypatch, appdir(tmp / "tree", ["libgtk-3.so.0"]), tmp / "packed")
        assert tool.main([str(image), "--appimagetool", str(tmp / "no-tool")]) == 0
        assert "left unchanged" in capsys.readouterr().out
        assert image.read_bytes().endswith(b"squashfs image")


def test_a_repack_that_still_holds_the_library_is_refused(monkeypatch, capsys):
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        image = tmp / "Codex.AppImage"
        image.write_bytes(elf_head(0, 32, 2) + b"squashfs image")
        before = image.read_bytes()
        tree = appdir(tmp / "tree", ["libwayland-client.so.0"])
        # The repacked file unpacks to the tree that still holds the library.
        extract_from(monkeypatch, tree, tree)
        assert tool.main([str(image), "--appimagetool", str(fake_appimagetool(tmp / "appimagetool", tmp / "packed"))]) == 2
        assert "still holds" in capsys.readouterr().err
        assert image.read_bytes() == before, "the original is left in place"


def test_both_release_workflows_drop_the_host_libraries_before_the_glibc_gate():
    for workflow in (PUBLISH, CHECK):
        text = workflow.read_text()
        build = text.index("--bundles deb,appimage")
        drop = text.index("tools/release/drop_host_libraries.py \"$APPIMAGE\"")
        check = text.index("tools/release/drop_host_libraries.py --check \"$APPIMAGE\"")
        gate = text.index("python3 tools/release/check_glibc_floor.py")
        assert build < drop < check < gate, workflow.name
    # The proof build runs whenever the tool changes.
    assert len(re.findall(r"- 'tools/release/drop_host_libraries.py'", CHECK.read_text())) == 2
