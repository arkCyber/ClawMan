#!/bin/bash
# Tauri + Qwen 14B 启动脚本
# 用途: 自动启动 llama-server 和 Tauri 应用

set -e

echo "🚀 启动 Tauri + Qwen 14B 实时对话测试环境"
echo "================================================"

# 配置
MODEL_PATH="$HOME/.openclaw/models/qwen3.5-14b-instruct-gguf/Qwen3-14B-Q4_K_M.gguf"
LLAMA_SERVER_PORT=8080
LLAMA_SERVER_HOST="127.0.0.1"
CONTEXT_LENGTH=4096
GPU_LAYERS=0

# 检查模型文件是否存在
if [ ! -f "$MODEL_PATH" ]; then
    echo "❌ 错误: 模型文件未找到"
    echo "   路径: $MODEL_PATH"
    echo ""
    echo "请先下载模型文件，参考 QWEN3_14B_GGUF_SETUP.md"
    exit 1
fi

echo "✅ 模型文件: $MODEL_PATH"

# 检查 llama-server 是否已安装
if ! command -v llama-server &> /dev/null; then
    echo "❌ 错误: llama-server 未安装"
    echo ""
    echo "请先安装 llama.cpp:"
    echo "  brew install llama.cpp"
    echo "  或从源码编译: https://github.com/ggerganov/llama.cpp"
    exit 1
fi

echo "✅ llama-server 已安装"

# 检查端口是否被占用
if lsof -Pi :$LLAMA_SERVER_PORT -sTCP:LISTEN -t >/dev/null 2>&1; then
    echo "⚠️  警告: 端口 $LLAMA_SERVER_PORT 已被占用"
    echo ""
    read -p "是否杀死占用进程并继续? (y/N) " -n 1 -r
    echo
    if [[ $REPLY =~ ^[Yy]$ ]]; then
        PID=$(lsof -Pi :$LLAMA_SERVER_PORT -sTCP:LISTEN -t)
        echo "正在杀死进程 $PID..."
        kill -9 $PID 2>/dev/null || true
        sleep 1
    else
        echo "已取消启动"
        exit 1
    fi
fi

# 启动 llama-server
echo ""
echo "🔧 启动 llama-server..."
echo "   主机: $LLAMA_SERVER_HOST"
echo "   端口: $LLAMA_SERVER_PORT"
echo "   上下文: $CONTEXT_LENGTH tokens"
echo "   GPU 层: $GPU_LAYERS"
echo ""

llama-server \
    -m "$MODEL_PATH" \
    --host "$LLAMA_SERVER_HOST" \
    --port "$LLAMA_SERVER_PORT" \
    -c "$CONTEXT_LENGTH" \
    --n-gpu-layers "$GPU_LAYERS" \
    > /tmp/llama-server.log 2>&1 &

LLAMA_PID=$!
echo "✅ llama-server 已启动 (PID: $LLAMA_PID)"
echo "   日志: /tmp/llama-server.log"

# 等待 llama-server 就绪
echo ""
echo "⏳ 等待 llama-server 就绪..."
MAX_WAIT=30
WAITED=0
while ! curl -s "http://$LLAMA_SERVER_HOST:$LLAMA_SERVER_PORT/health" > /dev/null 2>&1; do
    if [ $WAITED -ge $MAX_WAIT ]; then
        echo "❌ 错误: llama-server 启动超时"
        echo "   请查看日志: tail -f /tmp/llama-server.log"
        kill -9 $LLAMA_PID 2>/dev/null || true
        exit 1
    fi
    sleep 1
    WAITED=$((WAITED + 1))
    echo -n "."
done

echo ""
echo "✅ llama-server 就绪"

# 保存 PID 以便后续清理
echo $LLAMA_PID > /tmp/llama-server.pid

# 启动 Tauri 应用
echo ""
echo "🚀 启动 Tauri 应用..."
echo ""

cd "$(dirname "$0")/.."
pnpm tauri:dev

# 清理函数
cleanup() {
    echo ""
    echo "🧹 清理资源..."
    if [ -f /tmp/llama-server.pid ]; then
        LLAMA_PID=$(cat /tmp/llama-server.pid)
        if kill -0 $LLAMA_PID 2>/dev/null; then
            echo "停止 llama-server (PID: $LLAMA_PID)..."
            kill $LLAMA_PID 2>/dev/null || true
        fi
        rm /tmp/llama-server.pid
    fi
    echo "✅ 清理完成"
}

# 注册清理函数
trap cleanup EXIT INT TERM

echo ""
echo "================================================"
echo "✅ Tauri + Qwen 14B 已启动"
echo ""
echo "访问方式:"
echo "  1. Tauri 窗口会自动打开"
echo "  2. 点击左侧导航 Chat → Chat Test"
echo "  3. 开始对话测试"
echo ""
echo "按 Ctrl+C 停止所有服务"
echo "================================================"
