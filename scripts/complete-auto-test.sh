#!/bin/bash

echo "🚀 OpenClaw 完整自动化测试套件"
echo "============================="

echo ""
echo "📊 服务状态检查"
echo "==============="

# 检查 llama.cpp 服务
echo "🔍 检查 llama.cpp 服务..."
llama_status=$(curl -s http://127.0.0.1:8081/health 2>/dev/null)
if [[ $llama_status == *"ok"* ]]; then
    echo "✅ llama.cpp 服务正常运行"
    LLMACA_STATUS="OK"
else
    echo "❌ llama.cpp 服务异常"
    LLMACA_STATUS="FAIL"
fi

# 检查 OpenClaw 网关
echo "🔍 检查 OpenClaw 网关..."
gateway_status=$(curl -s http://127.0.0.1:18789/health 2>/dev/null)
if [[ $gateway_status == *"live"* ]]; then
    echo "✅ OpenClaw 网关正常运行"
    GATEWAY_STATUS="OK"
else
    echo "❌ OpenClaw 网关异常"
    GATEWAY_STATUS="FAIL"
fi

echo ""
echo "🧪 创建综合自动化测试"
echo "==================="

cat > /Users/arksong/ClawMan/comprehensive-auto-test.mjs << 'EOF'
import http from 'http';
import fs from 'fs';

class ComprehensiveAutoTest {
    constructor() {
        this.llamacpp_url = 'http://127.0.0.1:8081/v1/chat/completions';
        this.gateway_url = 'http://127.0.0.1:18789';
        this.model = 'Qwen3-14B-Q4_K_M.gguf';
        this.test_results = {
            timestamp: new Date().toISOString(),
            service_status: {},
            api_tests: [],
            performance_tests: [],
            functionality_tests: [],
            summary: {
                total_tests: 0,
                passed_tests: 0,
                failed_tests: 0,
                success_rate: 0
            }
        };
    }

    async sleep(ms) {
        return new Promise(resolve => setTimeout(resolve, ms));
    }

    async checkServiceHealth() {
        console.log('🔍 检查服务健康状态...');
        
        // 检查 llama.cpp
        try {
            const llama_response = await this.httpGet('http://127.0.0.1:8081/health');
            this.test_results.service_status.llamacpp = {
                status: 'OK',
                response_time: llama_response.response_time,
                details: llama_response.data
            };
            console.log('✅ llama.cpp: 正常');
        } catch (error) {
            this.test_results.service_status.llamacpp = {
                status: 'FAIL',
                error: error.message
            };
            console.log('❌ llama.cpp: ' + error.message);
        }
        
        // 检查 OpenClaw 网关
        try {
            const gateway_response = await this.httpGet('http://127.0.0.1:18789/health');
            this.test_results.service_status.gateway = {
                status: 'OK',
                response_time: gateway_response.response_time,
                details: gateway_response.data
            };
            console.log('✅ OpenClaw 网关: 正常');
        } catch (error) {
            this.test_results.service_status.gateway = {
                status: 'FAIL',
                error: error.message
            };
            console.log('❌ OpenClaw 网关: ' + error.message);
        }
    }

    async httpGet(url) {
        return new Promise((resolve, reject) => {
            const start_time = Date.now();
            const req = http.get(url, (res) => {
                let data = '';
                res.on('data', chunk => data += chunk);
                res.on('end', () => {
                    resolve({
                        statusCode: res.statusCode,
                        data: data,
                        response_time: Date.now() - start_time
                    });
                });
            });
            req.on('error', reject);
            req.setTimeout(5000, () => reject(new Error('请求超时')));
        });
    }

    async sendChatMessage(message, max_tokens = 200, timeout = 15000) {
        return new Promise((resolve, reject) => {
            const start_time = Date.now();
            
            const data = JSON.stringify({
                model: this.model,
                messages: [{ role: "user", content: message }],
                stream: false,
                max_tokens: max_tokens,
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
                                tokens_used: parsed.usage?.total_tokens || 0,
                                prompt_tokens: parsed.usage?.prompt_tokens || 0,
                                completion_tokens: parsed.usage?.completion_tokens || 0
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

    async runAPITests() {
        console.log('\n🧪 API 连接性测试');
        console.log('==================');
        
        const api_tests = [
            {
                name: "基础连接测试",
                message: "测试",
                max_tokens: 50,
                expected_time: 5000
            },
            {
                name: "短消息测试", 
                message: "你好",
                max_tokens: 100,
                expected_time: 8000
            },
            {
                name: "中等长度测试",
                message: "请简单介绍一下你自己",
                max_tokens: 150,
                expected_time: 10000
            }
        ];
        
        for (const test of api_tests) {
            console.log(`\n📋 ${test.name}:`);
            console.log(`📝 消息: "${test.message}"`);
            
            this.test_results.summary.total_tests++;
            
            try {
                const result = await this.sendChatMessage(test.message, test.max_tokens);
                
                console.log(`✅ 成功 - ${result.response_time}ms`);
                console.log(`💭 回复: ${result.content.substring(0, 100)}...`);
                console.log(`🔤 Tokens: ${result.tokens_used} (输入: ${result.prompt_tokens}, 输出: ${result.completion_tokens})`);
                
                // 性能评估
                const performance_rating = this.getPerformanceRating(result.response_time, test.expected_time);
                console.log(`⚡ 性能: ${performance_rating.rating} (${performance_rating.comment})`);
                
                this.test_results.api_tests.push({
                    name: test.name,
                    success: true,
                    response_time: result.response_time,
                    tokens_used: result.tokens_used,
                    content_length: result.content.length,
                    performance_rating: performance_rating.rating
                });
                
                this.test_results.summary.passed_tests++;
                
            } catch (error) {
                console.log(`❌ 失败: ${error.message}`);
                
                this.test_results.api_tests.push({
                    name: test.name,
                    success: false,
                    error: error.message
                });
                
                this.test_results.summary.failed_tests++;
            }
            
            // 测试间隔
            await this.sleep(1000);
        }
    }

    async runPerformanceTests() {
        console.log('\n⚡ 性能基准测试');
        console.log('================');
        
        const performance_tests = [
            {
                name: "快速响应测试",
                message: "OK",
                max_tokens: 10,
                target_time: 3000
            },
            {
                name: "标准响应测试", 
                message: "你好吗？",
                max_tokens: 50,
                target_time: 6000
            },
            {
                name: "复杂响应测试",
                message: "请简单解释什么是人工智能",
                max_tokens: 100,
                target_time: 12000
            }
        ];
        
        for (const test of performance_tests) {
            console.log(`\n📋 ${test.name}:`);
            console.log(`🎯 目标时间: ≤${test.target_time}ms`);
            
            this.test_results.summary.total_tests++;
            
            try {
                const result = await this.sendChatMessage(test.message, test.max_tokens);
                
                console.log(`⏱️  实际时间: ${result.response_time}ms`);
                console.log(`🔤 Tokens: ${result.tokens_used}`);
                
                // 性能评估
                const meets_target = result.response_time <= test.target_time;
                const performance_score = Math.min(100, (test.target_time / result.response_time) * 100);
                
                console.log(`🎯 目标达成: ${meets_target ? '✅' : '❌'}`);
                console.log(`📊 性能评分: ${performance_score.toFixed(1)}/100`);
                
                this.test_results.performance_tests.push({
                    name: test.name,
                    success: true,
                    response_time: result.response_time,
                    target_time: test.target_time,
                    meets_target: meets_target,
                    performance_score: performance_score,
                    tokens_used: result.tokens_used
                });
                
                this.test_results.summary.passed_tests++;
                
            } catch (error) {
                console.log(`❌ 失败: ${error.message}`);
                
                this.test_results.performance_tests.push({
                    name: test.name,
                    success: false,
                    error: error.message
                });
                
                this.test_results.summary.failed_tests++;
            }
            
            await this.sleep(2000);
        }
    }

    async runFunctionalityTests() {
        console.log('\n🎯 功能性测试');
        console.log('==============');
        
        const functionality_tests = [
            {
                name: "身份识别测试",
                message: "你是哪个模型？",
                keywords: ["qwen", "通义千问", "模型"],
                max_tokens: 100
            },
            {
                name: "中文理解测试",
                message: "请用中文回答：1+1等于多少？",
                keywords: ["2", "等于", "中文"],
                max_tokens: 80
            },
            {
                name: "逻辑推理测试",
                message: "如果今天下雨，地面会湿。今天地面是湿的，说明什么？",
                keywords: ["下雨", "逻辑", "推理"],
                max_tokens: 120
            },
            {
                name: "编程能力测试",
                message: "用Python写一个打印Hello World的代码",
                keywords: ["python", "print", "hello world"],
                max_tokens: 100
            },
            {
                name: "创意能力测试",
                message: "请写一个关于科技的四字成语",
                keywords: ["科技", "成语", "创新"],
                max_tokens: 80
            }
        ];
        
        for (const test of functionality_tests) {
            console.log(`\n📋 ${test.name}:`);
            console.log(`📝 消息: "${test.message}"`);
            console.log(`🔍 关键词: [${test.keywords.join(', ')}]`);
            
            this.test_results.summary.total_tests++;
            
            try {
                const result = await this.sendChatMessage(test.message, test.max_tokens);
                
                console.log(`💭 回复: ${result.content.substring(0, 150)}...`);
                
                // 检查关键词匹配
                const found_keywords = test.keywords.filter(keyword => 
                    result.content.toLowerCase().includes(keyword.toLowerCase())
                );
                
                const keyword_match_rate = (found_keywords.length / test.keywords.length) * 100;
                
                console.log(`🔍 关键词匹配: ${found_keywords.length}/${test.keywords.length} (${keyword_match_rate.toFixed(1)}%)`);
                console.log(`⏱️  响应时间: ${result.response_time}ms`);
                
                // 功能评估
                let functionality_score = 0;
                if (keyword_match_rate >= 80) functionality_score += 50;
                if (result.response_time <= 15000) functionality_score += 30;
                if (result.content.length >= 20) functionality_score += 20;
                
                console.log(`📊 功能评分: ${functionality_score}/100`);
                
                this.test_results.functionality_tests.push({
                    name: test.name,
                    success: true,
                    response_time: result.response_time,
                    content_length: result.content.length,
                    keywords_found: found_keywords,
                    keyword_match_rate: keyword_match_rate,
                    functionality_score: functionality_score
                });
                
                this.test_results.summary.passed_tests++;
                
            } catch (error) {
                console.log(`❌ 失败: ${error.message}`);
                
                this.test_results.functionality_tests.push({
                    name: test.name,
                    success: false,
                    error: error.message
                });
                
                this.test_results.summary.failed_tests++;
            }
            
            await this.sleep(2000);
        }
    }

    getPerformanceRating(actual_time, expected_time) {
        const ratio = actual_time / expected_time;
        
        if (ratio <= 0.5) {
            return { rating: '优秀', comment: '非常快' };
        } else if (ratio <= 1.0) {
            return { rating: '良好', comment: '符合预期' };
        } else if (ratio <= 2.0) {
            return { rating: '一般', comment: '稍慢' };
        } else {
            return { rating: '需要优化', comment: '太慢' };
        }
    }

    generateReport() {
        console.log('\n📊 综合测试报告');
        console.log('='.repeat(60));
        
        // 计算总体成功率
        if (this.test_results.summary.total_tests > 0) {
            this.test_results.summary.success_rate = 
                (this.test_results.summary.passed_tests / this.test_results.summary.total_tests * 100).toFixed(1);
        }
        
        console.log(`📈 总体统计:`);
        console.log(`   总测试数: ${this.test_results.summary.total_tests}`);
        console.log(`   通过测试: ${this.test_results.summary.passed_tests}`);
        console.log(`   失败测试: ${this.test_results.summary.failed_tests}`);
        console.log(`   成功率: ${this.test_results.summary.success_rate}%`);
        
        // API 测试统计
        console.log(`\n🔗 API 测试统计:`);
        const api_passed = this.test_results.api_tests.filter(t => t.success).length;
        const api_total = this.test_results.api_tests.length;
        console.log(`   通过率: ${api_total > 0 ? (api_passed / api_total * 100).toFixed(1) : 0}%`);
        
        if (api_passed > 0) {
            const api_avg_time = this.test_results.api_tests
                .filter(t => t.success)
                .reduce((sum, t) => sum + t.response_time, 0) / api_passed;
            console.log(`   平均响应时间: ${Math.round(api_avg_time)}ms`);
        }
        
        // 性能测试统计
        console.log(`\n⚡ 性能测试统计:`);
        const perf_passed = this.test_results.performance_tests.filter(t => t.success).length;
        const perf_total = this.test_results.performance_tests.length;
        console.log(`   通过率: ${perf_total > 0 ? (perf_passed / perf_total * 100).toFixed(1) : 0}%`);
        
        const target_met = this.test_results.performance_tests.filter(t => t.success && t.meets_target).length;
        console.log(`   目标达成率: ${perf_passed > 0 ? (target_met / perf_passed * 100).toFixed(1) : 0}%`);
        
        if (perf_passed > 0) {
            const avg_perf_score = this.test_results.performance_tests
                .filter(t => t.success)
                .reduce((sum, t) => sum + t.performance_score, 0) / perf_passed;
            console.log(`   平均性能评分: ${avg_perf_score.toFixed(1)}/100`);
        }
        
        // 功能测试统计
        console.log(`\n🎯 功能测试统计:`);
        const func_passed = this.test_results.functionality_tests.filter(t => t.success).length;
        const func_total = this.test_results.functionality_tests.length;
        console.log(`   通过率: ${func_total > 0 ? (func_passed / func_total * 100).toFixed(1) : 0}%`);
        
        if (func_passed > 0) {
            const avg_func_score = this.test_results.functionality_tests
                .filter(t => t.success)
                .reduce((sum, t) => sum + t.functionality_score, 0) / func_passed;
            console.log(`   平均功能评分: ${avg_func_score.toFixed(1)}/100`);
        }
        
        // 总体评估
        console.log(`\n🎯 总体评估:`);
        const success_rate = parseFloat(this.test_results.summary.success_rate);
        
        if (success_rate >= 90) {
            console.log(`🎉 优秀！系统运行非常稳定，性能良好`);
        } else if (success_rate >= 75) {
            console.log(`✅ 良好！系统基本稳定，有少量优化空间`);
        } else if (success_rate >= 50) {
            console.log(`⚠️  一般！系统可用但需要进一步优化`);
        } else {
            console.log(`❌ 需要改进！系统存在较多问题`);
        }
        
        // 保存详细报告
        try {
            fs.writeFileSync('/Users/arksong/ClawMan/comprehensive-test-report.json', 
                JSON.stringify(this.test_results, null, 2));
            console.log(`\n📄 详细报告已保存: /Users/arksong/ClawMan/comprehensive-test-report.json`);
        } catch (error) {
            console.log(`\n⚠️  无法保存报告文件: ${error.message}`);
        }
        
        return this.test_results;
    }

    async runComprehensiveTest() {
        console.log('🚀 开始综合自动化测试...\n');
        
        // 1. 服务健康检查
        await this.checkServiceHealth();
        
        // 2. API 连接性测试
        await this.runAPITests();
        
        // 3. 性能基准测试
        await this.runPerformanceTests();
        
        // 4. 功能性测试
        await this.runFunctionalityTests();
        
        // 5. 生成报告
        return this.generateReport();
    }
}

// 运行综合测试
const tester = new ComprehensiveAutoTest();
tester.runComprehensiveTest().catch(console.error);
EOF

echo "✅ 创建综合自动化测试脚本"

echo ""
echo "🚀 运行综合自动化测试"
echo "===================="

node /Users/arksong/ClawMan/comprehensive-auto-test.mjs

echo ""
echo "📊 测试完成！"
echo "============="
echo "📄 详细报告: /Users/arksong/ClawMan/comprehensive-test-report.json"
echo "🌐 优化聊天界面: /Users/arksong/ClawMan/optimized-chat.html"

echo ""
echo "🎯 快速测试命令"
echo "==============="
echo "# 单独快速测试:"
echo "node /Users/arksong/ClawMan/quick-performance-test.mjs"
echo ""
echo "# llama.cpp 直接测试:"
echo "node /Users/arksong/ClawMan/llamacpp-direct-test.mjs"
echo ""
echo "# 查看服务状态:"
echo "curl -s http://127.0.0.1:8081/health"
echo "curl -s http://127.0.0.1:18789/health"

echo ""
echo "✅ 自动化测试套件部署完成！"
