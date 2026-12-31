import assert from "node:assert/strict";
import test from "node:test";
import {
  ONBOARDING_STEP_COUNT,
  clampOnboardingStep,
  isLastOnboardingStep,
  nextOnboardingStep,
  prevOnboardingStep,
  shouldAutoOpenOnboarding,
} from "../src/features/onboarding/state.ts";

test("auto-opens onboarding only when completion flag is absent or not '1'", () => {
  assert.equal(shouldAutoOpenOnboarding(null), true);
  assert.equal(shouldAutoOpenOnboarding(undefined), true);
  assert.equal(shouldAutoOpenOnboarding(""), true);
  assert.equal(shouldAutoOpenOnboarding("0"), true);
  assert.equal(shouldAutoOpenOnboarding("1"), false);
});

test("clamps onboarding step safely within valid range", () => {
  assert.equal(ONBOARDING_STEP_COUNT, 3);
  assert.equal(clampOnboardingStep(-5), 0);
  assert.equal(clampOnboardingStep(Number.NaN), 0);
  assert.equal(clampOnboardingStep(1.9), 1);
  assert.equal(clampOnboardingStep(0), 0);
  assert.equal(clampOnboardingStep(2), 2);
  assert.equal(clampOnboardingStep(99), 2);
});

test("steps forward, backward, and detects final step", () => {
  assert.equal(nextOnboardingStep(0), 1);
  assert.equal(nextOnboardingStep(1), 2);
  assert.equal(nextOnboardingStep(2), 2);

  assert.equal(prevOnboardingStep(2), 1);
  assert.equal(prevOnboardingStep(1), 0);
  assert.equal(prevOnboardingStep(0), 0);

  assert.equal(isLastOnboardingStep(0), false);
  assert.equal(isLastOnboardingStep(1), false);
  assert.equal(isLastOnboardingStep(2), true);
});
