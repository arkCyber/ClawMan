#!/bin/bash

# 自动化聊天测试脚本
# 自动向 OpenClaw 网关发送测试消息并验证 API key 注入修复

set -e

# 颜色定义
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m'

echo ""
echo "=================================="
echo "🤖 自动化聊天测试"
echo "=================================="
echo ""

# 配置
GATEWAY_URL="http://127.0.0.1:18789"
MODEL="Qwen3-14B-Q4_K_M.gguf"
PROVIDER="llamacpp"
TEST_COUNT=0
PASS_COUNT=0
FAIL_COUNT=0

# 测试消息
declare -a MESSAGES=(
    "你好，请用一句话介绍量子纠缠"
    "What is a black hole?"
    "请解释相对论的基本概念"
)

# 函数：检查网关健康
check_gateway() {
    echo -n "检查网关健康状态... "
    if curl -s "$GATEWAY_URL/health" > /dev/null 2>&1; then
        echo -e "${GREEN}✓ OK${NC}"
        return 0
    else
        echo -e "${RED}✗ FAILED${NC}"
        echo "网关未响应: $GATEWAY_URL"
        return 1
    fi
}

# 函数：发送聊天消息
send_message() {
    local message=$1
    local index=$2
    
    TEST_COUNT=$((TEST_COUNT + 1))
    echo ""
    echo -e "${BLUE}[测试 $TEST_COUNT]${NC} 发送消息："
    echo "  消息: $message"
    echo ""
    
    # 发送请求
    echo -n "  等待响应... "
    
    local response=$(curl -s -X POST "$GATEWAY_URL/api/chat" \
        -H "Content-Type: application/json" \
        -d "{\"message\": \"$message\", \"model\": \"$MODEL\", \"provider\": \"$PROVIDER\"}" \
        2>&1 || echo "")
    
    if [ -z "$response" ]; then
        echo -e "${RED}✗ 无响应${NC}"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        return 1
    fi
    
    # 检查是否包含错误
    if echo "$response" | grep -q "No API key\|API key required\|error"; then
        echo -e "${RED}✗ 错误${NC}"
        echo "  错误信息: $response"
        FAIL_COUNT=$((FAIL_COUNT + 1))
        return 1
    fi
    
    # 检查是否有有效响应
    if echo "$response" | grep -q "content\|text\|response"; then
        echo -e "${GREEN}✓ 成功${NC}"
        echo "  响应预览: $(echo "$response" | head -c 100)..."
        PASS_COUNT=$((PASS_COUNT + 1))
        return 0
    else
        echo -e "${YELLOW}⚠ 未知状态${NC}"
        echo "  原始响应: $response"
        return 1
    fi
}

# 函数：监控日志
monitor_logs() {
    echo ""
    echo -e "${BLUE}📋 日志监控${NC}"
    echo "查看最近的日志中 API key 注入的证据..."
    echo ""
    
    if [ -f /tmp/openclaw/openclaw-*.log ]; then
        tail -20 /tmp/openclaw/openclaw-*.log | grep -i "attempt.streamFn\|apiKey" || echo "  (未找到相关日志)"
    else
        echo "  (日志文件不存在)"
    fi
}

# 主程序
main() {
    # 检查网关
    if ! check_gateway; then
        echo -e "${RED}❌ 网关不可用，无法进行测试${NC}"
        exit 1
    fi
    
    # 发送测试消息
    echo ""
    echo -e "${BLUE}📤 发送测试消息${NC}"
    echo "=================================="
    
    for msg in "${MESSAGES[@]}"; do
        send_message "$msg"
        sleep 2  # 消息间隔
    done
    
    # 显示日志
    monitor_logs
    
    # 生成报告
    echo ""
    echo "=================================="
    echo -e "${BLUE}📊 测试报告${NC}"
    echo "=================================="
    echo "总测试: $TEST_COUNT"
    echo -e "成功: ${GREEN}$PASS_COUNT${NC}"
    echo -e "失败: ${RED}$FAIL_COUNT${NC}"
    echo ""
    
    if [ $FAIL_COUNT -eq 0 ] && [ $PASS_COUNT -gt 0 ]; then
        echo -e "${GREEN}✨ 所有测试通过！修复验证成功！✨${NC}"
        return 0
    else
        echo -e "${YELLOW}⚠ 部分测试未通过，请检查日志${NC}"
        return 1
    fi
}

main "$@"
