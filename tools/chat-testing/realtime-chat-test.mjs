import http from "http";
import readline from "readline";

class RealtimeChatTest {
  constructor() {
    this.apiEndpoint = "http://127.0.0.1:18790/api/chat";
    this.sessionId = this.generateSessionId();
    this.messageHistory = [];
    this.testResults = [];
  }

  generateSessionId() {
    return "test_session_" + Date.now() + "_" + Math.random().toString(36).substr(2, 9);
  }

  async sendMessage(message, testName = null) {
    const startTime = Date.now();

    console.log(`\n🤖 你: ${message}`);
    console.log("⏳ AI 正在思考...");

    return new Promise((resolve) => {
      const data = JSON.stringify({
        message: message,
        sessionId: this.sessionId,
      });

      const options = {
        hostname: "127.0.0.1",
        port: 18790,
        path: "/api/chat",
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          "Content-Length": Buffer.byteLength(data),
        },
      };

      const req = http.request(options, (res) => {
        let response_data = "";

        res.on("data", (chunk) => {
          response_data += chunk;
        });

        res.on("end", () => {
          const responseTime = Date.now() - startTime;

          if (res.statusCode === 200) {
            try {
              const parsed = JSON.parse(response_data);
              const content = parsed.choices?.[0]?.message?.content || "";

              console.log(`🤖 AI: ${content}`);
              console.log(`⏱️  响应时间: ${responseTime}ms`);

              // 添加到历史记录
              this.messageHistory.push({
                role: "user",
                content: message,
                timestamp: new Date().toISOString(),
              });

              this.messageHistory.push({
                role: "assistant",
                content: content,
                timestamp: new Date().toISOString(),
                responseTime: responseTime,
              });

              // 记录测试结果
              if (testName) {
                this.testResults.push({
                  testName,
                  message,
                  success: true,
                  responseTime,
                  replyContent: content.substring(0, 200),
                  timestamp: new Date().toISOString(),
                });
              }

              resolve({
                success: true,
                responseTime,
                content,
              });
            } catch {
              console.log("❌ 响应解析失败");
              console.log(`📄 原始响应: ${response_data.substring(0, 100)}...`);
              resolve({
                success: false,
                error: "响应解析失败",
              });
            }
          } else {
            console.log(`❌ HTTP 错误: ${res.statusCode}`);
            console.log(`📄 错误详情: ${response_data.substring(0, 100)}...`);
            resolve({
              success: false,
              error: `HTTP ${res.statusCode}`,
            });
          }
        });
      });

      req.on("error", (error) => {
        console.log(`❌ 请求失败: ${error.message}`);
        resolve({
          success: false,
          error: error.message,
        });
      });

      req.setTimeout(20000, () => {
        req.destroy();
        console.log("❌ 请求超时");
        resolve({
          success: false,
          error: "请求超时",
        });
      });

      req.write(data);
      req.end();
    });
  }

  async runInteractiveTest() {
    console.log("🎯 开始实时聊天测试");
    console.log('📝 输入消息进行测试，输入 "exit" 退出，输入 "help" 查看帮助');
    console.log("🔗 会话 ID:", this.sessionId);
    console.log("─".repeat(60));

    const rl = readline.createInterface({
      input: process.stdin,
      output: process.stdout,
    });

    const askQuestion = (query) => {
      return new Promise((resolve) => rl.question(query, resolve));
    };

    while (true) {
      try {
        const input = await askQuestion("🤖 你: ");

        if (input.toLowerCase() === "exit") {
          console.log("👋 退出测试");
          break;
        }

        if (input.toLowerCase() === "help") {
          this.showHelp();
          continue;
        }

        if (input.toLowerCase() === "status") {
          this.showStatus();
          continue;
        }

        if (input.toLowerCase() === "history") {
          this.showHistory();
          continue;
        }

        if (input.toLowerCase() === "test") {
          await this.runQuickTest();
          continue;
        }

        if (input.trim() === "") {
          continue;
        }

        await this.sendMessage(input);
      } catch (error) {
        console.log("❌ 测试过程中发生错误:", error.message);
      }
    }

    rl.close();
    this.generateFinalReport();
  }

  showHelp() {
    console.log("\n📋 帮助信息:");
    console.log("=============");
    console.log("🔸 直接输入消息进行聊天测试");
    console.log('🔸 输入 "help" - 显示此帮助信息');
    console.log('🔸 输入 "status" - 显示测试状态');
    console.log('🔸 输入 "history" - 显示聊天历史');
    console.log('🔸 输入 "test" - 运行快速测试套件');
    console.log('🔸 输入 "exit" - 退出测试');
    console.log("");
  }

  showStatus() {
    console.log("\n📊 测试状态:");
    console.log("=============");
    console.log(`🔗 会话 ID: ${this.sessionId}`);
    console.log(`📝 消息数量: ${this.messageHistory.length}`);
    console.log(`✅ 成功测试: ${this.testResults.filter((r) => r.success).length}`);
    console.log(`❌ 失败测试: ${this.testResults.filter((r) => !r.success).length}`);

    if (this.testResults.length > 0) {
      const avgResponseTime =
        this.testResults
          .filter((r) => r.success && r.responseTime)
          .reduce((sum, r) => sum + r.responseTime, 0) /
        this.testResults.filter((r) => r.success).length;
      console.log(`⏱️  平均响应时间: ${Math.round(avgResponseTime)}ms`);
    }
    console.log("");
  }

  showHistory() {
    console.log("\n📜 聊天历史:");
    console.log("=============");

    this.messageHistory.forEach((msg, index) => {
      const role = msg.role === "user" ? "🤖 你" : "🤖 AI";
      const time = new Date(msg.timestamp).toLocaleTimeString();
      const responseTime = msg.responseTime ? ` (${msg.responseTime}ms)` : "";
      console.log(
        `${index + 1}. ${role} [${time}]${responseTime}: ${msg.content.substring(0, 100)}...`,
      );
    });

    console.log("");
  }

  async runQuickTest() {
    console.log("\n🧪 运行快速测试套件...");
    console.log("─".repeat(40));

    const quickTests = [
      { name: "身份测试", message: "你好，请简单介绍一下你自己" },
      { name: "能力测试", message: "你能做哪些事情？" },
      { name: "创意测试", message: "请说一句鼓励的话" },
    ];

    for (const test of quickTests) {
      await this.sendMessage(test.message, test.name);
      console.log("⏳ 等待 2 秒...");
      await new Promise((resolve) => setTimeout(resolve, 2000));
    }

    console.log("✅ 快速测试完成\n");
  }

  generateFinalReport() {
    console.log("\n📊 最终测试报告");
    console.log("=".repeat(50));

    const totalTests = this.testResults.length;
    const successfulTests = this.testResults.filter((r) => r.success).length;
    const successRate = totalTests > 0 ? ((successfulTests / totalTests) * 100).toFixed(1) : 0;

    console.log(`📈 总测试数: ${totalTests}`);
    console.log(`✅ 成功测试: ${successfulTests}`);
    console.log(`❌ 失败测试: ${totalTests - successfulTests}`);
    console.log(`📊 成功率: ${successRate}%`);

    if (successfulTests > 0) {
      const avgResponseTime =
        this.testResults
          .filter((r) => r.success && r.responseTime)
          .reduce((sum, r) => sum + r.responseTime, 0) / successfulTests;

      console.log(`⏱️  平均响应时间: ${Math.round(avgResponseTime)}ms`);

      // 性能评级
      let rating = "需要优化";
      if (avgResponseTime < 3000) {
        rating = "优秀";
      } else if (avgResponseTime < 6000) {
        rating = "良好";
      } else if (avgResponseTime < 10000) {
        rating = "一般";
      } else {
        rating = "可接受";
      }

      console.log(`🏆 性能评级: ${rating}`);
    }

    console.log(`📝 总消息数: ${this.messageHistory.length}`);
    console.log(`🔗 会话 ID: ${this.sessionId}`);

    // 保存报告
    try {
      const fs = require("fs");
      const report = {
        sessionId: this.sessionId,
        timestamp: new Date().toISOString(),
        summary: {
          totalTests,
          successfulTests,
          failedTests: totalTests - successfulTests,
          successRate: parseFloat(successRate),
          avgResponseTime:
            successfulTests > 0
              ? Math.round(
                  this.testResults
                    .filter((r) => r.success && r.responseTime)
                    .reduce((sum, r) => sum + r.responseTime, 0) / successfulTests,
                )
              : 0,
          totalMessages: this.messageHistory.length,
        },
        results: this.testResults,
        history: this.messageHistory,
      };

      fs.writeFileSync(
        "/Users/arksong/ClawMan/realtime-chat-test-report.json",
        JSON.stringify(report, null, 2),
      );
      console.log("\n📄 详细报告已保存: /Users/arksong/ClawMan/realtime-chat-test-report.json");
    } catch (error) {
      console.log("\n⚠️  无法保存报告文件:", error.message);
    }

    console.log("\n🎉 实时聊天测试完成！");
  }
}

// 启动实时测试
console.log("🚀 启动 OpenClaw 实时聊天测试...\n");

const tester = new RealtimeChatTest();
tester.runInteractiveTest().catch(console.error);
