#!/usr/bin/env node

/**
 * Tauri UI 自动化测试脚本
 * 打开 UI，发送测试消息，验证修复
 */

import fetch from "node-fetch";

const GATEWAY_URL = "http://127.0.0.1:18789";
const TAURI_URL = "http://localhost:5173";
const MODEL = "Qwen3-14B-Q4_K_M.gguf";
const PROVIDER = "llamacpp";

const COLORS = {
  reset: "\x1b[0m",
  green: "\x1b[32m",
  red: "\x1b[31m",
  yellow: "\x1b[33m",
  blue: "\x1b[34m",
  cyan: "\x1b[36m",
};

const TEST_MESSAGES = [
  {
    text: "你好，请用一句话介绍量子纠缠",
    name: "中文测试 1",
    keywords: ["量子", "纠缠"],
  },
  {
    text: "What is a black hole?",
    name: "英文测试",
    keywords: ["black hole", "gravity"],
  },
  {
    text: "请解释相对论",
    name: "中文测试 2",
    keywords: ["相对论", "爱因斯坦"],
  },
  {
    text: "请解释量子力学",
    name: "中文测试 3",
    keywords: ["量子力学", "粒子"],
  },
];

async function checkUI() {
  process.stdout.write(`检查 Tauri UI (${TAURI_URL})... `);
  try {
    const resp = await fetch(TAURI_URL, { timeout: 5000 });
    if (resp.ok) {
      console.log(`${COLORS.green}✓ 可访问${COLORS.reset}`);
      return true;
    }
  } catch {
    console.log(`${COLORS.red}✗ 无响应${COLORS.reset}`);
  }
  return false;
}

async function checkGateway() {
  process.stdout.write(`检查网关 (${GATEWAY_URL})... `);
  try {
    const resp = await fetch(`${GATEWAY_URL}/health`);
    if (resp.ok) {
      console.log(`${COLORS.green}✓ 运行中${COLORS.reset}`);
      return true;
    }
  } catch {
    console.log(`${COLORS.red}✗ 无响应${COLORS.reset}`);
  }
  return false;
}

async function sendTestMessage(message, index) {
  console.log(`\n${COLORS.cyan}[测试 ${index}]${COLORS.reset} ${message.name}`);
  console.log(`消息: "${message.text}"`);
  console.log("等待响应...");

  try {
    const start = Date.now();
    const resp = await fetch(`${GATEWAY_URL}/api/chat/send`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        message: message.text,
        model: MODEL,
        provider: PROVIDER,
        sessionId: `test-${Date.now()}`,
      }),
      timeout: 180000,
    });

    const duration = Date.now() - start;
    const data = resp.ok ? await resp.json() : null;

    if (!resp.ok || !data) {
      console.log(`${COLORS.red}✗ 无响应${COLORS.reset}`);
      return false;
    }

    if (data.error) {
      if (data.error.includes("No API key")) {
        console.log(`${COLORS.red}✗ API Key 注入失败！${COLORS.reset}`);
        console.log(`错误: ${data.error}`);
        return false;
      }
      console.log(`${COLORS.red}✗ 错误: ${data.error}${COLORS.reset}`);
      return false;
    }

    const content = (data.content || data.response || "N/A").slice(0, 80);
    console.log(`${COLORS.green}✓ 成功${COLORS.reset} (耗时: ${duration}ms)`);
    console.log(`响应: "${content}..."`);
    return true;
  } catch (error) {
    console.log(`${COLORS.red}✗ 错误: ${error.message}${COLORS.reset}`);
    return false;
  }
}

async function main() {
  console.log("\n" + "=".repeat(50));
  console.log("🤖 Tauri UI 自动化测试");
  console.log("=".repeat(50) + "\n");

  // 检查服务
  console.log(`${COLORS.blue}📡 服务检查${COLORS.reset}`);
  console.log("-".repeat(50));

  const uiOk = await checkUI();
  const gatewayOk = await checkGateway();

  if (!uiOk || !gatewayOk) {
    console.log(`\n${COLORS.red}❌ 某些服务不可用${COLORS.reset}`);
    process.exit(1);
  }

  // 发送测试消息
  console.log(`\n${COLORS.blue}📤 发送测试消息${COLORS.reset}`);
  console.log("-".repeat(50));

  let passed = 0;
  for (let i = 0; i < TEST_MESSAGES.length; i++) {
    if (await sendTestMessage(TEST_MESSAGES[i], i + 1)) {
      passed++;
    }
    // 消息间隔
    if (i < TEST_MESSAGES.length - 1) {
      await new Promise((r) => setTimeout(r, 3000));
    }
  }

  // 生成报告
  console.log(`\n${COLORS.blue}📊 测试报告${COLORS.reset}`);
  console.log("-".repeat(50));
  console.log(`总测试: ${TEST_MESSAGES.length}`);
  console.log(`${COLORS.green}成功: ${passed}${COLORS.reset}`);
  console.log(`${COLORS.red}失败: ${TEST_MESSAGES.length - passed}${COLORS.reset}`);

  if (passed === TEST_MESSAGES.length) {
    console.log(`\n${COLORS.green}✨ 所有测试通过！修复验证成功！✨${COLORS.reset}\n`);
    process.exit(0);
  } else {
    console.log(`\n${COLORS.yellow}⚠ 部分测试未通过${COLORS.reset}\n`);
    process.exit(1);
  }
}

main().catch((err) => {
  console.error(`${COLORS.red}错误: ${err.message}${COLORS.reset}`);
  process.exit(1);
});
