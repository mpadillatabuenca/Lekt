export const ONBOARDING_STORAGE_KEY = "lekt-onboarding-done";
export const ONBOARDING_STEP_COUNT = 3;

export type OnboardingStep = 0 | 1 | 2;

export function shouldAutoOpenOnboarding(storedValue: string | null | undefined): boolean {
  return storedValue !== "1";
}

export function clampOnboardingStep(step: number): OnboardingStep {
  if (!Number.isFinite(step)) return 0;
  const floored = Math.floor(step);
  if (floored <= 0) return 0;
  if (floored >= ONBOARDING_STEP_COUNT - 1) return (ONBOARDING_STEP_COUNT - 1) as OnboardingStep;
  return floored as OnboardingStep;
}

export function nextOnboardingStep(step: OnboardingStep): OnboardingStep {
  return clampOnboardingStep(step + 1);
}

export function prevOnboardingStep(step: OnboardingStep): OnboardingStep {
  return clampOnboardingStep(step - 1);
}

export function isLastOnboardingStep(step: OnboardingStep): boolean {
  return step === ONBOARDING_STEP_COUNT - 1;
}
