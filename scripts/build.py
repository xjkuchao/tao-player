#!/usr/bin/env python3
"""构建 TaoPlayer 并部署到 bin/ 目录

使用 Tauri CLI 构建, 确保前端资源正确内嵌到可执行文件中。
"""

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


def build_env() -> dict[str, str]:
    """构建子进程环境, 移除可能干扰 Tauri CLI 的 CI 变量"""
    import os

    env = os.environ.copy()
    env.pop("CI", None)
    return env


def run(cmd: list[str], description: str) -> None:
    print(f"=== {description} ===", flush=True)
    result = subprocess.run(cmd, cwd=PROJECT_ROOT, env=build_env())
    if result.returncode != 0:
        print(f"失败: {' '.join(cmd)} (退出码 {result.returncode})", file=sys.stderr)
        sys.exit(result.returncode)


def main() -> None:
    bun = "bun.exe" if IS_WINDOWS else "bun"

    # Tauri CLI 会自动执行 beforeBuildCommand(编译前端)再编译 Rust 后端
    # --no-bundle 跳过打包安装程序, 只生成可执行文件
    run([bun, "run", "tauri", "build", "--no-bundle"], "构建 Tauri 应用")

    # 部署到 bin/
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
