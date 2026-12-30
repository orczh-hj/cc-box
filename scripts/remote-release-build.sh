#!/usr/bin/env bash
# 本地化发布：远程构建机（mac 测试机 / F416-02 的 WSL2）统一构建入口。
# 由 `scripts/release.js --local` 经 ssh 调用（阻塞式，日志实时回传本机）；
# 也可手动执行排障：
#   bash scripts/remote-release-build.sh <release-commit-sha>
#
# 环境前提（一次性准备见 cc-box-release skill「构建拓扑」）：
#   - ~/.cc-box/release/signing.key 与 signing.pwd（Tauri updater 签名私钥，绝不入仓库）
#   - node >= 20 + rust 工具链；Linux 另需 webkit2gtk 等 apt 依赖
set -euo pipefail

EXPECTED_SHA="${1:?用法: remote-release-build.sh <release-commit-sha>}"

# mac 测试机的 node 在 /opt/homebrew/bin（测试机事实，见 docs/development.md）
if [ -d /opt/homebrew/bin ]; then
  export PATH="/opt/homebrew/bin:$PATH"
fi

cd "$(dirname "$0")/.."

# 代码同步由调用方（ssh 命令里的 git fetch + git checkout --detach）完成；此处校验
# HEAD 确实是本次 Release commit——fetch 失败、Gitee 镜像滞后或工作区冲突导致
# checkout 没落地时在此拦截，绝不构建错版本
ACTUAL_SHA="$(git rev-parse HEAD)"
if [ "$ACTUAL_SHA" != "$EXPECTED_SHA" ]; then
  echo "SHA 不一致: HEAD=${ACTUAL_SHA} 期望=${EXPECTED_SHA}" >&2
  echo "构建机代码不是本次 Release commit（fetch/checkout 失败或镜像滞后）——先同步再重跑" >&2
  exit 2
fi

npm install --no-audit --no-fund

# 显式检查签名钥文件——不能靠 cat 失败兜底:export 内建会吞掉命令替换的
# 退出码,set -e 拦不住,缺钥会静默走到构建深处才报错(实测踩过)
for KEY_FILE in "$HOME/.cc-box/release/signing.key" "$HOME/.cc-box/release/signing.pwd"; do
  if [ ! -f "$KEY_FILE" ]; then
    echo "缺少签名钥文件: $KEY_FILE" >&2
    echo "准备方法见 cc-box-release skill「构建拓扑」" >&2
    exit 3
  fi
done

export TAURI_SIGNING_PRIVATE_KEY="$HOME/.cc-box/release/signing.key"
export TAURI_SIGNING_PRIVATE_KEY_PASSWORD="$(cat "$HOME/.cc-box/release/signing.pwd")"

npm run tauri:build -- --config scripts/tauri-updater-config.json
echo "BUILD_OK $(git rev-parse --short HEAD)"
