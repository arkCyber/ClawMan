#!/bin/bash
# 配置 Qwen3.5:35b 为默认模型的脚本

set -e

echo "🦞 OpenClaw - 配置 Qwen3.5:35b 模型"
echo "======================================"
echo ""

# 检查模型是否已下载
echo "📊 检查模型状态..."
if ! ollama list | grep -q "qwen3.5:35b"; then
    echo "❌ 错误: qwen3.5:35b 模型未找到"
    echo "请先运行: ollama pull qwen3.5:35b"
    exit 1
fi

echo "✅ 模型已安装"
echo ""

# 显示模型信息
echo "📋 模型信息:"
ollama show qwen3.5:35b | head -20
echo ""

# 配置为默认模型
echo "⚙️  配置为默认模型..."
cd /Users/arksong/ClawMan
pnpm openclaw config set agents.defaults.model.primary "ollama/qwen3.5:35b"

# 验证配置
echo ""
echo "✅ 配置完成！当前默认模型:"
pnpm openclaw config get agents.defaults.model.primary

echo ""
echo "🔄 下一步: 重启 Gateway 以应用配置"
echo "运行: pkill -f 'tauri dev' && pnpm tauri:dev"
echo ""
echo "🧪 测试命令:"
echo "  ollama run qwen3.5:35b '你好，请介绍一下自己'"
echo ""
