#!/usr/bin/env python3
import argparse
import hashlib
import platform
import shutil
import sys
import tarfile
import tempfile
import urllib.request
import zipfile
from pathlib import Path

PDFIUM_RELEASE = "chromium%2F8179"
PDFIUM_BASE_URL = f"https://github.com/bblanchon/pdfium-binaries/releases/download/{PDFIUM_RELEASE}"
LLAMA_RELEASE = "b13171"
LLAMA_BASE_URL = f"https://github.com/ggml-org/llama.cpp/releases/download/{LLAMA_RELEASE}"

PLATFORM_LINUX_X64 = "linux-x64"
PLATFORM_WINDOWS_X64 = "windows-x64"
PLATFORM_MACOS_ARM64 = "macos-arm64"
PLATFORM_MACOS_X64 = "macos-x64"

PDFIUM_ASSETS = {
    PLATFORM_LINUX_X64: ("pdfium-linux-x64.tgz", "b4766a6bf2856efbcc6c3cc7d6ae9022bdc6bb36ddc1acdd92d1f1873f773f4b"),
    PLATFORM_WINDOWS_X64: ("pdfium-win-x64.tgz", "836a77c9053f624839c66010cddea7b675628a36b8831d2330178bb169d241b6"),
    PLATFORM_MACOS_ARM64: ("pdfium-mac-arm64.tgz", "44b7c6f55dd33454d0909728bd0adf6c86a8e141b36f07a6b6f50e228e1dfb46"),
    PLATFORM_MACOS_X64: ("pdfium-mac-x64.tgz", "b29bbfe37efcad5b443fa3556c0485ec96fc1992d5b19d84df49d48fbed1d0d2"),
}

LLAMA_ASSETS = {
    PLATFORM_LINUX_X64: (
        f"llama-{LLAMA_RELEASE}-bin-ubuntu-vulkan-x64.tar.gz",
        "40233e459624654c2d05cc4e43df51c3072be4ac255e3d83e69380fe1a2708b0",
    ),
    PLATFORM_WINDOWS_X64: (
        f"llama-{LLAMA_RELEASE}-bin-win-vulkan-x64.zip",
        "71436f810fce3195ce5f90603184cc14da31f5401c60d1624ef8c723ff74a0cd",
    ),
    PLATFORM_MACOS_ARM64: (
        f"llama-{LLAMA_RELEASE}-bin-macos-arm64.tar.gz",
        "2aabc6be47f7287c30c734c6af2118a765b8e1db17bde84af3a34c134561d84b",
    ),
    PLATFORM_MACOS_X64: (
        f"llama-{LLAMA_RELEASE}-bin-macos-x64.tar.gz",
        "bae9cd399cb4d676a85c736edbc7c0ef4e186a5be615efd0b8d17bdaaff04b86",
    ),
}

LLAMA_CUDA_ASSETS = {
    PLATFORM_LINUX_X64: (
        (
            f"llama-{LLAMA_RELEASE}-bin-ubuntu-cuda-12.8-x64.tar.gz",
            "cf3216ad10c759152cefae78fd99ed06c3463a0fbe0ca90d03acf237cf666742",
        ),
        (
            f"cudart-llama-{LLAMA_RELEASE}-bin-ubuntu-cuda-12.8-x64.tar.gz",
            "ae71fc04fd352174d58f64280ffec8fef0b082e78abab54cf32b711581878699",
        ),
    ),
    PLATFORM_WINDOWS_X64: (
        (
            f"llama-{LLAMA_RELEASE}-bin-win-cuda-12.4-x64.zip",
            "eeb76673d161f9711eccc069628d922ed2e21447f9204908a8b51c48bf07207b",
        ),
        (
            "cudart-llama-bin-win-cuda-12.4-x64.zip",
            "8c79a9b226de4b3cacfd1f83d24f962d0773be79f1e7b75c6af4ded7e32ae1d6",
        ),
    ),
}

PDFIUM_LIBRARY_NAMES = {"libpdfium.so", "pdfium.dll", "libpdfium.dylib"}
LLAMA_SERVER_NAMES = {"llama-server", "llama-server.exe"}
SHARED_LIBRARY_MARKERS = (".so", ".dll", ".dylib")
LICENSE_PREFIX = "LICENSE"

RESOURCES_DIR = Path(__file__).resolve().parents[2] / "apps" / "desktop" / "src-tauri" / "resources"
PDFIUM_DIR = RESOURCES_DIR / "pdfium"
BINARIES_DIR = RESOURCES_DIR / "binaries"
CUDA_BINARIES_DIR = RESOURCES_DIR / "binaries-cuda"
EMPTY_MARKER = ".keep"
CHUNK_BYTES = 1 << 20


def detect_platform() -> str:
    system = platform.system()
    machine = platform.machine().lower()
    if system == "Linux":
        return PLATFORM_LINUX_X64
    if system == "Windows":
        return PLATFORM_WINDOWS_X64
    if system == "Darwin":
        return PLATFORM_MACOS_ARM64 if machine in {"arm64", "aarch64"} else PLATFORM_MACOS_X64
    raise SystemExit(f"unsupported platform: {system} {machine}")


def download(url: str, expected_sha256: str, target: Path) -> None:
    digest = hashlib.sha256()
    request = urllib.request.Request(url, headers={"User-Agent": "iris-build"})
    with urllib.request.urlopen(request) as response, target.open("wb") as output:
        while chunk := response.read(CHUNK_BYTES):
            digest.update(chunk)
            output.write(chunk)
    actual = digest.hexdigest()
    if actual != expected_sha256:
        target.unlink()
        raise SystemExit(f"sha256 mismatch for {url}: {actual}")


def extract(archive: Path, destination: Path) -> None:
    if archive.name.endswith(".zip"):
        with zipfile.ZipFile(archive) as bundle:
            bundle.extractall(destination)
    else:
        with tarfile.open(archive) as bundle:
            bundle.extractall(destination, filter="data")


def is_shared_library(path: Path) -> bool:
    return any(marker in path.name for marker in SHARED_LIBRARY_MARKERS)


def reset(directory: Path) -> None:
    shutil.rmtree(directory, ignore_errors=True)
    directory.mkdir(parents=True)


def install_pdfium(root: Path) -> None:
    reset(PDFIUM_DIR)
    libraries = [path for path in root.rglob("*") if path.name in PDFIUM_LIBRARY_NAMES]
    if not libraries:
        raise SystemExit("pdfium library not found")
    shutil.copy2(libraries[0], PDFIUM_DIR / libraries[0].name)
    for license_file in root.glob(f"{LICENSE_PREFIX}*"):
        if license_file.is_file():
            shutil.copy2(license_file, PDFIUM_DIR / f"PDFIUM-{license_file.name}")


def install_llama(root: Path) -> None:
    reset(BINARIES_DIR)
    copy_llama(root, BINARIES_DIR)


def copy_llama(root: Path, target: Path) -> None:
    servers = [path for path in root.rglob("*") if path.name in LLAMA_SERVER_NAMES]
    if not servers:
        raise SystemExit("llama-server not found")
    server = servers[0]
    folder = server.parent
    shutil.copy2(server, target / server.name)
    for path in folder.iterdir():
        if path.is_file() and is_shared_library(path):
            shutil.copy2(path, target / path.name, follow_symlinks=True)
    for license_file in root.rglob(f"{LICENSE_PREFIX}*"):
        if license_file.is_file():
            shutil.copy2(license_file, target / f"LLAMA-{license_file.name}")


def install_cuda(target_platform: str, scratch_dir: Path) -> None:
    reset(CUDA_BINARIES_DIR)
    (CUDA_BINARIES_DIR / EMPTY_MARKER).touch()
    assets = LLAMA_CUDA_ASSETS.get(target_platform)
    if assets is None:
        return
    (server_name, server_sha256), (runtime_name, runtime_sha256) = assets
    server_archive = scratch_dir / server_name
    download(f"{LLAMA_BASE_URL}/{server_name}", server_sha256, server_archive)
    server_root = scratch_dir / f"{server_name}.d"
    extract(server_archive, server_root)
    copy_llama(server_root, CUDA_BINARIES_DIR)
    runtime_archive = scratch_dir / runtime_name
    download(f"{LLAMA_BASE_URL}/{runtime_name}", runtime_sha256, runtime_archive)
    runtime_root = scratch_dir / f"{runtime_name}.d"
    extract(runtime_archive, runtime_root)
    for path in runtime_root.rglob("*"):
        if path.is_file() and is_shared_library(path):
            shutil.copy2(path, CUDA_BINARIES_DIR / path.name, follow_symlinks=True)


def fetch(target_platform: str, with_cuda: bool) -> None:
    with tempfile.TemporaryDirectory() as scratch:
        scratch_dir = Path(scratch)
        for base_url, assets, installer in (
            (PDFIUM_BASE_URL, PDFIUM_ASSETS, install_pdfium),
            (LLAMA_BASE_URL, LLAMA_ASSETS, install_llama),
        ):
            name, sha256 = assets[target_platform]
            archive = scratch_dir / name
            download(f"{base_url}/{name}", sha256, archive)
            unpacked = scratch_dir / f"{name}.d"
            extract(archive, unpacked)
            installer(unpacked)
        if with_cuda:
            install_cuda(target_platform, scratch_dir)
        else:
            reset(CUDA_BINARIES_DIR)
            (CUDA_BINARIES_DIR / EMPTY_MARKER).touch()


def copy_local(pdfium_dir: Path, llama_dir: Path) -> None:
    install_pdfium(pdfium_dir)
    install_llama(llama_dir)
    reset(CUDA_BINARIES_DIR)
    (CUDA_BINARIES_DIR / EMPTY_MARKER).touch()


def main() -> None:
    parser = argparse.ArgumentParser(description="Place PDFium and llama-server into the Tauri resources folder.")
    parser.add_argument("--platform", choices=sorted(PDFIUM_ASSETS), default=None)
    parser.add_argument("--local-pdfium", type=Path, default=None)
    parser.add_argument("--local-llama", type=Path, default=None)
    parser.add_argument("--with-cuda", action="store_true", help="Also fetch the CUDA build of llama-server (about 830 MB compressed).")
    arguments = parser.parse_args()
    if arguments.local_pdfium and arguments.local_llama:
        copy_local(arguments.local_pdfium, arguments.local_llama)
    else:
        fetch(arguments.platform or detect_platform(), arguments.with_cuda)
    print(f"runtime ready in {RESOURCES_DIR}", file=sys.stderr)


if __name__ == "__main__":
    main()
