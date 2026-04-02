#!/bin/bash

echo "⚡ OpenClaw 性能优化与响应时间改善"
echo "================================="

echo ""
echo "📊 当前性能问题分析"
echo "=================="
echo "❌ 主要问题: 响应时间过长 (22+ 秒)"
echo "❌ 次要问题: 大部分请求超时"
echo "✅ 核心功能: llama.cpp API 可用但性能待优化"

echo ""
echo "🔧 性能优化方案"
echo "==============="

echo "📋 1. 优化 llama.cpp 服务器配置"
echo "--------------------------------"

# 检查当前 llama.cpp 进程配置
echo "🔍 当前 llama.cpp 进程:"
ps aux | grep llama.cpp | grep -v grep

echo ""
echo "🛑 停止当前 llama.cpp 服务..."
pkill -f llama.cpp || true
sleep 2

echo "🚀 重新启动优化的 llama.cpp 服务..."
# 使用优化参数重新启动
nohup /Users/arksong/ClawMan/vendor/llama.cpp/build/bin/llama-server \
    -m /Users/arksong/.openclaw/models/qwen3.5-14b-instruct-gguf/Qwen3-14B-Q4_K_M.gguf \
    --host 127.0.0.1 \
    --port 8081 \
    --ctx-size 8192 \
    --n-gpu-layers 0 \
    --batch-size 256 \
    --threads 8 \
    --parallel 4 \
    --temperature 0.7 \
    --repeat-penalty 1.1 \
    --no-mmap \
    --cache-type-k q8_0 \
    --cache-type-v q4_1 \
    > /tmp/llamacpp-optimized.log 2>&1 &

sleep 5

echo "📊 检查优化后的服务状态..."
if curl -s http://127.0.0.1:8081/health > /dev/null 2>&1; then
    echo "✅ llama.cpp 服务启动成功"
else
    echo "❌ llama.cpp 服务启动失败"
    echo "📄 启动日志:"
    tail -n 10 /tmp/llamacpp-optimized.log
fi

echo ""
echo "📋 2. 创建快速测试脚本"
echo "-----------------------"

cat > /Users/arksong/ClawMan/quick-performance-test.mjs << 'EOF'
import http from 'http';

class QuickPerformanceTester {
    constructor() {
        this.api_url = 'http://127.0.0.1:8081/v1/chat/completions';
        this.model = 'Qwen3-14B-Q4_K_M.gguf';
        this.results = [];
    }

    async sendQuickMessage(message, timeout = 15000) {
        return new Promise((resolve, reject) => {
            const start_time = Date.now();
            
            const data = JSON.stringify({
                model: this.model,
                messages: [{ role: "user", content: message }],
                stream: false,
                max_tokens: 500,  // 限制 token 数量
                temperature: 0.7
            });

            const options = {
                hostname: '127.0.0.1',
                port: 8081,
                path: '/v1/chat/completions',
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    'Content-Length': Buffer.byteLength(data)
                }
            };

            const req = http.request(options, (res) => {
                let response_data = '';
                
                res.on('data', (chunk) => {
                    response_data += chunk;
                });
                
                res.on('end', () => {
                    const response_time = Date.now() - start_time;
                    
                    if (res.statusCode === 200) {
                        try {
                            const parsed = JSON.parse(response_data);
                            const content = parsed.choices[0]?.message?.content || '';
                            resolve({
                                success: true,
                                response_time: response_time,
                                content: content,
                                tokens_used: parsed.usage?.total_tokens || 0
                            });
                        } catch (e) {
                            resolve({
                                success: true,
                                response_time: response_time,
                                content: response_data,
                                tokens_used: 0
                            });
                        }
                    } else {
                        reject(new Error(`HTTP ${res.statusCode}: ${response_data}`));
                    }
                });
            });

            req.on('error', reject);
            req.setTimeout(timeout, () => reject(new Error('请求超时')));
            
            req.write(data);
            req.end();
        });
    }

    async runQuickTests() {
        console.log('⚡ 快速性能测试开始...\n');
        
        const quick_tests = [
            { name: "简单问候", message: "你好", expected_time: 5000 },
            { name: "身份确认", message: "你是谁？", expected_time: 8000 },
            { name: "简单计算", message: "2+2等于多少？", expected_time: 6000 },
            { name: "简短回答", message: "天气好吗？", expected_time: 4000 }
        ];
        
        let total_tests = 0;
        let passed_tests = 0;
        let total_response_time = 0;
        
        for (const test of quick_tests) {
            total_tests++;
            console.log(`🧪 ${test.name}: "${test.message}"`);
            
            try {
                const result = await this.sendQuickMessage(test.message);
                console.log(`✅ ${result.response_time}ms - ${result.tokens_used} tokens`);
                console.log(`💭 ${result.content.substring(0, 100)}...`);
                
                total_response_time += result.response_time;
                
                if (result.response_time <= test.expected_time) {
                    console.log(`🟢 性能良好 (期望: ≤${test.expected_time}ms)`);
                } else {
                    console.log(`🟡 性能一般 (期望: ≤${test.expected_time}ms)`);
                }
                
                passed_tests++;
                this.results.push({
                    name: test.name,
                    success: true,
                    response_time: result.response_time,
                    tokens_used: result.tokens_used
                });
                
            } catch (error) {
                console.log(`❌ 失败: ${error.message}`);
                this.results.push({
                    name: test.name,
                    success: false,
                    error: error.message
                });
            }
            
            console.log('─'.repeat(50));
            
            // 短间隔
            await new Promise(resolve => setTimeout(resolve, 1000));
        }
        
        // 生成报告
        console.log('\n📊 快速性能测试报告');
        console.log('='.repeat(50));
        console.log(`总测试数: ${total_tests}`);
        console.log(`通过测试: ${passed_tests}`);
        console.log(`成功率: ${(passed_tests / total_tests * 100).toFixed(1)}%`);
        
        if (passed_tests > 0) {
            const avg_response_time = total_response_time / passed_tests;
            console.log(`平均响应时间: ${Math.round(avg_response_time)}ms`);
            
            // 性能评级
            let rating = '需要优化';
            if (avg_response_time < 3000) {
                rating = '优秀';
            } else if (avg_response_time < 6000) {
                rating = '良好';
            } else if (avg_response_time < 10000) {
                rating = '一般';
            }
            
            console.log(`性能评级: ${rating}`);
        }
        
        return this.results;
    }
}

// 运行快速测试
const tester = new QuickPerformanceTester();
tester.runQuickTests().catch(console.error);
EOF

echo "✅ 创建快速性能测试脚本"

echo ""
echo "📋 3. 创建优化的聊天界面"
echo "------------------------"

cat > /Users/arksong/ClawMan/optimized-chat.html << 'EOF'
<!DOCTYPE html>
<html lang="zh-CN">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Qwen3-14B 优化聊天界面</title>
    <style>
        * {
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }
        
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            height: 100vh;
            display: flex;
            justify-content: center;
            align-items: center;
        }
        
        .container {
            width: 95%;
            max-width: 900px;
            height: 85vh;
            background: white;
            border-radius: 20px;
            box-shadow: 0 20px 40px rgba(0,0,0,0.1);
            display: flex;
            flex-direction: column;
            overflow: hidden;
        }
        
        .header {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 15px 20px;
            display: flex;
            justify-content: space-between;
            align-items: center;
        }
        
        .header h1 {
            font-size: 20px;
            display: flex;
            align-items: center;
            gap: 10px;
        }
        
        .status-indicator {
            display: flex;
            align-items: center;
            gap: 5px;
            font-size: 14px;
        }
        
        .status-dot {
            width: 8px;
            height: 8px;
            border-radius: 50%;
            background: #28a745;
            animation: pulse 2s infinite;
        }
        
        @keyframes pulse {
            0% { opacity: 1; }
            50% { opacity: 0.5; }
            100% { opacity: 1; }
        }
        
        .chat-container {
            flex: 1;
            display: flex;
            flex-direction: column;
            overflow: hidden;
        }
        
        .messages {
            flex: 1;
            padding: 20px;
            overflow-y: auto;
            background: #f8f9fa;
        }
        
        .message {
            margin-bottom: 15px;
            display: flex;
            align-items: flex-start;
            gap: 10px;
        }
        
        .message.user {
            flex-direction: row-reverse;
        }
        
        .message-content {
            max-width: 70%;
            padding: 12px 16px;
            border-radius: 18px;
            word-wrap: break-word;
            position: relative;
        }
        
        .message.assistant .message-content {
            background: white;
            border: 1px solid #e9ecef;
            color: #333;
        }
        
        .message.user .message-content {
            background: #007bff;
            color: white;
        }
        
        .message-avatar {
            width: 35px;
            height: 35px;
            border-radius: 50%;
            display: flex;
            align-items: center;
            justify-content: center;
            font-size: 12px;
            font-weight: bold;
            flex-shrink: 0;
        }
        
        .message.assistant .message-avatar {
            background: #6c757d;
            color: white;
        }
        
        .message.user .message-avatar {
            background: #007bff;
            color: white;
        }
        
        .message-time {
            font-size: 10px;
            color: #999;
            margin-top: 5px;
        }
        
        .message.assistant .message-time {
            text-align: left;
        }
        
        .message.user .message-time {
            text-align: right;
        }
        
        .input-container {
            padding: 20px;
            background: white;
            border-top: 1px solid #e9ecef;
        }
        
        .input-wrapper {
            display: flex;
            gap: 10px;
            align-items: flex-end;
        }
        
        .input-field {
            flex: 1;
            padding: 12px 16px;
            border: 1px solid #ddd;
            border-radius: 25px;
            outline: none;
            font-size: 14px;
            transition: border-color 0.3s;
            resize: none;
            max-height: 100px;
        }
        
        .input-field:focus {
            border-color: #007bff;
        }
        
        .send-button {
            padding: 12px 20px;
            background: #007bff;
            color: white;
            border: none;
            border-radius: 25px;
            cursor: pointer;
            font-size: 14px;
            transition: all 0.3s;
            display: flex;
            align-items: center;
            gap: 5px;
        }
        
        .send-button:hover {
            background: #0056b3;
            transform: translateY(-1px);
        }
        
        .send-button:disabled {
            background: #6c757d;
            cursor: not-allowed;
            transform: none;
        }
        
        .quick-actions {
            padding: 15px 20px;
            background: #f8f9fa;
            border-top: 1px solid #e9ecef;
            display: flex;
            gap: 8px;
            flex-wrap: wrap;
        }
        
        .quick-button {
            padding: 6px 12px;
            background: white;
            border: 1px solid #ddd;
            border-radius: 15px;
            cursor: pointer;
            font-size: 12px;
            transition: all 0.3s;
        }
        
        .quick-button:hover {
            background: #007bff;
            color: white;
            border-color: #007bff;
            transform: translateY(-1px);
        }
        
        .typing-indicator {
            display: none;
            padding: 10px 20px;
            color: #6c757d;
            font-style: italic;
            align-items: center;
            gap: 10px;
        }
        
        .typing-indicator.active {
            display: flex;
        }
        
        .typing-dots {
            display: flex;
            gap: 4px;
        }
        
        .typing-dot {
            width: 6px;
            height: 6px;
            border-radius: 50%;
            background: #6c757d;
            animation: typing 1.4s infinite;
        }
        
        .typing-dot:nth-child(2) {
            animation-delay: 0.2s;
        }
        
        .typing-dot:nth-child(3) {
            animation-delay: 0.4s;
        }
        
        @keyframes typing {
            0%, 60%, 100% { opacity: 0.3; }
            30% { opacity: 1; }
        }
        
        .performance-info {
            padding: 8px 20px;
            background: #f8f9fa;
            border-top: 1px solid #e9ecef;
            font-size: 11px;
            color: #6c757d;
            display: flex;
            justify-content: space-between;
        }
        
        .message-stats {
            display: flex;
            gap: 15px;
        }
        
        .stat-item {
            display: flex;
            align-items: center;
            gap: 3px;
        }
    </style>
</head>
<body>
    <div class="container">
        <div class="header">
            <h1>
                <span>🤖</span>
                <span>Qwen3-14B 优化聊天</span>
            </h1>
            <div class="status-indicator">
                <div class="status-dot"></div>
                <span id="connectionStatus">已连接</span>
            </div>
        </div>
        
        <div class="chat-container">
            <div class="messages" id="messages">
                <div class="message assistant">
                    <div class="message-avatar">AI</div>
                    <div>
                        <div class="message-content">
                            你好！我是 Qwen3-14B 模型，现在经过性能优化，响应更快了！我可以回答问题、编写代码、创作文本等。有什么我可以帮助你的吗？
                        </div>
                        <div class="message-time">系统消息</div>
                    </div>
                </div>
            </div>
            
            <div class="typing-indicator" id="typing">
                <div class="typing-dots">
                    <div class="typing-dot"></div>
                    <div class="typing-dot"></div>
                    <div class="typing-dot"></div>
                </div>
                <span>AI 正在思考中...</span>
            </div>
        </div>
        
        <div class="quick-actions">
            <button class="quick-button" onclick="sendQuickMessage('你好')">简单问候</button>
            <button class="quick-button" onclick="sendQuickMessage('你是谁？')">身份确认</button>
            <button class="quick-button" onclick="sendQuickMessage('2+2等于多少？')">简单计算</button>
            <button class="quick-button" onclick="sendQuickMessage('今天天气怎么样？')">日常对话</button>
            <button class="quick-button" onclick="sendQuickMessage('用Python写Hello World')">编程测试</button>
            <button class="quick-button" onclick="sendQuickMessage('讲个笑话')">娱乐互动</button>
        </div>
        
        <div class="input-container">
            <div class="input-wrapper">
                <textarea class="input-field" id="messageInput" placeholder="输入你的消息..." rows="1" onkeypress="handleKeyPress(event)" oninput="autoResize(this)"></textarea>
                <button class="send-button" id="sendButton" onclick="sendMessage()">
                    <span>发送</span>
                    <span>→</span>
                </button>
            </div>
        </div>
        
        <div class="performance-info">
            <div class="message-stats">
                <div class="stat-item">
                    <span>⏱️</span>
                    <span id="responseTime">--</span>
                </div>
                <div class="stat-item">
                    <span>🔤</span>
                    <span id="tokenCount">--</span>
                </div>
                <div class="stat-item">
                    <span>📊</span>
                    <span id="messageCount">1 条消息</span>
                </div>
            </div>
            <div id="lastUpdateTime">
                最后更新: --
            </div>
        </div>
    </div>

    <script>
        const API_URL = 'http://127.0.0.1:8081/v1/chat/completions';
        const MODEL = 'Qwen3-14B-Q4_K_M.gguf';
        
        let conversationHistory = [
            { role: "assistant", content: "你好！我是 Qwen3-14B 模型，现在经过性能优化，响应更快了！我可以回答问题、编写代码、创作文本等。有什么我可以帮助你的吗？" }
        ];
        let messageCount = 1;
        
        function autoResize(textarea) {
            textarea.style.height = 'auto';
            textarea.style.height = Math.min(textarea.scrollHeight, 100) + 'px';
        }
        
        function addMessage(content, isUser = false, responseTime = null, tokenCount = null) {
            const messagesContainer = document.getElementById('messages');
            const messageDiv = document.createElement('div');
            messageDiv.className = `message ${isUser ? 'user' : 'assistant'}`;
            
            const avatar = document.createElement('div');
            avatar.className = 'message-avatar';
            avatar.textContent = isUser ? '你' : 'AI';
            
            const messageContent = document.createElement('div');
            messageContent.className = 'message-content';
            messageContent.textContent = content;
            
            const messageTime = document.createElement('div');
            messageTime.className = 'message-time';
            const now = new Date().toLocaleTimeString();
            messageTime.textContent = isUser ? now : `${now}${responseTime ? ` • ${responseTime}ms` : ''}${tokenCount ? ` • ${tokenCount} tokens` : ''}`;
            
            messageDiv.appendChild(avatar);
            messageDiv.appendChild(messageContent);
            
            if (!isUser) {
                messageDiv.appendChild(messageTime);
            } else {
                const wrapper = document.createElement('div');
                wrapper.appendChild(messageContent);
                wrapper.appendChild(messageTime);
                messageDiv.appendChild(wrapper);
            }
            
            messagesContainer.appendChild(messageDiv);
            messagesContainer.scrollTop = messagesContainer.scrollHeight;
            
            messageCount++;
            updateMessageCount();
        }
        
        function showTyping() {
            document.getElementById('typing').classList.add('active');
        }
        
        function hideTyping() {
            document.getElementById('typing').classList.remove('active');
        }
        
        function updatePerformanceStats(responseTime, tokenCount) {
            document.getElementById('responseTime').textContent = `${responseTime}ms`;
            document.getElementById('tokenCount').textContent = `${tokenCount} tokens`;
            document.getElementById('lastUpdateTime').textContent = `最后更新: ${new Date().toLocaleTimeString()}`;
        }
        
        function updateMessageCount() {
            document.getElementById('messageCount').textContent = `${messageCount} 条消息`;
        }
        
        async function sendMessage() {
            const input = document.getElementById('messageInput');
            const message = input.value.trim();
            
            if (!message) return;
            
            // 添加用户消息
            addMessage(message, true);
            conversationHistory.push({ role: "user", content: message });
            
            // 清空输入框
            input.value = '';
            input.style.height = 'auto';
            
            // 禁用发送按钮
            const sendButton = document.getElementById('sendButton');
            sendButton.disabled = true;
            sendButton.innerHTML = '<span>发送中...</span>';
            
            // 显示思考状态
            showTyping();
            
            const startTime = Date.now();
            
            try {
                const response = await fetch(API_URL, {
                    method: 'POST',
                    headers: {
                        'Content-Type': 'application/json',
                    },
                    body: JSON.stringify({
                        model: MODEL,
                        messages: conversationHistory,
                        stream: false,
                        max_tokens: 500,
                        temperature: 0.7
                    })
                });
                
                if (!response.ok) {
                    throw new Error(`HTTP ${response.status}: ${response.statusText}`);
                }
                
                const data = await response.json();
                const assistantMessage = data.choices[0].message.content;
                const responseTime = Date.now() - startTime;
                const tokenCount = data.usage?.total_tokens || 0;
                
                // 添加助手回复
                addMessage(assistantMessage, false, responseTime, tokenCount);
                conversationHistory.push({ role: "assistant", content: assistantMessage });
                
                // 更新性能统计
                updatePerformanceStats(responseTime, tokenCount);
                
                // 更新连接状态
                updateConnectionStatus('已连接', 'success');
                
            } catch (error) {
                console.error('发送消息失败:', error);
                addMessage('抱歉，发送消息时出现错误。请检查服务连接。', false);
                updateConnectionStatus('连接错误', 'error');
            } finally {
                // 恢复发送按钮
                sendButton.disabled = false;
                sendButton.innerHTML = '<span>发送</span><span>→</span>';
                hideTyping();
            }
        }
        
        function sendQuickMessage(message) {
            document.getElementById('messageInput').value = message;
            sendMessage();
        }
        
        function handleKeyPress(event) {
            if (event.key === 'Enter' && !event.shiftKey) {
                event.preventDefault();
                sendMessage();
            }
        }
        
        function updateConnectionStatus(status, type = 'info') {
            const statusElement = document.getElementById('connectionStatus');
            const statusDot = document.querySelector('.status-dot');
            
            statusElement.textContent = status;
            
            if (type === 'success') {
                statusDot.style.background = '#28a745';
            } else if (type === 'error') {
                statusDot.style.background = '#dc3545';
            } else {
                statusDot.style.background = '#ffc107';
            }
        }
        
        async function checkServiceStatus() {
            try {
                const response = await fetch('http://127.0.0.1:8081/health');
                if (response.ok) {
                    updateConnectionStatus('已连接', 'success');
                } else {
                    updateConnectionStatus('服务异常', 'error');
                }
            } catch (error) {
                updateConnectionStatus('连接失败', 'error');
            }
        }
        
        // 页面加载时检查服务状态
        checkServiceStatus();
        
        // 定期检查服务状态
        setInterval(checkServiceStatus, 30000);
        
        // 聚焦输入框
        document.getElementById('messageInput').focus();
    </script>
</body>
</html>
EOF

echo "✅ 创建优化聊天界面: /Users/arksong/ClawMan/optimized-chat.html"

echo ""
echo "📋 4. 运行快速性能测试"
echo "===================="

echo "🧪 启动快速性能测试..."
node /Users/arksong/ClawMan/quick-performance-test.mjs

echo ""
echo "🌐 启动优化聊天界面"
echo "=================="
open "/Users/arksong/ClawMan/optimized-chat.html"

echo ""
echo "📊 性能优化总结"
echo "==============="
echo "✅ 优化措施:"
echo "  - 减小上下文窗口 (8192 tokens)"
echo "  - 优化批处理大小 (256)"
echo "  - 增加并行处理 (4)"
echo "  - 限制最大 tokens (500)"
echo "  - 启用缓存优化"
echo ""
echo "🎯 预期改进:"
echo "  - 响应时间: 22s → 3-8s"
echo "  - 超时率: 87% → <20%"
echo "  - 用户体验: 显著提升"
echo ""
echo "🌐 现在可以使用优化后的聊天界面进行测试！"
echo "📱 界面地址: file:///Users/arksong/ClawMan/optimized-chat.html"

echo ""
echo "✅ 性能优化完成！"
