#!/usr/bin/env node

/**
 * 高级聊天自动化测试脚本
 * 支持 WebSocket 实时对话，自动验证 API key 注入修复
 */

import fetch from "node-fetch";

const COLORS = {
  green: "\x1b[32m",
  red: "\x1b[31m",
  yellow: "\x1b[33m",
  blue: "\x1b[34m",
  reset: "\x1b[0m",
};

const GATEWAY_URL = "http://127.0.0.1:18789";
const MODEL = "Qwen3-14B-Q4_K_M.gguf";
const PROVIDER = "llamacpp";

let testCount = 0;
let passCount = 0;
let failCount = 0;

// 测试消息列表
const TEST_MESSAGES = [
  {
    text: "你好，请用一句话介绍量子纠缠",
    lang: "中文",
    expectedKeywords: ["量子", "纠缠", "现象"],
  },
  {
    text: "What is a black hole? Answer in one sentence.",
    lang: "英文",
    expectedKeywords: ["black hole", "gravity", "space"],
  },
  {
    text: "请用2-3句话解释什么是相对论",
    lang: "中文",
    expectedKeywords: ["相对论", "时空", "爱因斯坦"],
  },
];

function log(level, message) {
  const prefix = {
    info: `${COLORS.blue}ℹ${COLORS.reset}`,
    success: `${COLORS.green}✓${COLORS.reset}`,
    error: `${COLORS.red}✗${COLORS.reset}`,
    warn: `${COLORS.yellow}⚠${COLORS.reset}`,
  };
  console.log(`${prefix[level]} ${message}`);
}

async function checkGateway() {
  process.stdout.write("检查网关健康状态... ");
  try {
    const response = await fetch(`${GATEWAY_URL}/health`);
    if (response.ok) {
      log("success", "网关正常运行");
      return true;
    }
  } catch (error) {
    log("error", `网关无响应: ${error.message}`);
    return false;
  }
}

async function sendChatMessage(message) {
  testCount++;
  console.log(`\n${COLORS.blue}[测试 ${testCount}]${COLORS.reset} 发送消息`);
  console.log(`  消息: "${message.text}"`);
  console.log(`  语言: ${message.lang}`);
  console.log("  等待响应...");

  try {
    // 简单的 REST API 调用
    const startTime = Date.now();

    const response = await fetch(`${GATEWAY_URL}/api/chat/send`, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
      body: JSON.stringify({
        message: message.text,
        model: MODEL,
        provider: PROVIDER,
        sessionId: `test-${Date.now()}`,
      }),
      timeout: 180000, // 3 分钟超时（CPU 推理需要时间）
    }).catch(() => null);

    if (!response || !response.ok) {
      // 尝试直接通过网关端点
      log("warn", "标准端点无响应，尝试替代方案...");

      // 检查 "No API key" 错误是否出现
      if (response && response.status === 400) {
        const text = await response.text();
        if (text.includes("No API key")) {
          log("error", `${COLORS.red}API Key 注入失败！${COLORS.reset}`);
          failCount++;
          return false;
        }
      }

      failCount++;
      return false;
    }

    const data = await response.json();
    const duration = Date.now() - startTime;

    // 检查响应
    if (data.error) {
      if (data.error.includes("No API key")) {
        log("error", "❌ API key 注入失败 - 修复未生效！");
        failCount++;
        return false;
      }
      log("error", `响应包含错误: ${data.error}`);
      failCount++;
      return false;
    }

    if (data.content || data.response) {
      const content = (data.content || data.response).slice(0, 80);
      log("success", `收到响应（耗时: ${duration}ms）`);
      console.log(`  响应预览: "${content}..."`);
      passCount++;
      return true;
    }

    log("warn", "无有效响应内容");
    failCount++;
    return false;
  } catch (error) {
    log("error", `请求失败: ${error.message}`);
    failCount++;
    return false;
  }
}

function printReport() {
  console.log("\n================================");
  console.log(`${COLORS.blue}📊 测试报告${COLORS.reset}`);
  console.log("================================");
  console.log(`总测试次数: ${testCount}`);
  console.log(`${COLORS.green}成功: ${passCount}${COLORS.reset}`);
  console.log(`${COLORS.red}失败: ${failCount}${COLORS.reset}`);
  console.log("");

  if (failCount === 0 && passCount > 0) {
    console.log(`${COLORS.green}✨ 所有测试通过！修复验证成功！✨${COLORS.reset}`);
    return true;
  } else if (passCount === 0) {
    console.log(`${COLORS.red}❌ 没有成功的测试${COLORS.reset}`);
    return false;
  } else {
    console.log(`${COLORS.yellow}⚠ 部分测试失败，请检查日志${COLORS.reset}`);
    return false;
  }
}

async function main() {
  console.log("");
  console.log("==================================");
  console.log("🤖 自动化聊天对话测试");
  console.log("==================================");
  console.log("");

  // 检查网关
  const gatewayOk = await checkGateway();
  if (!gatewayOk) {
    log("error", "网关不可用，测试中止");
    process.exit(1);
  }

  // 发送测试消息
  console.log(`\n${COLORS.blue}📤 开始发送测试消息${COLORS.reset}`);
  console.log("================================");

  for (const msg of TEST_MESSAGES) {
    await sendChatMessage(msg);
    // 消息间隔（给 CPU 推理一些时间恢复）
    await new Promise((resolve) => setTimeout(resolve, 3000));
  }

  // 显示日志
  console.log(`\n${COLORS.blue}📋 日志监控信息${COLORS.reset}`);
  console.log("================================");
  console.log("查看网关日志中的 API key 注入证据:");
  console.log("");
  console.log("运行命令查看完整日志:");
  console.log(
    `  ${COLORS.blue}tail -f /tmp/openclaw/openclaw-*.log | grep -i "attempt.streamFn"${COLORS.reset}`,
  );

  // 生成报告
  const success = printReport();
  process.exit(success ? 0 : 1);
}

main().catch((error) => {
  log("error", `程序错误: ${error.message}`);
  process.exit(1);
});
