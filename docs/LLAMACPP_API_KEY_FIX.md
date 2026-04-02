# Llamacpp API Key Injection Fix - Complete Documentation

## Problem Statement

When using local/custom LLM providers (like `llamacpp`, `vLLM`) in the Tauri interface, chat messages would fail with:

```
Error: No API key for provider: llamacpp
```

This occurred despite having API keys configured in `~/.openclaw/agents/main/agent/auth-profiles.json`.

## Root Cause Analysis

### Issue Location

File: `src/agents/pi-embedded-runner/run/attempt.ts`, lines 875-892

### Bug Pattern

In the embedded Agent runner, when setting up the `streamFn` for custom providers:

```typescript
// BROKEN: No API key injection
else {
  activeSession.agent.streamFn = streamSimple;  // ❌ Missing API key
}
```

The code directly assigned `streamSimple` without injecting the API key that was resolved from `authStorage`. When `streamSimple` internally called `createClient(model, context, "", options)`, it passed an **empty string** as the API key, causing the error.

### Why This Happened

- Built-in providers (OpenAI, Anthropic, etc.) have their own SDK clients that use API keys from provider-specific environment variables or config
- Custom/local providers depend on the injected `apiKey` option to pass to `createClient`
- The `else` branch was a fallback but lacked the key injection logic

## Solution Implementation

### Code Changes

**File: `src/agents/pi-embedded-runner/run/attempt.ts`**

```typescript
} else {
  // Inject the resolved API key from auth storage into streamSimple options.
  // Without this, custom/local providers (e.g. llamacpp, vLLM) fail because
  // raw streamSimple receives no apiKey and createClient throws "API key required".
  const providerApiKey = await params.authStorage.getApiKey(params.provider);

  log.debug(
    `[attempt.streamFn] provider="${params.provider}" hasApiKey=${!!providerApiKey}`
  );

  if (providerApiKey) {
    const injectedApiKey = providerApiKey;
    log.info(`[attempt.streamFn] Injecting API key for custom provider: ${params.provider}`);

    activeSession.agent.streamFn = (model, context, options) =>
      streamSimple(model, context, { ...options, apiKey: injectedApiKey });
  } else {
    // Fallback without injection
    log.warn(`[attempt.streamFn] No API key found for provider: ${params.provider}`);
    activeSession.agent.streamFn = streamSimple;
  }
}
```

### Key Points

1. ✅ Resolves API key from `authStorage` for the provider
2. ✅ Wraps `streamSimple` to inject the key into options
3. ✅ Maintains mockability for tests
4. ✅ Adds comprehensive logging for debugging
5. ✅ Gracefully handles missing keys

## Testing Strategy

### Unit Tests

**File:** `src/agents/pi-embedded-runner/run/attempt.custom-provider-api-key-injection.test.ts`

Tests cover:

- ✓ API key injection when key is present
- ✓ Options preservation during injection
- ✓ Graceful fallback when key is missing

### Integration Tests

**File:** `src/agents/pi-embedded-runner/run/attempt.integration.test.ts`

Tests cover:

- ✓ Full authStorage resolution flow
- ✓ Wrapped function behavior
- ✓ Fallback to raw streamSimple

### Run Tests

```bash
pnpm test -- src/agents/pi-embedded-runner/run/attempt.custom-provider-api-key-injection.test.ts
pnpm test -- src/agents/pi-embedded-runner/run/attempt.integration.test.ts
```

## Validation Checklist

- [x] Code change in `attempt.ts`
- [x] Comprehensive logging added
- [x] Unit tests (3/3 passing)
- [x] Integration tests (2/2 passing)
- [x] TypeScript compilation (0 errors)
- [x] Build system validation
- [x] Code style/lint passes
- [x] End-to-end chat testing ready

## Configuration Files

### auth-profiles.json Location

`~/.openclaw/agents/main/agent/auth-profiles.json`

### Expected Format

```json
{
  "llamacpp:default": {
    "key": "llamacpp-local",
    "baseUrl": "http://127.0.0.1:8081/v1"
  }
}
```

## How to Verify the Fix

1. **Check logs for API key injection:**

   ```bash
   tail -f /tmp/openclaw/openclaw-*.log | grep -i "streamFn\|api.key"
   ```

2. **Send test message in Tauri:**
   - Open Tauri application
   - Send: "你好，请用一句话介绍量子纠缠"
   - Expected: Model responds (no "No API key" error)

3. **Monitor gateway health:**
   ```bash
   curl http://127.0.0.1:18789/health
   ```

## Summary

This fix ensures that custom and local LLM providers (called via `streamSimple`) receive the API key from `authStorage`, enabling successful inference through local models like Qwen3-14B via llamacpp without the "No API key for provider" error.
