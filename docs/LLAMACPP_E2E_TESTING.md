# End-to-End Testing Guide for Llamacpp API Key Fix

## Quick Test (5 minutes)

### Prerequisites

- llama-server running on port 8081 with Qwen3-14B model
- OpenClaw gateway running on port 18789
- Tauri application running on port 5173

### Steps

1. **Verify Services Running:**

   ```bash
   curl -s http://127.0.0.1:18789/health | jq .
   curl -s http://127.0.0.1:8081/health | jq .
   ```

2. **Open Tauri Chat Interface:**
   - Start Tauri: `pnpm tauri dev` or open bundled app
   - Navigate to Chat section
   - Verify model shows: `Qwen3-14B-Q4_K_M.gguf`

3. **Send Test Messages:**

   **Message 1 (Chinese):**

   ```
   你好，请用一句话介绍量子纠缠
   ```

   Expected: 2-3 sentence response in Chinese about quantum entanglement

   **Message 2 (English):**

   ```
   What is a black hole? Answer in one sentence.
   ```

   Expected: 1 sentence response in English about black holes

   **Message 3 (Reasoning):**

   ```
   请用2-3句话解释什么是相对论
   ```

   Expected: 2-3 sentence explanation of relativity

4. **Verify Success:**
   - ✓ Messages display in chat
   - ✓ Model streams responses
   - ✓ **NO "No API key for provider" error**
   - ✓ Responses are meaningful

### Timeout Expectations

- First message: 90-120 seconds (model warmup)
- Subsequent: 60-90 seconds (CPU inference)

## Comprehensive Testing (15 minutes)

### 1. Unit Test Validation

```bash
echo "Running API key injection unit tests..."
pnpm test -- \
  src/agents/pi-embedded-runner/run/attempt.custom-provider-api-key-injection.test.ts \
  --reporter=verbose

# Expected output:
# ✓ injects API key into streamSimple for custom providers
# ✓ passes through existing options when injecting API key
# ✓ handles missing API key gracefully by using raw streamSimple
```

### 2. Integration Test Validation

```bash
echo "Running integration tests..."
pnpm test -- \
  src/agents/pi-embedded-runner/run/attempt.integration.test.ts \
  --reporter=verbose

# Expected output:
# ✓ resolves and injects API key for llamacpp provider
# ✓ falls back to raw streamSimple when authStorage returns undefined
```

### 3. Build Validation

```bash
echo "Building project..."
pnpm build

# Should complete without errors
```

### 4. Type Checking

```bash
echo "Running TypeScript checks..."
pnpm tsgo src/agents/pi-embedded-runner/run/attempt.ts

# Should output: no errors
```

### 5. Log Analysis

During test message sending, monitor logs:

```bash
# Terminal 1: Watch gateway logs
tail -f /tmp/openclaw/openclaw-*.log | grep -E "\[attempt\.streamFn\]|apiKey"

# Expected output:
# [attempt.streamFn] provider="llamacpp" hasApiKey=true keyLength=15
# [attempt.streamFn] Injecting API key for custom provider: llamacpp
# [attempt.streamFn.wrapped] Calling streamSimple for model="Qwen3-14B-Q4_K_M.gguf" with injected apiKey
```

## Test Report Template

```
===========================================
LLAMACPP API KEY INJECTION - TEST REPORT
===========================================

Date: [date]
Tester: [name]

UNIT TESTS:
  Custom Provider Injection: [PASS/FAIL]
  Options Preservation:      [PASS/FAIL]
  Missing Key Handling:      [PASS/FAIL]

INTEGRATION TESTS:
  AuthStorage Resolution: [PASS/FAIL]
  Wrapped Function Behavior: [PASS/FAIL]

SYSTEM TESTS:
  Build Success:     [PASS/FAIL]
  Type Checks:       [PASS/FAIL]
  Lint & Format:     [PASS/FAIL]

E2E CHAT TESTS:
  Message 1 (Chinese):  [PASS/FAIL] - Response: [summary]
  Message 2 (English):  [PASS/FAIL] - Response: [summary]
  Message 3 (Complex):  [PASS/FAIL] - Response: [summary]

LOGS VERIFICATION:
  API Key Injection Logged: [YES/NO]
  No Error Messages:        [YES/NO]
  Model Call Logged:        [YES/NO]

OVERALL: [PASS/FAIL]

Notes:
[any issues or observations]
```

## Troubleshooting

### Symptom: Still seeing "No API key for provider" error

**Solution 1: Rebuild and restart gateway**

```bash
pnpm build
pkill -f "openclaw gateway" || true
sleep 2
LLAMACPP_API_KEY=llamacpp-local node dist/cli.js gateway run --port 18789 --bind loopback
```

**Solution 2: Verify auth-profiles.json**

```bash
cat ~/.openclaw/agents/main/agent/auth-profiles.json | grep -A2 "llamacpp"
# Should show: "key": "llamacpp-local" or valid value
```

**Solution 3: Check gateway logs for actual error**

```bash
tail -100 /tmp/openclaw/openclaw-*.log | grep -i "error\|key"
```

### Symptom: Model not responding

**Solution: Monitor llama-server logs**

```bash
tail -50 /tmp/llama-server-8081.log
# Look for CPU utilization and inference progress
```

## Success Criteria

✅ All unit tests pass
✅ All integration tests pass  
✅ Build completes without errors
✅ Type checking shows 0 errors
✅ At least one E2E chat message succeeds
✅ Logs show API key injection happening
✅ No "No API key" errors in output
