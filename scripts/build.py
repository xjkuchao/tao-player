#!/usr/bin/env python3
"""构建 TaoPlayer 并部署到 bin/ 目录"""

import platform
import shutil
import subprocess
import sys
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
PROJECT_ROOT = SCRIPT_DIR.parent
BIN_DIR = PROJECT_ROOT / "bin"

IS_WINDOWS = platform.system() == "Windows"
EXE_NAME = "TaoPlayer.exe" if IS_WINDOWS else "TaoPlayer"


def run(cmd: list[str], description: str) -> None:
    print(f"=== {description} ===", flush=True)
    result = subprocess.run(cmd, cwd=PROJECT_ROOT)
    if result.returncode != 0:
        print(f"失败: {' '.join(cmd)} (退出码 {result.returncode})", file=sys.stderr)
        sys.exit(result.returncode)


def main() -> None:
    run(["cargo", "build", "--release"], "编译 Release")

    print("=== 部署到 bin/ ===", flush=True)
    BIN_DIR.mkdir(parents=True, exist_ok=True)

    src = PROJECT_ROOT / "target" / "release" / EXE_NAME
    dst = BIN_DIR / EXE_NAME
    shutil.copy2(src, dst)

    print("=== 构建完成 ===", flush=True)
    print(f"可执行文件: {dst}")
    if IS_WINDOWS:
        print(r"运行方式: cd bin && .\TaoPlayer.exe")
    else:
        print("运行方式: cd bin && ./TaoPlayer")
    sys.stdout.flush()


if __name__ == "__main__":
    main()
