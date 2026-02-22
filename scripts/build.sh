#!/bin/bash
# 构建 TaoPlayer 并部署到 bin/ 目录
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
BIN_DIR="$PROJECT_ROOT/bin"

cd "$PROJECT_ROOT"

echo "=== 编译前端 ==="
bun run build

echo "=== 编译 Rust 后端 ==="
cargo build -p tao-player

echo "=== 部署到 bin/ ==="
mkdir -p "$BIN_DIR"
cp target/debug/TaoPlayer "$BIN_DIR/"

# bin/config.toml 不存在时, 首次运行 TaoPlayer 会自动生成默认配置

echo "=== 构建完成 ==="
echo "可执行文件: $BIN_DIR/TaoPlayer"
echo "运行方式: cd bin && ./TaoPlayer"
