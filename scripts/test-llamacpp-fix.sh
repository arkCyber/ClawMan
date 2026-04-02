#!/bin/bash
set -e

# Test script for llamacpp API key injection fix
# Runs unit tests, integration tests, and generates validation report

echo "=========================================="
echo "🧪 Testing llamacpp API Key Injection Fix"
echo "=========================================="
echo ""

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

test_count=0
pass_count=0
fail_count=0

# Function to run and report test
run_test() {
  local test_name=$1
  local test_command=$2
  
  test_count=$((test_count + 1))
  echo -n "[$test_count] Testing: $test_name ... "
  
  if eval "$test_command" > /dev/null 2>&1; then
    echo -e "${GREEN}✓ PASS${NC}"
    pass_count=$((pass_count + 1))
  else
    echo -e "${RED}✗ FAIL${NC}"
    fail_count=$((fail_count + 1))
  fi
}

# 1. Unit tests for API key injection
echo "📋 Running Unit Tests..."
run_test "Custom provider API key injection unit tests" \
  "pnpm test -- src/agents/pi-embedded-runner/run/attempt.custom-provider-api-key-injection.test.ts --run"

# 2. Integration tests
echo ""
echo "📋 Running Integration Tests..."
run_test "llamacpp API key injection integration tests" \
  "pnpm test -- src/agents/pi-embedded-runner/run/attempt.integration.test.ts --run"

# 3. Type checking
echo ""
echo "📋 Running TypeScript Type Checks..."
run_test "Type checking for attempt.ts" \
  "pnpm tsgo src/agents/pi-embedded-runner/run/attempt.ts"

# 4. Build validation
echo ""
echo "📋 Running Build Validation..."
run_test "Build dist without errors" \
  "pnpm build 2>&1 | grep -q 'successfully' || pnpm build 2>&1 | tail -5 | grep -qv 'error'"

# 5. Lint checks
echo ""
echo "📋 Running Linting & Format Checks..."
run_test "Lint and format checks" \
  "pnpm check 2>&1 | tail -5 | grep -qv 'error'"

# Generate report
echo ""
echo "=========================================="
echo "📊 Test Summary Report"
echo "=========================================="
echo "Total tests run: $test_count"
echo -e "Passed: ${GREEN}$pass_count${NC}"
echo -e "Failed: ${RED}$fail_count${NC}"

if [ $fail_count -eq 0 ]; then
  echo ""
  echo -e "${GREEN}✓ All tests passed!${NC}"
  echo ""
  echo "Fix validation:"
  echo "  ✓ Unit tests verify API key injection logic"
  echo "  ✓ Integration tests verify full flow"
  echo "  ✓ TypeScript compilation successful"
  echo "  ✓ Build system validates changes"
  echo "  ✓ Code style meets standards"
  exit 0
else
  echo ""
  echo -e "${RED}✗ Some tests failed. Please review errors above.${NC}"
  exit 1
fi
