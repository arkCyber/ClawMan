import http from "http";

const LLAMACPP_URL = "http://127.0.0.1:8081/v1/chat/completions";

// 创建聊天 API 代理服务器
const server = http.createServer(async (req, res) => {
  // 设置 CORS 头
  res.setHeader("Access-Control-Allow-Origin", "*");
  res.setHeader("Access-Control-Allow-Methods", "GET, POST, OPTIONS");
  res.setHeader("Access-Control-Allow-Headers", "Content-Type, Authorization");

  if (req.method === "OPTIONS") {
    res.writeHead(200);
    res.end();
    return;
  }

  // 只处理 POST 请求
  if (req.method !== "POST") {
    res.writeHead(405, { "Content-Type": "application/json" });
    res.end(JSON.stringify({ error: "Method not allowed" }));
    return;
  }

  // 只处理聊天端点
  if (req.url !== "/api/chat" && req.url !== "/api/v1/chat/completions") {
    res.writeHead(404, { "Content-Type": "application/json" });
    res.end(JSON.stringify({ error: "Not found" }));
    return;
  }

  try {
    // 解析请求体
    let body = "";
    req.on("data", (chunk) => {
      body += chunk.toString();
    });

    req.on("end", async () => {
      try {
        const requestData = JSON.parse(body);

        // 直接转发到 llama.cpp
        const llamaResponse = await fetch(LLAMACPP_URL, {
          method: "POST",
          headers: {
            "Content-Type": "application/json",
          },
          body: JSON.stringify({
            model: "Qwen3-14B-Q4_K_M.gguf",
            messages: requestData.messages || [{ role: "user", content: requestData.message }],
            stream: false,
            max_tokens: 500,
          }),
        });

        if (llamaResponse.ok) {
          const responseData = await llamaResponse.json();
          res.writeHead(200, { "Content-Type": "application/json" });
          res.end(JSON.stringify(responseData));
        } else {
          const errorText = await llamaResponse.text();
          res.writeHead(llamaResponse.status, { "Content-Type": "application/json" });
          res.end(JSON.stringify({ error: errorText }));
        }
      } catch (error) {
        console.error("Chat proxy error:", error);
        res.writeHead(500, { "Content-Type": "application/json" });
        res.end(JSON.stringify({ error: "Internal server error" }));
      }
    });
  } catch (error) {
    console.error("Request parsing error:", error);
    res.writeHead(400, { "Content-Type": "application/json" });
    res.end(JSON.stringify({ error: "Bad request" }));
  }
});

const PORT = 18790;
server.listen(PORT, "127.0.0.1", () => {
  console.log(`🚀 Chat API Proxy running on http://127.0.0.1:${PORT}`);
  console.log(`📱 Endpoints:`);
  console.log(`   - http://127.0.0.1:${PORT}/api/chat`);
  console.log(`   - http://127.0.0.1:${PORT}/api/v1/chat/completions`);
  console.log(`🔗 Proxying to: ${LLAMACPP_URL}`);
});

// 优雅关闭
process.on("SIGINT", () => {
  console.log("\n🛑 Shutting down Chat API Proxy...");
  server.close(() => {
    console.log("✅ Chat API Proxy stopped");
    process.exit(0);
  });
});
